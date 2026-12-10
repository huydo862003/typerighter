use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemStruct, Type, TypePath};

use crate::utils::{asserts_struct_has_db_lifetime, extract_struct_fields};

pub fn derived_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
  let mut output = quote! {};

  /* Extract and validate database type from attribute */
  let db_typ = match extract_database_typ(attr) {
    Ok(db_typ) => db_typ,
    Err(error) => return error.to_compile_error(),
  };

  /* Extract derived struct node */
  let derived_struct_node = match syn::parse2::<ItemStruct>(item) {
    Ok(item) => item,
    Err(error) => return error.to_compile_error().into(),
  };

  let derived_struct_name = &derived_struct_node.ident;
  let derived_struct_visibility = &derived_struct_node.vis;

  /* Validate that the derived struct must have a non-static 'db lifetime as first generics */
  if let Some(error) = asserts_struct_has_db_lifetime(&derived_struct_node) {
    return error.to_compile_error();
  }

  /* Extract all fields of struct */
  let fields = match extract_struct_fields(&derived_struct_node) {
    Ok(fields) => fields,
    Err(error) => return error.to_compile_error(),
  };

  // Build tuple type from field types: (Type1, Type2, ...)
  let field_types: Vec<_> = fields.iter().map(|field| &field.typ).collect();
  let fields_tuple = quote! { (#(#field_types),*) };

  // Generate per-field getters
  let mut getter_tokens = quote! {};
  for (index, field) in fields.iter().enumerate() {
    let field_name = &field.name;
    let field_typ = &field.typ;
    let tuple_index = syn::Index::from(index);

    if field.return_ref {
      // Return &T bound to 'db lifetime - no clone
      getter_tokens.extend(quote! {
        pub fn #field_name<'db>(self, db: &'db #db_typ) -> &'db #field_typ {
          use ::typedown_incremental::QueryDatabase;
          let jar = <Self as ::typedown_incremental::DerivedIngredient<#fields_tuple>>::get_jar(db);
          let entry = jar.get(self.0).expect("invalid or stale derived id");
          &entry.#tuple_index
        }
      });
    } else {
      // Clone the value out
      getter_tokens.extend(quote! {
        pub fn #field_name(self, db: &#db_typ) -> #field_typ {
          use ::typedown_incremental::QueryDatabase;
          let jar = <Self as ::typedown_incremental::DerivedIngredient<#fields_tuple>>::get_jar(db);
          let entry = jar.get(self.0).expect("invalid or stale derived id");
          entry.#tuple_index.clone()
        }
      });
    }
  }

  output.extend(quote! {
    // Assert that the database type implements QueryDatabase
    const _: () = {
      const fn asserts_query_database_impl<D: ::typedown_incremental::QueryDatabase>() {}
      asserts_query_database_impl::<#db_typ>();
    };

    #derived_struct_visibility struct #derived_struct_name(::typedown_incremental::TaggedIndex);

    impl #derived_struct_name {
      #[doc(hidden)]
      fn __jar_offset() -> &'static ::std::sync::atomic::AtomicUsize {
        static OFFSET: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(::typedown_incremental::JAR_OFFSET_UNINIT);
        &OFFSET
      }

      #getter_tokens
    }

    // Register this ingredient's jar with inventory
    ::inventory::submit!(::typedown_incremental::JarDescriptor {
      db_typ_id: ::std::any::TypeId::of::<#db_typ>(),
      size: ::std::mem::size_of::<::typedown_incremental::Jar<#fields_tuple>>(),
      align: ::std::mem::align_of::<::typedown_incremental::Jar<#fields_tuple>>(),
      init: |ptr| unsafe {
        ptr.cast::<::typedown_incremental::Jar<#fields_tuple>>().write(::typedown_incremental::Jar::new());
      },
      drop: |ptr| unsafe {
        ::std::ptr::drop_in_place(ptr.cast::<::typedown_incremental::Jar<#fields_tuple>>());
      },
      offset: #derived_struct_name::__jar_offset(),
    });

    impl ::typedown_incremental::DerivedIngredient<#fields_tuple> for #derived_struct_name {
      type Database = #db_typ;

      #[inline(always)]
      fn get_jar(db: &Self::Database) -> &::typedown_incremental::Jar<#fields_tuple> {
        use ::typedown_incremental::QueryDatabase;

        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for Jar<Fields>
        unsafe { &*storage.as_data_ptr().add(offset).cast::<::typedown_incremental::Jar<#fields_tuple>>() }
      }
    }
  });

  output.into()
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
