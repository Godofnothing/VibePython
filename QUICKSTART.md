# Quick Start Guide

## Getting Started in 3 Steps

### Step 1: Install Rust (if not already installed)

```bash
# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Configure current shell
source $HOME/.cargo/env

# Set stable as default
rustup default stable
```

### Step 2: Build the Interpreter

```bash
cd PythonInterpreterInRust
cargo build --release
```

The compiled binary will be at: `target/release/pyrust`

### Step 3: Run Python Code!

#### Option A: REPL Mode (Interactive)

```bash
cargo run --release
```

Try some Python code:
```python
>>> x = 10
>>> y = 20
>>> print(x + y)
30
>>> def hello(name):
...     return "Hello, " + name
... 
>>> hello("World")
Hello, World
>>> exit()
```

#### Option B: Run a Python File

```bash
cargo run --release examples/test.py
```

Or use the binary directly:
```bash
./target/release/pyrust examples/test.py
```

## Quick Examples

### Example 1: Variables and Arithmetic

```python
x = 10
y = 20
z = x + y
print("Result:", z)
```

Save as `test.py` and run:
```bash
cargo run --release test.py
```

### Example 2: Functions

```python
def factorial(n):
    if n <= 1:
        return 1
    return n * factorial(n - 1)

print(factorial(5))  # Output: 120
```

### Example 3: Loops

```python
for i in range(5):
    print(i)

numbers = [1, 2, 3, 4, 5]
for num in numbers:
    print(num * 2)
```

### Example 4: Lambda Functions

```python
double = lambda x: x * 2
triple = lambda x: x * 3

print(double(5))   # Output: 10
print(triple(5))   # Output: 15
```

## Available Built-in Functions

- `print(...)` - Print to console
- `len(obj)` - Get length
- `range(start, stop, step)` - Generate numbers
- `int(x)`, `float(x)`, `str(x)`, `bool(x)` - Type conversions
- `type(x)` - Get type
- `abs(x)` - Absolute value
- `min(...)`, `max(...)`, `sum(...)` - Math operations

## Run All Examples

```bash
# Make test script executable
chmod +x test.sh

# Run all examples
./test.sh
```

Or manually:
```bash
cargo run --release examples/variables.py
cargo run --release examples/functions.py
cargo run --release examples/loops.py
cargo run --release examples/conditionals.py
cargo run --release examples/fibonacci.py
cargo run --release examples/advanced.py
cargo run --release examples/test.py
```

## Troubleshooting

### Rust not found?
Install Rust first: https://rustup.rs/

### Build fails?
Make sure you have the latest stable Rust:
```bash
rustup update stable
rustup default stable
```

### Certificate errors?
If you're behind a proxy or firewall, you may need to configure your network settings.

## Next Steps

1. Read the full [README.md](README.md) for detailed documentation
2. Explore the `examples/` directory
3. Try writing your own Python scripts
4. Check out the source code in `src/` to learn how it works

## Project Structure

```
PythonInterpreterInRust/
├── src/
│   ├── main.rs       # Entry point, REPL
│   ├── lexer.rs      # Tokenizer
│   ├── parser.rs     # AST Parser
│   └── evaluator.rs  # Interpreter
├── examples/         # Example Python scripts
├── Cargo.toml       # Rust configuration
└── README.md        # Full documentation
```

## Features Implemented

✅ Variables and assignments  
✅ Arithmetic operations (+, -, *, /, //, %, **)  
✅ Comparison operators (==, !=, <, >, <=, >=)  
✅ Logical operators (and, or, not)  
✅ If/elif/else statements  
✅ While loops  
✅ For loops  
✅ Functions with recursion  
✅ Lambda expressions  
✅ Lists and dictionaries  
✅ String operations  
✅ Built-in functions  
✅ Comments  
✅ REPL mode  

## Have Fun!

Try implementing classic algorithms:
- Fibonacci sequence
- Factorial calculator
- Prime number checker
- Sorting algorithms
- String manipulations

Happy coding! 🦀🐍
