use crate::lexer::Token;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Integer(i64),
    Float(f64),
    String(String),
    Bool(bool),
    None,
    Identifier(String),
    BinaryOp {
        left: Box<Expr>,
        op: BinaryOperator,
        right: Box<Expr>,
    },
    UnaryOp {
        op: UnaryOperator,
        operand: Box<Expr>,
    },
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
    },
    List(Vec<Expr>),
    Dict(Vec<(Expr, Expr)>),
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    Attribute {
        object: Box<Expr>,
        attr: String,
    },
    Lambda {
        params: Vec<String>,
        body: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    FloorDiv,
    Modulo,
    Power,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    And,
    Or,
    Is,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOperator {
    Not,
    Minus,
    Plus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expression(Expr),
    Assignment {
        target: String,
        value: Expr,
    },
    If {
        condition: Expr,
        then_block: Vec<Stmt>,
        elif_blocks: Vec<(Expr, Vec<Stmt>)>,
        else_block: Option<Vec<Stmt>>,
    },
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        iter: Expr,
        body: Vec<Stmt>,
    },
    FunctionDef {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    Return(Option<Expr>),
    Break,
    Continue,
    Pass,
}

pub type Program = Vec<Stmt>;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }
    
    fn current(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }
    
    fn peek(&self, offset: usize) -> &Token {
        self.tokens.get(self.pos + offset).unwrap_or(&Token::Eof)
    }
    
    fn advance(&mut self) -> Token {
        let token = self.current().clone();
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        token
    }
    
    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if self.current() == &expected {
            self.advance();
            Ok(())
        } else {
            Err(format!("Expected {:?}, found {:?}", expected, self.current()))
        }
    }
    
    fn skip_newlines(&mut self) {
        while matches!(self.current(), Token::Newline) {
            self.advance();
        }
    }
    
    fn parse_program(&mut self) -> Result<Program, String> {
        let mut statements = Vec::new();
        
        self.skip_newlines();
        
        while !matches!(self.current(), Token::Eof) {
            statements.push(self.parse_statement()?);
            self.skip_newlines();
        }
        
        Ok(statements)
    }
    
    fn parse_statement(&mut self) -> Result<Stmt, String> {
        match self.current() {
            Token::Def => self.parse_function_def(),
            Token::If => self.parse_if_statement(),
            Token::While => self.parse_while_statement(),
            Token::For => self.parse_for_statement(),
            Token::Return => self.parse_return_statement(),
            Token::Break => {
                self.advance();
                self.skip_newlines();
                Ok(Stmt::Break)
            }
            Token::Continue => {
                self.advance();
                self.skip_newlines();
                Ok(Stmt::Continue)
            }
            Token::Pass => {
                self.advance();
                self.skip_newlines();
                Ok(Stmt::Pass)
            }
            Token::Identifier(_) => {
                // Could be assignment or expression
                if matches!(self.peek(1), Token::Assign) {
                    self.parse_assignment()
                } else {
                    let expr = self.parse_expression()?;
                    self.skip_newlines();
                    Ok(Stmt::Expression(expr))
                }
            }
            _ => {
                let expr = self.parse_expression()?;
                self.skip_newlines();
                Ok(Stmt::Expression(expr))
            }
        }
    }
    
    fn parse_assignment(&mut self) -> Result<Stmt, String> {
        let target = match self.advance() {
            Token::Identifier(name) => name,
            _ => return Err("Expected identifier in assignment".to_string()),
        };
        
        self.expect(Token::Assign)?;
        let value = self.parse_expression()?;
        self.skip_newlines();
        
        Ok(Stmt::Assignment { target, value })
    }
    
    fn parse_function_def(&mut self) -> Result<Stmt, String> {
        self.expect(Token::Def)?;
        
        let name = match self.advance() {
            Token::Identifier(n) => n,
            _ => return Err("Expected function name".to_string()),
        };
        
        self.expect(Token::LeftParen)?;
        
        let mut params = Vec::new();
        while !matches!(self.current(), Token::RightParen) {
            match self.advance() {
                Token::Identifier(param) => params.push(param),
                _ => return Err("Expected parameter name".to_string()),
            }
            
            if matches!(self.current(), Token::Comma) {
                self.advance();
            }
        }
        
        self.expect(Token::RightParen)?;
        self.expect(Token::Colon)?;
        self.skip_newlines();
        
        let body = self.parse_block()?;
        
        Ok(Stmt::FunctionDef { name, params, body })
    }
    
    fn parse_if_statement(&mut self) -> Result<Stmt, String> {
        self.expect(Token::If)?;
        
        let condition = self.parse_expression()?;
        self.expect(Token::Colon)?;
        self.skip_newlines();
        
        let then_block = self.parse_block()?;
        
        let mut elif_blocks = Vec::new();
        while matches!(self.current(), Token::Elif) {
            self.advance();
            let elif_condition = self.parse_expression()?;
            self.expect(Token::Colon)?;
            self.skip_newlines();
            let elif_body = self.parse_block()?;
            elif_blocks.push((elif_condition, elif_body));
        }
        
        let else_block = if matches!(self.current(), Token::Else) {
            self.advance();
            self.expect(Token::Colon)?;
            self.skip_newlines();
            Some(self.parse_block()?)
        } else {
            None
        };
        
        Ok(Stmt::If {
            condition,
            then_block,
            elif_blocks,
            else_block,
        })
    }
    
    fn parse_while_statement(&mut self) -> Result<Stmt, String> {
        self.expect(Token::While)?;
        
        let condition = self.parse_expression()?;
        self.expect(Token::Colon)?;
        self.skip_newlines();
        
        let body = self.parse_block()?;
        
        Ok(Stmt::While { condition, body })
    }
    
    fn parse_for_statement(&mut self) -> Result<Stmt, String> {
        self.expect(Token::For)?;
        
        let var = match self.advance() {
            Token::Identifier(name) => name,
            _ => return Err("Expected variable name in for loop".to_string()),
        };
        
        self.expect(Token::In)?;
        let iter = self.parse_expression()?;
        self.expect(Token::Colon)?;
        self.skip_newlines();
        
        let body = self.parse_block()?;
        
        Ok(Stmt::For { var, iter, body })
    }
    
    fn parse_return_statement(&mut self) -> Result<Stmt, String> {
        self.expect(Token::Return)?;
        
        if matches!(self.current(), Token::Newline | Token::Eof) {
            self.skip_newlines();
            Ok(Stmt::Return(None))
        } else {
            let value = self.parse_expression()?;
            self.skip_newlines();
            Ok(Stmt::Return(Some(value)))
        }
    }
    
    fn parse_block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(Token::Indent)?;
        
        let mut statements = Vec::new();
        
        while !matches!(self.current(), Token::Dedent | Token::Eof) {
            statements.push(self.parse_statement()?);
            self.skip_newlines();
        }
        
        if matches!(self.current(), Token::Dedent) {
            self.advance();
        }
        
        Ok(statements)
    }
    
    fn parse_expression(&mut self) -> Result<Expr, String> {
        self.parse_or()
    }
    
    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        
        while matches!(self.current(), Token::Or) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: BinaryOperator::Or,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_not()?;
        
        while matches!(self.current(), Token::And) {
            self.advance();
            let right = self.parse_not()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: BinaryOperator::And,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_not(&mut self) -> Result<Expr, String> {
        if matches!(self.current(), Token::Not) {
            self.advance();
            let operand = self.parse_not()?;
            Ok(Expr::UnaryOp {
                op: UnaryOperator::Not,
                operand: Box::new(operand),
            })
        } else {
            self.parse_comparison()
        }
    }
    
    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_addition()?;
        
        loop {
            let op = match self.current() {
                Token::Equal => BinaryOperator::Equal,
                Token::NotEqual => BinaryOperator::NotEqual,
                Token::Less => BinaryOperator::Less,
                Token::Greater => BinaryOperator::Greater,
                Token::LessEqual => BinaryOperator::LessEqual,
                Token::GreaterEqual => BinaryOperator::GreaterEqual,
                Token::Is => BinaryOperator::Is,
                _ => break,
            };
            
            self.advance();
            let right = self.parse_addition()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_addition(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_multiplication()?;
        
        loop {
            let op = match self.current() {
                Token::Plus => BinaryOperator::Add,
                Token::Minus => BinaryOperator::Subtract,
                _ => break,
            };
            
            self.advance();
            let right = self.parse_multiplication()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_multiplication(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_power()?;
        
        loop {
            let op = match self.current() {
                Token::Star => BinaryOperator::Multiply,
                Token::Slash => BinaryOperator::Divide,
                Token::DoubleSlash => BinaryOperator::FloorDiv,
                Token::Percent => BinaryOperator::Modulo,
                _ => break,
            };
            
            self.advance();
            let right = self.parse_power()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_power(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        
        if matches!(self.current(), Token::Power) {
            self.advance();
            let right = self.parse_power()?; // Right associative
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: BinaryOperator::Power,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.current() {
            Token::Minus => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::UnaryOp {
                    op: UnaryOperator::Minus,
                    operand: Box::new(operand),
                })
            }
            Token::Plus => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::UnaryOp {
                    op: UnaryOperator::Plus,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_postfix(),
        }
    }
    
    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        
        loop {
            match self.current() {
                Token::LeftParen => {
                    self.advance();
                    let mut args = Vec::new();
                    
                    while !matches!(self.current(), Token::RightParen) {
                        args.push(self.parse_expression()?);
                        
                        if matches!(self.current(), Token::Comma) {
                            self.advance();
                        }
                    }
                    
                    self.expect(Token::RightParen)?;
                    expr = Expr::Call {
                        func: Box::new(expr),
                        args,
                    };
                }
                Token::LeftBracket => {
                    self.advance();
                    let index = self.parse_expression()?;
                    self.expect(Token::RightBracket)?;
                    expr = Expr::Index {
                        object: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                Token::Dot => {
                    self.advance();
                    let attr = match self.advance() {
                        Token::Identifier(name) => name,
                        _ => return Err("Expected attribute name after '.'".to_string()),
                    };
                    expr = Expr::Attribute {
                        object: Box::new(expr),
                        attr,
                    };
                }
                _ => break,
            }
        }
        
        Ok(expr)
    }
    
    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.current().clone() {
            Token::Integer(n) => {
                self.advance();
                Ok(Expr::Integer(n))
            }
            Token::Float(f) => {
                self.advance();
                Ok(Expr::Float(f))
            }
            Token::String(s) => {
                self.advance();
                Ok(Expr::String(s))
            }
            Token::True => {
                self.advance();
                Ok(Expr::Bool(true))
            }
            Token::False => {
                self.advance();
                Ok(Expr::Bool(false))
            }
            Token::None => {
                self.advance();
                Ok(Expr::None)
            }
            Token::Identifier(name) => {
                self.advance();
                Ok(Expr::Identifier(name))
            }
            Token::LeftParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect(Token::RightParen)?;
                Ok(expr)
            }
            Token::LeftBracket => {
                self.advance();
                let mut elements = Vec::new();
                
                while !matches!(self.current(), Token::RightBracket) {
                    elements.push(self.parse_expression()?);
                    
                    if matches!(self.current(), Token::Comma) {
                        self.advance();
                    }
                }
                
                self.expect(Token::RightBracket)?;
                Ok(Expr::List(elements))
            }
            Token::LeftBrace => {
                self.advance();
                let mut pairs = Vec::new();
                
                while !matches!(self.current(), Token::RightBrace) {
                    let key = self.parse_expression()?;
                    self.expect(Token::Colon)?;
                    let value = self.parse_expression()?;
                    pairs.push((key, value));
                    
                    if matches!(self.current(), Token::Comma) {
                        self.advance();
                    }
                }
                
                self.expect(Token::RightBrace)?;
                Ok(Expr::Dict(pairs))
            }
            Token::Lambda => {
                self.advance();
                let mut params = Vec::new();
                
                // Parse parameters
                while !matches!(self.current(), Token::Colon) {
                    match self.advance() {
                        Token::Identifier(param) => params.push(param),
                        _ => return Err("Expected parameter name in lambda".to_string()),
                    }
                    
                    if matches!(self.current(), Token::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                
                self.expect(Token::Colon)?;
                let body = self.parse_expression()?;
                
                Ok(Expr::Lambda {
                    params,
                    body: Box::new(body),
                })
            }
            _ => Err(format!("Unexpected token in expression: {:?}", self.current())),
        }
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<Program, String> {
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}
