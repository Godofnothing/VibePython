#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Integer(i64),
    Float(f64),
    String(String),
    True,
    False,
    None,
    
    // Identifiers and keywords
    Identifier(String),
    
    // Keywords
    Def,
    Return,
    If,
    Elif,
    Else,
    While,
    For,
    In,
    Break,
    Continue,
    Pass,
    And,
    Or,
    Not,
    Is,
    Import,
    From,
    As,
    Class,
    Lambda,
    
    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    DoubleSlash,
    Percent,
    Power,
    
    // Comparison
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    
    // Assignment
    Assign,
    
    // Delimiters
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Comma,
    Colon,
    Semicolon,
    Dot,
    Arrow,
    
    // Special
    Newline,
    Indent,
    Dedent,
    Eof,
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = source.chars().collect();
    let mut pos = 0;
    let mut indent_stack = vec![0];
    let mut at_line_start = true;

    while pos < chars.len() {
        // Handle indentation at start of line
        if at_line_start && pos < chars.len() && chars[pos] != '\n' && chars[pos] != '#' {
            let mut indent_level = 0;
            while pos < chars.len() && (chars[pos] == ' ' || chars[pos] == '\t') {
                if chars[pos] == ' ' {
                    indent_level += 1;
                } else {
                    indent_level += 4; // Tab counts as 4 spaces
                }
                pos += 1;
            }
            
            at_line_start = false;
            
            // Skip empty lines and comments
            if pos >= chars.len() || chars[pos] == '\n' || chars[pos] == '#' {
                if pos < chars.len() && chars[pos] == '#' {
                    // Skip comment
                    while pos < chars.len() && chars[pos] != '\n' {
                        pos += 1;
                    }
                }
                if pos < chars.len() && chars[pos] == '\n' {
                    pos += 1;
                    at_line_start = true;
                }
                continue;
            }
            
            let current_indent = *indent_stack.last().unwrap();
            if indent_level > current_indent {
                indent_stack.push(indent_level);
                tokens.push(Token::Indent);
            } else if indent_level < current_indent {
                while let Some(&stack_level) = indent_stack.last() {
                    if stack_level <= indent_level {
                        break;
                    }
                    indent_stack.pop();
                    tokens.push(Token::Dedent);
                }
                if indent_stack.last() != Some(&indent_level) {
                    return Err(format!("Indentation error at position {}", pos));
                }
            }
        }
        
        if pos >= chars.len() {
            break;
        }
        
        let ch = chars[pos];
        
        // Skip whitespace (except newlines)
        if ch == ' ' || ch == '\t' {
            pos += 1;
            continue;
        }
        
        // Comments
        if ch == '#' {
            while pos < chars.len() && chars[pos] != '\n' {
                pos += 1;
            }
            continue;
        }
        
        // Newlines
        if ch == '\n' {
            // Only add newline if there are tokens and last token isn't already a newline
            if !tokens.is_empty() && !matches!(tokens.last(), Some(Token::Newline) | Some(Token::Indent) | Some(Token::Dedent)) {
                tokens.push(Token::Newline);
            }
            pos += 1;
            at_line_start = true;
            continue;
        }
        
        // Numbers
        if ch.is_ascii_digit() {
            let start = pos;
            let mut is_float = false;
            
            while pos < chars.len() && (chars[pos].is_ascii_digit() || chars[pos] == '.') {
                if chars[pos] == '.' {
                    if is_float {
                        break; // Second dot, not part of number
                    }
                    is_float = true;
                }
                pos += 1;
            }
            
            let num_str: String = chars[start..pos].iter().collect();
            if is_float {
                tokens.push(Token::Float(num_str.parse().unwrap()));
            } else {
                tokens.push(Token::Integer(num_str.parse().unwrap()));
            }
            continue;
        }
        
        // Strings
        if ch == '"' || ch == '\'' {
            let quote = ch;
            pos += 1;
            let mut string_val = String::new();
            
            while pos < chars.len() && chars[pos] != quote {
                if chars[pos] == '\\' && pos + 1 < chars.len() {
                    pos += 1;
                    match chars[pos] {
                        'n' => string_val.push('\n'),
                        't' => string_val.push('\t'),
                        'r' => string_val.push('\r'),
                        '\\' => string_val.push('\\'),
                        '\'' => string_val.push('\''),
                        '"' => string_val.push('"'),
                        _ => {
                            string_val.push('\\');
                            string_val.push(chars[pos]);
                        }
                    }
                } else {
                    string_val.push(chars[pos]);
                }
                pos += 1;
            }
            
            if pos >= chars.len() {
                return Err("Unterminated string".to_string());
            }
            
            pos += 1; // Skip closing quote
            tokens.push(Token::String(string_val));
            continue;
        }
        
        // Identifiers and keywords
        if ch.is_alphabetic() || ch == '_' {
            let start = pos;
            while pos < chars.len() && (chars[pos].is_alphanumeric() || chars[pos] == '_') {
                pos += 1;
            }
            
            let word: String = chars[start..pos].iter().collect();
            let token = match word.as_str() {
                "def" => Token::Def,
                "return" => Token::Return,
                "if" => Token::If,
                "elif" => Token::Elif,
                "else" => Token::Else,
                "while" => Token::While,
                "for" => Token::For,
                "in" => Token::In,
                "break" => Token::Break,
                "continue" => Token::Continue,
                "pass" => Token::Pass,
                "and" => Token::And,
                "or" => Token::Or,
                "not" => Token::Not,
                "is" => Token::Is,
                "True" => Token::True,
                "False" => Token::False,
                "None" => Token::None,
                "import" => Token::Import,
                "from" => Token::From,
                "as" => Token::As,
                "class" => Token::Class,
                "lambda" => Token::Lambda,
                _ => Token::Identifier(word),
            };
            tokens.push(token);
            continue;
        }
        
        // Two-character operators
        if pos + 1 < chars.len() {
            let two_char: String = chars[pos..pos+2].iter().collect();
            let token = match two_char.as_str() {
                "==" => Some(Token::Equal),
                "!=" => Some(Token::NotEqual),
                "<=" => Some(Token::LessEqual),
                ">=" => Some(Token::GreaterEqual),
                "//" => Some(Token::DoubleSlash),
                "**" => Some(Token::Power),
                "->" => Some(Token::Arrow),
                _ => None,
            };
            
            if let Some(tok) = token {
                tokens.push(tok);
                pos += 2;
                continue;
            }
        }
        
        // Single-character operators and delimiters
        let token = match ch {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '%' => Token::Percent,
            '=' => Token::Assign,
            '<' => Token::Less,
            '>' => Token::Greater,
            '(' => Token::LeftParen,
            ')' => Token::RightParen,
            '[' => Token::LeftBracket,
            ']' => Token::RightBracket,
            '{' => Token::LeftBrace,
            '}' => Token::RightBrace,
            ',' => Token::Comma,
            ':' => Token::Colon,
            ';' => Token::Semicolon,
            '.' => Token::Dot,
            _ => return Err(format!("Unexpected character: '{}' at position {}", ch, pos)),
        };
        
        tokens.push(token);
        pos += 1;
    }
    
    // Add dedents for remaining indent levels
    while indent_stack.len() > 1 {
        indent_stack.pop();
        tokens.push(Token::Dedent);
    }
    
    // Ensure there's a newline before EOF if needed
    if !tokens.is_empty() && !matches!(tokens.last(), Some(Token::Newline) | Some(Token::Dedent)) {
        tokens.push(Token::Newline);
    }
    
    tokens.push(Token::Eof);
    Ok(tokens)
}
