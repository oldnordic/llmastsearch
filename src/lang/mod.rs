//! Language detection and parser abstraction.
//!
//! This module provides language detection from file extensions and
//! tree-sitter parser factory for supported programming languages.
//!
//! # Language Detection
//!
//! The [`detect_language`] function uses a table-driven approach to detect
//! programming languages from file extensions. It never guesses or infers
//! from file content - unknown extensions return `None`.
//!
//! # Parser Creation
//!
//! The [`Parser`] struct provides a unified interface to tree-sitter parsers
//! for all supported languages.
//!
//! # Examples
//!
//! ```
//! use llmastsearch::lang::{detect_language, Language};
//! use std::path::Path;
//!
//! // Detect language from file path
//! let lang = detect_language(Path::new("main.rs"));
//! assert_eq!(lang, Some(Language::Rust));
//!
//! // Create a parser for a specific language
//! use llmastsearch::Parser;
//! let parser = Parser::new(Language::Rust).unwrap();
//! ```
//!
//! # Supported Languages
//!
//! - Rust (`.rs`)
//! - Python (`.py`)
//! - C (`.c`, `.h`)
//! - C++ (`.cpp`, `.hpp`, `.cc`, `.cxx`)
//! - Java (`.java`)
//! - JavaScript (`.js`, `.mjs`, `.cjs`)
//! - TypeScript (`.ts`, `.tsx`)

pub mod detect;
pub mod parser;

// Re-exports for public API
pub use detect::{detect_language, Language};
pub use parser::Parser;
