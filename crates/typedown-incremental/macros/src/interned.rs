use proc_macro2::TokenStream;
use quote::quote;
use syn::{GenericParam, ItemStruct, Type, TypePath};

use crate::utils::{FieldInfo, erase_db_lifetime, extract_struct_fields};

pub fn interned_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
  /* Extract and validate database type from attribute */
  let db_typ = match extract_database_typ(attr) {
    Ok(db_typ) => db_typ,
    Err(error) => return error.to_compile_error(),
  };

  /* Extract interned struct node */
  let interned_struct_node = match syn::parse2::<ItemStruct>(item) {
    Ok(item) => item,
    Err(error) => return error.to_compile_error(),
  };

  let interned_struct_name = &interned_struct_node.ident;
  let interned_struct_visibility = &interned_struct_node.vis;

  // Infer persistence from 'db lifetime presence
  let has_db_lifetime = interned_struct_node
    .generics
    .params
    .iter()
    .any(|param| matches!(param, GenericParam::Lifetime(lifetime_node) if lifetime_node.lifetime.ident == "db"));

  /* Extract all fields */
  let fields = match extract_struct_fields(&interned_struct_node) {
    Ok(fields) => fields,
    Err(error) => return error.to_compile_error(),
  };

  if has_db_lifetime {
    // Ephemeral interned: fields may contain 'db lifetimes, so generate two structs:
    // __FooFields<'db> (user-facing) and __FooStorage (stored with 'db erased to 'static)
    let fields_name = quote::format_ident!("__{}Fields", interned_struct_name);
    let erased_name = quote::format_ident!("__{}Storage", interned_struct_name);
    let jar_typ = quote! { ::typedown_incremental::InternedJar<#erased_name> };

    let value_struct = generate_ephemeral_value_struct(
      &fields,
      interned_struct_visibility,
      &fields_name,
      &erased_name,
    );
    let new_method = generate_ephemeral_new_method(
      &fields,
      &db_typ,
      &fields_name,
      &erased_name,
      interned_struct_name,
    );
    let value_method = generate_ephemeral_value_method(&db_typ, &fields_name, &erased_name);
    let inventory_submit = generate_inventory_submit(&db_typ, &jar_typ, interned_struct_name);

    let body = generate_ephemeral(
      interned_struct_visibility,
      interned_struct_name,
      &db_typ,
      &jar_typ,
      &quote! { #erased_name },
      &new_method,
      &value_method,
      &inventory_submit,
    );
    quote! { #value_struct #body }
  } else {
    let value_struct_name = quote::format_ident!("__{}Value", interned_struct_name);
    let jar_typ = quote! { ::typedown_incremental::InternedJar<#value_struct_name> };

    let value_struct =
      generate_persistent_value_struct(&fields, interned_struct_visibility, &value_struct_name);
    let value_method = generate_persistent_value_method(&db_typ, &value_struct_name);
    let new_method =
      generate_persistent_new_method(&fields, &db_typ, &value_struct_name, interned_struct_name);
    let inventory_submit = generate_inventory_submit(&db_typ, &jar_typ, interned_struct_name);

    let body = generate_persistent(
      interned_struct_visibility,
      interned_struct_name,
      &db_typ,
      &jar_typ,
      &quote! { #value_struct_name },
      &new_method,
      &value_method,
      &inventory_submit,
    );
    quote! { #value_struct #body }
  }
}

/// Generates two structs for ephemeral interned types:
/// __FooFields<'db> is user-facing with original field types
/// __FooStorage stores the same fields with 'db erased to 'static
fn generate_ephemeral_value_struct(
  fields: &[FieldInfo],
  visibility: &syn::Visibility,
  db_bound_value_struct_name: &syn::Ident,
  erased_value_struct_name: &syn::Ident,
) -> TokenStream {
  let field_definitions: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let typ = &field.typ;
      quote! { pub #name: #typ }
    })
    .collect();

  let erased_field_definitions: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let erased_typ = erase_db_lifetime(&field.typ);
      quote! { pub #name: #erased_typ }
    })
    .collect();

  quote! {
    // User-facing fields view with 'db lifetime, never stored directly
    #[doc(hidden)]
    #visibility struct #db_bound_value_struct_name<'db> {
      _lifetime: ::std::marker::PhantomData<&'db ()>,
      #(#field_definitions,)*
    }

    // Same fields but 'db erased to 'static, stored in the jar
    #[doc(hidden)]
    #[derive(Clone, PartialEq, Eq, Hash)]
    #visibility struct #erased_value_struct_name {
      _lifetime: ::std::marker::PhantomData<&'static ()>,
      #(#erased_field_definitions,)*
    }
  }
}

/// Returns &'db FieldsStruct<'db> by transmuting from the storage struct, plus per-field accessors
fn generate_ephemeral_value_method(
  db_typ: &TypePath,
  db_bound_value_struct_name: &syn::Ident,
  erased_value_struct_name: &syn::Ident,
) -> TokenStream {
  quote! {
    #[inline]
    pub fn value(self, db: &'db #db_typ) -> &'db #db_bound_value_struct_name<'db> {
      let jar = Self::__get_jar(db);
      let erased = jar.get(self.0).expect("invalid or stale interned id");
      // SAFETY: erased struct has same layout as 'db version (PhantomData fields only differ)
      unsafe { &*(erased as *const #erased_value_struct_name as *const #db_bound_value_struct_name<'db>) }
    }
  }
}

fn generate_ephemeral_new_method(
  fields: &[FieldInfo],
  db_typ: &TypePath,
  fields_name: &syn::Ident,
  erased_name: &syn::Ident,
  struct_name: &syn::Ident,
) -> TokenStream {
  let new_params: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let typ = &field.typ;
      quote! { #name: #typ }
    })
    .collect();

  let field_names: Vec<_> = fields.iter().map(|field| &field.name).collect();

  quote! {
    #[inline]
    pub fn new(db: &'db #db_typ, #(#new_params),*) -> #struct_name<'db> {
      let jar = Self::__get_jar(db);
      // SAFETY: erased struct has same layout as 'db version (PhantomData fields only differ)
      #[allow(clippy::useless_transmute)]
      let erased: #erased_name = unsafe {
        ::std::mem::transmute(#fields_name { _lifetime: ::std::marker::PhantomData, #(#field_names),* })
      };
      let tagged_index = jar.intern(erased);
      #struct_name(tagged_index, ::std::marker::PhantomData)
    }
  }
}

/// Owned value struct stored in the jar for the persistent case (no 'db)
fn generate_persistent_value_struct(
  fields: &[FieldInfo],
  visibility: &syn::Visibility,
  value_struct_name: &syn::Ident,
) -> TokenStream {
  let field_definitions: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let typ = &field.typ;
      quote! { pub #name: #typ }
    })
    .collect();

  quote! {
    #[doc(hidden)]
    #[derive(Clone, PartialEq, Eq, Hash)]
    #visibility struct #value_struct_name {
      #(#field_definitions,)*
    }
  }
}

fn generate_persistent_value_method(
  db_typ: &TypePath,
  value_struct_name: &syn::Ident,
) -> TokenStream {
  quote! {
    #[inline]
    pub fn value<'db>(self, db: &'db #db_typ) -> &'db #value_struct_name {
      let jar = Self::__get_jar(db);
      jar.get(self.0).expect("invalid or stale interned id")
    }
  }
}

fn generate_persistent_new_method(
  fields: &[FieldInfo],
  db_typ: &TypePath,
  value_struct_name: &syn::Ident,
  struct_name: &syn::Ident,
) -> TokenStream {
  let new_params: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let typ = &field.typ;
      quote! { #name: #typ }
    })
    .collect();

  let field_names: Vec<_> = fields.iter().map(|field| &field.name).collect();

  quote! {
    #[inline]
    pub fn new(db: &#db_typ, #(#new_params),*) -> #struct_name {
      let jar = Self::__get_jar(db);
      let tagged_index = jar.intern(#value_struct_name { #(#field_names),* });
      #struct_name(tagged_index)
    }
  }
}

fn generate_inventory_submit(
  db_typ: &TypePath,
  jar_typ: &TokenStream,
  struct_name: &syn::Ident,
) -> TokenStream {
  quote! {
    ::typedown_incremental::inventory::submit!(::typedown_incremental::JarDescriptor {
      db_typ_id: ::std::any::TypeId::of::<#db_typ>(),
      size: ::std::mem::size_of::<#jar_typ>(),
      align: ::std::mem::align_of::<#jar_typ>(),
      init: |ptr| unsafe {
        ptr.cast::<#jar_typ>().write(::typedown_incremental::InternedJar::new());
      },
      drop: |ptr| unsafe {
        ::std::ptr::drop_in_place(ptr.cast::<#jar_typ>());
      },
      offset: #struct_name::__jar_offset(),
      green_check: None,
    });
  }
}

#[allow(clippy::too_many_arguments)]
fn generate_ephemeral(
  visibility: &syn::Visibility,
  struct_name: &syn::Ident,
  db_typ: &TypePath,
  jar_typ: &TokenStream,
  value_typ: &TokenStream,
  new_method: &TokenStream,
  value_method: &TokenStream,
  inventory_submit: &TokenStream,
) -> TokenStream {
  quote! {
    const _: () = {
      const fn asserts_query_database_impl<D: ::typedown_incremental::QueryDatabase>() {}
      asserts_query_database_impl::<#db_typ>();
    };

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #visibility struct #struct_name<'db>(
      ::typedown_incremental::TaggedIndex,
      ::std::marker::PhantomData<&'db #db_typ>,
    );

    impl<'db> #struct_name<'db> {
      #[doc(hidden)]
      const fn __jar_offset() -> &'static ::std::sync::atomic::AtomicUsize {
        static OFFSET: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(::typedown_incremental::JAR_OFFSET_UNINIT);
        &OFFSET
      }

      #[doc(hidden)]
      #[inline(always)]
      fn __get_jar(db: &#db_typ) -> &#jar_typ {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for InternedJar<Fields>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<#jar_typ>() }
      }

      #new_method
      #value_method
    }

    impl<'db> ::typedown_incremental::QueryDependencyId for #struct_name<'db> {
      #[inline]
      fn as_id(&self) -> ::typedown_incremental::DependencyId {
        ::typedown_incremental::DependencyId {
          jar_offset: Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
          index: self.0,
        }
      }
    }

    impl<'db> ::std::convert::From<#struct_name<'db>> for ::typedown_incremental::TaggedIndex {
      #[inline]
      fn from(value:#struct_name<'db>) -> ::typedown_incremental::TaggedIndex {
        value.0
      }
    }

    #inventory_submit

    impl<'db> ::typedown_incremental::InternedIngredient<#value_typ> for #struct_name<'db> {
      type Database = #db_typ;

      #[inline(always)]
      fn get_jar(db: &Self::Database) -> &::typedown_incremental::InternedJar<#value_typ> {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for InternedJar<Fields>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<#jar_typ>() }
      }
    }
  }
}

#[allow(clippy::too_many_arguments)]
fn generate_persistent(
  visibility: &syn::Visibility,
  struct_name: &syn::Ident,
  db_typ: &TypePath,
  jar_typ: &TokenStream,
  value_typ: &TokenStream,
  new_method: &TokenStream,
  value_method: &TokenStream,
  inventory_submit: &TokenStream,
) -> TokenStream {
  quote! {
    const _: () = {
      const fn asserts_query_database_impl<D: ::typedown_incremental::QueryDatabase>() {}
      asserts_query_database_impl::<#db_typ>();
    };

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #visibility struct #struct_name(::typedown_incremental::TaggedIndex);

    impl #struct_name {
      #[doc(hidden)]
      const fn __jar_offset() -> &'static ::std::sync::atomic::AtomicUsize {
        static OFFSET: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(::typedown_incremental::JAR_OFFSET_UNINIT);
        &OFFSET
      }

      #[doc(hidden)]
      #[inline(always)]
      fn __get_jar(db: &#db_typ) -> &#jar_typ {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for InternedJar<Fields>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<#jar_typ>() }
      }

      #new_method
      #value_method
    }

    impl ::typedown_incremental::QueryDependencyId for #struct_name {
      #[inline]
      fn as_id(&self) -> ::typedown_incremental::DependencyId {
        ::typedown_incremental::DependencyId {
          jar_offset: Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
          index: self.0,
        }
      }
    }

    impl ::std::convert::From<#struct_name> for ::typedown_incremental::TaggedIndex {
      #[inline]
      fn from(value:#struct_name) -> ::typedown_incremental::TaggedIndex {
        value.0
      }
    }

    #inventory_submit

    impl ::typedown_incremental::InternedIngredient<#value_typ> for #struct_name {
      type Database = #db_typ;

      #[inline(always)]
      fn get_jar(db: &Self::Database) -> &::typedown_incremental::InternedJar<#value_typ> {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for InternedJar<Fields>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<#jar_typ>() }
      }
    }
  }
}

fn extract_database_typ(attr: TokenStream) -> Result<TypePath, syn::Error> {
  let typ: Type = syn::parse2(attr.clone()).map_err(|_| {
    syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[interned(MyDb)]"#,
    )
  })?;

  match typ {
    Type::Path(path) => Ok(path),
    _ => Err(syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[interned(MyDb)]"#,
    )),
  }
}
