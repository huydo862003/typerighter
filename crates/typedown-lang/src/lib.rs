//! Typedown language: syntax, typechecking, and evaluation

extern crate self as typedown_lang;

pub mod db;
pub mod integrations;
pub mod syntax;

#[cfg(test)]
mod tests;
