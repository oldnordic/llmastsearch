# Changelog

All notable changes to llmastsearch will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-01-16

### Added
- Initial release of llmastsearch - AST-based code search with tree-sitter
- tree-sitter integration for 7 languages (Rust, Python, C, C++, Java, JavaScript, TypeScript)
- CLI tool with query language and pattern arguments
- JSON output with execution_id, symbol, kind, path, byte_start, byte_end, line, column
- Deterministic ordering (sorted by path, byte_start)
- Rust library API with QueryBuilder
- 4 runnable examples
- File filtering (ignores .git, node_modules, target, __pycache__, etc.)
- Glob pattern file matching
- Language filtering by name
- 158 tests (64 lib + 27 CLI integration + 42 language fixtures + 25 doc)
- Comprehensive documentation (README.md, MANUAL.md, QUERIES.md)

### Dependencies
- tree-sitter (Rust grammar)
- tree-sitter-python
- tree-sitter-c
- tree-sitter-cpp
- tree-sitter-java
- tree-sitter-javascript
- tree-sitter-typescript

### Platform
- Tested on Linux only

---

## [Unreleased]

### Planned for v0.2.0
- Performance optimizations (query caching, parallel file processing)
- Additional languages (Go, Ruby, PHP, Swift)
- Advanced query features (composition, macros, saved queries)

---

[0.1.0]: https://github.com/yourusername/llmastsearch/releases/tag/v0.1.0
