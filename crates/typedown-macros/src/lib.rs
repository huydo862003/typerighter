use proc_macro::TokenStream;

mod ast;
mod diagnostic;
mod specialize;

#[proc_macro_derive(AstNode)]
pub fn ast_node_derive(item: TokenStream) -> TokenStream {
  ast::ast_node_derive_impl(item)
}

/// Attribute macro for synthetic AST nodes that wrap multiple SyntaxKind variants
#[proc_macro_attribute]
pub fn wrapper_ast_node(attr: TokenStream, item: TokenStream) -> TokenStream {
  ast::wrapper_ast_node_impl(attr, item)
}

#[proc_macro_attribute]
pub fn typedown_diagnostic_kind(attr: TokenStream, item: TokenStream) -> TokenStream {
  diagnostic::typedown_diagnostic_kind_impl(attr, item)
}

#[proc_macro]
pub fn specialize(input: TokenStream) -> TokenStream {
  specialize::specialize_impl(input)
}
