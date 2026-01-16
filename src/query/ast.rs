//! Query execution types for tree-sitter queries.
//!
//! Provides the QueryExecutor for running S-expression queries against
//! parsed source code and extracting matching nodes.

use crate::lang::Parser;
use crate::query::position::{byte_position_to_line_column, Position};
use serde::{Deserialize, Serialize};

/// Error type for query execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryError {
    /// The query string is invalid.
    InvalidQuery(String),
    /// Failed to parse the source code.
    ParseError,
}

impl std::fmt::Display for QueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QueryError::InvalidQuery(msg) => write!(f, "Invalid query: {}", msg),
            QueryError::ParseError => write!(f, "Failed to parse source code"),
        }
    }
}

impl std::error::Error for QueryError {}

impl From<tree_sitter::QueryError> for QueryError {
    fn from(err: tree_sitter::QueryError) -> Self {
        QueryError::InvalidQuery(err.to_string())
    }
}

/// A single capture from a query match.
///
/// Represents one named capture in a query pattern, containing the
/// matching AST node's byte range information.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Capture {
    /// The capture index.
    pub index: u32,
    /// The name of the capture (e.g., "@function", "@name").
    pub name: String,
    /// Byte offset where the capture starts.
    pub byte_start: usize,
    /// Byte offset where the capture ends.
    pub byte_end: usize,
}

impl Capture {
    /// Create a new capture.
    pub fn new(index: u32, name: String, byte_start: usize, byte_end: usize) -> Self {
        Self {
            index,
            name,
            byte_start,
            byte_end,
        }
    }

    /// Get the byte range of this capture.
    pub fn byte_range(&self) -> std::ops::Range<usize> {
        self.byte_start..self.byte_end
    }
}

/// A match from a query execution.
///
/// Represents one match of a query pattern against the source code,
/// containing all captures for that pattern.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Match {
    /// The index of the pattern that matched.
    pub pattern_index: u32,
    /// The captures for this match.
    pub captures: Vec<Capture>,
    /// Byte offset where the match starts.
    pub byte_start: usize,
    /// Byte offset where the match ends.
    pub byte_end: usize,
    /// Start position (line:column).
    pub start: Position,
    /// End position (line:column).
    pub end: Position,
}

impl Match {
    /// Create a new match.
    pub fn new(
        pattern_index: u32,
        captures: Vec<Capture>,
        byte_start: usize,
        byte_end: usize,
        start: Position,
        end: Position,
    ) -> Self {
        Self {
            pattern_index,
            captures,
            byte_start,
            byte_end,
            start,
            end,
        }
    }

    /// Get the capture by name, if it exists.
    pub fn capture_by_name(&self, name: &str) -> Option<&Capture> {
        self.captures.iter().find(|c| c.name == name)
    }

    /// Get the capture by index, if it exists.
    pub fn capture_by_index(&self, index: u32) -> Option<&Capture> {
        self.captures.iter().find(|c| c.index == index)
    }
}

/// Executor for tree-sitter queries.
///
/// Provides the ability to parse and execute tree-sitter queries
/// against source code for a specific language.
pub struct QueryExecutor {
    /// The parser for creating syntax trees.
    parser: Parser,
    /// Query cursor for executing queries.
    cursor: tree_sitter::QueryCursor,
}

impl QueryExecutor {
    /// Create a new query executor for the specified language.
    ///
    /// # Errors
    ///
    /// Returns an error if the parser cannot be created.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use llmastsearch::query::QueryExecutor;
    /// # use llmastsearch::lang::Language;
    /// let executor = QueryExecutor::new(Language::Rust).unwrap();
    /// ```
    pub fn new(language: crate::lang::Language) -> anyhow::Result<Self> {
        let parser = Parser::new(language)?;
        Ok(Self {
            parser,
            cursor: tree_sitter::QueryCursor::new(),
        })
    }

    /// Execute a query against source code.
    ///
    /// # Arguments
    ///
    /// * `source` - The source code to query, as bytes
    /// * `query_str` - The tree-sitter S-expression query string
    ///
    /// # Returns
    ///
    /// A vector of matches, or an error if the query is invalid or parsing fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use llmastsearch::query::QueryExecutor;
    /// # use llmastsearch::lang::Language;
    /// let mut executor = QueryExecutor::new(Language::Rust).unwrap();
    /// let source = b"fn main() { println!(\"Hello\"); }";
    /// let query = "(function_item name: (identifier) @name)";
    /// let matches = executor.execute(source, query).unwrap();
    /// ```
    pub fn execute(&mut self, source: &[u8], query_str: &str) -> Result<Vec<Match>, QueryError> {
        // Get the tree-sitter language
        let ts_language = self.parser.language().get_tree_sitter_language();

        // Parse the query
        let query = tree_sitter::Query::new(&ts_language, query_str)?;

        // Parse the source code
        let tree = self.parser.parse(source).ok_or(QueryError::ParseError)?;

        // Execute the query
        let query_matches = self.cursor.matches(&query, tree.root_node(), source);

        let mut results = Vec::new();

        for match_ in query_matches {
            let pattern_index = match_.pattern_index;
            let mut match_captures = Vec::new();
            let mut byte_start = usize::MAX;
            let mut byte_end = 0;

            for capture in match_.captures {
                let capture_name = query.capture_names()[capture.index as usize]
                    .to_string();

                let node_byte_start = capture.node.start_byte();
                let node_byte_end = capture.node.end_byte();

                // Track the span
                byte_start = byte_start.min(node_byte_start);
                byte_end = byte_end.max(node_byte_end);

                match_captures.push(Capture::new(
                    capture.index,
                    capture_name,
                    node_byte_start,
                    node_byte_end,
                ));
            }

            // Calculate positions
            let start = byte_position_to_line_column(source, byte_start);
            let end = byte_position_to_line_column(source, byte_end);

            results.push(Match::new(
                pattern_index as u32,
                match_captures,
                byte_start,
                byte_end,
                start,
                end,
            ));
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Language;

    #[test]
    fn test_create_query_executor() {
        let executor = QueryExecutor::new(Language::Rust);
        assert!(executor.is_ok());
    }

    #[test]
    fn test_execute_simple_function_query() {
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let source = b"fn main() { println!(\"Hello\"); }";
        let query = "(function_item name: (identifier) @name)";
        let matches = executor.execute(source, query);

        assert!(matches.is_ok());
        let matches = matches.unwrap();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].captures.len(), 1);
        // tree-sitter returns capture names without @ prefix
        assert_eq!(matches[0].captures[0].name, "name");
    }

    #[test]
    fn test_execute_multiple_capture_query() {
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        // Test multiple patterns in a single query
        let source = b"fn test() {} const x: i32 = 5;";
        let query = "(function_item) @func (const_item) @const";
        let matches = executor.execute(source, query);

        assert!(matches.is_ok());
        let matches = matches.unwrap();
        // Should have matches for both function and const
        assert!(!matches.is_empty());

        // Should have at least one function or const capture
        let all_captures: Vec<_> = matches
            .iter()
            .flat_map(|m| m.captures.iter())
            .collect();

        assert!(!all_captures.is_empty());
    }

    #[test]
    fn test_execute_invalid_query_returns_error() {
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let source = b"fn main() {}";
        let query = "(invalid_query_syntax"; // Invalid query
        let result = executor.execute(source, query);

        assert!(result.is_err());
        match result.unwrap_err() {
            QueryError::InvalidQuery(_) => {}
            _ => panic!("Expected InvalidQuery error"),
        }
    }

    #[test]
    fn test_execute_query_returns_spans() {
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let source = b"fn test() {}\nfn main() {}";
        let query = "(function_item) @func";
        let matches = executor.execute(source, query).unwrap();

        assert_eq!(matches.len(), 2);

        // First match is fn test()
        let m1 = &matches[0];
        assert_eq!(m1.start.row, 1);
        assert_eq!(m1.start.column, 0);
        assert!(m1.byte_end > m1.byte_start);

        // Second match is fn main()
        let m2 = &matches[1];
        assert_eq!(m2.start.row, 2);
        assert_eq!(m2.start.column, 0);
    }

    #[test]
    fn test_function_definition_query_with_rust_source() {
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let source = r#"
fn hello() {
    println!("Hello, world!");
}

fn goodbye(name: &str) {
    println!("Goodbye, {}!", name);
}
"#;
        let query = "(function_item name: (identifier) @func_name)";
        let matches = executor.execute(source.as_bytes(), query).unwrap();

        assert_eq!(matches.len(), 2);

        // Extract function names from byte ranges
        let names: Vec<String> = matches
            .iter()
            .filter_map(|m| m.capture_by_name("func_name"))
            .map(|c| {
                let range = c.byte_range();
                String::from_utf8_lossy(&source.as_bytes()[range]).to_string()
            })
            .collect();

        assert_eq!(names, vec!["hello", "goodbye"]);
    }

    #[test]
    fn test_capture_by_name() {
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let source = b"fn test() {}";
        let query = "(function_item name: (identifier) @name)";
        let matches = executor.execute(source, query).unwrap();

        let match_ = &matches[0];
        // tree-sitter returns capture names without @ prefix
        assert!(match_.capture_by_name("name").is_some());
        assert!(match_.capture_by_name("nonexistent").is_none());
    }

    #[test]
    fn test_capture_byte_range() {
        let mut executor = QueryExecutor::new(Language::Rust).unwrap();
        let source = b"fn test() {}";
        let query = "(function_item) @func";
        let matches = executor.execute(source, query).unwrap();

        let capture = &matches[0].captures[0];
        let range = capture.byte_range();
        assert!(range.end > range.start);
    }

    #[test]
    fn test_python_query_execution() {
        let mut executor = QueryExecutor::new(Language::Python).unwrap();
        let source = b"def test(): pass";
        let query = "(function_definition name: (identifier) @name)";
        let matches = executor.execute(source, query);

        assert!(matches.is_ok());
        let matches = matches.unwrap();
        assert_eq!(matches.len(), 1);
        // tree-sitter returns capture names without @ prefix
        assert_eq!(matches[0].captures[0].name, "name");
    }

    #[test]
    fn test_javascript_query_execution() {
        let mut executor = QueryExecutor::new(Language::JavaScript).unwrap();
        let source = b"function test() { return 42; }";
        let query = "(function_declaration name: (identifier) @name)";
        let matches = executor.execute(source, query);

        assert!(matches.is_ok());
        let matches = matches.unwrap();
        assert_eq!(matches.len(), 1);
        // tree-sitter returns capture names without @ prefix
        assert_eq!(matches[0].captures[0].name, "name");
    }

    #[test]
    fn test_capture_serialize_deserialize() {
        let capture = Capture::new(0, "test_name".to_string(), 10, 20);
        let json = serde_json::to_string(&capture).unwrap();
        assert_eq!(json, r#"{"index":0,"name":"test_name","byte_start":10,"byte_end":20}"#);

        let deserialized: Capture = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.index, capture.index);
        assert_eq!(deserialized.name, capture.name);
        assert_eq!(deserialized.byte_start, capture.byte_start);
        assert_eq!(deserialized.byte_end, capture.byte_end);
    }

    #[test]
    fn test_match_serialize_deserialize() {
        let capture = Capture::new(0, "test".to_string(), 10, 20);
        let start = Position::new(1, 0);
        let end = Position::new(2, 5);
        let match_ = Match::new(0, vec![capture], 10, 20, start, end);

        let json = serde_json::to_string(&match_).unwrap();
        let deserialized: Match = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.pattern_index, match_.pattern_index);
        assert_eq!(deserialized.captures.len(), match_.captures.len());
        assert_eq!(deserialized.byte_start, match_.byte_start);
        assert_eq!(deserialized.byte_end, match_.byte_end);
    }

    #[test]
    fn test_query_error_serialize_deserialize() {
        let error = QueryError::InvalidQuery("test error".to_string());
        let json = serde_json::to_string(&error).unwrap();
        assert_eq!(json, r#"{"InvalidQuery":"test error"}"#);

        let deserialized: QueryError = serde_json::from_str(&json).unwrap();
        match deserialized {
            QueryError::InvalidQuery(msg) => assert_eq!(msg, "test error"),
            _ => panic!("Expected InvalidQuery"),
        }
    }
}
