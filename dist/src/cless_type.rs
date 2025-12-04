/// Type des opérateurs unaire
#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    /// négation booléenne
    Not,
    /// moins unaire (i.e., -x)
    MinusM,
    /// déréference (i.e., *x)
    Deref,
}
impl UnaryOp {
    pub fn to_c(&self) -> &'static str {
        match self {
            UnaryOp::Not => "!",
            UnaryOp::MinusM => "-",
            UnaryOp::Deref => "*",
        }
    }
}

/// Type des opérateurs binaires
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    /// Multiplication (i.e., *)
    Mult,
    /// Addition (i.e., +)
    Add,
    /// Division (i.e., /)
    Div,
    /// Soustraction (i.e., -)
    Sub,
    /// Modulo (i.e., %)
    Mod,
    /// ET booléen (i.e., &&)
    And,
    /// OU booléen (i.e., ||)
    Or,
    /// Egalité (i.e., ==)
    Eq,
    /// Inegalité (i.e., !=)
    Neq,
    /// Plus petit ou égale (i.e., <=)
    Le,
    /// Strictement plus petit (i.e., <)
    Lt,
    /// Gestion des tableaux
    Index,
    /// Assigne une valeur à une reference (i.e., &x = y)
    SetReference,
}
impl BinaryOp {
    pub fn to_c(&self) -> &'static str {
        match self {
            BinaryOp::Mult => "*",
            BinaryOp::Add => "+",
            BinaryOp::Div => "/",
            BinaryOp::Sub => "-",
            BinaryOp::Mod => "%",
            BinaryOp::And => "&&",
            BinaryOp::Or => "||",
            BinaryOp::Eq => "==",
            BinaryOp::Neq => "!=",
            BinaryOp::Le => "<=",
            BinaryOp::Lt => "<",
            BinaryOp::Index => "",
            BinaryOp::SetReference => "=",
        }
    }
}

/// C expressions
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    /// nom d'une variable
    Var(String),
    /// entier littéral, i.e. constante
    IntegerLiteral(i32),
    /// assigement de variable (i.e., Set("x", e) -> x = e;)
    Set(String, Box<Expression>),
    /// appel de fonction (i.e., Call("f", [e1, e2, ...]) -> f(e1, e2, ...))
    Call(String, Vec<Expression>),
    /// application d'opérateur unaire
    UnaryOp(UnaryOp, Box<Expression>),
    /// application d'opérateur binaire
    BinaryOp(Box<Expression>, BinaryOp, Box<Expression>),
    /// séquence d'expression (i.e., Seq([e1, e2, ...]) -> e1; e2; ...)
    Seq(Vec<Expression>),
    /// string littéral i.e. chaine de caractères constante
    StringLiteral(String),
    /// Assigement de tableau (i.e., SetArray("x", i, e) -> x\[i\] = e;)
    SetArray(String, Box<Expression>, Box<Expression>),
    /// prendre une reference (i.e., &x)
    Ref(String),
}
impl Expression {
    pub fn to_c(&self) -> String {
        match self {
            Expression::Var(name) => name.clone(),
            Expression::IntegerLiteral(n) => n.to_string(),
            Expression::Set(name, expr) => format!("{} = {}", name, expr.to_c()),
            Expression::Call(func, args) => {
                let args_str = args.iter().map(|a| a.to_c()).collect::<Vec<_>>().join(", ");
                format!("{}({})", func, args_str)
            }
            Expression::UnaryOp(op, expr) => format!("({}{})", op.to_c(), expr.to_c()),
            Expression::BinaryOp(left, op, right) => match op {
                BinaryOp::Index => format!("{}[{}]", left.to_c(), right.to_c()),
                BinaryOp::SetReference => format!("(*{}={})", left.to_c(), right.to_c()),
                _ => format!("{}{}{}", left.to_c(), op.to_c(), right.to_c()),
            },
            Expression::Seq(exprs) => {
                let exprs_str = exprs
                    .iter()
                    .map(|e| e.to_c())
                    .collect::<Vec<_>>()
                    .join(";\n");
                format!("{};\n", exprs_str)
            }
            Expression::StringLiteral(s) => format!("\"{}\"", s),
            Expression::SetArray(name, index, expr) => {
                format!("{}[{}]={};", name, index.to_c(), expr.to_c())
            }
            Expression::Ref(name) => format!("&{}", name),
        }
    }

    pub fn apply<F>(&self, f: &F) -> Expression where F: Fn(&Expression) -> Option<Expression>, {
        match f(self) {
            Option::Some (e) => {e},
            Option::None => {
                match self {
                    Expression::Var(name) => {Expression::Var(name.clone())},
                    Expression::BinaryOp(e1,bop,e2) => {
                        Expression::BinaryOp(Box::new(e1.apply(f)),bop.clone(),Box::new(e2.apply(f)))
                    },
                    Expression::UnaryOp(mop,e) => {
                        Expression::UnaryOp(mop.clone(),Box::new(e.apply(f)))
                    },
                    Expression::Set(s,e) => {
                        Expression::Set(s.clone(),Box::new(e.apply(f)))
                    }, 
                    Expression::Seq(el) => {
                        let el2 = el.iter().map(|e| e.apply(f)).collect::<Vec<_>>();
                        Expression::Seq(el2)
                    },
                    Expression::IntegerLiteral(i) => { Expression::IntegerLiteral(i.clone())},
                    Expression::StringLiteral(s) => { Expression::StringLiteral(s.clone())},
                    Expression::Ref(x) => {Expression::Ref(x.clone())}, 
                    Expression::SetArray(s,i,e) => {
                        Expression::SetArray(s.clone(),Box::new(i.apply(f)),Box::new(e.apply(f)))
                    },
                    Expression::Call(funname, el) => {
                        let el2 = el.iter().map(|e| e.apply(f)).collect::<Vec<_>>();
                        Expression::Call(funname.clone(),el2)
                    },
                }
            }
        }
    }
}

/// C statements
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    /// bloc: liste de déclaration de variable locale et liste de statement
    CompoundStmt(Vec<String>, Vec<Statement>),
    /// une expression
    Expr(Expression),
    /// bloc if-then-else: IfStmt(e, s1, s2) -> if(e) { s1 } else { s2 }
    IfStmt(Expression, Box<Statement>, Box<Statement>),
    /// bloc while: WhileStmt(e, s) -> while(e) { s }
    WhileStmt(Expression, Box<Statement>),
    /// retour d'une fonction
    ReturnStmt(Option<Expression>),
}

impl Statement {
    fn to_c_curly(&self, indent: usize) -> String {
        let indent_str = "\t".repeat(indent);
        match self {
            Statement::CompoundStmt(_, _) => self.to_c(indent),
            _ => {
                format!(
                    "{}{{\n{}{}}}\n",
                    indent_str,
                    self.to_c(indent + 1),
                    indent_str
                )
            }
        }
    }

    pub fn to_c(&self, indent: usize) -> String {
        let indent_str = "\t".repeat(indent);
        match self {
            Statement::CompoundStmt(decls, stmts) => {
                let decls_str = decls
                    .iter()
                    .map(|d| format!("{}int {};", "\t".repeat(indent + 1), d))
                    .collect::<Vec<_>>()
                    .join("\n");
                if !decls.is_empty() {
                    let _ = format!(";\n");
                };
                let stmts_str = stmts
                    .iter()
                    .map(|s| s.to_c(indent + 1))
                    .collect::<Vec<_>>()
                    .join("");

                format!(
                    "{}{{\n{}{}{}}}\n",
                    indent_str, decls_str, stmts_str, indent_str
                )
            }
            Statement::Expr(expr) => format!("{}{};\n", indent_str, expr.to_c()),
            Statement::IfStmt(cond, then_stmt, else_stmt) => {
                let then_str = then_stmt.to_c_curly(indent + 1);
                let else_str = else_stmt.to_c_curly(indent + 1);
                format!(
                    "{}if ({})\n{}{}else\n{}",
                    indent_str,
                    cond.to_c(),
                    then_str,
                    indent_str,
                    else_str
                )
            }
            Statement::WhileStmt(cond, stmt) => {
                let body = stmt.to_c(indent + 1);
                format!("{}while ({})\n{}", indent_str, cond.to_c(), body,)
            }
            Statement::ReturnStmt(expr) => match expr {
                Some(e) => format!("{}return {};\n", indent_str, e.to_c()),
                None => format!("{}return;\n", indent_str),
            },
        }
    }
    pub fn apply<F,G>(&self, f: &F, g: &G) -> Statement where F: Fn(&Expression) -> Option<Expression>,
    G: Fn(&Statement) -> Option<Statement>, {
        match g(self) {
            Option::Some (e) => {e},
            Option::None => {
                match self {
                    Statement::CompoundStmt(dl,sl)=>{
                        let sl2 = sl.iter().map(|e| e.apply(f,g)).collect::<Vec<_>>();
                        let dl2 = dl.iter().map(|d| d.clone()).collect::<Vec<_>>();
                        Statement::CompoundStmt(dl2,sl2)                        
                    },
                    Statement::Expr(e) => { 
                        Statement::Expr(e.apply(f))
                    },
                    Statement::ReturnStmt(e) => {
                        match e {
                            Option::None => {Statement::ReturnStmt(None)},
                            Option::Some(es) => {Statement::ReturnStmt(Some(es.apply(f)))}
                        } 
                    },
                    Statement::IfStmt(e,s1,s2) => {
                        Statement::IfStmt(e.apply(f),Box::new(s1.apply(f,g)),Box::new(s2.apply(f,g)))
                    }
                    Statement::WhileStmt(e,s1) => {
                        Statement::WhileStmt(e.apply(f),Box::new(s1.apply(f,g)))
                    }
                }
            
        }
    }
    }
}

/// Declaration types
#[derive(Debug, Clone, PartialEq)]
pub enum Declaration {
    /// définition de variable global
    VarDecl(String, Option<i32>),
    /// définition de fonction avec son nom, la liste des noms des ses arguments et le corp de la fonction sous forme de [Statement].
    FunctionDecl(String, Vec<String>, Box<Statement>),
}
impl Declaration {
    pub fn to_c(&self) -> String {
        match self {
            Declaration::VarDecl(name, value) => match value {
                Some(v) => format!("int {} = {}", name, v),
                None => format!("int {}", name),
            },
            Declaration::FunctionDecl(name, params, body) => {
                let params_str = params.join(", ");
                let body_str = body.to_c_curly(0);
                format!("int {}({}){}\n", name, params_str, body_str)
            }
        }
    }
    pub fn apply<F,G>(&self, f: &F, g: &G) -> Declaration where F: Fn(&Expression) -> Option<Expression>,
    G: Fn(&Statement) -> Option<Statement>, {
        match self {
            Declaration::VarDecl(n,v) => { Declaration::VarDecl(n.clone(), v.clone())},
            Declaration::FunctionDecl(funname,al,s) => { 
                let al2 = al.iter().map(|d| d.clone()).collect::<Vec<_>>();
                Declaration::FunctionDecl(funname.clone(),al2, Box::new(s.apply(f,g)))},
        }
    }
}
