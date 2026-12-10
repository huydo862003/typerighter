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

    impl ::typedown_incremental::DerivedIngredient for #derived_struct_name {
      type Database = #db_typ;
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
