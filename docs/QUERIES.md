# Tree-Sitter Query Reference

This document provides proven query patterns for all supported languages in llmastsearch. These patterns have been tested and verified to work correctly with the tree-sitter grammars.

## Tree-Sitter Query Syntax Basics

Tree-sitter queries use S-expression patterns to match nodes in the syntax tree:

- `(node_type)` - Match any node of this type
- `(node_type (child_type))` - Match node_type with a child of child_type
- `(node_type field: (child_type) @capture)` - Match and capture a specific field
- `@capture_name` - Name a capture for later retrieval
- `.` - Anonymous wildcard, matches any node
- `_*` - Match zero or more nodes
- `+` - Match one or more nodes

Captures are returned without the `@` prefix when using QueryExecutor.

---

## Rust

**File extensions:** `.rs`

### Find function definitions

```scheme
(function_item name: (identifier) @name)
```

- **Matches:** `fn` items with their names
- **Captures:** `@name` - function identifier
- **Example:**
  ```rust
  fn hello() -> String {
      "world".to_string()
  }
  ```
  Returns: `hello`

### Find struct definitions

```scheme
(struct_item name: (type_identifier) @name)
```

- **Matches:** `struct` declarations
- **Captures:** `@name` - struct name
- **Example:**
  ```rust
  struct Point {
      x: i32,
      y: i32,
  }
  ```
  Returns: `Point`

### Find trait definitions

```scheme
(trait_item name: (type_identifier) @name)
```

- **Matches:** `trait` declarations
- **Captures:** `@name` - trait name
- **Example:**
  ```rust
  trait Drawable {
      fn draw(&self);
  }
  ```
  Returns: `Drawable`

### Find impl blocks

```scheme
(impl_item type: (type_identifier) @type)
```

- **Matches:** `impl` blocks
- **Captures:** `@type` - the type being implemented
- **Example:**
  ```rust
  impl Point {
      fn new(x: i32, y: i32) -> Self {
          Point { x, y }
      }
  }
  ```
  Returns: `Point`

### Find all top-level items

```scheme
(function_item) @func
(struct_item) @struct
(enum_item) @enum
(trait_item) @trait
(impl_item) @impl
(const_item) @const
(static_item) @static
(mod_item) @mod
```

---

## Python

**File extensions:** `.py`

### Find function definitions

```scheme
(function_definition name: (identifier) @name)
```

- **Matches:** `def` statements with function names
- **Captures:** `@name` - function identifier
- **Example:**
  ```python
  def hello():
      return "world"
  ```
  Returns: `hello`

### Find class definitions

```scheme
(class_definition name: (identifier) @name)
```

- **Matches:** `class` declarations
- **Captures:** `@name` - class name
- **Example:**
  ```python
  class Point:
      def __init__(self, x, y):
          self.x = x
          self.y = y
  ```
  Returns: `Point`

### Find decorators

```scheme
(decorator (identifier) @decorator)
```

- **Matches:** Decorator names (simple case)
- **Captures:** `@decorator` - decorator identifier
- **Example:**
  ```python
  @staticmethod
  def helper():
      pass
  ```
  Returns: `staticmethod`

### Find import statements

```scheme
(import_statement name: (dotted_name (identifier)) @name)
```

- **Matches:** Simple imports
- **Captures:** `@name` - imported module name
- **Example:**
  ```python
  import os
  import sys
  ```
  Returns: `os`, `sys`

### Find from imports

```scheme
(import_from_statement module_name: (dotted_name (identifier)) @module)
```

- **Matches:** `from X import Y` statements
- **Captures:** `@module` - source module
- **Example:**
  ```python
  from collections import defaultdict
  ```
  Returns: `collections`

---

## C

**File extensions:** `.c`, `.h`

### Find function definitions

```scheme
(function_definition declarator: (function_declarator declarator: (identifier) @name))
```

- **Matches:** Function definitions
- **Captures:** `@name` - function name
- **Example:**
  ```c
  int add(int a, int b) {
      return a + b;
  }
  ```
  Returns: `add`

### Find struct definitions

```scheme
(struct_specifier name: (type_identifier) @name)
```

- **Matches:** `struct` declarations with names
- **Captures:** `@name` - struct name
- **Example:**
  ```c
  struct Point {
      int x;
      int y;
  };
  ```
  Returns: `Point`

### Find preprocessor includes

```scheme
(preproc_include (string_literal) @path)
```

- **Matches:** `#include` directives with string paths
- **Captures:** `@path` - include path as string
- **Example:**
  ```c
  #include "myheader.h"
  ```
  Returns: `"myheader.h"`

### Find preprocessor includes with angle brackets

```scheme
(preproc_include (preproc_path) @path)
```

- **Matches:** `#include` directives with angle brackets
- **Captures:** `@path` - include path
- **Example:**
  ```c
  #include <stdio.h>
  ```
  Returns: `<stdio.h>`

---

## C++

**File extensions:** `.cpp`, `.hpp`, `.cc`, `.cxx`

### Find function definitions

```scheme
(function_definition declarator: (function_declarator declarator: (identifier) @name))
```

- **Matches:** Function definitions
- **Captures:** `@name` - function name
- **Example:**
  ```cpp
  int add(int a, int b) {
      return a + b;
  }
  ```
  Returns: `add`

### Find class definitions

```scheme
(class_specifier name: (type_identifier) @name)
```

- **Matches:** `class` declarations
- **Captures:** `@name` - class name
- **Example:**
  ```cpp
  class Point {
  public:
      Point(int x, int y) : x_(x), y_(y) {}
  private:
      int x_;
      int y_;
  };
  ```
  Returns: `Point`

### Find namespace definitions

```scheme
(namespace_definition name: (namespace_identifier) @name)
```

- **Matches:** `namespace` declarations
- **Captures:** `@name` - namespace name
- **Example:**
  ```cpp
  namespace utils {
      int helper() {
          return 42;
      }
  }
  ```
  Returns: `utils`

### Find template functions

```scheme
(template_declaration function_definition declarator: (function_declarator declarator: (identifier) @name))
```

- **Matches:** Template function declarations
- **Captures:** `@name` - function name
- **Example:**
  ```cpp
  template<typename T>
  T max(T a, T b) {
      return a > b ? a : b;
  }
  ```
  Returns: `max`

---

## Java

**File extensions:** `.java`

### Find class declarations

```scheme
(class_declaration name: (identifier) @name)
```

- **Matches:** `class` declarations
- **Captures:** `@name` - class name
- **Example:**
  ```java
  public class Point {
      private int x;
      private int y;
  }
  ```
  Returns: `Point`

### Find method declarations

```scheme
(method_declaration name: (identifier) @name)
```

- **Matches:** Method declarations
- **Captures:** `@name` - method name
- **Example:**
  ```java
  public int add(int a, int b) {
      return a + b;
  }
  ```
  Returns: `add`

### Find interface declarations

```scheme
(interface_declaration name: (identifier) @name)
```

- **Matches:** `interface` declarations
- **Captures:** `@name` - interface name
- **Example:**
  ```java
  public interface Drawable {
      void draw();
  }
  ```
  Returns: `Drawable`

### Find annotations

```scheme
(annotation name: (identifier) @name)
```

- **Matches:** Annotations
- **Captures:** `@name` - annotation name
- **Example:**
  ```java
  @Override
  public String toString() {
      return "Example";
  }
  ```
  Returns: `Override`

---

## JavaScript

**File extensions:** `.js`, `.mjs`, `.cjs`

### Find function declarations

```scheme
(function_declaration name: (identifier) @name)
```

- **Matches:** `function` declarations
- **Captures:** `@name` - function name
- **Example:**
  ```javascript
  function hello() {
      return "world";
  }
  ```
  Returns: `hello`

### Find class declarations

```scheme
(class_declaration name: (identifier) @name)
```

- **Matches:** `class` declarations
- **Captures:** `@name` - class name
- **Example:**
  ```javascript
  class Point {
      constructor(x, y) {
          this.x = x;
          this.y = y;
      }
  }
  ```
  Returns: `Point`

### Find arrow functions

```scheme
(arrow_function)
```

- **Matches:** Arrow functions (`=>`)
- **Note:** Captures don't include name (arrow functions are usually anonymous)
- **Example:**
  ```javascript
  const add = (a, b) => a + b;
  const greet = name => console.log(`Hello, ${name}`);
  ```
  Returns: matches for both arrow functions

### Find variable declarations

```scheme
(variable_declaration (variable_declarator name: (identifier) @name))
```

- **Matches:** Variable declarations (`const`, `let`, `var`)
- **Captures:** `@name` - variable name
- **Example:**
  ```javascript
  const x = 5;
  let y = 10;
  var z = 15;
  ```
  Returns: `x`, `y`, `z`

### Find all functions (declaration and expression)

```scheme
(function_declaration) @func
(function_expression) @func
(arrow_function) @func
(method_definition) @func
```

---

## TypeScript

**File extensions:** `.ts`, `.tsx`

### Find function declarations

```scheme
(function_declaration name: (identifier) @name)
```

- **Matches:** Function declarations with types
- **Captures:** `@name` - function name
- **Example:**
  ```typescript
  function hello(name: string): string {
      return `Hello, ${name}`;
  }
  ```
  Returns: `hello`

### Find class declarations

```scheme
(class_declaration name: (type_identifier) @name)
```

- **Matches:** `class` declarations
- **Captures:** `@name` - class name
- **Example:**
  ```typescript
  class Point {
      x: number;
      y: number;
  }
  ```
  Returns: `Point`

### Find interface declarations

```scheme
(interface_declaration name: (type_identifier) @name)
```

- **Matches:** `interface` declarations
- **Captures:** `@name` - interface name
- **Example:**
  ```typescript
  interface Drawable {
      draw(): void;
  }
  ```
  Returns: `Drawable`

### Find type aliases

```scheme
(type_alias_declaration name: (type_identifier) @name)
```

- **Matches:** Type alias declarations
- **Captures:** `@name` - type alias name
- **Example:**
  ```typescript
  type Point = {
      x: number;
      y: number;
  };

  type ID = string | number;
  ```
  Returns: `Point`, `ID`

### Find enum declarations

```scheme
(enum_declaration name: (type_identifier) @name)
```

- **Matches:** `enum` declarations
- **Captures:** `@name` - enum name
- **Example:**
  ```typescript
  enum Color {
      Red,
      Green,
      Blue
  }
  ```
  Returns: `Color`

---

## Language-Specific Gotchas

### Rust
- Use `type_identifier` for struct/enum/trait names
- Use `identifier` for function/variable names
- Impl blocks don't include trait names in the same pattern

### Python
- Decorators can be dotted names (`@module.decorator`)
- Class definitions need to check for inheritance clause
- Lambda functions are `lambda` expressions, not `function_definition`

### C/C++
- Function pointers have complex declarator structure
- Templates in C++ create nested structures
- Preprocessor directives are separate from the grammar tree

### Java
- Annotations can have arguments
- Generic types use `type_arguments` in the tree
- Method declarations include throws clause

### JavaScript/TypeScript
- Arrow functions are different from function declarations
- Method definitions in classes use `method_definition`
- TypeScript uses `type_identifier` for class/interface names

---

## Common Query Patterns

### Find all definitions (functions, classes, etc.)

This pattern varies by language but typically involves combining multiple patterns:

**Rust:**
```scheme
(function_item) @def
(struct_item) @def
(enum_item) @def
(trait_item) @def
(impl_item) @def
```

**Python:**
```scheme
(function_definition) @def
(class_definition) @def
```

**JavaScript:**
```scheme
(function_declaration) @def
(class_declaration) @def
```

### Find function calls

**Rust:**
```scheme
(call_expression function: (identifier) @name)
```

**Python:**
```scheme
(call function: (identifier) @name)
```

**JavaScript:**
```scheme
(call_expression function: (identifier) @name)
```

### Find comments

Note: Comments are not always included in the syntax tree by default.

```scheme
(comment) @comment
```

### Find string literals

```scheme
(string_literal) @string
```

---

## Testing Queries

The best way to test queries is using the test fixtures in `tests/language_fixtures.rs`. Each language module contains working examples that demonstrate:

1. How to construct queries for that language
2. What patterns match specific constructs
3. How to extract captured values
4. How position tracking works

Run the tests with:
```bash
cargo test language_fixtures
```

For specific languages:
```bash
cargo test rust_tests
cargo test python_tests
cargo test javascript_tests
```

---

## Additional Resources

- [Tree-sitter query documentation](https://tree-sitter.github.io/tree-sitter/using-parsers#query-syntax)
- [Tree-sitter language grammars](https://tree-sitter.github.io/tree-sitter/)
- [Node type reference](https://tree-sitter.github.io/tree-sitter/creating-parsers#node-seedocs)

For more examples, see the test fixtures in `tests/language_fixtures.rs`.
