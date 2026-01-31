#!/bin/bash

# Test script for Python interpreter

echo "================================"
echo "Python Interpreter in Rust - Tests"
echo "================================"
echo ""

# Check if cargo is available
if ! command -v cargo &> /dev/null; then
    echo "Error: Rust/Cargo not found. Please install Rust first:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo "  rustup default stable"
    exit 1
fi

# Build the project
echo "Building the interpreter..."
cargo build --release

if [ $? -ne 0 ]; then
    echo "Build failed!"
    exit 1
fi

echo "Build successful!"
echo ""

# Run example files
echo "Running example Python scripts:"
echo "================================"

for file in examples/*.py; do
    if [ -f "$file" ]; then
        echo ""
        echo ">>> Running: $file"
        echo "---"
        cargo run --release --quiet "$file"
        echo ""
    fi
done

echo "================================"
echo "All tests completed!"
echo ""
echo "To start REPL mode, run:"
echo "  cargo run --release"
echo ""
echo "To run a specific file:"
echo "  cargo run --release examples/fibonacci.py"
