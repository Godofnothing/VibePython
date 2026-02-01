use crate::lexer::Token;
use crate::parser::{Statement, Expression};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum Object {
    Integer(i64),
    Boolean(bool),
    Null,
    ReturnValue(Box<Object>),
    Error(String),
    Function(Vec<String>, Statement, Environment),
    Builtin(String), // Store name of builtin
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Object::Integer(val) => write!(f, "{}", val),
            Object::Boolean(val) => write!(f, "{}", val),
            Object::Null => write!(f, "null"),
            Object::ReturnValue(val) => write!(f, "{}", val),
            Object::Error(msg) => write!(f, "ERROR: {}", msg),
            Object::Function(params, _, _) => write!(f, "fn({}) {{ ... }}", params.join(", ")),
            Object::Builtin(name) => write!(f, "builtin function {}", name),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Environment {
    store: HashMap<String, Object>,
    outer: Option<Box<Environment>>,
}

impl Environment {
    pub fn new() -> Environment {
        let mut env = Environment {
            store: HashMap::new(),
            outer: None,
        };
        env.set("exit".to_string(), Object::Builtin("exit".to_string()));
        env
    }

    pub fn new_enclosed(outer: Environment) -> Environment {
        Environment {
            store: HashMap::new(),
            outer: Some(Box::new(outer)),
        }
    }

    pub fn get(&self, name: &str) -> Option<Object> {
        match self.store.get(name) {
            Some(obj) => Some(obj.clone()),
            None => match &self.outer {
                Some(outer) => outer.get(name),
                None => None,
            },
        }
    }

    pub fn set(&mut self, name: String, val: Object) -> Object {
        self.store.insert(name, val.clone());
        val
    }
}

pub fn eval(node: &Statement, env: &mut Environment) -> Object {
    match node {
        Statement::Expression(expr) => eval_expression(expr, env),
        Statement::Return(expr) => {
            let val = eval_expression(expr, env);
            if is_error(&val) { val } else { Object::ReturnValue(Box::new(val)) }
        },
        Statement::Assign(name, expr) => {
            let val = eval_expression(expr, env);
            if is_error(&val) { return val; }
            env.set(name.clone(), val)
        },
        Statement::Block(statements) => eval_block_statement(statements, env),
    }
}

fn eval_block_statement(statements: &Vec<Statement>, env: &mut Environment) -> Object {
    let mut result = Object::Null;
    for stmt in statements {
        result = eval(stmt, env);
        if let Object::ReturnValue(_) = result {
            return result;
        }
        if let Object::Error(_) = result {
            return result;
        }
    }
    result
}

fn eval_expression(node: &Expression, env: &mut Environment) -> Object {
    match node {
        Expression::Integer(val) => Object::Integer(*val),
        Expression::Boolean(val) => Object::Boolean(*val),
        Expression::Prefix(op, right) => {
            let right_val = eval_expression(right, env);
            if is_error(&right_val) { return right_val; }
            eval_prefix_expression(op, right_val)
        },
        Expression::Infix(left, op, right) => {
            let left_val = eval_expression(left, env);
            if is_error(&left_val) { return left_val; }
            let right_val = eval_expression(right, env);
            if is_error(&right_val) { return right_val; }
            eval_infix_expression(op, left_val, right_val)
        },
        Expression::Identifier(name) => eval_identifier(name, env),
        Expression::If(condition, consequence, alternative) => {
            eval_if_expression(condition, consequence, alternative, env)
        },
        Expression::Function(params, body) => {
            Object::Function(params.clone(), *body.clone(), env.clone())
        },
        Expression::Call(function, args) => {
            let func = eval_expression(function, env);
            if is_error(&func) { return func; }
            let args = eval_expressions(args, env);
            if args.len() == 1 && is_error(&args[0]) {
                return args[0].clone();
            }
            apply_function(func, args)
        }
    }
}

fn eval_expressions(exps: &Vec<Expression>, env: &mut Environment) -> Vec<Object> {
    let mut result = Vec::new();
    for e in exps {
        let val = eval_expression(e, env);
        if is_error(&val) {
            return vec![val];
        }
        result.push(val);
    }
    result
}

fn apply_function(func: Object, args: Vec<Object>) -> Object {
    match func {
        Object::Function(params, body, env) => {
            let mut extended_env = Environment::new_enclosed(env);
            for (i, param) in params.iter().enumerate() {
                extended_env.set(param.clone(), args.get(i).unwrap_or(&Object::Null).clone());
            }
            let evaluated = eval(&body, &mut extended_env);
            unwrap_return_value(evaluated)
        },
        Object::Builtin(name) => {
            if name == "exit" {
                std::process::exit(0);
            }
            Object::Error(format!("unknown builtin function: {}", name))
        },
        _ => Object::Error(format!("not a function: {}", func)),
    }
}

fn unwrap_return_value(obj: Object) -> Object {
    if let Object::ReturnValue(val) = obj {
        *val
    } else {
        obj
    }
}

fn eval_if_expression(condition: &Expression, consequence: &Statement, alternative: &Option<Box<Statement>>, env: &mut Environment) -> Object {
    let condition_val = eval_expression(condition, env);
    if is_error(&condition_val) { return condition_val; }

    if is_truthy(&condition_val) {
        eval(consequence, env)
    } else if let Some(alt) = alternative {
        eval(alt, env)
    } else {
        Object::Null
    }
}

fn is_truthy(obj: &Object) -> bool {
    match obj {
        Object::Null => false,
        Object::Boolean(true) => true,
        Object::Boolean(false) => false,
        _ => true,
    }
}

fn eval_prefix_expression(op: &Token, right: Object) -> Object {
    match op {
        Token::Bang => eval_bang_operator_expression(right),
        Token::Minus => eval_minus_prefix_operator_expression(right),
        _ => Object::Error(format!("unknown operator: {:?}{:?}", op, right)),
    }
}

fn eval_bang_operator_expression(right: Object) -> Object {
    match right {
        Object::Boolean(true) => Object::Boolean(false),
        Object::Boolean(false) => Object::Boolean(true),
        Object::Null => Object::Boolean(true),
        _ => Object::Boolean(false),
    }
}

fn eval_minus_prefix_operator_expression(right: Object) -> Object {
    match right {
        Object::Integer(val) => Object::Integer(-val),
        _ => Object::Error(format!("unknown operator: -{:?}", right)),
    }
}

fn eval_infix_expression(op: &Token, left: Object, right: Object) -> Object {
    match (left, right) {
        (Object::Integer(left_val), Object::Integer(right_val)) => {
            eval_integer_infix_expression(op, left_val, right_val)
        },
        (Object::Boolean(left_val), Object::Boolean(right_val)) => {
             eval_boolean_infix_expression(op, left_val, right_val)
        }
        (l, r) => Object::Error(format!("type mismatch: {:?} {:?} {:?}", l, op, r)),
    }
}

fn eval_integer_infix_expression(op: &Token, left: i64, right: i64) -> Object {
    match op {
        Token::Plus => Object::Integer(left + right),
        Token::Minus => Object::Integer(left - right),
        Token::Asterisk => Object::Integer(left * right),
        Token::Slash => Object::Integer(left / right),
        Token::LT => Object::Boolean(left < right),
        Token::GT => Object::Boolean(left > right),
        Token::EQ => Object::Boolean(left == right),
        Token::NotEq => Object::Boolean(left != right),
        _ => Object::Error(format!("unknown operator: integer {:?} integer", op)),
    }
}

fn eval_boolean_infix_expression(op: &Token, left: bool, right: bool) -> Object {
    match op {
        Token::EQ => Object::Boolean(left == right),
        Token::NotEq => Object::Boolean(left != right),
        _ => Object::Error(format!("unknown operator: boolean {:?} boolean", op)),
    }
}

fn eval_identifier(name: &str, env: &Environment) -> Object {
    match env.get(name) {
        Some(val) => val.clone(),
        None => Object::Error(format!("identifier not found: {}", name)),
    }
}

fn is_error(obj: &Object) -> bool {
    match obj {
        Object::Error(_) => true,
        _ => false,
    }
}
