use proc_macro2::TokenStream;
use quote::quote;
use syn::{FnArg, Ident, ItemFn, Type, TypePath, TypeReference};

use crate::utils::{erase_db_lifetime, extract_fn_args};

pub fn query_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
  /* Extract and validate database type from attribute */
  let db_typ = match extract_database_typ(attr) {
    Ok(db_typ) => db_typ,
    Err(error) => return error.to_compile_error(),
  };

  /* Extract query function */
  let func = match syn::parse2::<ItemFn>(item) {
    Ok(func) => func,
    Err(error) => return error.to_compile_error(),
  };

  /* Validate 'db lifetime */
  let has_db_lifetime = func
    .sig
    .generics
    .lifetimes()
    .any(|param| param.lifetime.ident == "db");
  if !has_db_lifetime {
    return syn::Error::new_spanned(
      &func.sig,
      r#"#[query] function must be generic over 'db, e.g. fn foo<'db>(...)"#,
    )
    .to_compile_error();
  }

  /* Validate first arg is &'db DB */
  let all_args: Vec<_> = func.sig.inputs.iter().collect();
  if all_args.is_empty() {
    return syn::Error::new_spanned(
      &func.sig,
      "query function must take &'db DB as first argument",
    )
    .to_compile_error();
  }

  let db_arg = all_args[0];
  if let FnArg::Typed(pattern_typ) = db_arg {
    if let Type::Reference(TypeReference { lifetime, .. }) = pattern_typ.ty.as_ref() {
      let has_db_lifetime = lifetime.as_ref().is_some_and(|lt| lt.ident == "db");
      if !has_db_lifetime {
        return syn::Error::new_spanned(db_arg, "first argument must be &'db DB")
          .to_compile_error();
      }
    } else {
      return syn::Error::new_spanned(db_arg, "first argument must be a reference to a database")
        .to_compile_error();
    }
  }

  /* Validate return type */
  let ret_typ = match &func.sig.output {
    syn::ReturnType::Type(_, typ) => typ.as_ref(),
    syn::ReturnType::Default => {
      return syn::Error::new_spanned(&func.sig, "query function must have a return type")
        .to_compile_error();
    }
  };

  /* Extract key args (all args after db) */
  let key_args: Vec<_> = all_args[1..].to_vec();
  let key_infos = extract_fn_args(&key_args);
  let key_names: Vec<_> = key_infos.iter().map(|info| info.name).collect();
  let key_typs: Vec<_> = key_infos.iter().map(|info| info.typ).collect();

  let mod_name = &func.sig.ident;
  let func_name = &func.sig.ident;
  let func_visibility = &func.vis;
  let func_block = &func.block;

  let stored_ret_typ = erase_db_lifetime(ret_typ);
  let stored_key_typs: Vec<_> = key_typs.iter().map(|t| erase_db_lifetime(t)).collect();
  let stored_key_tuple_typ = quote! { (#(#stored_key_typs,)*) };
  let jar_typ = quote! { ::typedown_incremental::QueryJar<#stored_key_tuple_typ, #stored_ret_typ> };

  let waiting_arm = make_waiting_arm(mod_name);
  let get_method = make_get_method(mod_name, &stored_ret_typ, ret_typ, &key_names, &waiting_arm);
  let spawn_task_method =
    make_spawn_task_method(mod_name, &stored_ret_typ, ret_typ, &key_names, &waiting_arm);

  quote! {
    /* Implementation module */
    #[doc(hidden)]
    #[allow(non_camel_case_types)]
    mod #mod_name {
      use super::*;

      pub const fn __jar_offset() -> &'static ::std::sync::atomic::AtomicUsize {
        static OFFSET: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(::typedown_incremental::JAR_OFFSET_UNINIT);
        &OFFSET
      }

      #[inline(always)]
      pub fn __get_jar(db: &#db_typ) -> &#jar_typ {
        use ::typedown_incremental::QueryDatabase;
        let offset = __jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for QueryJar<Key, Value>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<#jar_typ>() }
      }

      pub fn __execute<'db>(#db_arg, #(#key_names: #key_typs),*) -> #ret_typ
        #func_block

      pub struct Ingredient;

      impl ::typedown_incremental::QueryIngredient<#stored_key_tuple_typ, #stored_ret_typ> for Ingredient {
        type Database = #db_typ;

        #[inline(always)]
        fn get_jar(db: &Self::Database) -> &#jar_typ {
          use ::typedown_incremental::QueryDatabase;
          let offset = __jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
          let storage = db.storage();
          // SAFETY: offset was computed by QueryStorage::new() for QueryJar<Key, Value>
          unsafe { &*storage.as_jar_ptr().add(offset).cast::<#jar_typ>() }
        }
      }

      #[must_use = "query not executed - call .get() or .spawn_task()"]
      pub struct Call<'db> {
        pub(super) db: &'db #db_typ,
        pub(super) key: #stored_key_tuple_typ,
      }

      /// Returns a query builder with `.get()` and `.spawn()` execution modes
      #[inline]
      pub fn call<'db>(#db_arg, #(#key_names: #key_typs),*) -> Call<'db> {
        #[allow(clippy::useless_transmute)]
        let key: #stored_key_tuple_typ = (#(unsafe { ::std::mem::transmute(#key_names.clone()) },)*);
        Call { db, key }
      }

      #[allow(clippy::useless_transmute)]
      impl<'db> Call<'db> {
        /// Execute the query inline on the calling thread
        #get_method

        /// Offload to rayon worker if uncached, calling thread does work-stealing
        #spawn_task_method
      }
    }

    /* Register this query's jar with inventory */
    ::typedown_incremental::inventory::submit!(::typedown_incremental::JarDescriptor {
      db_typ_id: ::std::any::TypeId::of::<#db_typ>(),
      size: ::std::mem::size_of::<#jar_typ>(),
      align: ::std::mem::align_of::<#jar_typ>(),
      init: |ptr| unsafe {
        ptr.cast::<#jar_typ>().write(::typedown_incremental::QueryJar::new());
      },
      drop: |ptr| unsafe {
        ::std::ptr::drop_in_place(ptr.cast::<#jar_typ>());
      },
      offset: #mod_name::__jar_offset(),
      green_check: Some(|jar_ptr, db_ptr, tagged_index, recorded_changed_at| {
        use ::typedown_incremental::QueryDatabase;
        // SAFETY: db_ptr was submitted as *const #db_typ cast to *const u8
        let db = unsafe { &*(db_ptr as *const #db_typ) };
        let jar = unsafe { &*jar_ptr.cast::<#jar_typ>() };
        let Some(key) = jar.get_key(tagged_index.index() as usize).cloned() else { return false };
        let current_revision = db.storage().revision();
        let green_check_dependency = |dep: &::typedown_incremental::DependencyId, dep_changed_at: ::typedown_incremental::Revision| -> bool {
          db.storage().green_check_dependency(db, dep, dep_changed_at)
        };
        loop {
          match jar.lookup(&key, current_revision, &green_check_dependency) {
            ::typedown_incremental::QueryJarEntryLookup::Computed(_, _, changed_at) => {
              return changed_at <= recorded_changed_at;
            }
            ::typedown_incremental::QueryJarEntryLookup::Claimed(claimed) => {
              let guard = db.storage().begin_query(::typedown_incremental::DependencyId {
                jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(tagged_index.index()),
              });
              let (#(#key_names,)*) = key.clone();
              #[allow(clippy::useless_transmute)]
              let value = #mod_name::__execute(db, #(unsafe { ::std::mem::transmute(#key_names) }),*);
              let dependencies = guard.complete();
              #[allow(clippy::useless_transmute)]
              let stored = unsafe { ::std::mem::transmute(value) };
              claimed.complete(stored, dependencies, current_revision);
            }
            #waiting_arm
          }
        }
      }),
    });

    /* Public wrapper: returns builder with .get() and .spawn_task() */
    #[inline]
    #func_visibility fn #func_name<'db>(#db_arg, #(#key_names: #key_typs),*) -> #mod_name::Call<'db> {
      #mod_name::call(db, #(#key_names),*)
    }
  }
}

/// Generates `Call::get()` - executes the query inline on the calling thread
fn make_get_method(
  mod_name: &Ident,
  stored_ret_typ: &Type,
  ret_typ: &Type,
  key_names: &[&Ident],
  waiting_arm: &TokenStream,
) -> TokenStream {
  quote! {
    #[inline]
    pub fn get(self) -> #ret_typ {
      use ::typedown_incremental::QueryDatabase;
      let db = self.db;
      let key = self.key;
      let current_revision = db.storage().revision();
      let jar = #mod_name::__get_jar(db);

      let green_check_dependency = |dep: &::typedown_incremental::DependencyId, recorded_changed_at: ::typedown_incremental::Revision| -> bool {
        db.storage().green_check_dependency(db, dep, recorded_changed_at)
      };

      loop {
        match jar.lookup(&key, current_revision, &green_check_dependency) {
          ::typedown_incremental::QueryJarEntryLookup::Computed(value, entry_index, changed_at) => {
            db.storage().record_dependency(
              ::typedown_incremental::DependencyId {
                jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(entry_index),
              },
              changed_at,
            );
            let owned = value.into_owned();
            return unsafe { ::std::mem::transmute::<#stored_ret_typ, #ret_typ>(owned) };
          }
          ::typedown_incremental::QueryJarEntryLookup::Claimed(claimed) => {
            let entry_index = claimed.entry_index();
            let guard = db.storage().begin_query(::typedown_incremental::DependencyId {
              jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
              index: ::typedown_incremental::TaggedIndex::new(entry_index),
            });
            let (#(#key_names,)*) = key.clone();
            let value = #mod_name::__execute(db, #(unsafe { ::std::mem::transmute(#key_names) }),*);
            let dependencies = guard.complete();
            let stored_value = unsafe { ::std::mem::transmute::<#ret_typ, #stored_ret_typ>(value) };
            let changed_at = claimed.complete(stored_value.clone(), dependencies, current_revision);
            db.storage().record_dependency(
              ::typedown_incremental::DependencyId {
                jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(entry_index),
              },
              changed_at,
            );
            return unsafe { ::std::mem::transmute::<#stored_ret_typ, #ret_typ>(stored_value) };
          }
          #waiting_arm
        }
      }
    }
  }
}

/// Generates `Call::spawn()` - spawns computation to rayon, calling thread does work-stealing
fn make_spawn_task_method(
  mod_name: &Ident,
  stored_ret_typ: &Type,
  ret_typ: &Type,
  key_names: &[&Ident],
  waiting_arm: &TokenStream,
) -> TokenStream {
  quote! {
    #[inline]
    pub fn spawn_task(self) -> #ret_typ {
      use ::typedown_incremental::QueryDatabase;
      let db = self.db;
      let key = self.key;
      let current_revision = db.storage().revision();
      let jar = #mod_name::__get_jar(db);

      let green_check_dependency = |dep: &::typedown_incremental::DependencyId, recorded_changed_at: ::typedown_incremental::Revision| -> bool {
        db.storage().green_check_dependency(db, dep, recorded_changed_at)
      };

      loop {
        match jar.lookup(&key, current_revision, &green_check_dependency) {
          ::typedown_incremental::QueryJarEntryLookup::Computed(value, entry_index, changed_at) => {
            db.storage().record_dependency(
              ::typedown_incremental::DependencyId {
                jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(entry_index),
              },
              changed_at,
            );
            let owned = value.into_owned();
            return unsafe { ::std::mem::transmute::<#stored_ret_typ, #ret_typ>(owned) };
          }
          ::typedown_incremental::QueryJarEntryLookup::Claimed(claimed) => {
            let entry_index = claimed.entry_index();
            let dep = ::typedown_incremental::DependencyId {
              jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
              index: ::typedown_incremental::TaggedIndex::new(entry_index),
            };
            let key_clone = key.clone();
            // Spawn execution to a rayon worker; calling thread participates in work-stealing
            ::typedown_incremental::tasks::in_place_scope(|scope| {
              scope.spawn(move |_| {
                let guard = db.storage().begin_query(dep);
                let (#(#key_names,)*) = key_clone;
                let value = #mod_name::__execute(db, #(unsafe { ::std::mem::transmute(#key_names) }),*);
                let dependencies = guard.complete();
                let stored = unsafe { ::std::mem::transmute(value) };
                claimed.complete(stored, dependencies, current_revision);
              });
            });
            // Scope blocks until spawn completes, loop back to hit Computed
          }
          #waiting_arm
        }
      }
    }
  }
}

/// Generates the Waiting match arm (shared by get, spawn, and green_check loops)
fn make_waiting_arm(mod_name: &Ident) -> TokenStream {
  quote! {
    ::typedown_incremental::QueryJarEntryLookup::Waiting(waiting_index) => {
      let jar_offset = #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32;
      let dependency = ::typedown_incremental::DependencyId {
        jar_offset,
        index: ::typedown_incremental::TaggedIndex::new(waiting_index),
      };
      if db.storage().is_query_active(dependency) {
        ::std::panic::panic_any(::typedown_incremental::QueryCycle {
          jar_offset,
          entry_index: waiting_index,
        });
      }
      db.storage().yield_for_query(dependency);
    }
  }
}

fn extract_database_typ(attr: TokenStream) -> Result<TypePath, syn::Error> {
  let typ: Type = syn::parse2(attr.clone()).map_err(|_| {
    syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[query(MyDb)]"#,
    )
  })?;

  match typ {
    Type::Path(path) => Ok(path),
    _ => Err(syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[query(MyDb)]"#,
    )),
  }
}
