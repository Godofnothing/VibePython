use crate::parser::{BinaryOperator, Expr, Program, Stmt, UnaryOperator};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone)]
pub enum Value {
    Integer(i64),
    Float(f64),
    String(String),
    Bool(bool),
    None,
    List(Vec<Value>),
    Dict(HashMap<String, Value>),
    Function {
        params: Vec<String>,
        body: Vec<Stmt>,
        closure: HashMap<String, Value>,
    },
    Lambda {
        params: Vec<String>,
        body: Box<Expr>,
        closure: HashMap<String, Value>,
    },
    BuiltinFunction(fn(&[Value]) -> Result<Value, String>),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Integer(n) => write!(f, "{}", n),
            Value::Float(fl) => write!(f, "{}", fl),
            Value::String(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", if *b { "True" } else { "False" }),
            Value::None => write!(f, "None"),
            Value::List(items) => {
                write!(f, "[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, "]")
            }
            Value::Dict(map) => {
                write!(f, "{{")?;
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "'{}': {}", k, v)?;
                }
                write!(f, "}}")
            }
            Value::Function { .. } => write!(f, "<function>"),
            Value::Lambda { .. } => write!(f, "<lambda>"),
            Value::BuiltinFunction(_) => write!(f, "<built-in function>"),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Integer(a), Value::Integer(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Integer(a), Value::Float(b)) => *a as f64 == *b,
            (Value::Float(a), Value::Integer(b)) => *a == *b as f64,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::None, Value::None) => true,
            (Value::List(a), Value::List(b)) => a == b,
            _ => false,
        }
    }
}

impl Value {
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::None => false,
            Value::Integer(n) => *n != 0,
            Value::Float(f) => *f != 0.0,
            Value::String(s) => !s.is_empty(),
            Value::List(l) => !l.is_empty(),
            Value::Dict(d) => !d.is_empty(),
            _ => true,
        }
    }
    
    pub fn to_integer(&self) -> Result<i64, String> {
        match self {
            Value::Integer(n) => Ok(*n),
            Value::Float(f) => Ok(*f as i64),
            Value::Bool(b) => Ok(if *b { 1 } else { 0 }),
            _ => Err(format!("Cannot convert {} to integer", self)),
        }
    }
    
    pub fn to_float(&self) -> Result<f64, String> {
        match self {
            Value::Integer(n) => Ok(*n as f64),
            Value::Float(f) => Ok(*f),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            _ => Err(format!("Cannot convert {} to float", self)),
        }
    }
}

#[derive(Clone)]
pub struct Environment {
    scopes: Vec<HashMap<String, Value>>,
}

impl Environment {
    pub fn new() -> Self {
        let mut env = Environment {
            scopes: vec![HashMap::new()],
        };
        
        // Add built-in functions
        env.define("print".to_string(), Value::BuiltinFunction(builtin_print));
        env.define("len".to_string(), Value::BuiltinFunction(builtin_len));
        env.define("range".to_string(), Value::BuiltinFunction(builtin_range));
        env.define("int".to_string(), Value::BuiltinFunction(builtin_int));
        env.define("float".to_string(), Value::BuiltinFunction(builtin_float));
        env.define("str".to_string(), Value::BuiltinFunction(builtin_str));
        env.define("bool".to_string(), Value::BuiltinFunction(builtin_bool));
        env.define("type".to_string(), Value::BuiltinFunction(builtin_type));
        env.define("abs".to_string(), Value::BuiltinFunction(builtin_abs));
        env.define("min".to_string(), Value::BuiltinFunction(builtin_min));
        env.define("max".to_string(), Value::BuiltinFunction(builtin_max));
        env.define("sum".to_string(), Value::BuiltinFunction(builtin_sum));
        
        env
    }
    
    pub fn define(&mut self, name: String, value: Value) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        }
    }
    
    pub fn get(&self, name: &str) -> Option<Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(name) {
                return Some(value.clone());
            }
        }
        None
    }
    
    pub fn set(&mut self, name: &str, value: Value) -> Result<(), String> {
        for scope in self.scopes.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), value);
                return Ok(());
            }
        }
        // If not found in any scope, define in current scope
        self.define(name.to_string(), value);
        Ok(())
    }
    
    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }
    
    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }
    
    pub fn get_all(&self) -> HashMap<String, Value> {
        let mut result = HashMap::new();
        for scope in &self.scopes {
            for (k, v) in scope {
                result.insert(k.clone(), v.clone());
            }
        }
        result
    }
}

#[derive(Debug)]
pub enum ControlFlow {
    None,
    Return(Value),
    Break,
    Continue,
}

pub fn eval_program(program: &Program, env: &mut Environment) -> Result<Option<Value>, String> {
    let mut last_value = None;
    
    for stmt in program {
        match eval_statement(stmt, env)? {
            ControlFlow::Return(val) => return Ok(Some(val)),
            ControlFlow::Break | ControlFlow::Continue => {
                return Err("Break/Continue outside loop".to_string());
            }
            ControlFlow::None => {}
        }
        
        // In REPL mode, capture expression results
        if let Stmt::Expression(expr) = stmt {
            last_value = Some(eval_expression(expr, env)?);
        }
    }
    
    Ok(last_value)
}

pub fn eval_statement(stmt: &Stmt, env: &mut Environment) -> Result<ControlFlow, String> {
    match stmt {
        Stmt::Expression(expr) => {
            eval_expression(expr, env)?;
            Ok(ControlFlow::None)
        }
        Stmt::Assignment { target, value } => {
            let val = eval_expression(value, env)?;
            env.set(target, val)?;
            Ok(ControlFlow::None)
        }
        Stmt::If {
            condition,
            then_block,
            elif_blocks,
            else_block,
        } => {
            let cond_val = eval_expression(condition, env)?;
            
            if cond_val.is_truthy() {
                for stmt in then_block {
                    let flow = eval_statement(stmt, env)?;
                    if !matches!(flow, ControlFlow::None) {
                        return Ok(flow);
                    }
                }
            } else {
                let mut executed = false;
                
                for (elif_cond, elif_body) in elif_blocks {
                    let elif_val = eval_expression(elif_cond, env)?;
                    if elif_val.is_truthy() {
                        for stmt in elif_body {
                            let flow = eval_statement(stmt, env)?;
                            if !matches!(flow, ControlFlow::None) {
                                return Ok(flow);
                            }
                        }
                        executed = true;
                        break;
                    }
                }
                
                if !executed {
                    if let Some(else_body) = else_block {
                        for stmt in else_body {
                            let flow = eval_statement(stmt, env)?;
                            if !matches!(flow, ControlFlow::None) {
                                return Ok(flow);
                            }
                        }
                    }
                }
            }
            
            Ok(ControlFlow::None)
        }
        Stmt::While { condition, body } => {
            loop {
                let cond_val = eval_expression(condition, env)?;
                if !cond_val.is_truthy() {
                    break;
                }
                
                for stmt in body {
                    match eval_statement(stmt, env)? {
                        ControlFlow::Break => return Ok(ControlFlow::None),
                        ControlFlow::Continue => break,
                        ControlFlow::Return(val) => return Ok(ControlFlow::Return(val)),
                        ControlFlow::None => {}
                    }
                }
            }
            
            Ok(ControlFlow::None)
        }
        Stmt::For { var, iter, body } => {
            let iter_val = eval_expression(iter, env)?;
            
            let items = match iter_val {
                Value::List(items) => items,
                Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
                _ => return Err("For loop requires iterable".to_string()),
            };
            
            for item in items {
                env.set(var, item)?;
                
                for stmt in body {
                    match eval_statement(stmt, env)? {
                        ControlFlow::Break => return Ok(ControlFlow::None),
                        ControlFlow::Continue => break,
                        ControlFlow::Return(val) => return Ok(ControlFlow::Return(val)),
                        ControlFlow::None => {}
                    }
                }
            }
            
            Ok(ControlFlow::None)
        }
        Stmt::FunctionDef { name, params, body } => {
            let func = Value::Function {
                params: params.clone(),
                body: body.clone(),
                closure: env.get_all(),
            };
            env.define(name.clone(), func);
            Ok(ControlFlow::None)
        }
        Stmt::Return(expr) => {
            let val = if let Some(e) = expr {
                eval_expression(e, env)?
            } else {
                Value::None
            };
            Ok(ControlFlow::Return(val))
        }
        Stmt::Break => Ok(ControlFlow::Break),
        Stmt::Continue => Ok(ControlFlow::Continue),
        Stmt::Pass => Ok(ControlFlow::None),
    }
}

pub fn eval_expression(expr: &Expr, env: &mut Environment) -> Result<Value, String> {
    match expr {
        Expr::Integer(n) => Ok(Value::Integer(*n)),
        Expr::Float(f) => Ok(Value::Float(*f)),
        Expr::String(s) => Ok(Value::String(s.clone())),
        Expr::Bool(b) => Ok(Value::Bool(*b)),
        Expr::None => Ok(Value::None),
        Expr::Identifier(name) => {
            env.get(name)
                .ok_or_else(|| format!("Undefined variable: {}", name))
        }
        Expr::BinaryOp { left, op, right } => {
            let left_val = eval_expression(left, env)?;
            let right_val = eval_expression(right, env)?;
            eval_binary_op(&left_val, op, &right_val)
        }
        Expr::UnaryOp { op, operand } => {
            let val = eval_expression(operand, env)?;
            eval_unary_op(op, &val)
        }
        Expr::Call { func, args } => {
            let func_val = eval_expression(func, env)?;
            let arg_vals: Result<Vec<_>, _> = args.iter().map(|a| eval_expression(a, env)).collect();
            let arg_vals = arg_vals?;
            
            match func_val {
                Value::BuiltinFunction(f) => f(&arg_vals),
                Value::Function { params, body, closure } => {
                    if params.len() != arg_vals.len() {
                        return Err(format!(
                            "Function expects {} arguments, got {}",
                            params.len(),
                            arg_vals.len()
                        ));
                    }
                    
                    env.push_scope();
                    
                    // Restore closure
                    for (k, v) in closure {
                        env.define(k, v);
                    }
                    
                    // Bind parameters
                    for (param, arg) in params.iter().zip(arg_vals.iter()) {
                        env.define(param.clone(), arg.clone());
                    }
                    
                    let mut result = Value::None;
                    for stmt in &body {
                        match eval_statement(stmt, env)? {
                            ControlFlow::Return(val) => {
                                result = val;
                                break;
                            }
                            ControlFlow::Break | ControlFlow::Continue => {
                                env.pop_scope();
                                return Err("Break/Continue outside loop".to_string());
                            }
                            ControlFlow::None => {}
                        }
                    }
                    
                    env.pop_scope();
                    Ok(result)
                }
                Value::Lambda { params, body, closure } => {
                    if params.len() != arg_vals.len() {
                        return Err(format!(
                            "Lambda expects {} arguments, got {}",
                            params.len(),
                            arg_vals.len()
                        ));
                    }
                    
                    env.push_scope();
                    
                    // Restore closure
                    for (k, v) in closure {
                        env.define(k, v);
                    }
                    
                    // Bind parameters
                    for (param, arg) in params.iter().zip(arg_vals.iter()) {
                        env.define(param.clone(), arg.clone());
                    }
                    
                    let result = eval_expression(&body, env)?;
                    env.pop_scope();
                    Ok(result)
                }
                _ => Err(format!("Cannot call non-function: {}", func_val)),
            }
        }
        Expr::List(elements) => {
            let values: Result<Vec<_>, _> = elements.iter().map(|e| eval_expression(e, env)).collect();
            Ok(Value::List(values?))
        }
        Expr::Dict(pairs) => {
            let mut map = HashMap::new();
            for (key_expr, val_expr) in pairs {
                let key = eval_expression(key_expr, env)?;
                let key_str = match key {
                    Value::String(s) => s,
                    Value::Integer(n) => n.to_string(),
                    _ => return Err("Dictionary keys must be strings or integers".to_string()),
                };
                let val = eval_expression(val_expr, env)?;
                map.insert(key_str, val);
            }
            Ok(Value::Dict(map))
        }
        Expr::Index { object, index } => {
            let obj_val = eval_expression(object, env)?;
            let idx_val = eval_expression(index, env)?;
            
            match (obj_val, idx_val) {
                (Value::List(items), Value::Integer(idx)) => {
                    let idx = if idx < 0 {
                        (items.len() as i64 + idx) as usize
                    } else {
                        idx as usize
                    };
                    
                    items.get(idx)
                        .cloned()
                        .ok_or_else(|| "Index out of range".to_string())
                }
                (Value::String(s), Value::Integer(idx)) => {
                    let chars: Vec<char> = s.chars().collect();
                    let idx = if idx < 0 {
                        (chars.len() as i64 + idx) as usize
                    } else {
                        idx as usize
                    };
                    
                    chars.get(idx)
                        .map(|c| Value::String(c.to_string()))
                        .ok_or_else(|| "Index out of range".to_string())
                }
                (Value::Dict(map), Value::String(key)) => {
                    map.get(&key)
                        .cloned()
                        .ok_or_else(|| format!("Key not found: {}", key))
                }
                _ => Err("Invalid index operation".to_string()),
            }
        }
        Expr::Attribute { object, attr } => {
            let _obj_val = eval_expression(object, env)?;
            Err(format!("Attribute access not yet implemented: {}", attr))
        }
        Expr::Lambda { params, body } => {
            Ok(Value::Lambda {
                params: params.clone(),
                body: body.clone(),
                closure: env.get_all(),
            })
        }
    }
}

fn eval_binary_op(left: &Value, op: &BinaryOperator, right: &Value) -> Result<Value, String> {
    match op {
        BinaryOperator::Add => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a + b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(*a as f64 + b)),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a + *b as f64)),
            (Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
            (Value::List(a), Value::List(b)) => {
                let mut result = a.clone();
                result.extend(b.clone());
                Ok(Value::List(result))
            }
            _ => Err(format!("Cannot add {:?} and {:?}", left, right)),
        },
        BinaryOperator::Subtract => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a - b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(*a as f64 - b)),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a - *b as f64)),
            _ => Err("Invalid operands for subtraction".to_string()),
        },
        BinaryOperator::Multiply => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a * b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(*a as f64 * b)),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a * *b as f64)),
            (Value::String(s), Value::Integer(n)) | (Value::Integer(n), Value::String(s)) => {
                Ok(Value::String(s.repeat(*n as usize)))
            }
            (Value::List(l), Value::Integer(n)) | (Value::Integer(n), Value::List(l)) => {
                let mut result = Vec::new();
                for _ in 0..*n {
                    result.extend(l.clone());
                }
                Ok(Value::List(result))
            }
            _ => Err("Invalid operands for multiplication".to_string()),
        },
        BinaryOperator::Divide => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => {
                if *b == 0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(Value::Float(*a as f64 / *b as f64))
                }
            }
            (Value::Float(a), Value::Float(b)) => {
                if *b == 0.0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(Value::Float(a / b))
                }
            }
            (Value::Integer(a), Value::Float(b)) => {
                if *b == 0.0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(Value::Float(*a as f64 / b))
                }
            }
            (Value::Float(a), Value::Integer(b)) => {
                if *b == 0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(Value::Float(a / *b as f64))
                }
            }
            _ => Err("Invalid operands for division".to_string()),
        },
        BinaryOperator::FloorDiv => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => {
                if *b == 0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(Value::Integer(a / b))
                }
            }
            _ => {
                let a = left.to_float()?;
                let b = right.to_float()?;
                if b == 0.0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(Value::Integer((a / b).floor() as i64))
                }
            }
        },
        BinaryOperator::Modulo => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => {
                if *b == 0 {
                    Err("Modulo by zero".to_string())
                } else {
                    Ok(Value::Integer(a % b))
                }
            }
            _ => Err("Invalid operands for modulo".to_string()),
        },
        BinaryOperator::Power => {
            let a = left.to_float()?;
            let b = right.to_float()?;
            Ok(Value::Float(a.powf(b)))
        },
        BinaryOperator::Equal => Ok(Value::Bool(left == right)),
        BinaryOperator::NotEqual => Ok(Value::Bool(left != right)),
        BinaryOperator::Less => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Bool(a < b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a < b)),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Bool((*a as f64) < *b)),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Bool(*a < (*b as f64))),
            (Value::String(a), Value::String(b)) => Ok(Value::Bool(a < b)),
            _ => Err("Invalid operands for comparison".to_string()),
        },
        BinaryOperator::Greater => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Bool(a > b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a > b)),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Bool((*a as f64) > *b)),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Bool(*a > (*b as f64))),
            (Value::String(a), Value::String(b)) => Ok(Value::Bool(a > b)),
            _ => Err("Invalid operands for comparison".to_string()),
        },
        BinaryOperator::LessEqual => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Bool(a <= b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a <= b)),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Bool((*a as f64) <= *b)),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Bool(*a <= (*b as f64))),
            (Value::String(a), Value::String(b)) => Ok(Value::Bool(a <= b)),
            _ => Err("Invalid operands for comparison".to_string()),
        },
        BinaryOperator::GreaterEqual => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Bool(a >= b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a >= b)),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Bool((*a as f64) >= *b)),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Bool(*a >= (*b as f64))),
            (Value::String(a), Value::String(b)) => Ok(Value::Bool(a >= b)),
            _ => Err("Invalid operands for comparison".to_string()),
        },
        BinaryOperator::And => {
            if !left.is_truthy() {
                Ok(left.clone())
            } else {
                Ok(right.clone())
            }
        }
        BinaryOperator::Or => {
            if left.is_truthy() {
                Ok(left.clone())
            } else {
                Ok(right.clone())
            }
        }
        BinaryOperator::Is => {
            let result = match (left, right) {
                (Value::None, Value::None) => true,
                (Value::Bool(a), Value::Bool(b)) => a == b,
                _ => false,
            };
            Ok(Value::Bool(result))
        }
    }
}

fn eval_unary_op(op: &UnaryOperator, operand: &Value) -> Result<Value, String> {
    match op {
        UnaryOperator::Not => Ok(Value::Bool(!operand.is_truthy())),
        UnaryOperator::Minus => match operand {
            Value::Integer(n) => Ok(Value::Integer(-n)),
            Value::Float(f) => Ok(Value::Float(-f)),
            _ => Err("Invalid operand for unary minus".to_string()),
        },
        UnaryOperator::Plus => match operand {
            Value::Integer(n) => Ok(Value::Integer(*n)),
            Value::Float(f) => Ok(Value::Float(*f)),
            _ => Err("Invalid operand for unary plus".to_string()),
        },
    }
}

// Built-in functions

fn builtin_print(args: &[Value]) -> Result<Value, String> {
    for (i, arg) in args.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", arg);
    }
    println!();
    Ok(Value::None)
}

fn builtin_len(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("len() takes exactly 1 argument ({} given)", args.len()));
    }
    
    match &args[0] {
        Value::String(s) => Ok(Value::Integer(s.len() as i64)),
        Value::List(l) => Ok(Value::Integer(l.len() as i64)),
        Value::Dict(d) => Ok(Value::Integer(d.len() as i64)),
        _ => Err("len() argument must be a sequence".to_string()),
    }
}

fn builtin_range(args: &[Value]) -> Result<Value, String> {
    let (start, end, step) = match args.len() {
        1 => {
            let end = args[0].to_integer()?;
            (0, end, 1)
        }
        2 => {
            let start = args[0].to_integer()?;
            let end = args[1].to_integer()?;
            (start, end, 1)
        }
        3 => {
            let start = args[0].to_integer()?;
            let end = args[1].to_integer()?;
            let step = args[2].to_integer()?;
            if step == 0 {
                return Err("range() step argument must not be zero".to_string());
            }
            (start, end, step)
        }
        _ => return Err("range() takes 1 to 3 arguments".to_string()),
    };
    
    let mut result = Vec::new();
    if step > 0 {
        let mut i = start;
        while i < end {
            result.push(Value::Integer(i));
            i += step;
        }
    } else {
        let mut i = start;
        while i > end {
            result.push(Value::Integer(i));
            i += step;
        }
    }
    
    Ok(Value::List(result))
}

fn builtin_int(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() {
        return Ok(Value::Integer(0));
    }
    if args.len() != 1 {
        return Err(format!("int() takes at most 1 argument ({} given)", args.len()));
    }
    
    match &args[0] {
        Value::Integer(n) => Ok(Value::Integer(*n)),
        Value::Float(f) => Ok(Value::Integer(*f as i64)),
        Value::String(s) => s.trim()
            .parse::<i64>()
            .map(Value::Integer)
            .map_err(|_| format!("invalid literal for int(): '{}'", s)),
        Value::Bool(b) => Ok(Value::Integer(if *b { 1 } else { 0 })),
        _ => Err("int() argument must be a string or a number".to_string()),
    }
}

fn builtin_float(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() {
        return Ok(Value::Float(0.0));
    }
    if args.len() != 1 {
        return Err(format!("float() takes at most 1 argument ({} given)", args.len()));
    }
    
    match &args[0] {
        Value::Integer(n) => Ok(Value::Float(*n as f64)),
        Value::Float(f) => Ok(Value::Float(*f)),
        Value::String(s) => s.trim()
            .parse::<f64>()
            .map(Value::Float)
            .map_err(|_| format!("invalid literal for float(): '{}'", s)),
        _ => Err("float() argument must be a string or a number".to_string()),
    }
}

fn builtin_str(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() {
        return Ok(Value::String(String::new()));
    }
    if args.len() != 1 {
        return Err(format!("str() takes at most 1 argument ({} given)", args.len()));
    }
    
    Ok(Value::String(format!("{}", args[0])))
}

fn builtin_bool(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() {
        return Ok(Value::Bool(false));
    }
    if args.len() != 1 {
        return Err(format!("bool() takes at most 1 argument ({} given)", args.len()));
    }
    
    Ok(Value::Bool(args[0].is_truthy()))
}

fn builtin_type(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("type() takes exactly 1 argument ({} given)", args.len()));
    }
    
    let type_name = match &args[0] {
        Value::Integer(_) => "int",
        Value::Float(_) => "float",
        Value::String(_) => "str",
        Value::Bool(_) => "bool",
        Value::None => "NoneType",
        Value::List(_) => "list",
        Value::Dict(_) => "dict",
        Value::Function { .. } => "function",
        Value::Lambda { .. } => "lambda",
        Value::BuiltinFunction(_) => "builtin_function",
    };
    
    Ok(Value::String(format!("<class '{}'>", type_name)))
}

fn builtin_abs(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("abs() takes exactly 1 argument ({} given)", args.len()));
    }
    
    match &args[0] {
        Value::Integer(n) => Ok(Value::Integer(n.abs())),
        Value::Float(f) => Ok(Value::Float(f.abs())),
        _ => Err("abs() argument must be a number".to_string()),
    }
}

fn builtin_min(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() {
        return Err("min() expected at least 1 argument, got 0".to_string());
    }
    
    let items = if args.len() == 1 {
        match &args[0] {
            Value::List(items) => items.clone(),
            _ => return Err("min() argument must be an iterable".to_string()),
        }
    } else {
        args.to_vec()
    };
    
    if items.is_empty() {
        return Err("min() arg is an empty sequence".to_string());
    }
    
    let mut min_val = items[0].clone();
    for item in &items[1..] {
        match (&min_val, item) {
            (Value::Integer(a), Value::Integer(b)) => {
                if b < a {
                    min_val = item.clone();
                }
            }
            (Value::Float(a), Value::Float(b)) => {
                if b < a {
                    min_val = item.clone();
                }
            }
            _ => return Err("min() arguments must be comparable".to_string()),
        }
    }
    
    Ok(min_val)
}

fn builtin_max(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() {
        return Err("max() expected at least 1 argument, got 0".to_string());
    }
    
    let items = if args.len() == 1 {
        match &args[0] {
            Value::List(items) => items.clone(),
            _ => return Err("max() argument must be an iterable".to_string()),
        }
    } else {
        args.to_vec()
    };
    
    if items.is_empty() {
        return Err("max() arg is an empty sequence".to_string());
    }
    
    let mut max_val = items[0].clone();
    for item in &items[1..] {
        match (&max_val, item) {
            (Value::Integer(a), Value::Integer(b)) => {
                if b > a {
                    max_val = item.clone();
                }
            }
            (Value::Float(a), Value::Float(b)) => {
                if b > a {
                    max_val = item.clone();
                }
            }
            _ => return Err("max() arguments must be comparable".to_string()),
        }
    }
    
    Ok(max_val)
}

fn builtin_sum(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() || args.len() > 2 {
        return Err(format!("sum() takes at most 2 arguments ({} given)", args.len()));
    }
    
    let items = match &args[0] {
        Value::List(items) => items,
        _ => return Err("sum() argument must be an iterable".to_string()),
    };
    
    let start = if args.len() == 2 {
        args[1].clone()
    } else {
        Value::Integer(0)
    };
    
    let mut result = start;
    for item in items {
        result = eval_binary_op(&result, &BinaryOperator::Add, item)?;
    }
    
    Ok(result)
}
