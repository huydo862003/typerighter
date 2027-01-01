use proc_macro2::TokenStream;
use quote::quote;
use syn::{
  FnArg, Ident, ItemFn, Token, Type, TypePath, TypeReference, parse::Parser, punctuated::Punctuated,
};

use crate::utils::{erase_db_lifetime, extract_fn_args};

pub fn derived_query_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
  /* Extract and validate database type (and optional receiver type for methods) */
  let (db_typ, self_typ) = match extract_attr_typs(attr) {
    Ok(typs) => typs,
    Err(error) => return error.to_compile_error(),
  };

  /* Dispatch: free function vs impl block vs standalone method */
  let func = match syn::parse2::<syn::Item>(item) {
    /* Free function or standalone method */
    Ok(syn::Item::Fn(func)) => func,
    /* Impl block with #[query_derived] methods */
    Ok(syn::Item::Impl(item_impl)) => return derived_query_impl_block(db_typ, item_impl),
    Ok(other) => {
      return syn::Error::new_spanned(other, "expected a function or impl block")
        .to_compile_error();
    }
    Err(error) => return error.to_compile_error(),
  };

  /* Standalone method with explicit receiver type in attribute */
  if matches!(func.sig.inputs.first(), Some(FnArg::Receiver(_))) {
    let Some(self_typ) = self_typ else {
      return syn::Error::new_spanned(
        &func.sig,
        "query method must specify the receiver type, e.g. #[query_derived(MyDb, MyType)]",
      )
      .to_compile_error();
    };
    return query_method_impl(db_typ, self_typ, func);
  }

  /* Free function: validate 'db lifetime */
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
  let db_ident = match db_arg {
    FnArg::Typed(pattern_typ) => {
      if let Type::Reference(TypeReference { lifetime, .. }) = pattern_typ.ty.as_ref() {
        let has_db_lifetime = lifetime
          .as_ref()
          .is_some_and(|lifetime| lifetime.ident == "db");
        if !has_db_lifetime {
          return syn::Error::new_spanned(db_arg, "first argument must be &'db DB")
            .to_compile_error();
        }
      } else {
        return syn::Error::new_spanned(db_arg, "first argument must be a reference to a database")
          .to_compile_error();
      }
      match pattern_typ.pat.as_ref() {
        syn::Pat::Ident(pat_ident) => &pat_ident.ident,
        _ => {
          return syn::Error::new_spanned(db_arg, "database argument must be an identifier")
            .to_compile_error();
        }
      }
    }
    _ => {
      return syn::Error::new_spanned(db_arg, "first argument must be &'db DB").to_compile_error();
    }
  };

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

  let (inner_ret_typ, returns_handle) = match unwrap_query_handle_ret(ret_typ) {
    Some(inner) => (inner, true),
    None => (ret_typ.clone(), false),
  };
  let stored_ret_typ = erase_db_lifetime(&inner_ret_typ);
  let stored_key_typs: Vec<_> = key_typs.iter().map(|t| erase_db_lifetime(t)).collect();
  let stored_key_tuple_typ = quote! { (#(#stored_key_typs,)*) };
  let jar_typ = quote! { ::typedown_incremental::QueryJar<#stored_key_tuple_typ, #stored_ret_typ> };

  let wrapper_body = if returns_handle {
    quote! {
      ::typedown_incremental::QueryHandle::new(
        #db_ident,
        key,
        jar_offset,
        #mod_name::__execute,
        #mod_name::__from_stored,
      )
    }
  } else {
    quote! {
      ::typedown_incremental::QueryHandle::execute_get(
        #db_ident,
        key,
        jar_offset,
        #mod_name::__execute,
        #mod_name::__from_stored,
      )
    }
  };

  let waiting_arm = make_waiting_arm(quote! { #mod_name::__jar_offset() });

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

      pub fn __execute_inner<'db>(#db_arg, #(#key_names: #key_typs),*) -> #inner_ret_typ
        #func_block

      #[inline]
      pub fn __execute<'db>(#db_ident: &'db #db_typ, key: #stored_key_tuple_typ) -> #stored_ret_typ {
        let (#(#key_names,)*) = key;
        #[allow(clippy::useless_transmute)]
        let value = __execute_inner(#db_ident, #(unsafe { ::std::mem::transmute(#key_names) }),*);
        #[allow(clippy::useless_transmute)]
        unsafe { ::std::mem::transmute::<#inner_ret_typ, #stored_ret_typ>(value) }
      }

      #[inline]
      #[allow(clippy::useless_transmute)]
      pub fn __from_stored<'db>(stored: #stored_ret_typ) -> #inner_ret_typ {
        unsafe { ::std::mem::transmute::<#stored_ret_typ, #inner_ret_typ>(stored) }
      }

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
              let stored = #mod_name::__execute(db, key.clone());
              let dependencies = guard.complete();
              claimed.complete(stored, dependencies, current_revision);
            }
            #waiting_arm
          }
        }
      }),
    });

    /* Public wrapper: returns QueryHandle if requested, otherwise executes inline */
    #[inline]
    #func_visibility fn #func_name<'db>(#db_arg, #(#key_names: #key_typs),*)
      -> #ret_typ
    {
      let jar_offset = #mod_name::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
      #[allow(clippy::useless_transmute)]
      let key: #stored_key_tuple_typ = (#(unsafe { ::std::mem::transmute(#key_names.clone()) },)*);
      #wrapper_body
    }
  }
}

/* Case 1: #[query_derived(Db)] impl MyType { ... } */
/* Extracts self_ty from the impl block and transforms methods annotated with #[query_derived] */
fn derived_query_impl_block(db_typ: TypePath, mut item_impl: syn::ItemImpl) -> TokenStream {
  let self_typ = match item_impl.self_ty.as_ref() {
    Type::Path(path) => path.clone(),
    other => {
      return syn::Error::new_spanned(other, "expected a type path for impl target")
        .to_compile_error();
    }
  };

  let mut items_out = Vec::new();
  for impl_item in item_impl.items.drain(..) {
    match impl_item {
      syn::ImplItem::Fn(mut method) => {
        let has_query_attr = method
          .attrs
          .iter()
          .any(|attr| attr.path().is_ident("query_derived"));
        if has_query_attr {
          method
            .attrs
            .retain(|attr| !attr.path().is_ident("query_derived"));
          let item_fn = ItemFn {
            attrs: method.attrs,
            vis: method.vis,
            modifiers: syn::FnModifiers::default(),
            sig: method.sig,
            block: Box::new(method.block),
          };
          items_out.push(query_method_impl(db_typ.clone(), self_typ.clone(), item_fn));
        } else {
          items_out.push(quote! { #method });
        }
      }
      other => items_out.push(quote! { #other }),
    }
  }

  let attrs = &item_impl.attrs;
  let defaultness = &item_impl.modifiers.defaultness;
  let impl_token = &item_impl.impl_token;
  let generics = &item_impl.generics;
  let (_, _typ_generics, where_clause) = generics.split_for_impl();
  let trait_part = item_impl.trait_.as_ref().map(|(path, for_token)| {
    quote! { #path #for_token }
  });
  let self_typ = &item_impl.self_ty;

  quote! {
    #(#attrs)*
    #defaultness #impl_token #generics #trait_part #self_typ #where_clause {
      #(#items_out)*
    }
  }
}

fn query_method_impl(db_typ: TypePath, self_typ: TypePath, func: ItemFn) -> TokenStream {
  let all_args: Vec<_> = func.sig.inputs.iter().collect();
  if all_args.len() < 2 {
    return syn::Error::new_spanned(
      &func.sig,
      "query method must take self and &'db DB as first two arguments",
    )
    .to_compile_error();
  }

  let receiver = match all_args[0] {
    FnArg::Receiver(receiver) => receiver,
    _ => unreachable!(),
  };

  let db_arg = all_args[1];
  let db_ident = match db_arg {
    FnArg::Typed(pattern_typ) => {
      if let Type::Reference(TypeReference { lifetime, .. }) = pattern_typ.ty.as_ref() {
        let has_db_lifetime = lifetime.as_ref().is_some_and(|lt| lt.ident == "db");
        if !has_db_lifetime {
          return syn::Error::new_spanned(db_arg, "second argument must be &'db DB")
            .to_compile_error();
        }
      } else {
        return syn::Error::new_spanned(
          db_arg,
          "second argument must be a reference to a database",
        )
        .to_compile_error();
      }
      match pattern_typ.pat.as_ref() {
        syn::Pat::Ident(pat_ident) => &pat_ident.ident,
        _ => {
          return syn::Error::new_spanned(db_arg, "database argument must be an identifier")
            .to_compile_error();
        }
      }
    }
    _ => {
      return syn::Error::new_spanned(db_arg, "second argument must be &'db DB").to_compile_error();
    }
  };

  let ret_typ = match &func.sig.output {
    syn::ReturnType::Type(_, typ) => typ.as_ref(),
    syn::ReturnType::Default => {
      return syn::Error::new_spanned(&func.sig, "query method must have a return type")
        .to_compile_error();
    }
  };

  let key_args: Vec<_> = all_args[2..].to_vec();
  let key_infos = extract_fn_args(&key_args);
  let key_names: Vec<_> = key_infos.iter().map(|info| info.name).collect();
  let key_typs: Vec<_> = key_infos.iter().map(|info| info.typ).collect();

  let func_name = &func.sig.ident;
  let func_visibility = &func.vis;
  let func_generics = &func.sig.generics;
  let func_attrs = &func.attrs;

  let (inner_ret_typ, returns_handle) = match unwrap_query_handle_ret(ret_typ) {
    Some(inner) => (inner, true),
    None => (ret_typ.clone(), false),
  };
  let stored_ret_typ = erase_db_lifetime(&inner_ret_typ);
  let stored_self_typ = erase_db_lifetime(&Type::Path(self_typ.clone()));
  let stored_key_typs: Vec<_> = key_typs.iter().map(|typ| erase_db_lifetime(typ)).collect();
  let stored_key_tuple_typ = quote! { (#stored_self_typ, #(#stored_key_typs,)*) };
  let jar_typ = quote! { ::typedown_incremental::QueryJar<#stored_key_tuple_typ, #stored_ret_typ> };

  let self_ident = syn::Ident::new("__query_self", proc_macro2::Span::call_site());
  let rewritten_block = replace_self(&func.block, &self_ident);

  let self_clone_expr = if matches!(receiver.kind, syn::ReceiverKind::Reference(..)) {
    quote! { self.clone() }
  } else {
    quote! { self }
  };

  let method_wrapper_body = if returns_handle {
    quote! {
      ::typedown_incremental::QueryHandle::new(#db_ident, key, jar_offset, __execute, __from_stored)
    }
  } else {
    quote! {
      ::typedown_incremental::QueryHandle::execute_get(#db_ident, key, jar_offset, __execute, __from_stored)
    }
  };

  let waiting_arm = make_waiting_arm(quote! { __jar_offset() });

  quote! {
    #(#func_attrs)*
    #[inline]
    #func_visibility fn #func_name #func_generics (#receiver, #db_arg #(, #key_names: #key_typs)*)
      -> #ret_typ
    {
      #[inline(always)]
      const fn __jar_offset() -> &'static ::std::sync::atomic::AtomicUsize {
        static OFFSET: ::std::sync::atomic::AtomicUsize =
          ::std::sync::atomic::AtomicUsize::new(::typedown_incremental::JAR_OFFSET_UNINIT);
        &OFFSET
      }

      #[inline]
      fn __execute_inner<'db>(#db_arg, #self_ident: #self_typ #(, #key_names: #key_typs)*) -> #inner_ret_typ
        #rewritten_block

      #[inline]
      fn __execute<'db>(#db_ident: &'db #db_typ, key: #stored_key_tuple_typ) -> #stored_ret_typ {
        let (#self_ident, #(#key_names,)*) = key;
        #[allow(clippy::useless_transmute)]
        let value = __execute_inner(
          #db_ident,
          unsafe { ::std::mem::transmute(#self_ident) },
          #(unsafe { ::std::mem::transmute(#key_names) }),*
        );
        #[allow(clippy::useless_transmute)]
        unsafe { ::std::mem::transmute::<#inner_ret_typ, #stored_ret_typ>(value) }
      }

      #[inline]
      #[allow(clippy::useless_transmute)]
      fn __from_stored<'db>(stored: #stored_ret_typ) -> #inner_ret_typ {
        unsafe { ::std::mem::transmute::<#stored_ret_typ, #inner_ret_typ>(stored) }
      }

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
                  jar_offset: __jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
                  index: ::typedown_incremental::TaggedIndex::new(tagged_index.index()),
                });
                let stored = __execute(db, key.clone());
                let dependencies = guard.complete();
                claimed.complete(stored, dependencies, current_revision);
              }
              #waiting_arm
            }
          }
        }),
      });

      let jar_offset = __jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
      #[allow(clippy::useless_transmute)]
      let key: #stored_key_tuple_typ = (unsafe { ::std::mem::transmute(#self_clone_expr) }, #(unsafe { ::std::mem::transmute(#key_names.clone()) },)*);
      #method_wrapper_body
    }
  }
}

/// Generates the Waiting match arm (shared by green_check loops)
fn make_waiting_arm(jar_offset_expr: TokenStream) -> TokenStream {
  quote! {
    ::typedown_incremental::QueryJarEntryLookup::Waiting(waiting_index) => {
      let jar_offset = #jar_offset_expr.load(::std::sync::atomic::Ordering::Relaxed) as u32;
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

fn replace_self(block: &syn::Block, replacement: &Ident) -> syn::Block {
  use syn::fold::Fold;

  struct SelfReplacer<'a> {
    replacement: &'a Ident,
  }

  impl<'a> Fold for SelfReplacer<'a> {
    fn fold_path(&mut self, mut path: syn::Path) -> syn::Path {
      if path.leading_colon.is_none() && path.segments.len() > 1 && path.segments[0].ident == "self"
      {
        /* Keep module paths like self::foo untouched */
        return path;
      }
      path.segments = path
        .segments
        .into_iter()
        .map(|seg| self.fold_path_segment(seg))
        .collect();
      path
    }

    fn fold_ident(&mut self, ident: Ident) -> Ident {
      if ident == "self" {
        self.replacement.clone()
      } else {
        ident
      }
    }
  }

  SelfReplacer { replacement }.fold_block(block.clone())
}

fn extract_attr_typs(attr: TokenStream) -> Result<(TypePath, Option<TypePath>), syn::Error> {
  let parser = Punctuated::<Type, Token![,]>::parse_terminated;
  let typs = parser.parse2(attr.clone()).map_err(|_| {
    syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[query_derived(MyDb)] or #[query_derived(MyDb, MyType)]"#,
    )
  })?;

  let mut iter = typs.into_iter();
  let db_typ = match iter.next() {
    Some(Type::Path(path)) => path,
    _ => {
      return Err(syn::Error::new_spanned(
        &attr,
        r#"Expected a database struct type, e.g. #[query_derived(MyDb)]"#,
      ));
    }
  };

  let self_typ = match iter.next() {
    Some(Type::Path(path)) => Some(path),
    Some(_) => {
      return Err(syn::Error::new_spanned(
        &attr,
        r#"Expected a receiver type path, e.g. #[query_derived(MyDb, MyType)]"#,
      ));
    }
    None => None,
  };

  Ok((db_typ, self_typ))
}

fn unwrap_query_handle_ret(typ: &Type) -> Option<Type> {
  let Type::Path(type_path) = typ else {
    return None;
  };
  let last = type_path.path.segments.last()?;
  if last.ident != "QueryHandle" {
    return None;
  }
  let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
    return None;
  };
  /* Last type argument in QueryHandle<'db, DB, K, StoredV, V> is V */
  args.args.iter().rev().find_map(|arg| match arg {
    syn::GenericArgument::Type(inner) => Some(inner.clone()),
    _ => None,
  })
}
