use proc_macro2::TokenStream;
use quote::quote;
use syn::{FnArg, ItemFn, Type, TypePath, TypeReference};

use crate::utils::{erase_db_lifetime, extract_fn_args};

pub fn query_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
  let mut output = quote! {};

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

  /* Extract return type */
  let ret_typ = match &func.sig.output {
    syn::ReturnType::Type(_, typ) => typ.as_ref(),
    syn::ReturnType::Default => {
      return syn::Error::new_spanned(&func.sig, "query function must have a return type")
        .to_compile_error();
    }
  };

  /* Detect method vs free function */
  let all_args: Vec<_> = func.sig.inputs.iter().collect();
  if all_args.is_empty() {
    return syn::Error::new_spanned(&func.sig, "query function must take &'db DB as an argument")
      .to_compile_error();
  }

  let options = FnOptions {
    db_typ: &db_typ,
    func_visibility: &func.vis,
    func_name: &func.sig.ident,
    func_block: &func.block,
    ret_typ,
    all_args,
  };

  let is_method = matches!(options.all_args[0], FnArg::Receiver(_));

  if is_method {
    query_method_impl(&mut output, &options);
  } else {
    query_free_fn_impl(&mut output, &options);
  }

  output
}

struct FnOptions<'a> {
  db_typ: &'a TypePath,
  func_visibility: &'a syn::Visibility,
  func_name: &'a syn::Ident,
  func_block: &'a syn::Block,
  ret_typ: &'a Type,
  all_args: Vec<&'a FnArg>,
}

/// Generate query wrapper for a free function: `fn foo<'db>(db: &'db DB, args...) -> R`
fn query_free_fn_impl(output: &mut TokenStream, options: &FnOptions) {
  let FnOptions {
    db_typ,
    func_visibility,
    func_name,
    func_block,
    ret_typ,
    all_args,
  } = options;

  /* Validate first arg is &'db DB */
  let db_arg = all_args[0];
  if let FnArg::Typed(pattern_typ) = db_arg {
    if let Type::Reference(TypeReference { lifetime, .. }) = pattern_typ.ty.as_ref() {
      let has_db_lifetime = lifetime
        .as_ref()
        .is_some_and(|lifetime| lifetime.ident == "db");
      if !has_db_lifetime {
        *output =
          syn::Error::new_spanned(db_arg, "first argument must be &'db DB").to_compile_error();
        return;
      }
    } else {
      *output = syn::Error::new_spanned(db_arg, "first argument must be a reference to a database")
        .to_compile_error();
      return;
    }
  }

  /* Extract key args */
  let key_args: Vec<_> = all_args[1..].to_vec();
  let key_infos = extract_fn_args(&key_args);
  let key_names: Vec<_> = key_infos.iter().map(|info| info.name).collect();
  let key_typs: Vec<_> = key_infos.iter().map(|info| info.typ).collect();
  let mod_name = func_name;

  // erase 'db lifetimes to 'static for jar storage
  // interned types with 'db use PhantomData only so the layout is identical
  let stored_ret_typ = erase_db_lifetime(ret_typ);
  let stored_key_typs: Vec<_> = key_typs.iter().map(|t| erase_db_lifetime(t)).collect();
  let stored_key_tuple_typ = quote! { (#(#stored_key_typs,)*) };
  let jar_typ = quote! { ::typedown_incremental::QueryJar<#stored_key_tuple_typ, #stored_ret_typ> };

  output.extend(quote! {
    /* Implementation module: jar offset, jar accessor, execute function, ingredient trait */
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
        let green_check_dep = |dep: &::typedown_incremental::DependencyId, dep_changed_at: ::typedown_incremental::Revision| -> bool {
          db.storage().green_check_dep(db, dep, dep_changed_at)
        };
        loop {
          match jar.lookup(&key, current_revision, &green_check_dep) {
            ::typedown_incremental::QueryJarEntryLookup::Computed(_, _, changed_at) => {
              return changed_at <= recorded_changed_at;
            }
            ::typedown_incremental::QueryJarEntryLookup::Claimed(claimed) => {
              let guard = db.storage().begin_query(::typedown_incremental::DependencyId {
                jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(tagged_index.index()),
              });
              let (#(#key_names,)*) = key.clone();
              // SAFETY: stored keys have same layout as 'db versions (PhantomData only)
              #[allow(clippy::useless_transmute)]
              let value = #mod_name::__execute(db, #(unsafe { ::std::mem::transmute(#key_names) }),*);
              let dependencies = guard.complete();
              // SAFETY: 'db-lifetime types use PhantomData only so layout matches 'static
              // type inference resolves the transmute target from claimed.complete's parameter
              #[allow(clippy::useless_transmute)]
              let stored = unsafe { ::std::mem::transmute(value) };
              claimed.complete(stored, dependencies, current_revision);
            }
            ::typedown_incremental::QueryJarEntryLookup::Waiting(waiting_index) => {
              let jar_offset = #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32;
              let dependency = ::typedown_incremental::DependencyId {
                jar_offset,
                index: ::typedown_incremental::TaggedIndex::new(waiting_index),
              };
              if db.storage().is_query_active(dependency) {
                ::std::panic::panic_any(::typedown_incremental::QueryCycle { jar_offset: jar_offset, entry_index: waiting_index });
              }
              db.storage().yield_for_query(dependency);
            }
          }
        }
      }),
    });

    /* Public wrapper */
    #[inline]
    #func_visibility fn #func_name<'db>(#db_arg, #(#key_names: #key_typs),*) -> #ret_typ {
      use ::typedown_incremental::QueryDatabase;
      let current_revision = db.storage().revision();
      let jar = #mod_name::__get_jar(db);
      // SAFETY: stored keys have same layout as 'db versions (PhantomData only)
      #[allow(clippy::useless_transmute)]
      let key: #stored_key_tuple_typ = (#(unsafe { ::std::mem::transmute(#key_names.clone()) },)*);

      let green_check_dep = |dep: &::typedown_incremental::DependencyId, recorded_changed_at: ::typedown_incremental::Revision| -> bool {
        db.storage().green_check_dep(db, dep, recorded_changed_at)
      };

      loop {
        match jar.lookup(&key, current_revision, &green_check_dep) {
          // Cache hit
          ::typedown_incremental::QueryJarEntryLookup::Computed(value, entry_index, changed_at) => {
            db.storage().record_dependency(
              ::typedown_incremental::DependencyId {
                jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(entry_index),
              },
              changed_at,
            );
            // SAFETY: 'db-lifetime types use PhantomData only so layout matches 'static
            #[allow(clippy::useless_transmute)]
            return unsafe { ::std::mem::transmute::<#stored_ret_typ, #ret_typ>(value) };
          }
          // Cache miss or stale, this thread claimed the slot
          ::typedown_incremental::QueryJarEntryLookup::Claimed(claimed) => {
            let entry_index = claimed.entry_index();
            let guard = db.storage().begin_query(::typedown_incremental::DependencyId {
              jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
              index: ::typedown_incremental::TaggedIndex::new(entry_index),
            });
            let value = #mod_name::__execute(db, #(#key_names),*);
            let dependencies = guard.complete();
            // SAFETY: 'db-lifetime types use PhantomData only so layout matches 'static
            #[allow(clippy::useless_transmute)]
            let stored_value = unsafe { ::std::mem::transmute::<#ret_typ, #stored_ret_typ>(value) };
            let changed_at = claimed.complete(stored_value.clone(), dependencies, current_revision);
            db.storage().record_dependency(
              ::typedown_incremental::DependencyId {
                jar_offset: #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(entry_index),
              },
              changed_at,
            );
            // SAFETY: 'db-lifetime types use PhantomData only so layout matches 'static
            #[allow(clippy::useless_transmute)]
            return unsafe { ::std::mem::transmute::<#stored_ret_typ, #ret_typ>(stored_value) };
          }
          // another thread is computing this slot, yield and retry (cycle check first)
          ::typedown_incremental::QueryJarEntryLookup::Waiting(waiting_index) => {
            let jar_offset = #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32;
            let dependency = ::typedown_incremental::DependencyId {
              jar_offset,
              index: ::typedown_incremental::TaggedIndex::new(waiting_index),
            };
            if db.storage().is_query_active(dependency) {
              ::std::panic::panic_any(::typedown_incremental::QueryCycle { jar_offset: jar_offset, entry_index: waiting_index });
            }
            db.storage().yield_for_query(dependency);
          }
        }
      }
    }
  });
}

/// Generate query wrapper for a method: `fn foo<'db>(&self, db: &'db DB, args...) -> R`
/// self is included in the key tuple
fn query_method_impl(output: &mut TokenStream, options: &FnOptions) {
  let FnOptions {
    db_typ,
    func_visibility,
    func_name,
    func_block,
    ret_typ,
    all_args,
  } = options;

  /* Validate argument count */
  if all_args.len() < 2 {
    *output = syn::Error::new_spanned(all_args[0], "query method must take &self and &'db DB")
      .to_compile_error();
    return;
  }

  /* Validate second arg is &'db DB */
  let db_arg = all_args[1];
  if let FnArg::Typed(pattern_typ) = db_arg {
    if let Type::Reference(TypeReference { lifetime, .. }) = pattern_typ.ty.as_ref() {
      let has_db_lifetime = lifetime
        .as_ref()
        .is_some_and(|lifetime| lifetime.ident == "db");
      if !has_db_lifetime {
        *output =
          syn::Error::new_spanned(db_arg, "second argument must be &'db DB").to_compile_error();
        return;
      }
    } else {
      *output =
        syn::Error::new_spanned(db_arg, "second argument must be a reference to a database")
          .to_compile_error();
      return;
    }
  } else {
    *output = syn::Error::new_spanned(db_arg, "second argument must be a typed parameter")
      .to_compile_error();
    return;
  }

  /* Validate &self is immutable */
  let self_arg = all_args[0];
  if let FnArg::Receiver(receiver) = self_arg
    && receiver.mutability.is_some()
  {
    *output = syn::Error::new_spanned(self_arg, "query method must take &self, not &mut self")
      .to_compile_error();
    return;
  }

  /* Extract key args - Self is included in the key tuple */
  let key_args: Vec<_> = all_args[2..].to_vec();
  let key_infos = extract_fn_args(&key_args);
  let key_names: Vec<_> = key_infos.iter().map(|info| info.name).collect();
  let key_typs: Vec<_> = key_infos.iter().map(|info| info.typ).collect();
  let stored_ret_typ_method = erase_db_lifetime(ret_typ);
  let stored_key_typs_method: Vec<_> = key_typs.iter().map(|t| erase_db_lifetime(t)).collect();
  // Self is used as key and should not contain 'db in method queries
  let stored_key_tuple_typ_method = quote! { (Self, #(#stored_key_typs_method,)*) };
  let jar_typ = quote! { ::typedown_incremental::QueryJar<#stored_key_tuple_typ_method, #stored_ret_typ_method> };

  output.extend(quote! {
    /* Public wrapper: jar helpers inlined, lookup cache, claim on miss, execute, store result */
    #[inline]
    #func_visibility fn #func_name<'db>(#self_arg, #db_arg, #(#key_names: #key_typs),*) -> #ret_typ {
      use ::typedown_incremental::QueryDatabase;

      const fn __jar_offset() -> &'static ::std::sync::atomic::AtomicUsize {
        static OFFSET: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(::typedown_incremental::JAR_OFFSET_UNINIT);
        &OFFSET
      }

      #[inline(always)]
      fn __get_jar(db: &#db_typ) -> &#jar_typ {
        let offset = __jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for QueryJar<Key, Value>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<#jar_typ>() }
      }

      fn __execute<'db>(#self_arg, #db_arg, #(#key_names: #key_typs),*) -> #ret_typ
        #func_block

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
        offset: __jar_offset(),
        green_check: Some(|jar_ptr, db_ptr, tagged_index, recorded_changed_at| {
          use ::typedown_incremental::QueryDatabase;
          // SAFETY: db_ptr was submitted as *const #db_typ cast to *const u8
          let db = unsafe { &*(db_ptr as *const #db_typ) };
          let jar = unsafe { &*jar_ptr.cast::<#jar_typ>() };
          let Some(key) = jar.get_key(tagged_index.index() as usize).cloned() else { return false };
          let current_revision = db.storage().revision();
          let green_check_dep = |dep: &::typedown_incremental::DependencyId, dep_changed_at: ::typedown_incremental::Revision| -> bool {
            db.storage().green_check_dep(db, dep, dep_changed_at)
          };
          loop {
            match jar.lookup(&key, current_revision, &green_check_dep) {
              ::typedown_incremental::QueryJarEntryLookup::Computed(_, _, changed_at) => {
                return changed_at <= recorded_changed_at;
              }
              ::typedown_incremental::QueryJarEntryLookup::Claimed(claimed) => {
                let (self_val, #(#key_names,)*) = key.clone();
                let guard = db.storage().begin_query(
                  __jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                  tagged_index.index(),
                );
                // SAFETY: stored keys have same layout as 'db versions (PhantomData only)
                #[allow(clippy::useless_transmute)]
                let value = __execute(self_val, db, #(unsafe { ::std::mem::transmute(#key_names) }),*);
                let dependencies = guard.complete();
                // SAFETY: 'db-lifetime types use PhantomData only so layout matches 'static
                // type inference resolves the transmute target from claimed.complete's parameter
                #[allow(clippy::useless_transmute)]
                let stored = unsafe { ::std::mem::transmute(value) };
                claimed.complete(stored, dependencies, current_revision);
              }
              ::typedown_incremental::QueryJarEntryLookup::Waiting(waiting_index) => {
                let jar_offset = __jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32;
                if db.storage().is_query_active(jar_offset, waiting_index) {
                  ::std::panic::panic_any(::typedown_incremental::QueryCycle { jar_offset: jar_offset, entry_index: waiting_index });
                }
                db.storage().yield_for_query(::typedown_incremental::DependencyId {
                jar_offset,
                index: ::typedown_incremental::TaggedIndex::new(waiting_index),
              });
              }
            }
          }
        }),
      });

      let current_revision = db.storage().revision();
      let jar = __get_jar(db);
      // SAFETY: stored keys have same layout as 'db versions (PhantomData only)
      #[allow(clippy::useless_transmute)]
      let key: #stored_key_tuple_typ_method = (self.clone(), #(unsafe { ::std::mem::transmute(#key_names.clone()) },)*);

      let green_check_dep = |dep: &::typedown_incremental::DependencyId, recorded_changed_at: ::typedown_incremental::Revision| -> bool {
        db.storage().green_check_dep(db, dep, recorded_changed_at)
      };

      loop {
        match jar.lookup(&key, current_revision, &green_check_dep) {
          // Cache hit
          ::typedown_incremental::QueryJarEntryLookup::Computed(value, entry_index, changed_at) => {
            db.storage().record_dependency(
              ::typedown_incremental::DependencyId {
                jar_offset: __jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(entry_index),
              },
              changed_at,
            );
            // SAFETY: 'db-lifetime types use PhantomData only so layout matches 'static
            #[allow(clippy::useless_transmute)]
            return unsafe { ::std::mem::transmute::<#stored_ret_typ_method, #ret_typ>(value) };
          }
          // Cache miss or stale, this thread claimed the slot
          ::typedown_incremental::QueryJarEntryLookup::Claimed(claimed) => {
            let entry_index = claimed.entry_index();
            let guard = db.storage().begin_query(
              __jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
              entry_index,
            );
            let value = __execute(self, db, #(#key_names),*);
            let dependencies = guard.complete();
            // SAFETY: 'db-lifetime types use PhantomData only so layout matches 'static
            #[allow(clippy::useless_transmute)]
            let stored_value = unsafe { ::std::mem::transmute::<#ret_typ, #stored_ret_typ_method>(value) };
            let changed_at = claimed.complete(stored_value.clone(), dependencies, current_revision);
            db.storage().record_dependency(
              ::typedown_incremental::DependencyId {
                jar_offset: __jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                index: ::typedown_incremental::TaggedIndex::new(entry_index),
              },
              changed_at,
            );
            // SAFETY: 'db-lifetime types use PhantomData only so layout matches 'static
            #[allow(clippy::useless_transmute)]
            return unsafe { ::std::mem::transmute::<#stored_ret_typ_method, #ret_typ>(stored_value) };
          }
          // another thread is computing this slot, yield and retry (cycle check first)
          ::typedown_incremental::QueryJarEntryLookup::Waiting(waiting_index) => {
            let jar_offset = __jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32;
            if db.storage().is_query_active(jar_offset, waiting_index) {
              ::std::panic::panic_any(::typedown_incremental::QueryCycle { jar_offset: jar_offset, entry_index: waiting_index });
            }
            db.storage().yield_for_query(::typedown_incremental::DependencyId {
              jar_offset,
              index: ::typedown_incremental::TaggedIndex::new(waiting_index),
            });
          }
        }
      }
    }
  });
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
