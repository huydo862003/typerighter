---
_label: "Compiler Research"
_icon: icon.folder
_ssg:
  crawlable: false
---

[[[directory-index]]]

Research docs covering compiler architecture patterns used by typedown: rust-analyzer architecture, red-green trees, incremental compilation with salsa, and rustc internals.

- [**`rust-analyzer`**](01-rust-analyzer/index): An implementation of LSP for the Rust programming language - a good reference model.
- [**`rustc Development Guide`**](02-rustc/index): Covers incremental compilation persistence, cache management, and stable hashing.
- [**`libsyntax`**](03-libsyntax): Rust compiler's crate that documents some design notes on tree structure and parser.
- [**`salsa`**](04-salsa/index): An incremental computation framework for building responsive compilers and language servers.
