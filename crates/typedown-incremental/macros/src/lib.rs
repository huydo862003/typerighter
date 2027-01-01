mod derived;
mod input;
mod interned;
mod query_db;
mod utils;

use proc_macro::TokenStream;

use crate::derived::{derived_query_impl, derived_struct_impl};
use crate::input::input_impl;
use crate::interned::interned_impl;
use crate::query_db::query_db_impl;

#[proc_macro_attribute]
pub fn query_db(attr: TokenStream, item: TokenStream) -> TokenStream {
  query_db_impl(attr.into(), item.into()).into()
}

#[proc_macro_attribute]
pub fn query_derived(attr: TokenStream, item: TokenStream) -> TokenStream {
  let item_tokens: proc_macro2::TokenStream = item.clone().into();
  match syn::parse::<syn::Item>(item) {
    Ok(syn::Item::Fn(_)) | Ok(syn::Item::Impl(_)) => {
      derived_query_impl(attr.into(), item_tokens).into()
    }
    _ => derived_struct_impl(attr.into(), item_tokens).into(),
  }
}

#[proc_macro_attribute]
pub fn query_input(attr: TokenStream, item: TokenStream) -> TokenStream {
  input_impl(attr.into(), item.into()).into()
}

#[proc_macro_attribute]
pub fn query_interned(attr: TokenStream, item: TokenStream) -> TokenStream {
  interned_impl(attr.into(), item.into()).into()
}

#[proc_macro]
pub fn task_thread_local(input: TokenStream) -> TokenStream {
  let input: proc_macro2::TokenStream = input.into();
  quote::quote! {
    ::std::thread_local! {
      #input
    }
  }
  .into()
}
