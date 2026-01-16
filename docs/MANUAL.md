# llmastsearch User Manual

**llmastsearch** - Deterministic AST queries with LLM-optimized JSON output

This manual provides usage examples for llmastsearch, a command-line tool that performs syntax-aware code search using tree-sitter parsers.

---

## What Actually Works (v0.1.0)

**Verified on Linux:**
- CLI builds and runs (tested with cargo build --release)
- AST queries on Rust source code (tested on llmastsearch's own src/ directory)
- JSON output with execution IDs, byte offsets, and line/column positions
- Language detection for 7 languages (Rust, Python, C, C++, Java, JavaScript, TypeScript)
- Glob pattern file matching
- 158 tests passing (64 lib + 27 CLI integration + 42 language fixtures + 25 doc)
- File filtering (ignores .git, node_modules, target, __pycache__, etc.)

**Not yet published:** This tool is not available on crates.io. Install from source only.

---

## Table of Contents

1. [Installation](#installation)
2. [Quick Start](#quick-start)
3. [Basic Usage](#basic-usage)
4. [Query Syntax](#query-syntax)
5. [Common Search Patterns](#common-search-patterns)
6. [Language-Specific Examples](#language-specific-examples)
7. [Output Modes](#output-modes)
8. [Advanced Options](#advanced-options)
9. [Tips and Tricks](#tips-and-tricks)
10. [Troubleshooting](#troubleshooting)

---

## Installation

### From Source

```bash
git clone https://github.com/yourusername/llmastsearch.git
cd llmastsearch
cargo build --release
cp target/release/llmastsearch ~/.local/bin/
```

### Verify Installation

```bash
llmastsearch --version
```

Expected output:
```
llmastsearch 0.1.0
```

---

## Quick Start

### Example 1: Find All Functions in a Rust Project

```bash
llmastsearch --query "(function_item name: (identifier) @name)" --root . --language rust
```

This searches all Rust files in the current directory.

### Example 2: Search Python Code for Class Definitions

```bash
llmastsearch --query "(class_definition name: (identifier) @name)" --root ./my_python_project
```

### Example 3: Get JSON Output for Programmatic Processing

```bash
llmastsearch --query "(function_item)" --root . --json | jq '.[] | .matches | length'
```

---

## Basic Usage

### Command Syntax

```bash
llmastsearch [OPTIONS]
```

### Required Arguments

- `--query <PATTERN>` - Tree-sitter query pattern (required)

### Optional Arguments

- `--root <PATH>` - Root directory to search (default: current directory)
- `--language <LANG>` - Filter by language (rust, python, c, cpp, java, javascript, typescript)
- `--glob <PATTERN>` - Filter files by glob pattern
- `--json` - Output results as JSON
- `--verbose` - Show detailed progress information
- `--help` - Display help information
- `--version` - Display version information

---

## Query Syntax

### Tree-Sitter Query Basics

Tree-sitter queries use S-expression patterns to match nodes in the syntax tree:

```
(node_type)
(node_type (child_type))
(node_type field: (child_type) @capture)
```

### Capture Syntax

- `@name` - Create a named capture
- Captures are returned in the results

### Example Queries

**Match all functions:**
```
(function_item)
```

**Match functions and capture their names:**
```
(function_item name: (identifier) @name)
```

**Match functions with specific patterns:**
```
(function_item name: (identifier) @name
  body: (block
    (expression_statement
      (call_expression
        function: (identifier) @func_name))))
```

For more query examples, see [QUERIES.md](QUERIES.md).

---

## Common Search Patterns

### Find All Function Definitions

**Rust:**
```bash
llmastsearch --query "(function_item name: (identifier) @name)" --root . --language rust
```

**Python:**
```bash
llmastsearch --query "(function_definition name: (identifier) @name)" --root . --language python
```

**JavaScript:**
```bash
llmastsearch --query "(function_declaration name: (identifier) @name)" --root . --language javascript
```

### Find All Class Definitions

**Rust:**
```bash
llmastsearch --query "(struct_item name: (type_identifier) @name)" --root . --language rust
```

**Python:**
```bash
llmastsearch --query "(class_definition name: (identifier) @name)" --root . --language python
```

**TypeScript:**
```bash
llmastsearch --query "(class_declaration name: (type_identifier) @name)" --root . --language typescript
```

### Find All Imports

**Python:**
```bash
llmastsearch --query "(import_statement name: (dotted_name (identifier)) @name)" --root . --language python
```

**JavaScript:**
```bash
llmastsearch --query "(import_statement (import_clause (identifier) @name))" --root . --language javascript
```

### Find Function Calls

**Rust:**
```bash
llmastsearch --query "(call_expression function: (identifier) @name)" --root . --language rust
```

**Python:**
```bash
llmastsearch --query "(call function: (identifier) @name)" --root . --language python
```

---

## Language-Specific Examples

### Rust

#### Find All Struct Definitions

```bash
llmastsearch \
  --query "(struct_item name: (type_identifier) @name)" \
  --root . \
  --language rust
```

#### Find Trait Implementations

```bash
llmastsearch \
  --query "(impl_item type: (type_identifier) @type)" \
  --root . \
  --language rust
```

#### Find Public Functions

```bash
llmastsearch \
  --query "(function_item visibility: (public) @pub name: (identifier) @name)" \
  --root . \
  --language rust
```

#### Find Async Functions

```bash
llmastsearch \
  --query "(function_item name: (identifier) @name (async) @async)" \
  --root . \
  --language rust
```

### Python

#### Find All Classes

```bash
llmastsearch \
  --query "(class_definition name: (identifier) @name)" \
  --root . \
  --language python
```

#### Find Decorated Functions

```bash
llmastsearch \
  --query "(function_definition name: (identifier) @name (decorator) @decorator)" \
  --root . \
  --language python
```

#### Find Methods with Specific Names

```bash
llmastsearch \
  --query "(function_definition name: (identifier) @_test)" \
  --root . \
  --language python
```

Note: This uses `@_test` as a capture name pattern (any identifier matching test)

### JavaScript/TypeScript

#### Find All Arrow Functions

```bash
llmastsearch \
  --query "(arrow_function)" \
  --root . \
  --language javascript
```

#### Find Class Declarations

```bash
llmastsearch \
  --query "(class_declaration name: (identifier) @name)" \
  --root . \
  --language javascript
```

#### Find Export Declarations

```bash
llmastsearch \
  --query "(export_statement (identifier) @name)" \
  --root . \
  --language javascript
```

### C/C++

#### Find Function Definitions

```bash
llmastsearch \
  --query "(function_definition declarator: (function_declarator declarator: (identifier) @name))" \
  --root . \
  --language cpp
```

#### Find Struct Definitions

```bash
llmastsearch \
  --query "(struct_specifier name: (type_identifier) @name)" \
  --root . \
  --language cpp
```

#### Find Template Declarations

```bash
llmastsearch \
  --query "(template_declaration)" \
  --root . \
  --language cpp
```

### Java

#### Find All Classes

```bash
llmastsearch \
  --query "(class_declaration name: (identifier) @name)" \
  --root . \
  --language java
```

#### Find All Methods

```bash
llmastsearch \
  --query "(method_declaration name: (identifier) @name)" \
  --root . \
  --language java
```

#### Find All Interfaces

```bash
llmastsearch \
  --query "(interface_declaration name: (identifier) @name)" \
  --root . \
  --language java
```

---

## Output Modes

### Human-Readable Output (Default)

Output is written to stderr and includes:
- Query information
- Number of files searched
- Total matches
- Per-file breakdown with match positions

```bash
llmastsearch --query "(function_item)" --root .
```

### JSON Output

Use `--json` for machine-readable output:

```bash
llmastsearch --query "(function_item)" --root . --json
```

Example JSON output:
```json
[
  {
    "file_path": "/path/to/file.rs",
    "language": "Rust",
    "query": "(function_item)",
    "matches": [
      {
        "id": "match-1",
        "captures": {},
        "start_byte": 42,
        "end_byte": 156,
        "start_position": {"row": 2, "column": 4},
        "end_position": {"row": 5, "column": 8}
      }
    ],
    "match_count": 1
  }
]
```

### Processing JSON Output

#### Count matches per file

```bash
llmastsearch --query "(function_item)" --root . --json | \
  jq '.[] | {file: .file_path, count: .match_count}'
```

#### Extract specific captures

```bash
llmastsearch --query "(function_item name: (identifier) @name)" --root . --json | \
  jq '.[] | .matches[].captures.name'
```

#### Find files with most matches

```bash
llmastsearch --query "(function_item)" --root . --json | \
  jq 'sort_by(.match_count) | reverse | .[0:5]'
```

---

## Advanced Options

### File Filtering with Glob Patterns

Search only specific file patterns:

```bash
# Search only test files
llmastsearch --query "(function_item)" --root . --glob "**/*test*.rs"

# Search only src directory
llmastsearch --query "(function_item)" --root . --glob "src/**/*.rs"
```

### Language Filtering

Search only specific languages:

```bash
# Only Python files
llmastsearch --query "(function_definition)" --root . --language python

# Only Rust files
llmastsearch --query "(function_item)" --root . --language rust
```

Supported languages: `rust`, `python`, `c`, `cpp`, `java`, `javascript`, `typescript`

### Verbose Mode

Get detailed progress information:

```bash
llmastsearch --query "(function_item)" --root . --verbose
```

---

## Tips and Tricks

### Automatically Ignored Directories

llmastsearch automatically ignores these directories:
- `target/` - Rust build artifacts
- `node_modules/` - Node.js dependencies
- `__pycache__/` - Python cache
- `.git/` - Git metadata

### Efficient Searching

1. **Use language filters** - Reduces files to parse
   ```bash
   llmastsearch --query "(function_item)" --root . --language rust
   ```

2. **Use glob patterns** - Narrow down file scope
   ```bash
   llmastsearch --query "(function_item)" --root . --glob "src/**/*.rs"
   ```

3. **Combine filters** - Most efficient search
   ```bash
   llmastsearch --query "(function_item)" --root . --language rust --glob "src/**/*.rs"
   ```

### Query Development

1. **Start simple** - Begin with basic patterns
   ```
   (function_item)
   ```

2. **Add captures gradually** - Add one capture at a time
   ```
   (function_item name: (identifier) @name)
   ```

3. **Test on small files** - Verify query works before large searches

4. **Use JSON output** - Easier to debug structure
   ```bash
   llmastsearch --query "..." --root . --json | jq '.'
   ```

---

## Troubleshooting

### No Matches Found

**Problem:** Query returns no matches

**Solutions:**
1. Verify query syntax for your language
2. Check that files exist in search path
3. Ensure correct language filter
4. Try simpler query first

### Invalid Query

**Problem:** Query syntax error

**Solutions:**
1. Check for balanced parentheses
2. Verify node types for your language
3. Test on known-good code snippet
4. See [QUERIES.md](QUERIES.md) for examples

### Performance Issues

**Problem:** Search is slow

**Solutions:**
1. Add language filter
2. Use glob patterns to reduce scope
3. Avoid overly broad queries
4. Search specific directories instead of entire project

---

## Additional Resources

- [QUERIES.md](QUERIES.md) - Comprehensive query reference
- [README.md](../README.md) - Project overview and architecture
- [Tree-sitter Query Documentation](https://tree-sitter.github.io/tree-sitter/using-parsers#query-syntax)
- [Tree-sitter Language Grammars](https://tree-sitter.github.io/tree-sitter/)

---

**llmastsearch** - Making code search deterministic and LLM-friendly
