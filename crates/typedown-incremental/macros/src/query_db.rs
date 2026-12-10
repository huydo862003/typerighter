use proc_macro2::TokenStream;
use syn::{ItemStruct, Type};
use quote::quote;

pub fn query_db_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
  let mut output = quote! {};

  /* Extract database struct node */
  let db_struct_node = match syn::parse2::<ItemStruct>(item) {
    Ok(item) => item,
    Err(error) => return error.to_compile_error().into(),
  };

  let db_struct_name = &db_struct_node.ident;

  /* Extract storage field type, enforce db must have a bare struct-typed "storage" field that implements QueryStorage */
  let storage_field_node = match db_struct_node.fields.iter().find(|field_node| {
    field_node
      .ident
      .as_ref()
      .is_some_and(|field_ident_node| field_ident_node == "storage")
  }) {
    Some(item) => item,
    None => {
      return syn::Error::new_spanned(
        db_struct_node,
        r#"The database struct must contain a field named "storage""#,
      )
      .to_compile_error()
      .into();
    }
  };

  let storage_field_typ = match &storage_field_node.ty {
    Type::Path(path_item) => path_item,
    _ => return syn::Error::new_spanned(&storage_field_node.ty, r#"The "storage" field must have struct type implementing the QueryStorage trait"#).to_compile_error().into(),
  };

  /* Generate output */
  output.extend(quote! {
    {
      let _ = const {
        const fn asserts_query_storage_impl<S: ::typedown_incremental::QueryStorage>();
        asserts_query_storage_impl::<#storage_field_typ>()
      }
    }

    #db_struct_node

    impl ::typedown_incremental::QueryDatabase<Storage = #storage_field_typ> for #db_struct_name {}
  });

  output.into()
}
