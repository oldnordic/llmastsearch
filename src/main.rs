use clap::Parser;
use llmastsearch::{detect_language, Language};
use std::path::PathBuf;

/// Deterministic AST queries with LLM-optimized JSON output
#[derive(Parser, Debug)]
#[command(name = "llmastsearch")]
#[command(version = "0.1.0")]
#[command(about = "AST-based code search with tree-sitter", long_about = None)]
struct Args {
    /// AST query to execute (e.g., "function_definition", "class_declaration")
    #[arg(short, long)]
    query: String,

    /// Root directory to search (default: current directory)
    #[arg(short, long, default_value = ".")]
    root: PathBuf,

    /// Glob pattern for file matching (e.g., "**/*.rs", "src/**/*.py")
    #[arg(short, long, value_name = "PATTERN")]
    glob: Option<String>,

    /// Filter to specific language (rust, python, c, cpp, java, javascript, typescript)
    #[arg(short, long, value_name = "LANG")]
    language: Option<String>,

    /// Output results as JSON (default: human-readable with JSON preview)
    #[arg(long, default_value_t = false)]
    json: bool,

    /// Verbose output (show detailed information)
    #[arg(short, long, default_value_t = false)]
    verbose: bool,
}

/// Directories to ignore during file walking.
const IGNORED_DIRS: &[&str] = &[
    // Version control
    ".git",
    ".github",
    ".gitlab",
    // Node.js
    "node_modules",
    ".npm",
    // Rust
    "target",
    // Python
    "__pycache__",
    ".pytest_cache",
    "venv",
    ".venv",
    // Build outputs
    "build",
    "dist",
    "out",
    // Editor directories
    ".idea",
    ".vscode",
];

/// Files to ignore during file walking.
const IGNORED_FILES: &[&str] = &[
    // Lock files
    "yarn.lock",
    "pnpm-lock.yaml",
    "Cargo.lock",
    // Python cache
    ".pyc",
    // Build artifacts
    ".o",
    ".a",
    ".so",
    ".dll",
    ".exe",
    ".dylib",
];

/// Walk directories and return list of files with detected languages.
///
/// # Arguments
///
/// * `root` - Root directory to search
/// * `glob_pattern` - Optional glob pattern for file matching
///
/// # Returns
///
/// Vector of (file_path, Language) pairs for supported language files.
fn walk_files(root: &PathBuf, glob_pattern: Option<&str>) -> Vec<(PathBuf, Language)> {
    use walkdir::{WalkDir, DirEntry};

    let mut results = Vec::new();

    // Filter function to skip ignored directories
    let is_ignored_dir = |entry: &DirEntry| -> bool {
        entry.file_type().is_dir()
            && entry
                .file_name()
                .to_str()
                .map(|name| IGNORED_DIRS.contains(&name))
                .unwrap_or(false)
    };

    // Filter function to skip ignored files
    let is_ignored_file = |entry: &DirEntry| -> bool {
        entry.file_type().is_file()
            && entry
                .file_name()
                .to_str()
                .map(|name| IGNORED_FILES.contains(&name))
                .unwrap_or(false)
    };

    // Create walker
    let mut walker = WalkDir::new(root).into_iter();

    while let Some(entry) = walker.next() {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue, // Skip entries we can't access
        };

        // Skip ignored directories
        if is_ignored_dir(&entry) {
            walker.skip_current_dir();
            continue;
        }

        // Skip ignored files
        if is_ignored_file(&entry) {
            continue;
        }

        // Only process files
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path();

        // Apply glob pattern if provided
        if let Some(pattern) = glob_pattern {
            match glob::Pattern::new(pattern) {
                Ok(glob) => {
                    // Convert path to string for glob matching
                    let path_str = match path.to_str() {
                        Some(s) => s,
                        None => continue,
                    };

                    if !glob.matches(path_str) {
                        continue;
                    }
                }
                Err(_) => {
                    // Invalid glob pattern, log warning and skip
                    eprintln!("Warning: Invalid glob pattern '{}'", pattern);
                    continue;
                }
            }
        }

        // Detect language from file extension
        if let Some(language) = detect_language(path) {
            results.push((path.to_path_buf(), language));
        }
    }

    results
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    // Walk files and detect languages
    let files = walk_files(&args.root, args.glob.as_deref());

    // Filter by language if specified
    let files: Vec<(PathBuf, Language)> = if let Some(ref lang_str) = args.language {
        let target_lang = match lang_str.to_lowercase().as_str() {
            "rust" => Some(Language::Rust),
            "python" => Some(Language::Python),
            "c" => Some(Language::C),
            "cpp" | "c++" => Some(Language::Cpp),
            "java" => Some(Language::Java),
            "javascript" | "js" => Some(Language::JavaScript),
            "typescript" | "ts" => Some(Language::TypeScript),
            _ => {
                eprintln!("Error: Unknown language '{}'", lang_str);
                eprintln!("Supported languages: rust, python, c, cpp, java, javascript, typescript");
                std::process::exit(1);
            }
        };

        files.into_iter()
            .filter(|(_, lang)| Some(*lang) == target_lang)
            .collect()
    } else {
        files
    };

    if args.verbose {
        eprintln!("Found {} files to search", files.len());
    }

    // Execute query on each file
    use llmastsearch::{QueryExecutor, sort_results};
    use llmastsearch::query::QueryResult;
    use std::fs;

    let mut all_results = Vec::new();

    for (file_path, language) in files {
        // Read file contents
        let source = match fs::read(&file_path) {
            Ok(contents) => contents,
            Err(e) => {
                if args.verbose {
                    eprintln!("Warning: Could not read {}: {}", file_path.display(), e);
                }
                continue;
            }
        };

        // Create query executor for this language
        let mut executor = match QueryExecutor::new(language) {
            Ok(exec) => exec,
            Err(e) => {
                if args.verbose {
                    eprintln!("Warning: Could not create executor for {:?}: {}", language, e);
                }
                continue;
            }
        };

        // Execute query
        let matches = match executor.execute(&source, &args.query) {
            Ok(m) => m,
            Err(e) => {
                if args.verbose {
                    eprintln!("Warning: Query execution failed for {}: {}", file_path.display(), e);
                }
                continue;
            }
        };

        // Create QueryResult
        let result = QueryResult::new(
            file_path.clone(),
            language,
            args.query.clone(),
            matches,
        );

        all_results.push(result);
    }

    // Sort results for deterministic output
    sort_results(&mut all_results);

    // Output results
    if args.json {
        // JSON output
        let json = serde_json::to_string_pretty(&all_results)?;
        println!("{}", json);
    } else {
        // Human-readable output
        eprintln!("llmastsearch v0.1.0 - AST-based code search");
        eprintln!();
        eprintln!("Query: {}", args.query);
        eprintln!("Files searched: {}", all_results.len());
        eprintln!("Total matches: {}", all_results.iter().map(|r| r.match_count).sum::<usize>());
        eprintln!();

        for result in &all_results {
            eprintln!("File: {}", result.file_path.display());
            eprintln!("  Language: {:?}", result.language);
            eprintln!("  Matches: {}", result.match_count);

            // Show first few matches
            for (i, m) in result.matches.iter().take(3).enumerate() {
                eprintln!("    [{}] {}:{}", i + 1, m.start.row, m.start.column);
            }

            if result.match_count > 3 {
                eprintln!("    ... and {} more", result.match_count - 3);
            }

            eprintln!();
        }

        if all_results.is_empty() {
            eprintln!("No matches found.");
        }

        eprintln!("Use --json for structured output.");
    }

    Ok(())
}
