use syn::{Fields, GenericParam, ItemStruct};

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

pub struct FieldInfo {
  pub name: syn::Ident,
  pub typ: syn::Type,
  pub return_ref: bool,
}

pub fn extract_struct_fields(struct_node: &ItemStruct) -> Result<Vec<FieldInfo>, syn::Error> {
  match &struct_node.fields {
    Fields::Named(named_fields_node) => {
      let mut fields = Vec::new();

      for field in &named_fields_node.named {
        let name = field
          .ident
          .clone()
          .expect("NamedFields must contain only named fields");
        let return_ref = field
          .attrs
          .iter()
          .any(|attr| attr.path().is_ident("return_ref"));
        fields.push(FieldInfo {
          name,
          typ: field.ty.clone(),
          return_ref,
        });
      }

      Ok(fields)
    }
    _ => Err(syn::Error::new_spanned(
      &struct_node.fields,
      r#"The struct must contain named fields"#,
    )),
  }
}
