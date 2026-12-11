use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemStruct, Type, TypePath};

use crate::utils::{FieldInfo, extract_struct_fields};

pub fn input_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
  /* Extract and validate database type from attribute */
  let db_typ = match extract_database_typ(attr) {
    Ok(db_typ) => db_typ,
    Err(error) => return error.to_compile_error(),
  };

  /* Extract input struct node */
  let input_struct_node = match syn::parse2::<ItemStruct>(item) {
    Ok(item) => item,
    Err(error) => return error.to_compile_error(),
  };

  let input_struct_name = &input_struct_node.ident;
  let input_struct_visibility = &input_struct_node.vis;

  /* Extract all fields */
  let fields = match extract_struct_fields(&input_struct_node) {
    Ok(fields) => fields,
    Err(error) => return error.to_compile_error(),
  };

  let value_struct_name = quote::format_ident!("__{}Value", input_struct_name);
  let value_struct = generate_value_struct(&fields, input_struct_visibility, &value_struct_name);
  let new_method = generate_new_method(&fields, &db_typ, &value_struct_name, input_struct_name);
  let value_method = generate_value_method(&db_typ, &value_struct_name);
  let green_check_fn = generate_green_check(&value_struct_name);

  quote! {
    const _: () = {
      const fn asserts_query_database_impl<D: ::typedown_incremental::QueryDatabase>() {}
      asserts_query_database_impl::<#db_typ>();
    };

    #value_struct

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #input_struct_visibility struct #input_struct_name(::typedown_incremental::TaggedIndex);

    impl #input_struct_name {
      #[doc(hidden)]
      const fn __jar_offset() -> &'static ::std::sync::atomic::AtomicUsize {
        static OFFSET: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(::typedown_incremental::JAR_OFFSET_UNINIT);
        &OFFSET
      }

      #[doc(hidden)]
      #[inline(always)]
      fn __get_jar(db: &#db_typ) -> &::typedown_incremental::InputJar<#value_struct_name> {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for InputJar<ValueStruct>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<::typedown_incremental::InputJar<#value_struct_name>>() }
      }

      #[doc(hidden)]
      #[inline(always)]
      // Callers must ensure this is never called when other threads are accessing this
      fn __get_jar_mut(db: &mut #db_typ) -> &mut ::typedown_incremental::InputJar<#value_struct_name> {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage_mut();
        // SAFETY: offset was computed by QueryStorage::new() for InputJar<ValueStruct>
        unsafe { &mut *storage.as_jar_ptr_mut().add(offset).cast::<::typedown_incremental::InputJar<#value_struct_name>>() }
      }

      #new_method
      #value_method
    }

    ::typedown_incremental::inventory::submit!(::typedown_incremental::JarDescriptor {
      db_typ_id: ::std::any::TypeId::of::<#db_typ>(),
      size: ::std::mem::size_of::<::typedown_incremental::InputJar<#value_struct_name>>(),
      align: ::std::mem::align_of::<::typedown_incremental::InputJar<#value_struct_name>>(),
      init: |ptr| unsafe {
        ptr.cast::<::typedown_incremental::InputJar<#value_struct_name>>().write(::typedown_incremental::InputJar::new());
      },
      drop: |ptr| unsafe {
        ::std::ptr::drop_in_place(ptr.cast::<::typedown_incremental::InputJar<#value_struct_name>>());
      },
      offset: #input_struct_name::__jar_offset(),
      green_check: Some(#green_check_fn),
    });

    impl ::typedown_incremental::InputIngredient<#value_struct_name> for #input_struct_name {
      type Database = #db_typ;

      #[inline(always)]
      fn get_jar(db: &Self::Database) -> &::typedown_incremental::InputJar<#value_struct_name> {
        use ::typedown_incremental::QueryDatabase;
        let offset = Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed);
        let storage = db.storage();
        // SAFETY: offset was computed by QueryStorage::new() for InputJar<ValueStruct>
        unsafe { &*storage.as_jar_ptr().add(offset).cast::<::typedown_incremental::InputJar<#value_struct_name>>() }
      }
    }
  }
}

/// Owned value struct stored in the jar
fn generate_value_struct(
  fields: &[FieldInfo],
  visibility: &syn::Visibility,
  value_struct_name: &syn::Ident,
) -> TokenStream {
  let field_defs: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let typ = &field.typ;
      quote! { pub #name: #typ }
    })
    .collect();

  quote! {
    #[doc(hidden)]
    #[derive(Clone, PartialEq, Eq, Hash)]
    #visibility struct #value_struct_name {
      #(#field_defs,)*
    }
  }
}

/// Returns &'db ValueStruct directly, records dep
fn generate_value_method(db_typ: &TypePath, value_struct_name: &syn::Ident) -> TokenStream {
  quote! {
    #[inline]
    pub fn value<'db>(self, db: &'db #db_typ) -> &'db #value_struct_name {
      use ::typedown_incremental::QueryDatabase;
      let jar = Self::__get_jar(db);
      // Record struct-level dep
      if let Some(changed_at) = jar.changed_at(self.0) {
        db.storage().record_dependency(
          ::typedown_incremental::DependencyId {
            jar_offset: Self::__jar_offset().load(::std::sync::atomic::Ordering::Relaxed) as u32,
            index: self.0,
          },
          changed_at,
        );
      }
      jar.get(self.0).expect("invalid or stale input id")
    }

    #[inline]
    pub fn value_mut<'db>(self, db: &'db mut #db_typ) -> &'db mut #value_struct_name {
      use ::typedown_incremental::QueryDatabase;
      let revision = db.storage_mut().advance_revision();
      let jar = Self::__get_jar_mut(db);
      jar.set_changed_at(self.0, revision);
      // SAFETY: &mut db guarantees no concurrent access
      unsafe { &mut *jar.get_mut(self.0).expect("invalid or stale input id") }
    }
  }
}

fn generate_new_method(
  fields: &[FieldInfo],
  db_typ: &TypePath,
  value_struct_name: &syn::Ident,
  struct_name: &syn::Ident,
) -> TokenStream {
  let new_params: Vec<_> = fields
    .iter()
    .map(|field| {
      let name = &field.name;
      let typ = &field.typ;
      quote! { #name: #typ }
    })
    .collect();

  let field_names: Vec<_> = fields.iter().map(|field| &field.name).collect();

  quote! {
    #[inline]
    pub fn new(db: &mut #db_typ, #(#new_params),*) -> #struct_name {
      use ::typedown_incremental::QueryDatabase;
      let revision = db.storage().revision();
      let jar = Self::__get_jar(db);
      let tagged_index = jar.push(#value_struct_name { #(#field_names),* }, revision);
      #struct_name(tagged_index)
    }
  }
}

fn generate_green_check(value_struct_name: &syn::Ident) -> TokenStream {
  quote! {
    |jar_ptr, _db_ptr, tagged_index, recorded_changed_at| {
      // SAFETY: jar_ptr points to an initialized InputJar<ValueStruct>
      let jar = unsafe { &*jar_ptr.cast::<::typedown_incremental::InputJar<#value_struct_name>>() };
      let Some(changed_at) = jar.changed_at(tagged_index) else { return false };
      changed_at <= recorded_changed_at
    }
  }
}

fn extract_database_typ(attr: TokenStream) -> Result<TypePath, syn::Error> {
  let typ: Type = syn::parse2(attr.clone()).map_err(|_| {
    syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[input(MyDb)]"#,
    )
  })?;

  match typ {
    Type::Path(path) => Ok(path),
    _ => Err(syn::Error::new_spanned(
      &attr,
      r#"Expected a database struct type, e.g. #[input(MyDb)]"#,
    )),
  }
}
