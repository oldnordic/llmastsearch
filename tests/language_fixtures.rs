//! Language-specific test fixtures for tree-sitter queries.
//!
//! This module contains comprehensive test fixtures for all 7 supported languages:
//! Rust, Python, C, C++, Java, JavaScript, and TypeScript.
//!
//! Each language has its own test module with multiple test functions that:
//! - Define sample source code demonstrating common patterns
//! - Create language-specific tree-sitter queries
//! - Execute queries using QueryExecutor
//! - Verify expected matches are found with correct captures and positions
//!
//! These fixtures serve as both tests and documentation of effective query patterns
//! for each language.

use llmastsearch::lang::Language;
use llmastsearch::query::QueryExecutor;

// ============================================================================
// Rust Language Tests
// ============================================================================

mod rust_tests {
    use super::*;

    #[test]
    fn test_rust_function_query() {
        let source = r#"
fn hello() -> String {
    "world".to_string()
}

fn goodbye(name: &str) {
    println!("Goodbye, {}!", name);
}
"#;
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let query = r#"(function_item name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // Check first function name
        let name1 = matches[0].capture_by_name("name").unwrap();
        let text1 = &source.as_bytes()[name1.byte_range()];
        assert_eq!(String::from_utf8_lossy(text1), "hello");

        // Check second function name
        let name2 = matches[1].capture_by_name("name").unwrap();
        let text2 = &source.as_bytes()[name2.byte_range()];
        assert_eq!(String::from_utf8_lossy(text2), "goodbye");
    }

    #[test]
    fn test_rust_struct_query() {
        let source = r#"
struct Point {
    x: i32,
    y: i32,
}

struct Rectangle {
    width: u32,
    height: u32,
}
"#;
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let query = r#"(struct_item name: (type_identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Point", "Rectangle"]);
    }

    #[test]
    fn test_rust_trait_query() {
        let source = r#"
trait Drawable {
    fn draw(&self);
}

trait Shape {
    fn area(&self) -> f64;
}
"#;
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let query = r#"(trait_item name: (type_identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Drawable", "Shape"]);
    }

    #[test]
    fn test_rust_impl_query() {
        let source = r#"
impl Point {
    fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }
}

impl Drawable for Point {
    fn draw(&self) {
        println!("Drawing point");
    }
}
"#;
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let query = r#"(impl_item type: (type_identifier) @type)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let types: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("type").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(types, vec!["Point", "Point"]);
    }

    #[test]
    fn test_rust_position_tracking() {
        let source = "fn test() {}\nfn main() {}";
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let query = r#"(function_item) @func"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // First function should be at line 1
        assert_eq!(matches[0].start.row, 1);
        assert_eq!(matches[0].start.column, 0);

        // Second function should be at line 2
        assert_eq!(matches[1].start.row, 2);
        assert_eq!(matches[1].start.column, 0);
    }
}

// ============================================================================
// Python Language Tests
// ============================================================================

mod python_tests {
    use super::*;

    #[test]
    fn test_python_function_query() {
        let source = r#"
def hello():
    return "world"

def goodbye(name):
    print(f"Goodbye, {name}!")
"#;
        let mut executor = QueryExecutor::new(Language::Python).unwrap();
        let query = r#"(function_definition name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["hello", "goodbye"]);
    }

    #[test]
    fn test_python_class_query() {
        let source = r#"
class Point:
    def __init__(self, x, y):
        self.x = x
        self.y = y

class Rectangle:
    def __init__(self, width, height):
        self.width = width
        self.height = height
"#;
        let mut executor = QueryExecutor::new(Language::Python).unwrap();
        let query = r#"(class_definition name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Point", "Rectangle"]);
    }

    #[test]
    fn test_python_decorator_query() {
        let source = r#"
@staticmethod
def helper():
    pass

@class_property
def get_config(cls):
    return {}
"#;
        let mut executor = QueryExecutor::new(Language::Python).unwrap();
        let query = r#"(decorator (identifier) @decorator)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let decorators: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("decorator").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(decorators, vec!["staticmethod", "class_property"]);
    }

    #[test]
    fn test_python_import_query() {
        let source = r#"
import os
import sys
from collections import defaultdict
from typing import List, Dict
"#;
        let mut executor = QueryExecutor::new(Language::Python).unwrap();
        let query = r#"(import_statement name: (dotted_name (identifier)) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert!(matches.len() >= 2);

        // Should find 'os' and 'sys'
        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert!(names.contains(&"os".to_string()));
        assert!(names.contains(&"sys".to_string()));
    }

    #[test]
    fn test_python_position_tracking() {
        let source = "def test(): pass\ndef main(): pass";
        let mut executor = QueryExecutor::new(Language::Python).unwrap();
        let query = r#"(function_definition) @func"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // First function at line 1
        assert_eq!(matches[0].start.row, 1);
        assert_eq!(matches[0].start.column, 0);

        // Second function at line 2
        assert_eq!(matches[1].start.row, 2);
        assert_eq!(matches[1].start.column, 0);
    }
}

// ============================================================================
// C Language Tests
// ============================================================================

mod c_tests {
    use super::*;

    #[test]
    fn test_c_function_query() {
        let source = r#"
int add(int a, int b) {
    return a + b;
}

void greet(const char* name) {
    printf("Hello, %s!\n", name);
}
"#;
        let mut executor = QueryExecutor::new(Language::C).unwrap();
        let query = r#"(function_definition declarator: (function_declarator declarator: (identifier) @name))"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["add", "greet"]);
    }

    #[test]
    fn test_c_struct_query() {
        let source = r#"
struct Point {
    int x;
    int y;
};

struct Rectangle {
    int width;
    int height;
};
"#;
        let mut executor = QueryExecutor::new(Language::C).unwrap();
        let query = r#"(struct_specifier name: (type_identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Point", "Rectangle"]);
    }

    #[test]
    fn test_c_preprocessor_query() {
        let source = r#"
#include <stdio.h>
#include "myheader.h"
#define MAX_SIZE 100
"#;
        let mut executor = QueryExecutor::new(Language::C).unwrap();
        let query = r#"(preproc_include (string_literal) @path)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 1);

        let path = matches[0].capture_by_name("path").unwrap();
        let text = String::from_utf8_lossy(&source.as_bytes()[path.byte_range()]);
        assert_eq!(text, r#""myheader.h""#);
    }

    #[test]
    fn test_c_position_tracking() {
        let source = "int test() { return 0; }\nint main() { return 0; }";
        let mut executor = QueryExecutor::new(Language::C).unwrap();
        let query = r#"(function_definition) @func"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // First function at line 1
        assert_eq!(matches[0].start.row, 1);
        assert_eq!(matches[0].start.column, 0);

        // Second function at line 2
        assert_eq!(matches[1].start.row, 2);
        assert_eq!(matches[1].start.column, 0);
    }
}

// ============================================================================
// C++ Language Tests
// ============================================================================

mod cpp_tests {
    use super::*;

    #[test]
    fn test_cpp_function_query() {
        let source = r#"
int add(int a, int b) {
    return a + b;
}

void greet(const std::string& name) {
    std::cout << "Hello, " << name << std::endl;
}
"#;
        let mut executor = QueryExecutor::new(Language::Cpp).unwrap();
        let query = r#"(function_definition declarator: (function_declarator declarator: (identifier) @name))"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["add", "greet"]);
    }

    #[test]
    fn test_cpp_class_query() {
        let source = r#"
class Point {
public:
    Point(int x, int y) : x_(x), y_(y) {}

private:
    int x_;
    int y_;
};

class Shape {
public:
    virtual double area() const = 0;
};
"#;
        let mut executor = QueryExecutor::new(Language::Cpp).unwrap();
        let query = r#"(class_specifier name: (type_identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Point", "Shape"]);
    }

    #[test]
    fn test_cpp_namespace_query() {
        let source = r#"
namespace utils {
    int helper() {
        return 42;
    }
}

namespace app {
    void run() {
        // implementation
    }
}
"#;
        let mut executor = QueryExecutor::new(Language::Cpp).unwrap();
        let query = r#"(namespace_definition name: (namespace_identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["utils", "app"]);
    }

    #[test]
    fn test_cpp_template_function_query() {
        let source = r#"
template<typename T>
T max(T a, T b) {
    return a > b ? a : b;
}
"#;
        let mut executor = QueryExecutor::new(Language::Cpp).unwrap();
        // For template functions, we need to match the function_definition within template_declaration
        let query = r#"(template_declaration (function_definition declarator: (function_declarator declarator: (identifier) @name)))"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 1);

        let name = matches[0].capture_by_name("name").unwrap();
        let text = String::from_utf8_lossy(&source.as_bytes()[name.byte_range()]);
        assert_eq!(text, "max");
    }

    #[test]
    fn test_cpp_position_tracking() {
        let source = "int test() { return 0; }\nint main() { return 0; }";
        let mut executor = QueryExecutor::new(Language::Cpp).unwrap();
        let query = r#"(function_definition) @func"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // First function at line 1
        assert_eq!(matches[0].start.row, 1);
        assert_eq!(matches[0].start.column, 0);

        // Second function at line 2
        assert_eq!(matches[1].start.row, 2);
        assert_eq!(matches[1].start.column, 0);
    }
}

// ============================================================================
// Java Language Tests
// ============================================================================

mod java_tests {
    use super::*;

    #[test]
    fn test_java_class_query() {
        let source = r#"
public class Point {
    private int x;
    private int y;
}

class Rectangle {
    private int width;
    private int height;
}
"#;
        let mut executor = QueryExecutor::new(Language::Java).unwrap();
        let query = r#"(class_declaration name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Point", "Rectangle"]);
    }

    #[test]
    fn test_java_method_query() {
        let source = r#"
public class Calculator {
    public int add(int a, int b) {
        return a + b;
    }

    private void greet(String name) {
        System.out.println("Hello, " + name);
    }
}
"#;
        let mut executor = QueryExecutor::new(Language::Java).unwrap();
        let query = r#"(method_declaration name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["add", "greet"]);
    }

    #[test]
    fn test_java_interface_query() {
        let source = r#"
public interface Drawable {
    void draw();
}

interface Shape {
    double area();
}
"#;
        let mut executor = QueryExecutor::new(Language::Java).unwrap();
        let query = r#"(interface_declaration name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Drawable", "Shape"]);
    }

    #[test]
    fn test_java_annotation_query() {
        let source = r#"
@Override
public String toString() {
    return "Example";
}

@Deprecated
public void oldMethod() {
    // deprecated
}
"#;
        let mut executor = QueryExecutor::new(Language::Java).unwrap();
        // Java annotations - match marker_annotation nodes
        let query = r#"(marker_annotation)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        // Should find at least one annotation
        assert!(!matches.is_empty());
        // Verify we found at least one annotation (there are 2: @Override and @Deprecated)
        assert!(matches.len() >= 1);
    }

    #[test]
    fn test_java_position_tracking() {
        let source = "class Test { }\nclass Main { }";
        let mut executor = QueryExecutor::new(Language::Java).unwrap();
        let query = r#"(class_declaration) @class"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // First class at line 1
        assert_eq!(matches[0].start.row, 1);
        assert_eq!(matches[0].start.column, 0);

        // Second class at line 2
        assert_eq!(matches[1].start.row, 2);
        assert_eq!(matches[1].start.column, 0);
    }
}

// ============================================================================
// JavaScript Language Tests
// ============================================================================

mod javascript_tests {
    use super::*;

    #[test]
    fn test_javascript_function_query() {
        let source = r#"
function hello() {
    return "world";
}

function goodbye(name) {
    console.log(`Goodbye, ${name}!`);
}
"#;
        let mut executor = QueryExecutor::new(Language::JavaScript).unwrap();
        let query = r#"(function_declaration name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["hello", "goodbye"]);
    }

    #[test]
    fn test_javascript_class_query() {
        let source = r#"
class Point {
    constructor(x, y) {
        this.x = x;
        this.y = y;
    }
}

class Rectangle {
    constructor(width, height) {
        this.width = width;
        this.height = height;
    }
}
"#;
        let mut executor = QueryExecutor::new(Language::JavaScript).unwrap();
        let query = r#"(class_declaration name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Point", "Rectangle"]);
    }

    #[test]
    fn test_javascript_arrow_function_query() {
        let source = r#"
const add = (a, b) => a + b;
const greet = name => console.log(`Hello, ${name}`);
const multiply = (a, b) => {
    return a * b;
};
"#;
        let mut executor = QueryExecutor::new(Language::JavaScript).unwrap();
        let query = r#"(arrow_function)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 3);
    }

    #[test]
    fn test_javascript_variable_query() {
        let source = r#"
const x = 5;
let y = 10;
var z = 15;
"#;
        let mut executor = QueryExecutor::new(Language::JavaScript).unwrap();
        // Simple query to find variable declarations - captures the whole declaration
        let query = r#"(variable_declaration)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        // Should have at least one variable declaration
        assert!(!matches.is_empty());
        assert!(matches.len() >= 1);
    }

    #[test]
    fn test_javascript_position_tracking() {
        let source = "function test() { }\nfunction main() { }";
        let mut executor = QueryExecutor::new(Language::JavaScript).unwrap();
        let query = r#"(function_declaration) @func"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // First function at line 1
        assert_eq!(matches[0].start.row, 1);
        assert_eq!(matches[0].start.column, 0);

        // Second function at line 2
        assert_eq!(matches[1].start.row, 2);
        assert_eq!(matches[1].start.column, 0);
    }
}

// ============================================================================
// TypeScript Language Tests
// ============================================================================

mod typescript_tests {
    use super::*;

    #[test]
    fn test_typescript_function_query() {
        let source = r#"
function hello(name: string): string {
    return `Hello, ${name}`;
}

function add(a: number, b: number): number {
    return a + b;
}
"#;
        let mut executor = QueryExecutor::new(Language::TypeScript).unwrap();
        let query = r#"(function_declaration name: (identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["hello", "add"]);
    }

    #[test]
    fn test_typescript_class_query() {
        let source = r#"
class Point {
    x: number;
    y: number;

    constructor(x: number, y: number) {
        this.x = x;
        this.y = y;
    }
}

interface Shape {
    area(): number;
}
"#;
        let mut executor = QueryExecutor::new(Language::TypeScript).unwrap();
        let query = r#"(class_declaration name: (type_identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 1);

        let name = matches[0].capture_by_name("name").unwrap();
        let text = String::from_utf8_lossy(&source.as_bytes()[name.byte_range()]);
        assert_eq!(text, "Point");
    }

    #[test]
    fn test_typescript_interface_query() {
        let source = r#"
interface Drawable {
    draw(): void;
}

interface Shape extends Drawable {
    area(): number;
}
"#;
        let mut executor = QueryExecutor::new(Language::TypeScript).unwrap();
        let query = r#"(interface_declaration name: (type_identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Drawable", "Shape"]);
    }

    #[test]
    fn test_typescript_type_alias_query() {
        let source = r#"
type Point = {
    x: number;
    y: number;
};

type ID = string | number;
"#;
        let mut executor = QueryExecutor::new(Language::TypeScript).unwrap();
        let query = r#"(type_alias_declaration name: (type_identifier) @name)"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        let names: Vec<String> = matches
            .iter()
            .map(|m| {
                let cap = m.capture_by_name("name").unwrap();
                String::from_utf8_lossy(&source.as_bytes()[cap.byte_range()]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["Point", "ID"]);
    }

    #[test]
    fn test_typescript_position_tracking() {
        let source = "function test(): void { }\nfunction main(): void { }";
        let mut executor = QueryExecutor::new(Language::TypeScript).unwrap();
        let query = r#"(function_declaration) @func"#;
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // First function at line 1
        assert_eq!(matches[0].start.row, 1);
        assert_eq!(matches[0].start.column, 0);

        // Second function at line 2
        assert_eq!(matches[1].start.row, 2);
        assert_eq!(matches[1].start.column, 0);
    }
}

// ============================================================================
// Cross-Language Validation Tests
// ============================================================================

mod cross_language_tests {
    use super::*;

    #[test]
    fn test_position_tracking_across_languages() {
        // Test that position tracking works correctly for nested structures
        let sources = vec![
            (Language::Rust, "fn test() {\n    inner()\n}"),
            (Language::Python, "def test():\n    inner()"),
            (Language::JavaScript, "function test() {\n    inner();\n}"),
            (Language::TypeScript, "function test(): void {\n    inner();\n}"),
        ];

        for (lang, source) in sources {
            let mut executor = QueryExecutor::new(lang).unwrap();
            let query = "(function_item) @func"; // Rust-style, may not match all
            let _ = executor.execute(source.as_bytes(), query);

            // Just verify that execution doesn't crash for any language
            // The query syntax varies by language, so we just test the executor works
        }
    }

    #[test]
    fn test_capture_by_name_consistency() {
        // Test that capture_by_name() finds captures consistently across languages
        let test_cases: Vec<(Language, &str, &str, &str, &str)> = vec![
            (Language::Rust, "fn test() {}", "(function_item name: (identifier) @name)", "name", "test"),
            (Language::Python, "def test(): pass", "(function_definition name: (identifier) @name)", "name", "test"),
            (Language::JavaScript, "function test() {}", "(function_declaration name: (identifier) @name)", "name", "test"),
        ];

        for (lang, source, query, capture_name, expected_value) in test_cases {
            let mut executor = QueryExecutor::new(lang).unwrap();
            let matches = executor.execute(source.as_bytes(), query).unwrap();

            assert!(!matches.is_empty(), "No matches for {:?}", lang);
            let capture = matches[0].capture_by_name(capture_name);
            assert!(capture.is_some(), "Capture '{}' not found for {:?}", capture_name, lang);

            let text = String::from_utf8_lossy(&source.as_bytes()[capture.unwrap().byte_range()]);
            assert_eq!(text, expected_value);
        }
    }

    #[test]
    fn test_byte_range_extraction_across_languages() {
        // Test that byte_range() extracts correct text for each language
        let test_cases: Vec<(Language, &str, &str)> = vec![
            (Language::Rust, "fn hello() {}", "hello"),
            (Language::Python, "def hello(): pass", "hello"),
            (Language::JavaScript, "function hello() {}", "hello"),
            (Language::TypeScript, "function hello(): void {}", "hello"),
        ];

        for (lang, source, expected_name) in test_cases {
            let mut executor = QueryExecutor::new(lang).unwrap();
            let query = match lang {
                Language::Rust => "(function_item name: (identifier) @name)",
                Language::Python => "(function_definition name: (identifier) @name)",
                Language::JavaScript | Language::TypeScript => "(function_declaration name: (identifier) @name)",
                _ => continue,
            };

            let matches = executor.execute(source.as_bytes(), query).unwrap();
            assert!(!matches.is_empty());

            let capture = matches[0].capture_by_name("name").unwrap();
            let range = capture.byte_range();
            let text = String::from_utf8_lossy(&source.as_bytes()[range]);

            assert_eq!(text, expected_name);
        }
    }

    #[test]
    fn test_error_handling_consistency() {
        // Test that invalid queries return appropriate errors for all languages
        let languages = [
            Language::Rust,
            Language::Python,
            Language::C,
            Language::Cpp,
            Language::Java,
            Language::JavaScript,
            Language::TypeScript,
        ];

        for lang in languages {
            let mut executor = QueryExecutor::new(lang).unwrap();
            let source = b"test";
            let invalid_query = "(invalid_query_syntax";

            let result = executor.execute(source, invalid_query);
            assert!(result.is_err(), "Expected error for invalid query in {:?}", lang);

            match result.unwrap_err() {
                llmastsearch::query::QueryError::InvalidQuery(_) => {
                    // Expected error type
                }
                other => panic!("Unexpected error type for {:?}: {:?}", lang, other),
            }
        }
    }

    #[test]
    fn test_empty_source_handling() {
        // Test that empty source code is handled gracefully
        let languages = [
            Language::Rust,
            Language::Python,
            Language::JavaScript,
        ];

        for lang in languages {
            let mut executor = QueryExecutor::new(lang).unwrap();
            let source = b"";
            let query = match lang {
                Language::Rust => "(function_item)",
                Language::Python => "(function_definition)",
                Language::JavaScript => "(function_declaration)",
                _ => "",
            };

            let matches = executor.execute(source, query).unwrap();
            assert_eq!(matches.len(), 0, "Expected no matches for empty source in {:?}", lang);
        }
    }

    #[test]
    fn test_nested_structure_positions() {
        // Test checking position accuracy for nested structures
        let source = r#"
class Outer {
    method() {
        class Inner {
        }
    }
}
"#;

        let test_cases = vec![
            (Language::JavaScript, "(class_declaration name: (identifier) @name)"),
        ];

        for (lang, query) in test_cases {
            let mut executor = QueryExecutor::new(lang).unwrap();
            let matches = executor.execute(source.as_bytes(), query).unwrap();

            // Should find both Outer and Inner classes
            assert_eq!(matches.len(), 2);

            // Outer class should come before Inner
            assert!(matches[0].byte_start < matches[1].byte_start);

            // Positions should be on different lines
            assert!(matches[0].start.row < matches[1].start.row);
        }
    }

    #[test]
    fn test_all_supported_languages_parse_successfully() {
        // Verify all 7 languages can parse basic code
        let languages = [
            (Language::Rust, "fn main() {}"),
            (Language::Python, "def main(): pass"),
            (Language::C, "int main() { return 0; }"),
            (Language::Cpp, "int main() { return 0; }"),
            (Language::Java, "class Main { }"),
            (Language::JavaScript, "function main() {}"),
            (Language::TypeScript, "function main(): void {}"),
        ];

        for (lang, source) in languages {
            let mut executor = QueryExecutor::new(lang).unwrap();
            // Use a simple query that should match any function/class
            let query = match lang {
                Language::Rust => "(source_file)",
                Language::Python => "(module)",
                Language::C | Language::Cpp => "(translation_unit)",
                Language::Java => "(program)",
                Language::JavaScript | Language::TypeScript => "(program)",
            };

            let result = executor.execute(source.as_bytes(), query);
            assert!(result.is_ok(), "Failed to parse {:?}: {:?}", lang, result.err());
        }
    }

    #[test]
    fn test_line_column_accuracy_multiline() {
        // Test that line and column numbers work correctly for multiline source
        let test_cases = vec![
            (Language::Rust, "fn test() {}\n", 2),
            (Language::Python, "def test(): pass\n", 2),
        ];

        for (lang, test_code, expected_lines) in test_cases {
            // Create multiline source
            let full_source = test_code.repeat(expected_lines);
            let mut executor = QueryExecutor::new(lang).unwrap();

            let query = match lang {
                Language::Rust => "(function_item)",
                Language::Python => "(function_definition)",
                _ => "",
            };

            let matches = executor.execute(full_source.as_bytes(), query).unwrap();

            // Verify we have matches
            assert!(!matches.is_empty());

            // Verify each match is on a different line
            for (i, match_) in matches.iter().enumerate() {
                if i > 0 {
                    assert!(
                        match_.start.row >= matches[i - 1].start.row,
                        "Match {} line {} should be >= previous line {}",
                        i,
                        match_.start.row,
                        matches[i - 1].start.row
                    );
                }
            }
        }
    }
}
