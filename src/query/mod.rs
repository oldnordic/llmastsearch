//! Query execution module for tree-sitter queries.
//!
//! This module provides types and functions for executing tree-sitter queries
//! against parsed source code and extracting matching AST nodes with position
//! information.
//!
//! # Core Types
//!
//! - [`QueryExecutor`] - Execute queries against source code
//! - [`QueryBuilder`] - Fluent builder for convenient query construction
//! - [`QueryResult`] - Structured result with execution metadata
//! - [`Match`] - A single query match with captures
//! - [`Capture`] - A named capture within a match
//! - [`QueryError`] - Error type for query operations
//! - [`Position`] - Line/column position in source code
//!
//! # Examples
//!
//! ## Basic Query Execution
//!
//! ```
//! use llmastsearch::{Language, QueryExecutor};
//!
//! let mut executor = QueryExecutor::new(Language::Rust).unwrap();
//! let source = b"fn main() { println!(\"Hello\"); }";
//! let query = r#"(function_item name: (identifier) @name)"#;
//! let matches = executor.execute(source, query).unwrap();
//!
//! assert_eq!(matches.len(), 1);
//! ```
//!
//! ## Accessing Captures
//!
//! ```
//! use llmastsearch::{Language, QueryExecutor};
//!
//! let mut executor = QueryExecutor::new(Language::Rust).unwrap();
//! let source = b"fn test() {}";
//! let query = r#"(function_item name: (identifier) @name)"#;
//! let matches = executor.execute(source, query).unwrap();
//!
//! let match_ = &matches[0];
//! if let Some(capture) = match_.capture_by_name("name") {
//!     let range = capture.byte_range();
//!     let name = String::from_utf8_lossy(&source[range]);
//!     assert_eq!(name, "test");
//! }
//! ```

pub mod ast;
pub mod builder;
pub mod position;
pub mod result;
pub mod sort;

pub use ast::{Capture, Match, QueryError, QueryExecutor};
pub use builder::QueryBuilder;
pub use position::{Position, byte_position_to_line_column};
pub use result::QueryResult;
pub use sort::{sort_matches, sort_results};
