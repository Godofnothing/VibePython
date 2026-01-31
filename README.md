# Python Interpreter in Rust

A fully functional Python interpreter written in Rust, featuring a lexer, parser, and evaluator that can execute Python code with support for core language features.

## Features

### ✅ Implemented Features

#### Data Types
- **Integers**: `42`, `-10`
- **Floats**: `3.14`, `-2.5`
- **Strings**: `"hello"`, `'world'`
- **Booleans**: `True`, `False`
- **None**: `None`
- **Lists**: `[1, 2, 3]`, `["a", "b", "c"]`
- **Dictionaries**: `{"key": "value", "age": 30}`

#### Operators
- **Arithmetic**: `+`, `-`, `*`, `/`, `//`, `%`, `**`
- **Comparison**: `==`, `!=`, `<`, `>`, `<=`, `>=`
- **Logical**: `and`, `or`, `not`
- **Identity**: `is`

#### Control Flow
- **If/Elif/Else statements**
  ```python
  if x > 0:
      print("positive")
  elif x < 0:
      print("negative")
  else:
      print("zero")
  ```

- **While loops**
  ```python
  while count > 0:
      print(count)
      count = count - 1
  ```

- **For loops**
  ```python
  for i in range(10):
      print(i)
  
  for item in [1, 2, 3]:
      print(item)
  ```

- **Break and Continue**
- **Pass statement**

#### Functions
- **Function definitions**
  ```python
  def greet(name):
      return "Hello, " + name
  ```

- **Recursive functions**
  ```python
  def factorial(n):
      if n <= 1:
          return 1
      return n * factorial(n - 1)
  ```

- **Lambda expressions**
  ```python
  double = lambda x: x * 2
  ```

- **Closures and nested scopes**

#### Built-in Functions
- `print(*args)` - Print values to stdout
- `len(obj)` - Get length of string, list, or dict
- `range(start, stop, step)` - Generate range of numbers
- `int(x)` - Convert to integer
- `float(x)` - Convert to float
- `str(x)` - Convert to string
- `bool(x)` - Convert to boolean
- `type(x)` - Get type of value
- `abs(x)` - Absolute value
- `min(*args)` - Minimum value
- `max(*args)` - Maximum value
- `sum(iterable)` - Sum of values

#### Other Features
- **List indexing and slicing**: `list[0]`, `list[-1]`
- **String indexing**: `string[0]`
- **Dictionary access**: `dict["key"]`
- **List concatenation**: `[1, 2] + [3, 4]`
- **String concatenation**: `"hello" + " world"`
- **Repetition**: `"=" * 20`, `[1, 2] * 3`
- **Comments**: `# This is a comment`
- **REPL mode**: Interactive Python shell
- **File execution**: Run Python scripts from files

## Installation

### Prerequisites
- Rust toolchain (1.70 or later)
- Cargo (comes with Rust)

### Setup Rust
If you don't have Rust installed:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Set default toolchain
rustup default stable
```

### Build the Interpreter

```bash
# Clone or navigate to the project directory
cd PythonInterpreterInRust

# Build the project
cargo build --release

# The binary will be at target/release/python_interpreter_in_rust
```

## Usage

### REPL Mode (Interactive Shell)

```bash
cargo run
```

Or run the compiled binary:

```bash
./target/release/python_interpreter_in_rust
```

Example REPL session:

```python
>>> x = 10
>>> y = 20
>>> print(x + y)
30
>>> def factorial(n):
...     if n <= 1:
...         return 1
...     return n * factorial(n - 1)
... 
>>> factorial(5)
120
>>> exit()
```

### Running Python Files

```bash
cargo run examples/fibonacci.py
```

Or with the compiled binary:

```bash
./target/release/python_interpreter_in_rust examples/fibonacci.py
```

## Examples

The `examples/` directory contains several Python scripts demonstrating the interpreter's capabilities:

### 1. Variables and Basic Operations (`variables.py`)
```bash
cargo run examples/variables.py
```

Demonstrates:
- Variable assignment
- Arithmetic operations
- String operations
- List operations
- Boolean operations

### 2. Control Flow (`conditionals.py`)
```bash
cargo run examples/conditionals.py
```

Demonstrates:
- If/elif/else statements
- Nested conditions
- Logical operators (and, or, not)

### 3. Loops (`loops.py`)
```bash
cargo run examples/loops.py
```

Demonstrates:
- While loops
- For loops with range
- For loops with lists
- Nested loops

### 4. Functions (`functions.py`)
```bash
cargo run examples/functions.py
```

Demonstrates:
- Function definitions
- Recursive functions
- Lambda expressions
- Higher-order functions

### 5. Fibonacci Sequence (`fibonacci.py`)
```bash
cargo run examples/fibonacci.py
```

Demonstrates:
- Recursive algorithm
- Function calls in loops

### 6. Advanced Features (`advanced.py`)
```bash
cargo run examples/advanced.py
```

Demonstrates:
- Dictionary operations
- Nested data structures
- Built-in functions
- Type checking

## Architecture

The interpreter consists of three main components:

### 1. Lexer (`src/lexer.rs`)
- Tokenizes Python source code
- Handles indentation (INDENT/DEDENT tokens)
- Recognizes keywords, operators, literals
- Supports comments and string escaping

### 2. Parser (`src/parser.rs`)
- Builds Abstract Syntax Tree (AST) from tokens
- Implements operator precedence
- Supports Python's grammar including:
  - Expressions (binary/unary operations)
  - Statements (assignments, control flow)
  - Function definitions
  - Lambda expressions

### 3. Evaluator (`src/evaluator.rs`)
- Executes the AST
- Manages variable scopes and environments
- Implements built-in functions
- Handles control flow (return, break, continue)
- Supports closures and recursion

## Project Structure

```
PythonInterpreterInRust/
├── Cargo.toml              # Rust project configuration
├── README.md               # This file
├── src/
│   ├── main.rs            # Entry point, REPL, file execution
│   ├── lexer.rs           # Tokenizer
│   ├── parser.rs          # AST builder
│   └── evaluator.rs       # Interpreter/Evaluator
└── examples/              # Example Python scripts
    ├── variables.py       # Variable operations
    ├── conditionals.py    # If/elif/else statements
    ├── loops.py           # While and for loops
    ├── functions.py       # Function definitions
    ├── fibonacci.py       # Recursive Fibonacci
    └── advanced.py        # Advanced features
```

## Limitations

This interpreter is designed for educational purposes and has some limitations compared to CPython:

- No class definitions (yet)
- No import system
- No exception handling (try/except)
- No generators or decorators
- No list comprehensions (can be simulated with loops)
- Limited standard library (only basic built-ins)
- No file I/O operations
- No async/await
- Simplified type system

## Testing

Run the example scripts to test the interpreter:

```bash
# Run all examples
for file in examples/*.py; do
    echo "Running $file..."
    cargo run "$file"
    echo "---"
done
```

## Development

### Adding New Features

1. **New tokens**: Add to `Token` enum in `lexer.rs`
2. **New syntax**: Extend parser in `parser.rs`
3. **New operations**: Add to evaluator in `evaluator.rs`
4. **New built-ins**: Add function to `evaluator.rs` and register in `Environment::new()`

### Building for Development

```bash
# Build with debug info
cargo build

# Run with debug output
RUST_LOG=debug cargo run

# Run tests (when added)
cargo test
```

### Building for Production

```bash
# Build optimized binary
cargo build --release

# The binary will be smaller and faster
ls -lh target/release/python_interpreter_in_rust
```

## Contributing

Contributions are welcome! Some ideas for improvements:

- Add more built-in functions
- Implement classes and objects
- Add exception handling
- Improve error messages
- Add more operators
- Implement list comprehensions
- Add file I/O support
- Create a comprehensive test suite

## License

This project is created for educational purposes.

## Acknowledgments

This interpreter demonstrates:
- Lexical analysis and tokenization
- Recursive descent parsing
- Tree-walk interpretation
- Environment-based variable scoping
- Closure implementation

Perfect for learning about:
- Programming language implementation
- Compiler/interpreter design
- Abstract Syntax Trees
- Rust programming
