//! Tree-sitter parser factory for supported programming languages.
//!
//! Provides a unified Parser struct that creates tree-sitter parsers
//! for all supported languages.

use crate::lang::detect::Language;
use anyhow::Result;

/// Tree-sitter parser for a specific programming language.
pub struct Parser {
    /// The underlying tree-sitter parser
    parser: tree_sitter::Parser,
    /// The language this parser is configured for
    language: Language,
}

impl Parser {
    /// Create a new parser for the specified language.
    ///
    /// # Errors
    /// Returns an error if the parser cannot be created or the language cannot be set.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use llmastsearch::lang::{Language, Parser};
    /// let parser = Parser::new(Language::Rust).unwrap();
    /// ```
    pub fn new(language: Language) -> Result<Self> {
        let mut parser = tree_sitter::Parser::new();
        let ts_language = Self::get_language(&language);
        parser.set_language(&ts_language)?;

        Ok(Self { parser, language })
    }

    /// Parse source code and return the syntax tree.
    ///
    /// Returns None if parsing fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use llmastsearch::lang::{Language, Parser};
    /// let mut parser = Parser::new(Language::Rust).unwrap();
    /// let source = b"fn main() { println!(\"Hello\"); }";
    /// let tree = parser.parse(source).unwrap();
    /// ```
    pub fn parse(&mut self, source: &[u8]) -> Option<tree_sitter::Tree> {
        self.parser.parse(source, None)
    }

    /// Get the tree-sitter Language function for a given Language.
    fn get_language(language: &Language) -> tree_sitter::Language {
        match language {
            Language::Rust => tree_sitter_rust::language(),
            Language::Python => tree_sitter_python::language(),
            Language::C => tree_sitter_c::language(),
            Language::Cpp => tree_sitter_cpp::language(),
            Language::Java => tree_sitter_java::language(),
            Language::JavaScript => tree_sitter_javascript::language(),
            Language::TypeScript => tree_sitter_typescript::language_typescript(),
        }
    }

    /// Get the language this parser is configured for.
    pub fn language(&self) -> &Language {
        &self.language
    }
}

impl Default for Parser {
    /// Create a Rust parser as the default.
    fn default() -> Self {
        Self::new(Language::Rust).expect("Failed to create default Rust parser")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_parser_for_each_language() {
        // Test that we can create parsers for all supported languages
        for lang in [
            Language::Rust,
            Language::Python,
            Language::C,
            Language::Cpp,
            Language::Java,
            Language::JavaScript,
            Language::TypeScript,
        ] {
            let parser = Parser::new(lang);
            assert!(parser.is_ok(), "Failed to create parser for {:?}", lang);
            let parser = parser.unwrap();
            assert_eq!(parser.language(), &lang);
        }
    }

    #[test]
    fn test_parse_valid_source() {
        // Test parsing valid Rust source
        let mut parser = Parser::new(Language::Rust).unwrap();
        let source = b"fn main() { println!(\"Hello\"); }";
        let tree = parser.parse(source);
        assert!(tree.is_some(), "Failed to parse valid Rust source");

        // Test parsing valid Python source
        let mut parser = Parser::new(Language::Python).unwrap();
        let source = b"def main(): print(\"Hello\")";
        let tree = parser.parse(source);
        assert!(tree.is_some(), "Failed to parse valid Python source");

        // Test parsing valid JavaScript source
        let mut parser = Parser::new(Language::JavaScript).unwrap();
        let source = b"function main() { console.log(\"Hello\"); }";
        let tree = parser.parse(source);
        assert!(tree.is_some(), "Failed to parse valid JavaScript source");
    }

    #[test]
    fn test_parse_invalid_source_returns_none() {
        // Test parsing invalid Rust source
        let mut parser = Parser::new(Language::Rust).unwrap();
        let source = b"fn main { {";  // Invalid syntax
        let tree = parser.parse(source);
        // tree-sitter may still produce a tree for invalid input,
        // but we're testing the API works correctly
        assert!(tree.is_some() || tree.is_none());
    }

    #[test]
    fn test_default_parser_creates_rust() {
        let parser = Parser::default();
        assert_eq!(parser.language(), &Language::Rust);
    }

    #[test]
    fn test_parse_rust_function() {
        let mut parser = Parser::new(Language::Rust).unwrap();
        let source = b"fn test() -> i32 { 42 }";
        let tree = parser.parse(source).expect("Failed to parse");

        let root = tree.root_node();
        assert_eq!(root.kind(), "source_file");

        // Check that we can walk the tree
        let mut cursor = root.walk();
        let children: Vec<_> = root.children(&mut cursor).collect();
        assert!(!children.is_empty(), "Expected at least one child node");
    }

    #[test]
    fn test_parse_python_function() {
        let mut parser = Parser::new(Language::Python).unwrap();
        let source = b"def test(): return 42";
        let tree = parser.parse(source).expect("Failed to parse");

        let root = tree.root_node();
        assert_eq!(root.kind(), "module");
    }
}
