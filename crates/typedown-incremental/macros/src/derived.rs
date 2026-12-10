use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemStruct, Type, TypePath};

use crate::utils::{asserts_struct_has_db_lifetime, extract_struct_named_fields};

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
  let derived_fields = match extract_struct_named_fields(&derived_struct_node) {
    Ok(fields) => fields,
    Err(error) => return error.to_compile_error(),
  };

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
    }

    // Register this ingredient's jar with inventory
    ::inventory::submit!(::typedown_incremental::JarDescriptor {
      db_typ_id: ::std::any::TypeId::of::<#db_typ>(),
      size: ::std::mem::size_of::<::typedown_incremental::Jar>(),
      align: ::std::mem::align_of::<::typedown_incremental::Jar>(),
      init: |ptr| unsafe {
        ptr.cast::<::typedown_incremental::Jar>().write(::typedown_incremental::Jar::new());
      },
      drop: |ptr| unsafe {
        ::std::ptr::drop_in_place(ptr.cast::<::typedown_incremental::Jar>());
      },
      offset: #derived_struct_name::__jar_offset(),
    });

    impl ::typedown_incremental::DerivedIngredient for #derived_struct_name {
      type Database = #db_typ;

      #[inline(always)]
      fn get_jar(db: &Self::Database) -> &::typedown_incremental::Jar {
        use ::typedown_incremental::QueryDatabase;

        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for Jar
        unsafe { &*storage.as_data_ptr().add(offset).cast::<::typedown_incremental::Jar>() }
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
