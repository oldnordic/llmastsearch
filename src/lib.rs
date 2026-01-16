//! # llmastsearch
//!
//! Deterministic AST queries with LLM-optimized JSON output.
//!
//! This library provides tree-sitter-based AST parsing and query capabilities
//! designed for integration with Large Language Models.
//!
//! ## Features
//!
//! - **Deterministic Query Execution**: Tree-sitter-based AST queries with consistent, reproducible results
//! - **Multi-Language Support**: Parse and query code in 7 major programming languages
//! - **LLM-Optimized Output**: Structured JSON results perfect for LLM consumption
//! - **Position Tracking**: Accurate line/column information for all matches
//! - **Builder Pattern**: Fluent API for convenient query construction
//!
//! ## Language Support
//!
//! The library supports AST parsing and queries for the following programming languages:
//! - Rust (`.rs`)
//! - Python (`.py`)
//! - C (`.c`, `.h`)
//! - C++ (`.cpp`, `.hpp`, `.cc`, `.cxx`)
//! - Java (`.java`)
//! - JavaScript (`.js`, `.mjs`, `.cjs`)
//! - TypeScript (`.ts`, `.tsx`)
//!
//! ## Quick Start
//!
//! ### Basic Query Execution
//!
//! ```no_run
//! use llmastsearch::{Language, QueryExecutor};
//!
//! // Create a query executor for Rust
//! let mut executor = QueryExecutor::new(Language::Rust).unwrap();
//!
//! // Execute a query to find function definitions
//! let source = b"fn main() { println!(\"Hello\"); }";
//! let query = r#"(function_item name: (identifier) @name)"#;
//! let matches = executor.execute(source, query).unwrap();
//!
//! for m in matches {
//!     if let Some(capture) = m.capture_by_name("name") {
//!         let range = capture.byte_range();
//!         let name = String::from_utf8_lossy(&source[range]);
//!         println!("Found function: {} at {}", name, m.start);
//!     }
//! }
//! ```
//!
//! ### Using the Builder Pattern
//!
//! ```no_run
//! use llmastsearch::{Language, QueryBuilder};
//!
//! let source = b"fn main() { println!(\"Hello\"); }";
//!
//! // Build and execute a query fluently
//! let result = QueryBuilder::new()
//!     .language(Language::Rust)
//!     .query(r#"(function_item name: (identifier) @name)"#)
//!     .execute(source)
//!     .unwrap();
//!
//! println!("Found {} matches", result.match_count);
//! ```
//!
//! ### JSON Output for LLM Integration
//!
//! ```no_run
//! use llmastsearch::{Language, QueryExecutor, QueryResult};
//! use std::path::PathBuf;
//!
//! let mut executor = QueryExecutor::new(Language::Rust).unwrap();
//! let source = b"fn main() {}";
//! let query = r#"(function_item name: (identifier) @name)"#;
//! let matches = executor.execute(source, query).unwrap();
//!
//! // Create structured result
//! let result = QueryResult::new(
//!     PathBuf::from("main.rs"),
//!     Language::Rust,
//!     query.to_string(),
//!     matches,
//! );
//!
//! // Serialize to JSON for LLM consumption
//! let json = serde_json::to_string_pretty(&result).unwrap();
//! println!("{}", json);
//! ```
//!
//! ### Error Handling
//!
//! ```no_run
//! use llmastsearch::{Language, QueryExecutor, QueryError};
//!
//! let mut executor = QueryExecutor::new(Language::Rust).unwrap();
//! let source = b"fn main() {}";
//! let query = "(invalid_syntax";
//!
//! match executor.execute(source, query) {
//!     Ok(matches) => {
//!         for m in matches {
//!             println!("Match: {:?}", m);
//!         }
//!     }
//!     Err(QueryError::InvalidQuery(msg)) => {
//!         eprintln!("Query error: {}", msg);
//!     }
//!     Err(QueryError::ParseError) => {
//!         eprintln!("Failed to parse source code");
//!     }
//! }
//! ```
//!
//! ## Modules
//!
//! - [`lang`] - Language detection and parser abstraction
//! - [`query`] - Tree-sitter query execution and position tracking
//!
//! ## Re-exports
//!
//! The library re-exports the most commonly used types for convenient access:
//!
//! - [`Language`] - Enum of supported programming languages
//! - [`Parser`] - Tree-sitter parser abstraction
//! - [`detect_language`] - Detect language from file path
//! - [`QueryExecutor`] - Execute queries against source code
//! - [`QueryBuilder`] - Fluent builder for query construction
//! - [`QueryResult`] - Structured result with execution metadata
//! - [`QueryError`] - Error type for query operations
//! - [`Match`] - A single query match with captures
//! - [`Capture`] - A named capture within a match
//! - [`Position`] - Line/column position in source
//! - [`byte_position_to_line_column`] - Convert byte offset to position
//! - [`sort_matches`] - Sort matches by byte offset
//! - [`sort_results`] - Sort multiple query results

// Language detection and parser abstraction
pub mod lang;

// Query execution and position tracking
pub mod query;

// Re-export key types for convenient access
pub use lang::{Language, Parser, detect_language};
pub use query::{
    byte_position_to_line_column, sort_matches, sort_results, Capture, Match, Position,
    QueryBuilder, QueryError, QueryExecutor, QueryResult,
};
