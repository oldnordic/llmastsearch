//! Position conversion utilities for AST nodes.
//!
//! Provides conversion between byte offsets and line/column positions,
//! following tree-sitter's position semantics (0-indexed rows and columns).

use serde::{Deserialize, Serialize};
use std::fmt;

/// A position in source code.
///
/// Line numbers are 1-indexed for user-friendly display, while columns
/// are 0-indexed byte offsets within the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    /// 1-indexed line number
    pub row: usize,
    /// 0-indexed byte offset in line
    pub column: usize,
}

impl Position {
    /// Create a new position.
    pub fn new(row: usize, column: usize) -> Self {
        Self { row, column }
    }

    /// Create a position at the start of the file.
    pub fn start() -> Self {
        Self { row: 1, column: 0 }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.row, self.column)
    }
}

/// Convert a byte offset to line and column position.
///
/// # Arguments
///
/// * `source` - The source code as bytes
/// * `byte_offset` - The byte offset to convert
///
/// # Returns
///
/// A `Position` with 1-indexed line number and 0-indexed column.
///
/// # Examples
///
/// ```
/// use llmastsearch::query::byte_position_to_line_column;
///
/// let source = b"fn main() {\n    println!(\"Hello\");\n}";
/// let pos = byte_position_to_line_column(source, 12);
/// assert_eq!(pos.row, 2);
/// assert_eq!(pos.column, 0);
/// ```
pub fn byte_position_to_line_column(source: &[u8], byte_offset: usize) -> Position {
    if source.is_empty() {
        return Position::start();
    }

    // Clamp byte offset to source length
    let offset = byte_offset.min(source.len());

    let mut row = 1;
    let mut line_start = 0;

    // Scan through source counting newlines
    for (i, &byte) in source.iter().enumerate() {
        if i >= offset {
            break;
        }
        if byte == b'\n' {
            row += 1;
            line_start = i + 1;
        }
    }

    let column = offset - line_start;

    Position { row, column }
}

impl From<tree_sitter::Point> for Position {
    fn from(point: tree_sitter::Point) -> Self {
        // tree-sitter uses 0-indexed rows, convert to 1-indexed for users
        Self {
            row: point.row + 1,
            column: point.column,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_byte_position_to_line_column_basic() {
        let source = b"hello world";
        let pos = byte_position_to_line_column(source, 0);
        assert_eq!(pos.row, 1);
        assert_eq!(pos.column, 0);

        let pos = byte_position_to_line_column(source, 5);
        assert_eq!(pos.row, 1);
        assert_eq!(pos.column, 5);
    }

    #[test]
    fn test_byte_position_to_line_column_multiline() {
        let source = b"line1\nline2\nline3";
        let pos = byte_position_to_line_column(source, 0);
        assert_eq!(pos.row, 1);
        assert_eq!(pos.column, 0);

        let pos = byte_position_to_line_column(source, 5);
        assert_eq!(pos.row, 1);
        assert_eq!(pos.column, 5);

        let pos = byte_position_to_line_column(source, 6);
        assert_eq!(pos.row, 2);
        assert_eq!(pos.column, 0);

        let pos = byte_position_to_line_column(source, 12);
        assert_eq!(pos.row, 3);
        assert_eq!(pos.column, 0);
    }

    #[test]
    fn test_byte_position_to_line_column_empty_source() {
        let source = b"";
        let pos = byte_position_to_line_column(source, 0);
        assert_eq!(pos.row, 1);
        assert_eq!(pos.column, 0);
    }

    #[test]
    fn test_byte_position_to_line_column_past_end() {
        let source = b"short";
        let pos = byte_position_to_line_column(source, 100);
        assert_eq!(pos.row, 1);
        assert_eq!(pos.column, 5); // clamped to length
    }

    #[test]
    fn test_from_tree_sitter_point() {
        let point = tree_sitter::Point { row: 0, column: 5 };
        let pos = Position::from(point);
        assert_eq!(pos.row, 1); // 0-indexed to 1-indexed
        assert_eq!(pos.column, 5);

        let point = tree_sitter::Point { row: 4, column: 10 };
        let pos = Position::from(point);
        assert_eq!(pos.row, 5);
        assert_eq!(pos.column, 10);
    }

    #[test]
    fn test_position_display() {
        let pos = Position::new(5, 10);
        assert_eq!(format!("{}", pos), "5:10");
    }

    #[test]
    fn test_position_new_and_start() {
        let pos = Position::new(3, 7);
        assert_eq!(pos.row, 3);
        assert_eq!(pos.column, 7);

        let start = Position::start();
        assert_eq!(start.row, 1);
        assert_eq!(start.column, 0);
    }

    #[test]
    fn test_position_serialize_deserialize() {
        let pos = Position::new(5, 10);
        let json = serde_json::to_string(&pos).unwrap();
        assert_eq!(json, r#"{"row":5,"column":10}"#);

        let deserialized: Position = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, pos);
    }
}
