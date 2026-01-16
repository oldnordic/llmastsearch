//! Deterministic sorting utilities for query results.
//!
//! Provides sorting functions to ensure consistent output ordering
//! regardless of tree-sitter's internal traversal order.

use std::path::Path;

use crate::query::{Match, QueryResult};

/// Sort matches by byte offset for deterministic output.
///
/// This ensures consistent ordering regardless of tree-sitter's
/// internal traversal order. Matches are sorted by their byte_start
/// position in ascending order.
///
/// # Arguments
///
/// * `matches` - Matches to sort (modified in place)
///
/// # Examples
///
/// ```
/// # use llmastsearch::query::{Capture, Match, Position, sort_matches};
/// # use std::path::Path;
/// let capture1 = Capture::new(0, "test1".to_string(), 30, 40);
/// let start1 = Position::new(2, 0);
/// let end1 = Position::new(3, 0);
/// let match1 = Match::new(0, vec![capture1], 30, 40, start1, end1);
///
/// let capture2 = Capture::new(0, "test2".to_string(), 10, 20);
/// let start2 = Position::new(1, 0);
/// let end2 = Position::new(2, 0);
/// let match2 = Match::new(0, vec![capture2], 10, 20, start2, end2);
///
/// let mut matches = vec![match1, match2]; // Out of order
/// sort_matches(&mut matches, Path::new("test.rs"));
///
/// assert_eq!(matches[0].byte_start, 10);
/// assert_eq!(matches[1].byte_start, 30);
/// ```
pub fn sort_matches(matches: &mut Vec<Match>, _file_path: &Path) {
    // tree-sitter returns matches in traversal order, which is mostly
    // deterministic. We sort by byte_start to guarantee ordering.
    matches.sort_by_key(|m| m.byte_start);
}

/// Sort multiple QueryResults by file path, then by match byte offset.
///
/// Results are sorted primarily by file path for consistent ordering across
/// multiple files. For results with the same file path, they are sorted by
/// the byte_start of the first match.
///
/// # Arguments
///
/// * `results` - Results to sort (modified in place)
///
/// # Examples
///
/// ```
/// # use llmastsearch::query::{QueryResult, sort_results};
/// # use llmastsearch::lang::Language;
/// # use std::path::PathBuf;
/// let mut results = vec![
///     QueryResult::new(
///         PathBuf::from("z.rs"),
///         Language::Rust,
///         "(function_item) @func".to_string(),
///         vec![],
///     ),
///     QueryResult::new(
///         PathBuf::from("a.rs"),
///         Language::Rust,
///         "(function_item) @func".to_string(),
///         vec![],
///     ),
/// ];
///
/// sort_results(&mut results);
///
/// assert_eq!(results[0].file_path, PathBuf::from("a.rs"));
/// assert_eq!(results[1].file_path, PathBuf::from("z.rs"));
/// ```
pub fn sort_results(results: &mut [QueryResult]) {
    results.sort_by(|a, b| {
        a.file_path
            .cmp(&b.file_path)
            .then_with(|| {
                a.matches
                    .first()
                    .map(|m| m.byte_start)
                    .unwrap_or(0)
                    .cmp(&b.matches.first().map(|m| m.byte_start).unwrap_or(0))
            })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Language;
    use std::path::PathBuf;

    #[test]
    fn test_sort_matches_orders_by_byte_start() {
        let capture1 = crate::query::Capture::new(0, "test1".to_string(), 30, 40);
        let start1 = crate::query::Position::new(2, 0);
        let end1 = crate::query::Position::new(3, 0);
        let match1 = crate::query::Match::new(0, vec![capture1], 30, 40, start1, end1);

        let capture2 = crate::query::Capture::new(0, "test2".to_string(), 10, 20);
        let start2 = crate::query::Position::new(1, 0);
        let end2 = crate::query::Position::new(2, 0);
        let match2 = crate::query::Match::new(0, vec![capture2], 10, 20, start2, end2);

        let mut matches = vec![match1.clone(), match2.clone()];

        sort_matches(&mut matches, Path::new("test.rs"));

        assert_eq!(matches[0].byte_start, 10);
        assert_eq!(matches[1].byte_start, 30);
    }

    #[test]
    fn test_sort_matches_is_idempotent() {
        let capture1 = crate::query::Capture::new(0, "test1".to_string(), 30, 40);
        let start1 = crate::query::Position::new(2, 0);
        let end1 = crate::query::Position::new(3, 0);
        let match1 = crate::query::Match::new(0, vec![capture1], 30, 40, start1, end1);

        let capture2 = crate::query::Capture::new(0, "test2".to_string(), 10, 20);
        let start2 = crate::query::Position::new(1, 0);
        let end2 = crate::query::Position::new(2, 0);
        let match2 = crate::query::Match::new(0, vec![capture2], 10, 20, start2, end2);

        let mut matches = vec![match1, match2];

        sort_matches(&mut matches, Path::new("test.rs"));
        let first_order = matches.clone();

        sort_matches(&mut matches, Path::new("test.rs"));

        assert_eq!(matches, first_order);
    }

    #[test]
    fn test_sort_matches_handles_empty_collection() {
        let mut matches: Vec<Match> = vec![];
        sort_matches(&mut matches, Path::new("test.rs"));
        assert!(matches.is_empty());
    }

    #[test]
    fn test_sort_matches_handles_single_match() {
        let capture1 = crate::query::Capture::new(0, "test1".to_string(), 10, 20);
        let start1 = crate::query::Position::new(1, 0);
        let end1 = crate::query::Position::new(2, 0);
        let match1 = crate::query::Match::new(0, vec![capture1], 10, 20, start1, end1);

        let mut matches = vec![match1];

        sort_matches(&mut matches, Path::new("test.rs"));

        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].byte_start, 10);
    }

    #[test]
    fn test_sort_results_orders_by_file_path() {
        let mut results = vec![
            QueryResult::new(
                PathBuf::from("z.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![],
            ),
            QueryResult::new(
                PathBuf::from("a.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![],
            ),
            QueryResult::new(
                PathBuf::from("m.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![],
            ),
        ];

        sort_results(&mut results);

        assert_eq!(results[0].file_path, PathBuf::from("a.rs"));
        assert_eq!(results[1].file_path, PathBuf::from("m.rs"));
        assert_eq!(results[2].file_path, PathBuf::from("z.rs"));
    }

    #[test]
    fn test_sort_results_orders_by_byte_start_when_same_file() {
        // Create matches with different byte offsets
        let capture1 = crate::query::Capture::new(0, "test1".to_string(), 30, 40);
        let start1 = crate::query::Position::new(2, 0);
        let end1 = crate::query::Position::new(3, 0);
        let match1 = crate::query::Match::new(0, vec![capture1], 30, 40, start1, end1);

        let capture2 = crate::query::Capture::new(0, "test2".to_string(), 10, 20);
        let start2 = crate::query::Position::new(1, 0);
        let end2 = crate::query::Position::new(2, 0);
        let match2 = crate::query::Match::new(0, vec![capture2], 10, 20, start2, end2);

        let mut results = vec![
            QueryResult::new(
                PathBuf::from("test.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![match1], // byte_start = 30
            ),
            QueryResult::new(
                PathBuf::from("test.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![match2], // byte_start = 10
            ),
        ];

        sort_results(&mut results);

        // Second result should come first (lower byte_start)
        assert_eq!(results[0].matches[0].byte_start, 10);
        assert_eq!(results[1].matches[0].byte_start, 30);
    }

    #[test]
    fn test_sort_results_is_idempotent() {
        let mut results = vec![
            QueryResult::new(
                PathBuf::from("z.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![],
            ),
            QueryResult::new(
                PathBuf::from("a.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![],
            ),
        ];

        sort_results(&mut results);
        let first_order = results.clone();

        sort_results(&mut results);

        assert_eq!(results, first_order);
    }

    #[test]
    fn test_sort_results_handles_empty_collection() {
        let mut results: Vec<QueryResult> = vec![];
        sort_results(&mut results);
        assert!(results.is_empty());
    }

    #[test]
    fn test_sort_results_handles_results_with_no_matches() {
        let mut results = vec![
            QueryResult::new(
                PathBuf::from("z.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![],
            ),
            QueryResult::new(
                PathBuf::from("a.rs"),
                Language::Rust,
                "(function_item) @func".to_string(),
                vec![],
            ),
        ];

        sort_results(&mut results);

        assert_eq!(results[0].file_path, PathBuf::from("a.rs"));
        assert_eq!(results[1].file_path, PathBuf::from("z.rs"));
    }
}
