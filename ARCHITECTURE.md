# Python Interpreter Architecture Diagram

## Data Flow Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                         INPUT: Python Source Code                    │
│                                                                      │
│  Example:                                                           │
│    def factorial(n):                                                │
│        if n <= 1:                                                   │
│            return 1                                                 │
│        return n * factorial(n - 1)                                  │
│                                                                      │
│    print(factorial(5))                                              │
└─────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────┐
│                         LEXER (lexer.rs)                            │
│                         ~322 lines                                  │
│                                                                      │
│  Tokenization Process:                                              │
│  • Scans character by character                                     │
│  • Handles indentation (INDENT/DEDENT)                              │
│  • Recognizes keywords, operators, literals                         │
│  • Processes strings with escapes                                   │
│  • Tracks line/column positions                                     │
│                                                                      │
│  Output: Token Stream                                               │
└─────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────┐
│                      TOKEN STREAM                                   │
│                                                                      │
│  [Def, Identifier("factorial"), LeftParen, Identifier("n"),         │
│   RightParen, Colon, Newline, Indent, If, Identifier("n"),         │
│   LessEqual, Integer(1), Colon, Newline, Indent, Return,           │
│   Integer(1), Newline, Dedent, Return, Identifier("n"), Star, ... ]│
└─────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────┐
│                       PARSER (parser.rs)                            │
│                        ~649 lines                                   │
│                                                                      │
│  Parsing Process:                                                   │
│  • Recursive descent parsing                                        │
│  • Operator precedence handling                                     │
│  • Builds Abstract Syntax Tree (AST)                                │
│  • Validates syntax                                                 │
│  • Creates structured representation                                │
│                                                                      │
│  Output: AST (Abstract Syntax Tree)                                 │
└─────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────┐
│                    ABSTRACT SYNTAX TREE (AST)                       │
│                                                                      │
│  Program:                                                           │
│    FunctionDef {                                                    │
│      name: "factorial",                                             │
│      params: ["n"],                                                 │
│      body: [                                                        │
│        If {                                                         │
│          condition: BinaryOp(Identifier("n"), LessEqual, Int(1)),  │
│          then_block: [Return(Some(Integer(1)))],                   │
│          else_block: Some([                                         │
│            Return(BinaryOp(                                         │
│              Identifier("n"),                                       │
│              Multiply,                                              │
│              Call(Identifier("factorial"), [                        │
│                BinaryOp(Identifier("n"), Subtract, Int(1))         │
│              ])                                                     │
│            ))                                                       │
│          ])                                                         │
│        }                                                            │
│      ]                                                              │
│    },                                                               │
│    Expression(Call(Identifier("print"), [                          │
│      Call(Identifier("factorial"), [Integer(5)])                   │
│    ]))                                                              │
└─────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────┐
│                     EVALUATOR (evaluator.rs)                        │
│                        ~938 lines                                   │
│                                                                      │
│  Evaluation Process:                                                │
│  • Tree-walk interpretation                                         │
│  • Environment/scope management                                     │
│  • Value computation                                                │
│  • Function call handling                                           │
│  • Control flow execution                                           │
│                                                                      │
│  Components:                                                        │
│  ┌──────────────────────────────────────────────┐                  │
│  │  Environment (Variable Scopes)               │                  │
│  │  • Stack of scopes                           │                  │
│  │  • Variable lookup/storage                   │                  │
│  │  • Closure capture                           │                  │
│  └──────────────────────────────────────────────┘                  │
│                                                                      │
│  ┌──────────────────────────────────────────────┐                  │
│  │  Value Types                                 │                  │
│  │  • Integer, Float, String, Bool, None        │                  │
│  │  • List, Dict                                │                  │
│  │  • Function, Lambda, BuiltinFunction         │                  │
│  └──────────────────────────────────────────────┘                  │
│                                                                      │
│  ┌──────────────────────────────────────────────┐                  │
│  │  Built-in Functions (12)                     │                  │
│  │  print, len, range, int, float, str, bool,   │                  │
│  │  type, abs, min, max, sum                    │                  │
│  └──────────────────────────────────────────────┘                  │
└─────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────┐
│                           OUTPUT                                    │
│                                                                      │
│  120                                                                │
│                                                                      │
│  (factorial(5) = 5 * 4 * 3 * 2 * 1 = 120)                          │
└─────────────────────────────────────────────────────────────────────┘
```

## Component Interaction

```
┌──────────┐
│   REPL   │ ◄────────────────────────────┐
│  main.rs │                               │
│ 103 lines│                               │
└────┬─────┘                               │
     │                                     │
     │ 1. Read input                       │
     │                                     │
     ▼                                     │
┌──────────┐                               │
│  LEXER   │                               │
│ lexer.rs │                               │
│ 322 lines│                               │
└────┬─────┘                               │
     │                                     │
     │ 2. Tokenize                         │
     │    [Token, Token, ...]              │
     ▼                                     │
┌──────────┐                               │
│  PARSER  │                               │
│parser.rs │                               │
│ 649 lines│                               │
└────┬─────┘                               │
     │                                     │
     │ 3. Parse                            │
     │    Program (Vec<Stmt>)              │
     ▼                                     │
┌──────────┐                               │
│EVALUATOR │                               │
│eval*.rs  │                               │
│ 938 lines│                               │
└────┬─────┘                               │
     │                                     │
     │ 4. Execute                          │
     │    Result<Value>                    │
     │                                     │
     └─────────────────────────────────────┘
        5. Display result / error
```

## Lexer Token Flow

```
Source: "x = 10 + 20"
        ↓
┌───────────────────┐
│  Character Stream │
│  ['x', ' ', '=',  │
│   ' ', '1', '0',  │
│   ' ', '+', ' ',  │
│   '2', '0']       │
└────────┬──────────┘
         ↓
┌───────────────────┐
│  Lexer Processing │
│  • Skip spaces    │
│  • Group digits   │
│  • Recognize ops  │
└────────┬──────────┘
         ↓
┌───────────────────┐
│   Token Stream    │
│  [Identifier("x"),│
│   Assign,         │
│   Integer(10),    │
│   Plus,           │
│   Integer(20),    │
│   Newline,        │
│   Eof]            │
└───────────────────┘
```

## Parser AST Construction

```
Tokens: [Identifier("x"), Assign, Integer(10), Plus, Integer(20)]
                           ↓
                  ┌────────────────┐
                  │  parse_stmt()  │
                  └────────┬───────┘
                           ↓
              Is it assignment? YES
                           ↓
           ┌───────────────────────────┐
           │   parse_assignment()      │
           │   target = "x"            │
           │   value = parse_expr()    │
           └───────────┬───────────────┘
                       ↓
           ┌───────────────────────────┐
           │   parse_expression()      │
           │   (handles operator prec) │
           └───────────┬───────────────┘
                       ↓
           ┌───────────────────────────┐
           │   parse_addition()        │
           └───────────┬───────────────┘
                       ↓
        ┌──────────────────────────────┐
        │  Left: Integer(10)           │
        │  Op: Plus                    │
        │  Right: Integer(20)          │
        └──────────────┬───────────────┘
                       ↓
           ┌───────────────────────────┐
           │  AST Node:                │
           │  Assignment {             │
           │    target: "x",           │
           │    value: BinaryOp {      │
           │      left: Integer(10),   │
           │      op: Add,             │
           │      right: Integer(20)   │
           │    }                      │
           │  }                        │
           └───────────────────────────┘
```

## Evaluator Execution

```
AST: Assignment { target: "x", value: BinaryOp { ... } }
                         ↓
        ┌────────────────────────────┐
        │  eval_statement()          │
        └────────────┬───────────────┘
                     ↓
        Pattern match: Assignment
                     ↓
        ┌────────────────────────────┐
        │  1. Eval value expression  │
        │     eval_expression()      │
        └────────────┬───────────────┘
                     ↓
        ┌────────────────────────────┐
        │  2. Pattern match: BinaryOp│
        │     eval_binary_op()       │
        └────────────┬───────────────┘
                     ↓
        ┌────────────────────────────┐
        │  3. Eval left: Integer(10) │
        │     → Value::Integer(10)   │
        └────────────┬───────────────┘
                     ↓
        ┌────────────────────────────┐
        │  4. Eval right: Integer(20)│
        │     → Value::Integer(20)   │
        └────────────┬───────────────┘
                     ↓
        ┌────────────────────────────┐
        │  5. Apply Add operator     │
        │     10 + 20 = 30           │
        │     → Value::Integer(30)   │
        └────────────┬───────────────┘
                     ↓
        ┌────────────────────────────┐
        │  6. Store in environment   │
        │     env.set("x", Int(30))  │
        └────────────────────────────┘
```

## Environment Scope Management

```
┌─────────────────────────────────────┐
│  Global Scope (Level 0)             │
│  ┌─────────────────────────────┐   │
│  │ Variables:                  │   │
│  │ • print: BuiltinFunction    │   │
│  │ • len: BuiltinFunction      │   │
│  │ • range: BuiltinFunction    │   │
│  │ • factorial: Function       │   │
│  │ • x: Integer(30)            │   │
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
         │
         │ Function call: factorial(5)
         ▼
┌─────────────────────────────────────┐
│  Function Scope (Level 1)           │
│  ┌─────────────────────────────┐   │
│  │ Variables:                  │   │
│  │ • n: Integer(5)             │   │
│  │                             │   │
│  │ Closure captures:           │   │
│  │ • factorial (from parent)   │   │
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
         │
         │ Recursive call: factorial(4)
         ▼
┌─────────────────────────────────────┐
│  Function Scope (Level 2)           │
│  ┌─────────────────────────────┐   │
│  │ Variables:                  │   │
│  │ • n: Integer(4)             │   │
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
         │
         │ ... continues recursively
         ▼
```

## Operator Precedence Hierarchy

```
                    OR (lowest)
                     ↓
                    AND
                     ↓
                    NOT
                     ↓
        COMPARISON (==, !=, <, >, <=, >=, is)
                     ↓
              ADDITION (+, -)
                     ↓
        MULTIPLICATION (*, /, //, %)
                     ↓
            POWER (**) [right-assoc]
                     ↓
            UNARY (+, -, not)
                     ↓
        POSTFIX (call, index, attribute)
                     ↓
            PRIMARY (highest)
        (literals, identifiers, parentheses)
```

## Complete Example: Recursive Fibonacci

```
┌──────────────────────────────────────┐
│ Source Code:                         │
│                                      │
│ def fib(n):                          │
│     if n <= 1:                       │
│         return n                     │
│     return fib(n-1) + fib(n-2)       │
│                                      │
│ print(fib(5))                        │
└──────────────────────────────────────┘
            ↓
┌──────────────────────────────────────┐
│ Lexer: ~60 tokens                    │
│ [Def, Identifier, LeftParen, ...]    │
└──────────────────────────────────────┘
            ↓
┌──────────────────────────────────────┐
│ Parser: AST with 2 statements        │
│ 1. FunctionDef (fib)                 │
│ 2. Expression (print call)           │
└──────────────────────────────────────┘
            ↓
┌──────────────────────────────────────┐
│ Evaluator:                           │
│ 1. Define fib in environment         │
│ 2. Call print(fib(5))                │
│    → Call fib(5)                     │
│       → Call fib(4) + fib(3)         │
│          → ... (recursive tree)      │
│    → Returns 5                       │
│ 3. Print "5"                         │
└──────────────────────────────────────┘
            ↓
┌──────────────────────────────────────┐
│ Output: 5                            │
└──────────────────────────────────────┘
```

## Module Dependencies

```
main.rs
 ├── lexer.rs       (tokenization)
 ├── parser.rs      (AST construction)
 └── evaluator.rs   (execution)
      └── parser.rs (AST types)
```

## Error Flow

```
┌─────────────┐
│  Input      │
└──────┬──────┘
       │
       ▼
┌─────────────┐     Error?    ┌──────────────┐
│   Lexer     │────────────────▶ Lexer Error  │
└──────┬──────┘                └──────────────┘
       │
       ▼
┌─────────────┐     Error?    ┌──────────────┐
│   Parser    │────────────────▶ Parser Error │
└──────┬──────┘                └──────────────┘
       │
       ▼
┌─────────────┐     Error?    ┌──────────────┐
│  Evaluator  │────────────────▶ Runtime Error│
└──────┬──────┘                └──────────────┘
       │
       ▼
┌─────────────┐
│   Success   │
└─────────────┘
```

## Summary Statistics

- **Total Lines**: 2,012 lines of Rust
- **Modules**: 4 (main, lexer, parser, evaluator)
- **Token Types**: 30+
- **AST Node Types**: 21 (11 expr + 10 stmt)
- **Value Types**: 9
- **Built-in Functions**: 12
- **Example Scripts**: 7
- **Documentation**: 995 lines (3 files)
