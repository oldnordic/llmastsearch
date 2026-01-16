// CLI integration tests for llmastsearch
//
// These tests validate the complete CLI behavior including:
// - Query execution and output
// - Language filtering
// - Glob pattern matching
// - JSON output mode
// - Error handling
// - File filtering (ignored directories)
//
// NOTE: By default, llmastsearch writes human-readable output to stderr.
// Only JSON mode (--json) writes to stdout. Tests check the appropriate stream.

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// ============================================================================
// Basic Query Execution Tests
// ============================================================================

#[test]
fn test_basic_query_execution() {
    let temp_dir = TempDir::new().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    fs::write(
        &test_file,
        r#"fn hello() {
    println!("world");
}

fn goodbye() {
    println!("farewell");
}
"#,
    )
    .unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item name: (identifier) @name)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--glob")
        .arg("**/*.rs")
        .assert()
        .success()
        .stderr(predicate::str::contains("Matches: 2"));
}

#[test]
fn test_query_exits_with_zero_on_success() {
    let temp_dir = TempDir::new().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    fs::write(&test_file, "fn test() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success();
}

// ============================================================================
// Language Filtering Tests
// ============================================================================

#[test]
fn test_language_filter_rust() {
    let temp_dir = TempDir::new().unwrap();

    // Create Rust file
    let rust_file = temp_dir.path().join("main.rs");
    fs::write(&rust_file, "fn rust_function() {}").unwrap();

    // Create Python file
    let python_file = temp_dir.path().join("script.py");
    fs::write(&python_file, "def python_function(): pass").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--language")
        .arg("rust")
        .assert()
        .success()
        .stderr(predicate::str::contains("Language: Rust"));
}

#[test]
fn test_language_filter_python() {
    let temp_dir = TempDir::new().unwrap();

    // Create Rust file
    let rust_file = temp_dir.path().join("main.rs");
    fs::write(&rust_file, "fn rust_function() {}").unwrap();

    // Create Python file
    let python_file = temp_dir.path().join("script.py");
    fs::write(&python_file, "def python_function(): pass").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_definition)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--language")
        .arg("python")
        .assert()
        .success()
        .stderr(predicate::str::contains("Language: Python"));
}

#[test]
fn test_language_filter_multiple_files() {
    let temp_dir = TempDir::new().unwrap();

    // Create multiple Python files
    for i in 1..=3 {
        let file = temp_dir.path().join(format!("file{}.py", i));
        fs::write(&file, format!("def function_{}(): pass", i)).unwrap();
    }

    // Create a Rust file that should be ignored
    let rust_file = temp_dir.path().join("main.rs");
    fs::write(&rust_file, "fn rust_function() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_definition)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--language")
        .arg("python")
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 3"));
}

// ============================================================================
// Glob Pattern Matching Tests
// ============================================================================

#[test]
fn test_glob_pattern_matches_rust_files() {
    let temp_dir = TempDir::new().unwrap();

    // Create Rust files
    fs::write(temp_dir.path().join("main.rs"), "fn main() {}").unwrap();
    fs::write(temp_dir.path().join("lib.rs"), "fn lib_func() {}").unwrap();

    // Create non-Rust file
    fs::write(temp_dir.path().join("test.py"), "def test(): pass").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--glob")
        .arg("**/*.rs")
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 2"));
}

#[test]
fn test_glob_pattern_filters_by_extension() {
    let temp_dir = TempDir::new().unwrap();

    // Create Python and Rust files
    fs::write(temp_dir.path().join("test.py"), "def test(): pass").unwrap();
    fs::write(temp_dir.path().join("test.rs"), "fn test() {}").unwrap();
    fs::write(temp_dir.path().join("test.js"), "function test() {}").unwrap();

    // Glob pattern should filter to only .py files
    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_definition)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--glob")
        .arg("*.py")
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 1"))
        .stderr(predicate::str::contains("test.py"));
}

#[test]
fn test_glob_pattern_with_complex_wildcard() {
    let temp_dir = TempDir::new().unwrap();

    // Create nested structure
    let nested_dir = temp_dir.path().join("a/b/c");
    fs::create_dir_all(&nested_dir).unwrap();

    fs::write(nested_dir.join("deep.rs"), "fn deep() {}").unwrap();
    fs::write(temp_dir.path().join("top.rs"), "fn top() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--glob")
        .arg("**/*.rs")
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 2"));
}

// ============================================================================
// JSON Output Mode Tests
// ============================================================================

#[test]
fn test_json_output_produces_valid_json() {
    let temp_dir = TempDir::new().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    fs::write(&test_file, "fn test() {}").unwrap();

    // Check that output starts with '[' (JSON array)
    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--json")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("["));
}

#[test]
fn test_json_output_contains_expected_structure() {
    let temp_dir = TempDir::new().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    fs::write(&test_file, "fn test() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--json")
        .assert()
        .success()
        .stdout(predicate::str::contains(r#""file_path""#))
        .stdout(predicate::str::contains(r#""language""#))
        .stdout(predicate::str::contains(r#""query""#))
        .stdout(predicate::str::contains(r#""matches""#))
        .stdout(predicate::str::contains(r#""match_count""#));
}

#[test]
fn test_json_output_without_human_readable_output() {
    let temp_dir = TempDir::new().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    fs::write(&test_file, "fn test() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--json")
        .assert()
        .success()
        .stdout(predicate::str::contains("llmastsearch v").not())
        .stdout(predicate::str::contains("Query:").not())
        .stdout(predicate::str::contains("Files searched:").not());
}

// ============================================================================
// Error Handling Tests
// ============================================================================

#[test]
fn test_invalid_query_shows_no_matches() {
    let temp_dir = TempDir::new().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    fs::write(&test_file, "fn test() {}").unwrap();

    // Note: CLI currently doesn't fail on invalid queries, it just shows no matches
    // This test documents the current behavior
    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(invalid_unclosed_parenthesis")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("No matches found"));
}

#[test]
fn test_unknown_language_shows_error() {
    let temp_dir = TempDir::new().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    fs::write(&test_file, "fn test() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--language")
        .arg("unknown_language")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error: Unknown language"))
        .stderr(predicate::str::contains("Supported languages:"));
}

#[test]
fn test_non_existent_root_directory_handles_gracefully() {
    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg("/non/existent/directory/xyz")
        .assert()
        .success(); // Should succeed but find no files
}

#[test]
fn test_invalid_glob_pattern_shows_warning() {
    let temp_dir = TempDir::new().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    fs::write(&test_file, "fn test() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--glob")
        .arg("[invalid[glob")
        .assert()
        .success()
        .stderr(predicate::str::contains("Invalid glob pattern"));
}

// ============================================================================
// File Filtering Tests (Ignored Directories)
// ============================================================================

#[test]
fn test_target_directory_is_ignored() {
    let temp_dir = TempDir::new().unwrap();

    // Create target directory
    let target_dir = temp_dir.path().join("target");
    fs::create_dir_all(&target_dir).unwrap();

    // Create Rust file in target/
    let target_file = target_dir.join("lib.rs");
    fs::write(&target_file, "fn target_function() {}").unwrap();

    // Create Rust file at root
    let root_file = temp_dir.path().join("main.rs");
    fs::write(&root_file, "fn main_function() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 1"))
        .stderr(predicate::str::contains("main.rs"));
}

#[test]
fn test_node_modules_directory_is_ignored() {
    let temp_dir = TempDir::new().unwrap();

    // Create node_modules directory
    let node_modules = temp_dir.path().join("node_modules");
    fs::create_dir_all(&node_modules).unwrap();

    // Create JavaScript file in node_modules/
    let dep_file = node_modules.join("dependency.js");
    fs::write(&dep_file, "function dependency() {}").unwrap();

    // Create JavaScript file at root
    let app_file = temp_dir.path().join("app.js");
    fs::write(&app_file, "function app() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_declaration)")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 1"))
        .stderr(predicate::str::contains("app.js"));
}

#[test]
fn test_pycache_directory_is_ignored() {
    let temp_dir = TempDir::new().unwrap();

    // Create __pycache__ directory
    let pycache = temp_dir.path().join("__pycache__");
    fs::create_dir_all(&pycache).unwrap();

    // Create Python file in __pycache__/
    let cache_file = pycache.join("cached.py");
    fs::write(&cache_file, "def cached_function(): pass").unwrap();

    // Create Python file at root
    let app_file = temp_dir.path().join("app.py");
    fs::write(&app_file, "def app_function(): pass").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_definition)")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 1"))
        .stderr(predicate::str::contains("app.py"));
}

#[test]
fn test_git_directory_is_ignored() {
    let temp_dir = TempDir::new().unwrap();

    // Create .git directory
    let git_dir = temp_dir.path().join(".git");
    fs::create_dir_all(&git_dir).unwrap();

    // Create file in .git/
    let git_file = git_dir.join("config.rs");
    fs::write(&git_file, "fn git_function() {}").unwrap();

    // Create file at root
    let root_file = temp_dir.path().join("main.rs");
    fs::write(&root_file, "fn main_function() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 1"))
        .stderr(predicate::str::contains("main.rs"));
}

#[test]
fn test_multiple_ignored_directories() {
    let temp_dir = TempDir::new().unwrap();

    // Create multiple ignored directories
    let target = temp_dir.path().join("target");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("lib.rs"), "fn target_fn() {}").unwrap();

    let node_modules = temp_dir.path().join("node_modules");
    fs::create_dir_all(&node_modules).unwrap();
    fs::write(node_modules.join("dep.js"), "function dep() {}").unwrap();

    let pycache = temp_dir.path().join("__pycache__");
    fs::create_dir_all(&pycache).unwrap();
    fs::write(pycache.join("cache.py"), "def cache(): pass").unwrap();

    // Create files at root that should be found
    fs::write(temp_dir.path().join("main.rs"), "fn main_rs() {}").unwrap();
    fs::write(temp_dir.path().join("app.js"), "function app_js() {}").unwrap();
    fs::write(temp_dir.path().join("main.py"), "def main_py(): pass").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("Files searched: 1"));
}

// ============================================================================
// Verbose Mode Tests
// ============================================================================

#[test]
fn test_verbose_mode_shows_file_count() {
    let temp_dir = TempDir::new().unwrap();
    fs::write(temp_dir.path().join("test.rs"), "fn test() {}").unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--verbose")
        .assert()
        .success()
        .stderr(predicate::str::contains("Found 1 files to search"));
}

#[test]
fn test_invalid_glob_shows_warning() {
    let temp_dir = TempDir::new().unwrap();

    // Create a file so the glob warning will be triggered
    fs::write(temp_dir.path().join("test.rs"), "fn test() {}").unwrap();

    // Warning is shown when glob pattern is invalid
    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--glob")
        .arg("[invalid")
        .assert()
        .success()
        .stderr(predicate::str::contains("Warning: Invalid glob pattern"));
}

// ============================================================================
// Edge Case Tests
// ============================================================================

#[test]
fn test_empty_directory_returns_no_matches() {
    let temp_dir = TempDir::new().unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("No matches found"));
}

#[test]
fn test_query_with_no_matches_succeeds() {
    let temp_dir = TempDir::new().unwrap();
    fs::write(
        temp_dir.path().join("test.rs"),
        "fn test() { println!(\"hello\"); }",
    )
    .unwrap();

    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(struct_item)")
        .arg("--root")
        .arg(temp_dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("Matches: 0"));
}

#[test]
fn test_default_root_is_current_directory() {
    // This test runs in the project's root directory
    // Just verify the command doesn't fail without --root
    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_item)")
        .arg("--glob")
        .arg("tests/**/*.rs")
        .assert()
        .success();
}

#[test]
fn test_language_aliases() {
    let temp_dir = TempDir::new().unwrap();
    fs::write(temp_dir.path().join("test.js"), "function test() {}").unwrap();

    // Test "js" alias for javascript
    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_declaration)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--language")
        .arg("js")
        .assert()
        .success();
}

#[test]
fn test_cpp_language_alias() {
    let temp_dir = TempDir::new().unwrap();
    fs::write(temp_dir.path().join("test.cpp"), "void test() {}").unwrap();

    // Test "c++" alias for cpp
    Command::cargo_bin("llmastsearch")
        .unwrap()
        .arg("--query")
        .arg("(function_definition)")
        .arg("--root")
        .arg(temp_dir.path())
        .arg("--language")
        .arg("c++")
        .assert()
        .success();
}
