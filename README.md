# Python Interpreter in Rust

This is a simple Python interpreter written in Rust. It supports basic arithmetic, variables, boolean logic, functions, and control flow.

## Features

- Integers & Booleans
- Arithmetic operators (+, -, *, /)
- Comparison operators (<, >, ==, !=)
- Variable bindings (x = 5;)
- Return statements
- **If/Else expressions**
- **Functions** (closures)
- **Built-in functions** (exit)
- REPL (Read-Eval-Print Loop)

## Usage

To run the interpreter, use `cargo run`:

```bash
cargo run
```

This will start the REPL. You can type in commands like:

```python
>> x = 10;
>> y = 20;
>> x + y
30
>> if (x < y) { true } else { false }
true
>> add = def(a, b) { return a + b; };
>> add(x, y)
30
>> exit()
```

## Structure

- `src/lexer.rs`: Tokenizes the input.
- `src/parser.rs`: Parses tokens into an AST.
- `src/evaluator.rs`: Evaluates the AST.
- `src/main.rs`: Entry point and REPL.
