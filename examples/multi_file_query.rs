//! Multi-file query example.
//!
//! Demonstrates querying multiple files in a directory,
//! using language detection, and sorting results.

use anyhow::Result;
use std::fs;
use std::path::Path;
use llmastsearch::{detect_language, sort_results, Language, QueryExecutor, QueryResult};

fn main() -> Result<()> {
    // For this example, we'll create a temporary directory structure
    // In real usage, you would point this to your actual source directory
    let example_dir = Path::new("examples");

    // Collect Rust files from the examples directory
    let mut results = Vec::new();

    // Read the examples directory (skip if it doesn't contain .rs files)
    if let Ok(entries) = fs::read_dir(example_dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            // Skip directories and non-Rust files
            if path.is_dir() {
                continue;
            }

            // Detect the language from the file extension
            let Some(language) = detect_language(&path) else {
                continue;
            };

            // Only process Rust files for this example
            if language != Language::Rust {
                continue;
            }

            // Read the file content
            let source = fs::read(&path)?;

            // Create a query executor
            let mut executor = QueryExecutor::new(language)?;

            // Query to find function definitions
            let query = r#"(function_item name: (identifier) @name)"#;

            // Execute the query
            let matches = executor.execute(&source, query)?;

            // Create a QueryResult for this file
            let result = QueryResult::new(
                path.clone(),
                language,
                query.to_string(),
                matches,
            );

            results.push(result);
        }
    }

    // For demonstration, create a synthetic result if no files were found
    if results.is_empty() {
        println!("No Rust files found in examples directory.");
        println!("Creating a synthetic result for demonstration...\n");

        // Create synthetic source code
        let source = b"fn example() { println!(\"Hello\"); }";

        let mut executor = QueryExecutor::new(Language::Rust)?;
        let query = r#"(function_item name: (identifier) @name)"#;
        let matches = executor.execute(source, query)?;

        let result = QueryResult::new(
            Path::new("example.rs").to_path_buf(),
            Language::Rust,
            query.to_string(),
            matches,
        );

        results.push(result);
    }

    // Sort results by file path for deterministic output
    sort_results(&mut results);

    // Display results
    println!("Query Results Summary");
    println!("=====================\n");

    for result in &results {
        println!("File: {}", result.file_path.display());
        println!("Language: {}", result.language.as_str());
        println!("Matches: {}", result.match_count);

        // Show individual matches
        for m in &result.matches {
            if let Some(_capture) = m.capture_by_name("name") {
                println!(
                    "  - Function at line {}",
                    m.start.row
                );
            }
        }
        println!();
    }

    Ok(())
}
