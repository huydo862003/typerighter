use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemStruct, Type, TypePath};

use crate::utils::{
  FieldInfo, asserts_struct_has_db_lifetime, erase_db_lifetime, extract_struct_fields,
};

pub fn derived_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
  /* Extract and validate database type from attribute */
  let db_typ = match extract_database_typ(attr) {
    Ok(db_typ) => db_typ,
    Err(error) => return error.to_compile_error(),
  };

  /* Extract derived struct node */
  let derived_struct_node = match syn::parse2::<ItemStruct>(item) {
    Ok(item) => item,
    Err(error) => return error.to_compile_error(),
  };

  let derived_struct_name = &derived_struct_node.ident;
  let derived_struct_visibility = &derived_struct_node.vis;

  /* Validate 'db lifetime */
  if let Some(error) = asserts_struct_has_db_lifetime(&derived_struct_node) {
    return error.to_compile_error();
  }

  /* Extract all fields */
  let fields = match extract_struct_fields(&derived_struct_node) {
    Ok(fields) => fields,
    Err(error) => return error.to_compile_error(),
  };

  // __FooFields with 'db is the user-facing view returned by value
  let fields_name = quote::format_ident!("__{}Fields", derived_struct_name);
  // __FooStorage has the same layout but 'db erased to 'static and is stored in the jar
  let erased_name = quote::format_ident!("__{}Storage", derived_struct_name);
  let value_struct = generate_value_struct(
    &fields,
    derived_struct_visibility,
    &fields_name,
    &erased_name,
  );
  let new_method = generate_new_method(&fields, &db_typ, &fields_name, &erased_name);
  let value_method = generate_value_method(&db_typ, &fields_name, &erased_name);

  quote! {
    const _: () = {
      const fn asserts_query_database_impl<D: ::typedown_incremental::QueryDatabase>() {}
      asserts_query_database_impl::<#db_typ>();
    };

    #value_struct

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #derived_struct_visibility struct #derived_struct_name<'db>(
      ::typedown_incremental::TaggedIndex,
      ::std::marker::PhantomData<&'db #db_typ>,
    );

    impl<'db> #derived_struct_name<'db> {
      #[doc(hidden)]
      const fn __jar_offset() -> &'static ::std::sync::atomic::AtomicUsize {
        static OFFSET: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(::typedown_incremental::JAR_OFFSET_UNINIT);
        &OFFSET
      }

      #[doc(hidden)]
      #[inline(always)]
      fn __get_jar(db: &#db_typ) -> &::typedown_incremental::DerivedJar<#erased_name> {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage for DerivedJar<ErasedValueStruct>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<::typedown_incremental::DerivedJar<#erased_name>>() }
      }

      #new_method
      #value_method
    }

    impl<'db> ::typedown_incremental::QueryDependencyId for #derived_struct_name<'db> {
      #[inline]
      fn as_id(&self) -> ::typedown_incremental::DependencyId {
        ::typedown_incremental::DependencyId {
          jar_offset: Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
          index: self.0,
        }
      }
    }

    impl<'db> ::std::convert::From<#derived_struct_name<'db>> for ::typedown_incremental::TaggedIndex {
      #[inline]
      fn from(value: #derived_struct_name<'db>) -> ::typedown_incremental::TaggedIndex {
        value.0
      }
    }

    ::typedown_incremental::inventory::submit!(::typedown_incremental::JarDescriptor {
      db_typ_id: ::std::any::TypeId::of::<#db_typ>(),
      size: ::std::mem::size_of::<::typedown_incremental::DerivedJar<#erased_name>>(),
      align: ::std::mem::align_of::<::typedown_incremental::DerivedJar<#erased_name>>(),
      init: |ptr| unsafe {
        ptr.cast::<::typedown_incremental::DerivedJar<#erased_name>>().write(::typedown_incremental::DerivedJar::new());
      },
      drop: |ptr| unsafe {
        ::std::ptr::drop_in_place(ptr.cast::<::typedown_incremental::DerivedJar<#erased_name>>());
      },
      offset: #derived_struct_name::__jar_offset(),
      green_check: None,
    });

    impl<'db> ::typedown_incremental::DerivedIngredient<#erased_name> for #derived_struct_name<'db> {
      type Database = #db_typ;

      #[inline(always)]
      fn get_jar(db: &Self::Database) -> &::typedown_incremental::DerivedJar<#erased_name> {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage for DerivedJar<ErasedValueStruct>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<::typedown_incremental::DerivedJar<#erased_name>>() }
      }
    }
  }
}

/// Generates the user-facing fields struct (with 'db) and the storage struct ('static)
/// The storage struct is kept in the jar and transmuted back to the fields struct on access
fn generate_value_struct(
  fields: &[FieldInfo],
  visibility: &syn::Visibility,
  fields_name: &syn::Ident,
  erased_name: &syn::Ident,
) -> TokenStream {
  let field_defs: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let typ = &field.typ;
      quote! { pub #name: #typ }
    })
    .collect();

  let erased_field_defs: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let erased_typ = erase_db_lifetime(&field.typ);
      quote! { pub #name: #erased_typ }
    })
    .collect();

  quote! {
    // user-facing fields view with 'db lifetime, never stored directly
    #[doc(hidden)]
    #visibility struct #fields_name<'db> {
      _lifetime: ::std::marker::PhantomData<&'db ()>,
      #(#field_defs,)*
    }

    // same fields but 'db erased to 'static, stored in the jar
    #[doc(hidden)]
    #[derive(Clone)]
    #visibility struct #erased_name {
      _lifetime: ::std::marker::PhantomData<&'static ()>,
      #(#erased_field_defs,)*
    }
  }
}

/// Returns &'db FieldsStruct<'db> by transmuting from the storage struct
fn generate_value_method(
  db_typ: &TypePath,
  fields_name: &syn::Ident,
  erased_name: &syn::Ident,
) -> TokenStream {
  quote! {
    #[inline]
    pub fn value(self, db: &'db #db_typ) -> &'db #fields_name<'db> {
      let jar = Self::__get_jar(db);
      let erased = jar.get(self.0).expect("invalid or stale derived id");
      // SAFETY: erased struct has same layout as 'db version (PhantomData fields only differ)
      unsafe { &*(erased as *const #erased_name as *const #fields_name<'db>) }
    }
  }
}

fn generate_new_method(
  fields: &[FieldInfo],
  db_typ: &TypePath,
  fields_name: &syn::Ident,
  erased_name: &syn::Ident,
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
    #[allow(clippy::too_many_arguments)]
    pub fn new(db: &'db #db_typ, #(#new_params),*) -> Self {
      let jar = Self::__get_jar(db);
      // SAFETY: erased struct has same layout as 'db version (PhantomData fields only differ)
      let erased: #erased_name = unsafe {
        ::std::mem::transmute(#fields_name { _lifetime: ::std::marker::PhantomData, #(#field_names),* })
      };
      let tagged_index = jar.push(erased);
      Self(tagged_index, ::std::marker::PhantomData)
    }
  }
}

fn extract_database_typ(attr: TokenStream) -> Result<TypePath, syn::Error> {
  let typ: Type = syn::parse2(attr.clone()).map_err(|_| {
    syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[derived(MyDb)]"#,
    )
  })?;

  match typ {
    Type::Path(path) => Ok(path),
    _ => Err(syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[derived(MyDb)]"#,
    )),
  }
}
