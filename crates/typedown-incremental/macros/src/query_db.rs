use proc_macro2::TokenStream;
use quote::quote;
use syn::ItemStruct;

pub fn query_db_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
  let mut output = quote! {};

  /* Extract database struct node */
  let db_struct_node = match syn::parse2::<ItemStruct>(item) {
    Ok(item) => item,
    Err(error) => return error.to_compile_error(),
  };

  let db_struct_name = &db_struct_node.ident;

  /* Enforce db must have a "storage" field */
  let has_storage = db_struct_node
    .fields
    .iter()
    .any(|field| field.ident.as_ref().is_some_and(|ident| ident == "storage"));

  if !has_storage {
    return syn::Error::new_spanned(
      &db_struct_node,
      r#"The database struct must contain a field named "storage" of type QueryStorage<Self>"#,
    )
    .to_compile_error();
  }

  /* Generate QueryDatabase impl */
  output.extend(quote! {
    #db_struct_node

    impl ::typedown_incremental::QueryDatabase for #db_struct_name {
      #[inline(always)]
      fn storage(&self) -> &::typedown_incremental::QueryStorage<#db_struct_name> {
        &self.storage
      }

      #[inline(always)]
      fn storage_mut(&mut self) -> &mut ::typedown_incremental::QueryStorage<#db_struct_name> {
        &mut self.storage
      }
    }
  });

  output
}
