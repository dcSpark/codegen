#![deny(missing_debug_implementations, missing_docs)]

//! Provides a builder API for generating Rust code.
//!
//! The general strategy for using the crate is as follows:
//!
//! 1. Create a `Scope` instance.
//! 2. Use the builder API to add elements to the scope.
//! 3. Call `Scope::to_string()` to get the generated code.
//!
//! For example:
//!
//! ```rust
//! use codegen::Scope;
//!
//! let mut scope = Scope::new();
//!
//! scope.new_struct("Foo")
//!     .derive("Debug")
//!     .field("one", "usize")
//!     .field("two", "String");
//!
//! println!("{}", scope.to_string());
//! ```
//!
//! # Deterministic output
//!
//! Unlike a plain insertion-order builder, a `Scope` emits its top-level items in a **canonical,
//! deterministic order**: sorted by item name first, then by kind (a struct sorts ahead of other
//! items sharing its name). The order in which you add structs, enums, impls, etc. does **not**
//! affect the output — so a type's definition and its `impl` blocks always group together, and the
//! generated source stays stable across unrelated changes to the input. This makes the output
//! well-suited to snapshot testing and minimal diffs. Insertion order is preserved *within* an
//! item (struct fields, enum variants, function bodies).
//!
//! # Relationship to upstream
//!
//! This is a fork of the upstream [`codegen`](https://crates.io/crates/codegen) crate (0.3.0). On
//! top of upstream it adds the deterministic ordering above plus a few builder extensions — import
//! aliases (`use x as y`), per-field and tuple-field visibility, arbitrary attributes and
//! `cfg_attr` on items, and `Scope::append` for merging scopes. It carries no `syn`/`quote`
//! dependency.

mod associated_const;
mod associated_type;
mod block;
mod body;
mod bound;
mod docs;
mod field;
mod fields;
mod formatter;
mod function;
mod import;
mod item;
mod module;
mod scope;
mod type_def;
mod variant;

mod r#enum;
mod r#impl;
mod r#struct;
mod r#trait;
mod r#type;
mod type_alias;

pub use associated_const::*;
pub use associated_type::*;
pub use block::*;
pub use field::*;
pub use formatter::*;
pub use function::*;
pub use import::*;
pub use module::*;
pub use scope::*;
pub use type_alias::*;
pub use variant::*;

pub use r#enum::*;
pub use r#impl::*;
pub use r#struct::*;
pub use r#trait::*;
pub use r#type::*;
