use proc_macro2::TokenStream;
use quote::quote;
use syn::ItemStruct;

use crate::utils::{asserts_struct_has_db_lifetime, extract_struct_named_fields};

pub fn derived_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
  let mut output = quote! {};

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
    #derived_struct_visibility struct #derived_struct_name {
      
    }
  });

  output.into()
}
