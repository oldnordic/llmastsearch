//! JSON output example.
//!
//! Demonstrates creating QueryResult from query execution
//! and serializing to JSON for LLM integration.

use anyhow::Result;
use serde_json::json;
use std::path::PathBuf;
use llmastsearch::{Language, QueryExecutor, QueryResult};

fn main() -> Result<()> {
    // Sample source code
    let source = r#"
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    fn distance(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

fn main() {
    let p1 = Point::new(0.0, 0.0);
    let p2 = Point::new(3.0, 4.0);
    println!("Distance: {}", p1.distance(&p2));
}
"#;

    // Create executor
    let mut executor = QueryExecutor::new(Language::Rust)?;

    // Query to find struct and impl definitions
    let query = r#"
(struct_item name: (type_identifier) @struct_name)
(impl_item type: (type_identifier) @impl_name)
(function_item name: (identifier) @func_name)
"#;

    // Execute query
    let matches = executor.execute(source.as_bytes(), query)?;

    // Create QueryResult with execution metadata
    let result = QueryResult::new(
        PathBuf::from("src/point.rs"),
        Language::Rust,
        query.to_string(),
        matches,
    );

    // Serialize to JSON
    let json_output = serde_json::to_string_pretty(&result)?;

    println!("Complete JSON Output:");
    println!("=====================\n");
    println!("{}", json_output);
    println!();

    // You can also create custom JSON structures
    // For example, extracting just the function names:
    let function_names: Vec<String> = result
        .matches
        .iter()
        .filter_map(|m| m.capture_by_name("func_name"))
        .map(|c| {
            let range = c.byte_range();
            String::from_utf8_lossy(&source.as_bytes()[range]).to_string()
        })
        .collect();

    let custom_output = json!({
        "file": result.file_path,
        "language": result.language.as_str(),
        "functions": function_names,
        "total_functions": function_names.len()
    });

    println!("\nCustom JSON Output:");
    println!("===================\n");
    println!("{}", serde_json::to_string_pretty(&custom_output)?);

    Ok(())
}
