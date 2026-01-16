//! Query execution result for JSON output.
//!
//! Provides a structured result type containing execution metadata,
//! query context, and all matches for serialization to JSON.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

use crate::lang::Language;
use crate::query::Match;

/// Complete query execution result for JSON output.
///
/// This struct contains all information needed for LLM consumption:
/// - Unique execution ID for reproducibility
/// - Source file context (path and language)
/// - Query that was executed
/// - All matches found
/// - Total match count
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryResult {
    /// Unique execution ID (UUID v4)
    pub execution_id: Uuid,

    /// Source file path
    pub file_path: PathBuf,

    /// Detected language
    pub language: Language,

    /// Query pattern that was executed
    pub query: String,

    /// All matches found
    pub matches: Vec<Match>,

    /// Total match count
    pub match_count: usize,
}

impl QueryResult {
    /// Create a new query result.
    ///
    /// Automatically generates a unique execution ID using UUID v4.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path to the source file
    /// * `language` - Detected language of the source
    /// * `query` - Query pattern that was executed
    /// * `matches` - All matches found by the query
    ///
    /// # Examples
    ///
    /// ```
    /// # use llmastsearch::query::QueryResult;
    /// # use llmastsearch::lang::Language;
    /// # use std::path::PathBuf;
    /// let result = QueryResult::new(
    ///     PathBuf::from("main.rs"),
    ///     Language::Rust,
    ///     "(function_item) @func".to_string(),
    ///     vec![],
    /// );
    /// assert_eq!(result.match_count, 0);
    /// ```
    pub fn new(
        file_path: PathBuf,
        language: Language,
        query: String,
        matches: Vec<Match>,
    ) -> Self {
        let match_count = matches.len();
        Self {
            execution_id: Uuid::new_v4(),
            file_path,
            language,
            query,
            matches,
            match_count,
        }
    }

    /// Sort matches by byte offset for deterministic output.
    ///
    /// This ensures consistent ordering regardless of tree-sitter's
    /// internal traversal order.
    pub fn sort_matches(&mut self) {
        self.matches.sort_by_key(|m| m.byte_start);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_result_new_generates_unique_execution_id() {
        let result1 = QueryResult::new(
            PathBuf::from("test.rs"),
            Language::Rust,
            "(function_item) @func".to_string(),
            vec![],
        );

        let result2 = QueryResult::new(
            PathBuf::from("test.rs"),
            Language::Rust,
            "(function_item) @func".to_string(),
            vec![],
        );

        assert_ne!(result1.execution_id, result2.execution_id);
    }

    #[test]
    fn test_query_result_match_count() {
        let result = QueryResult::new(
            PathBuf::from("test.rs"),
            Language::Rust,
            "(function_item) @func".to_string(),
            vec![],
        );

        assert_eq!(result.match_count, 0);

        // Create a simple match
        let capture = crate::query::Capture::new(0, "test".to_string(), 10, 20);
        let start = crate::query::Position::new(1, 0);
        let end = crate::query::Position::new(2, 5);
        let match_ = crate::query::Match::new(0, vec![capture], 10, 20, start, end);

        let result = QueryResult::new(
            PathBuf::from("test.rs"),
            Language::Rust,
            "(function_item) @func".to_string(),
            vec![match_],
        );

        assert_eq!(result.match_count, 1);
    }

    #[test]
    fn test_query_result_serializes_to_json() {
        let result = QueryResult::new(
            PathBuf::from("test.rs"),
            Language::Rust,
            "(function_item) @func".to_string(),
            vec![],
        );

        let json = serde_json::to_string(&result).unwrap();

        // Verify the JSON contains expected fields
        assert!(json.contains("\"execution_id\""));
        assert!(json.contains("\"file_path\""));
        assert!(json.contains("\"language\""));
        assert!(json.contains("\"query\""));
        assert!(json.contains("\"matches\""));
        assert!(json.contains("\"match_count\""));
    }

    #[test]
    fn test_query_result_deserializes_from_json() {
        let result = QueryResult::new(
            PathBuf::from("test.rs"),
            Language::Rust,
            "(function_item) @func".to_string(),
            vec![],
        );

        let json = serde_json::to_string(&result).unwrap();
        let deserialized: QueryResult = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.file_path, result.file_path);
        assert_eq!(deserialized.language, result.language);
        assert_eq!(deserialized.query, result.query);
        assert_eq!(deserialized.match_count, result.match_count);
    }

    #[test]
    fn test_query_result_json_includes_all_fields() {
        let result = QueryResult::new(
            PathBuf::from("src/main.rs"),
            Language::Python,
            "(function_definition) @func".to_string(),
            vec![],
        );

        let json = serde_json::to_value(&result).unwrap();
        let obj = json.as_object().unwrap();

        assert!(obj.contains_key("execution_id"));
        assert!(obj.contains_key("file_path"));
        assert!(obj.contains_key("language"));
        assert!(obj.contains_key("query"));
        assert!(obj.contains_key("matches"));
        assert!(obj.contains_key("match_count"));

        assert_eq!(obj.get("file_path").unwrap().as_str(), Some("src/main.rs"));
        assert_eq!(obj.get("language").unwrap().as_str(), Some("Python"));
        assert_eq!(obj.get("query").unwrap().as_str(), Some("(function_definition) @func"));
        assert_eq!(obj.get("match_count").unwrap().as_u64(), Some(0));
    }

    #[test]
    fn test_sort_matches_orders_by_byte_start() {
        // Create matches in reverse order
        let capture1 = crate::query::Capture::new(0, "test1".to_string(), 30, 40);
        let start1 = crate::query::Position::new(2, 0);
        let end1 = crate::query::Position::new(3, 0);
        let match1 = crate::query::Match::new(0, vec![capture1], 30, 40, start1, end1);

        let capture2 = crate::query::Capture::new(0, "test2".to_string(), 10, 20);
        let start2 = crate::query::Position::new(1, 0);
        let end2 = crate::query::Position::new(2, 0);
        let match2 = crate::query::Match::new(0, vec![capture2], 10, 20, start2, end2);

        let mut result = QueryResult::new(
            PathBuf::from("test.rs"),
            Language::Rust,
            "(function_item) @func".to_string(),
            vec![match1, match2], // Intentionally out of order
        );

        result.sort_matches();

        assert_eq!(result.matches[0].byte_start, 10);
        assert_eq!(result.matches[1].byte_start, 30);
    }
}
