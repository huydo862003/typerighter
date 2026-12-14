use syn::{Fields, FnArg, GenericParam, ItemStruct, Type, fold::Fold};

/// Replace all 'db lifetimes with 'static in a type for use as a storage type
pub fn erase_db_lifetime(ty: &Type) -> Type {
  struct Eraser;
  impl Fold for Eraser {
    fn fold_lifetime(&mut self, lifetime: syn::Lifetime) -> syn::Lifetime {
      if lifetime.ident == "db" {
        syn::Lifetime::new("'static", lifetime.apostrophe)
      } else {
        lifetime
      }
    }
  }
  Eraser.fold_type(ty.clone())
}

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
        fields.push(FieldInfo {
          name,
          typ: field.ty.clone(),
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

pub struct ArgInfo<'a> {
  pub name: &'a syn::Ident,
  pub typ: &'a syn::Type,
}

pub fn extract_fn_args<'a>(args: &[&'a FnArg]) -> Vec<ArgInfo<'a>> {
  args
    .iter()
    .filter_map(|arg| {
      if let FnArg::Typed(pattern_typ) = arg {
        let name = if let syn::Pat::Ident(pattern_ident) = pattern_typ.pat.as_ref() {
          &pattern_ident.ident
        } else {
          return None;
        };
        Some(ArgInfo {
          name,
          typ: pattern_typ.ty.as_ref(),
        })
      } else {
        None
      }
    })
    .collect()
}
