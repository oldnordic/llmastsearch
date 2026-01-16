//! Builder pattern example.
//!
//! Demonstrates the QueryBuilder for fluent, convenient query construction.

use anyhow::Result;
use llmastsearch::{Language, QueryBuilder};
use std::path::PathBuf;

fn main() -> Result<()> {
    println!("QueryBuilder Examples");
    println!("=====================\n");

    // Example 1: Basic usage with explicit language
    println!("1. Basic usage with explicit language:");
    let source = b"fn hello() { println!(\"Hello\"); }";
    let result = QueryBuilder::new()
        .language(Language::Rust)
        .query(r#"(function_item name: (identifier) @name)"#)
        .execute(source)?;

    println!("   Found {} function(s)", result.match_count);
    for m in &result.matches {
        if let Some(capture) = m.capture_by_name("name") {
            let range = capture.byte_range();
            let name = String::from_utf8_lossy(&source[range]);
            println!("   - Function '{}' at line {}", name, m.start.row);
        }
    }
    println!();

    // Example 2: Auto-detect language from file path
    println!("2. Auto-detect language from file path:");
    let source = b"def test(): pass";
    let file_path = PathBuf::from("script.py");
    let result = QueryBuilder::new()
        .file_path(&file_path)  // Auto-detects Python from .py extension
        .query(r#"(function_definition name: (identifier) @name)"#)
        .execute(source)?;

    println!("   Detected language: {}", result.language.as_str());
    println!("   Found {} function(s)", result.match_count);
    for m in &result.matches {
        if let Some(capture) = m.capture_by_name("name") {
            let range = capture.byte_range();
            let name = String::from_utf8_lossy(&source[range]);
            println!("   - Function '{}' at line {}", name, m.start.row);
        }
    }
    println!();

    // Example 3: With file path metadata in result
    println!("3. File path included in result:");
    let source = b"const X: i32 = 5;";
    let file_path = PathBuf::from("src/config.rs");
    let result = QueryBuilder::new()
        .file_path(&file_path)
        .query(r#"(const_item name: (identifier) @name)"#)
        .execute(source)?;

    println!("   File: {}", result.file_path.display());
    println!("   Language: {}", result.language.as_str());
    println!("   Query: {}", result.query);
    println!("   Matches: {}", result.match_count);
    println!();

    // Example 4: Chained builder methods
    println!("4. Chained builder for complex query:");
    let source = r#"
struct Point { x: f64, y: f64 }
fn new_point(x: f64, y: f64) -> Point { Point { x, y } }
fn distance(p1: &Point, p2: &Point) -> f64 { 0.0 }
"#;

    let result = QueryBuilder::new()
        .language(Language::Rust)
        .query(
            r#"
(struct_item name: (type_identifier) @struct)
(function_item name: (identifier) @func)
"#,
        )
        .execute(source.as_bytes())?;

    println!("   Total matches: {}", result.match_count);

    // Count structs and functions
    let struct_count = result
        .matches
        .iter()
        .filter(|m| m.capture_by_name("struct").is_some())
        .count();
    let func_count = result
        .matches
        .iter()
        .filter(|m| m.capture_by_name("func").is_some())
        .count();

    println!("   - Structs: {}", struct_count);
    println!("   - Functions: {}", func_count);

    Ok(())
}
