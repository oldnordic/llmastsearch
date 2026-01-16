//! Simple query example.
//!
//! Demonstrates basic query execution on a single file,
//! including iterating matches and accessing captures.

use anyhow::Result;
use llmastsearch::{Language, QueryExecutor};

fn main() -> Result<()> {
    // Sample Rust source code to query
    let source = r#"
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn farewell(name: &str) {
    println!("Goodbye, {}!", name);
}

fn main() {
    greet("world");
    farewell("world");
}
"#;

    // Create a query executor for Rust
    let mut executor = QueryExecutor::new(Language::Rust)?;

    // Define a query to find function definitions with their names
    // This query captures the identifier (name) of each function
    let query = r#"(function_item name: (identifier) @func_name)"#;

    // Execute the query
    let matches = executor.execute(source.as_bytes(), query)?;

    println!("Found {} function(s)\n", matches.len());

    // Iterate through each match
    for m in matches {
        // Get the capture by name (@func_name becomes "func_name")
        if let Some(capture) = m.capture_by_name("func_name") {
            // Get the byte range of the capture
            let range = capture.byte_range();

            // Extract the function name from the source using the byte range
            let func_name = &source.as_bytes()[range];
            let func_name = String::from_utf8_lossy(func_name);

            // Print the function name and its position
            println!(
                "  Function '{}' at line {}, column {}",
                func_name, m.start.row, m.start.column
            );
        }
    }

    Ok(())
}
