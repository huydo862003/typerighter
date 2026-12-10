mod derived;
mod query_db;
mod utils;

use proc_macro::TokenStream;

use crate::derived::derived_impl;
use crate::query_db::query_db_impl;

#[proc_macro_attribute]
pub fn query_db(attr: TokenStream, item: TokenStream) -> TokenStream {
  query_db_impl(attr.into(), item.into()).into()
}

#[proc_macro_attribute]
pub fn derived(attr: TokenStream, item: TokenStream) -> TokenStream {
  derived_impl(attr.into(), item.into()).into()
}
