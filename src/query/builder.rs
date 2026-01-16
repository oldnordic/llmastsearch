//! Builder pattern for fluent query construction.
//!
//! Provides a convenient, chainable API for building and executing queries.

use std::path::Path;

use crate::lang::{detect_language, Language};
use crate::query::{QueryError, QueryExecutor, QueryResult};

/// Builder for fluent query construction and execution.
///
/// [`QueryBuilder`] provides a convenient, chainable API for constructing
/// and executing tree-sitter queries without manually managing the executor.
///
/// # Examples
///
/// ## Basic Usage
///
/// ```
/// use llmastsearch::{Language, QueryBuilder};
///
/// let source = b"fn main() { println!(\"Hello\"); }";
///
/// let result = QueryBuilder::new()
///     .language(Language::Rust)
///     .query(r#"(function_item name: (identifier) @name)"#)
///     .execute(source)
///     .unwrap();
///
/// println!("Found {} matches", result.match_count);
/// ```
///
/// ## With File Path
///
/// ```
/// use llmastsearch::QueryBuilder;
/// use std::path::PathBuf;
///
/// let source = b"fn test() {}";
/// let file_path = PathBuf::from("test.rs");
///
/// let result = QueryBuilder::new()
///     .file_path(&file_path)
///     .query(r#"(function_item) @func"#)
///     .execute(source)
///     .unwrap();
///
/// println!("Query result: {:?}", result);
/// ```
///
/// ## Auto-Detect Language
///
/// When `file_path` is set but `language` is not, the language will be
/// automatically detected from the file extension:
///
/// ```
/// use llmastsearch::QueryBuilder;
/// use std::path::PathBuf;
///
/// let source = b"fn test() {}";
/// let file_path = PathBuf::from("main.rs");  // .rs -> Rust
///
/// let result = QueryBuilder::new()
///     .file_path(&file_path)  // Auto-detects Rust
///     .query(r#"(function_item) @func"#)
///     .execute(source)
///     .unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct QueryBuilder {
    /// Optional file path for the source (used for language detection and result metadata)
    file_path: Option<std::path::PathBuf>,
    /// Optional language (explicitly set or auto-detected)
    language: Option<Language>,
    /// Query string to execute
    query_string: Option<String>,
}

impl QueryBuilder {
    /// Create a new query builder.
    ///
    /// # Examples
    ///
    /// ```
    /// use llmastsearch::QueryBuilder;
    ///
    /// let builder = QueryBuilder::new();
    /// ```
    pub fn new() -> Self {
        Self {
            file_path: None,
            language: None,
            query_string: None,
        }
    }

    /// Set the file path for the source code.
    ///
    /// This is used for:
    /// - Auto-detecting the language if not explicitly set
    /// - Including the file path in the result metadata
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the source file
    ///
    /// # Examples
    ///
    /// ```
    /// use llmastsearch::QueryBuilder;
    /// use std::path::PathBuf;
    ///
    /// let builder = QueryBuilder::new()
    ///     .file_path(&PathBuf::from("src/main.rs"));
    /// ```
    pub fn file_path(mut self, path: &Path) -> Self {
        self.file_path = Some(path.to_path_buf());

        // Auto-detect language if not already set
        if self.language.is_none() {
            if let Some(detected) = detect_language(path) {
                self.language = Some(detected);
            }
        }

        self
    }

    /// Set the language for parsing and query execution.
    ///
    /// # Arguments
    ///
    /// * `language` - The programming language
    ///
    /// # Examples
    ///
    /// ```
    /// use llmastsearch::{Language, QueryBuilder};
    ///
    /// let builder = QueryBuilder::new()
    ///     .language(Language::Python);
    /// ```
    pub fn language(mut self, language: Language) -> Self {
        self.language = Some(language);
        self
    }

    /// Set the query string to execute.
    ///
    /// # Arguments
    ///
    /// * `query` - Tree-sitter S-expression query string
    ///
    /// # Examples
    ///
    /// ```
    /// use llmastsearch::QueryBuilder;
    ///
    /// let builder = QueryBuilder::new()
    ///     .query(r#"(function_item name: (identifier) @name)"#);
    /// ```
    pub fn query(mut self, query: &str) -> Self {
        self.query_string = Some(query.to_string());
        self
    }

    /// Execute the query against the provided source code.
    ///
    /// This method consumes the builder and returns a [`QueryResult`].
    ///
    /// # Arguments
    ///
    /// * `source` - Source code to query, as bytes
    ///
    /// # Returns
    ///
    /// A [`QueryResult`] containing all matches and execution metadata.
    ///
    /// # Errors
    ///
    /// Returns [`QueryError`] if:
    /// - Language is not set and cannot be auto-detected
    /// - Query string is not set
    /// - The query is invalid
    /// - The source code cannot be parsed
    ///
    /// # Examples
    ///
    /// ```
    /// use llmastsearch::{Language, QueryBuilder};
    ///
    /// let source = b"fn main() {}";
    ///
    /// let result = QueryBuilder::new()
    ///     .language(Language::Rust)
    ///     .query(r#"(function_item) @func"#)
    ///     .execute(source)
    ///     .unwrap();
    /// ```
    pub fn execute(self, source: &[u8]) -> Result<QueryResult, QueryError> {
        // Get or detect language
        let language = self.language.ok_or(QueryError::ParseError)?;

        // Get query string
        let query_string = self
            .query_string
            .ok_or(QueryError::InvalidQuery("Query string not set".to_string()))?;

        // Create executor and execute query
        let mut executor = QueryExecutor::new(language).map_err(|_| QueryError::ParseError)?;
        let matches = executor.execute(source, &query_string)?;

        // Create result with file path (or default if not set)
        let file_path = self.file_path.unwrap_or_else(|| std::path::PathBuf::from("<unknown>"));

        Ok(QueryResult::new(file_path, language, query_string, matches))
    }
}

impl Default for QueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_new() {
        let builder = QueryBuilder::new();
        assert!(builder.language.is_none());
        assert!(builder.query_string.is_none());
        assert!(builder.file_path.is_none());
    }

    #[test]
    fn test_builder_language() {
        let builder = QueryBuilder::new().language(Language::Rust);
        assert_eq!(builder.language, Some(Language::Rust));
    }

    #[test]
    fn test_builder_query() {
        let query = "(function_item) @func";
        let builder = QueryBuilder::new().query(query);
        assert_eq!(builder.query_string, Some(query.to_string()));
    }

    #[test]
    fn test_builder_file_path_auto_detects_rust() {
        let builder = QueryBuilder::new().file_path(Path::new("main.rs"));
        assert_eq!(builder.language, Some(Language::Rust));
    }

    #[test]
    fn test_builder_file_path_auto_detects_python() {
        let builder = QueryBuilder::new().file_path(Path::new("script.py"));
        assert_eq!(builder.language, Some(Language::Python));
    }

    #[test]
    fn test_builder_explicit_language_overrides_detection() {
        let builder = QueryBuilder::new()
            .file_path(Path::new("main.rs"))
            .language(Language::Python);
        assert_eq!(builder.language, Some(Language::Python));
    }

    #[test]
    fn test_builder_execute_with_explicit_language() {
        let source = b"fn main() {}";
        let result = QueryBuilder::new()
            .language(Language::Rust)
            .query(r#"(function_item) @func"#)
            .execute(source);

        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.match_count, 1);
    }

    #[test]
    fn test_builder_execute_with_file_path() {
        let source = b"fn test() {}";
        let result = QueryBuilder::new()
            .file_path(Path::new("test.rs"))
            .query(r#"(function_item) @func"#)
            .execute(source);

        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.file_path, Path::new("test.rs"));
        assert_eq!(result.match_count, 1);
    }

    #[test]
    fn test_builder_execute_without_language_fails() {
        let source = b"fn main() {}";
        let result = QueryBuilder::new()
            .query(r#"(function_item) @func"#)
            .execute(source);

        assert!(result.is_err());
    }

    #[test]
    fn test_builder_execute_without_query_fails() {
        let source = b"fn main() {}";
        let result = QueryBuilder::new()
            .language(Language::Rust)
            .execute(source);

        assert!(result.is_err());
    }

    #[test]
    fn test_builder_default() {
        let builder = QueryBuilder::default();
        assert!(builder.language.is_none());
        assert!(builder.query_string.is_none());
    }
}
