use proc_macro2::TokenStream;
use quote::quote;
use syn::ItemStruct;

pub fn query_db_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
  let mut output = quote! {};

  /* Extract database struct node */
  let db_struct_node = match syn::parse2::<ItemStruct>(item) {
    Ok(item) => item,
    Err(error) => return error.to_compile_error().into(),
  };

  let db_struct_name = &db_struct_node.ident;

  /* Generate QueryDatabase impl */
  output.extend(quote! {
    #db_struct_node

    impl ::typedown_incremental::QueryDatabase for #db_struct_name {}
  });

  output.into()
}
