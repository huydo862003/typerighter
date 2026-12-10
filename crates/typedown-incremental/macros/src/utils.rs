use std::collections::HashMap;

use syn::{Fields, GenericParam, ItemStruct, Type};

pub fn asserts_struct_has_db_lifetime(struct_node: &ItemStruct) -> Option<syn::Error> {
  match struct_node
    .generics
    .params
    .iter()
    .find_map(|param_node| match param_node {
      GenericParam::Lifetime(lifetime_node) => {
        if lifetime_node.lifetime.ident == "db" {
          Some(lifetime_node)
        } else {
          None
        }
      }
      _ => None,
    }) {
    None => Some(syn::Error::new_spanned(
      &struct_node.generics,
      r#"The struct must contain a non-static 'db lifetime"#,
    )),
    Some(lifetime_node) if !lifetime_node.bounds.is_empty() => Some(syn::Error::new_spanned(
      lifetime_node,
      r#"The struct must contain a non-static 'db lifetime"#,
    )),
    _ => None,
  }
}

pub fn extract_struct_named_fields(
  struct_node: &ItemStruct,
) -> Result<HashMap<String, Type>, syn::Error> {
  match &struct_node.fields {
    Fields::Named(named_fields_node) => {
      let mut fields = HashMap::new();

      for field in &named_fields_node.named {
        let ident = field
          .ident
          .to_owned()
          .expect("NamedFields must contain only named fields");
        fields.insert(ident.to_string(), field.ty.clone());
      }

      Ok(fields)
    }
    _ => Err(syn::Error::new_spanned(
      &struct_node.fields,
      r#"The struct must contain named fields"#,
    )),
  }
}
