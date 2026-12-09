use proc_macro::TokenStream;

mod db;
mod decodable;
mod encodable;
mod stable_compare;
mod stable_hash;

#[proc_macro_attribute]
pub fn query_db(attr: TokenStream, item: TokenStream) -> TokenStream {
  db::query_db_impl(attr, item)
}

#[proc_macro_attribute]
pub fn query_input(attr: TokenStream, item: TokenStream) -> TokenStream {
  db::query_input_impl(attr, item)
}

#[proc_macro_attribute]
pub fn query_derived(attr: TokenStream, item: TokenStream) -> TokenStream {
  db::query_derived_impl(attr, item)
}

#[proc_macro_attribute]
pub fn query_interned(attr: TokenStream, item: TokenStream) -> TokenStream {
  db::query_interned_impl(attr, item)
}

#[proc_macro_derive(Encodable)]
pub fn encodable_derive(item: TokenStream) -> TokenStream {
  encodable::encodable_derive_impl(item)
}

#[proc_macro_derive(Decodable)]
pub fn decodable_derive(item: TokenStream) -> TokenStream {
  decodable::decodable_derive_impl(item)
}

#[proc_macro_derive(StableHash)]
pub fn stable_hash_derive(item: TokenStream) -> TokenStream {
  stable_hash::stable_hash_derive_impl(item)
}

#[proc_macro_derive(StableCompare)]
pub fn stable_compare_derive(item: TokenStream) -> TokenStream {
  stable_compare::stable_compare_derive_impl(item)
}
