# llmastsearch

> AST-based code search with tree-sitter

llmastsearch is a command-line tool and Rust library for performing syntax-aware code queries using tree-sitter. It provides structured JSON output designed for LLM consumption and programmatic analysis.

## What Actually Works (v0.1.0)

**Verified:**
- ✅ CLI builds and runs on Linux (tested)
- ✅ AST queries on Rust source code
- ✅ JSON output with execution IDs, byte offsets, and line/column positions
- ✅ Language detection for 7 languages (Rust, Python, C, C++, Java, JavaScript, TypeScript)
- ✅ Glob pattern file matching
- ✅ 158 tests passing (64 lib + 27 CLI integration + 42 language fixtures + 25 doc)
- ✅ File filtering (ignores .git, node_modules, target, __pycache__, etc.)

## Quick Start

### Build from source

```bash
git clone https://github.com/yourusername/llmastsearch.git
cd llmastsearch
cargo build --release
cp target/release/llmastsearch ~/.local/bin/
```

### Verify installation

```bash
llmastsearch --version
# llmastsearch 0.1.0
```

## Usage

```bash
# Find function definitions in Rust code
llmastsearch --query "(function_item name: (identifier) @name)" --root ./src

# JSON output for LLM consumption
llmastsearch --query "(function_item)" --root ./src --json

# Search only Python files
llmastsearch --query "(function_definition)" --glob "**/*.py"

# Filter by language
llmastsearch --query "(class_declaration)" --language rust
```

## CLI Options

| Option | Description |
|---------|-------------|
| `-q, --query <QUERY>` | tree-sitter query pattern |
| `-r, --root <ROOT>` | root directory to search (default: `.`) |
| `-g, --glob <PATTERN>` | glob pattern for file matching |
| `-l, --language <LANG>` | filter: `rust`, `python`, `c`, `cpp`, `java`, `javascript`, `typescript` |
| `--json` | output results as JSON |
| `-v, --verbose` | verbose output |
| `-h, --help` | show help |
| `-V, --version` | show version |

## JSON Output Format

```json
[{
  "execution_id": "uuid-v4",
  "file_path": "./src/main.rs",
  "language": "Rust",
  "query": "(function_item name: (identifier) @name)",
  "matches": [{
    "pattern_index": 0,
    "captures": [...],
    "byte_start": 100,
    "byte_end": 120,
    "start": {"row": 5, "column": 10},
    "end": {"row": 5, "column": 15}
  }]
}]
```

## Library Usage

```rust
use llmastsearch::{Language, QueryExecutor};

let source = r#"fn hello() { println!("world"); }"#;
let mut executor = QueryExecutor::new(Language::Rust)?;
let matches = executor.execute(source.as_bytes(), "(function_item name: (identifier) @name)")?;
println!("Found {} functions", matches.len());
```

## Documentation

- [MANUAL.md](docs/MANUAL.md) - Complete user manual with query patterns
- [QUERIES.md](docs/QUERIES.md) - Language-specific query examples

## Supported Languages

| Language | Extensions | Status |
|----------|------------|--------|
| Rust | `.rs` | ✅ Tested |
| Python | `.py` | ✅ Fixtures passing |
| C | `.c`, `.h` | ✅ Fixtures passing |
| C++ | `.cpp`, `.cc`, `.hpp`, `.h` | ✅ Fixtures passing |
| Java | `.java` | ✅ Fixtures passing |
| JavaScript | `.js`, `.mjs` | ✅ Fixtures passing |
| TypeScript | `.ts`, `.tsx` | ✅ Fixtures passing |

## Development

```bash
# Run tests
cargo test

# Run CLI integration tests
cargo test --test cli

# Build release binary
cargo build --release
```

## License

GPL-3.0-only - see [LICENSE](LICENSE)

## Acknowledgments

Built with [tree-sitter](https://tree-sitter.github.io/).
