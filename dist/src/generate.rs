//! Fichier principal. Compile du code C sous forme d'AST décrit dans le fichier
//! [crate::cless_type] en du code assembleur décris par le
//! type [crate::tools::AssemblyProgram].

use crate::cless_type::*;
use crate::tools::*;
use crate::add;

/// Le type [VarTable] represente les variables déclarées dans le programme
///   (local et global) , c'est une liste de paire contenant une chaine de
///  caratère et une addresse mémoire sous forme d'une chaine de caractere.
type VarTable = Vec<(String, String)>;

/// Génère les instructions implémentant l'expression `e` et les ajoute au programme `il` passé en paramètre.
///
/// # Arguments
///
/// * `varl` - L'environnement (table des variables definis).
/// * `sp` - La distance en octets entre le sommet et la base de la pile.
/// * `e` - L'expression à compiler.
/// * `il` - Le programme auquel la fonction ajoute le code compilé.
pub fn generate_asm_expression(varl: &VarTable, sp: i32, e: &Expression, il: &mut AssemblyProgram) {
    match e {
        Expression::IntegerLiteral(i) => {
            add!(il, "movq ${}, %rax", i);
        }
        Expression::UnaryOp(op, left) => {
            match op {
                UnaryOp::Not => {
                    generate_asm_expression(varl, sp, left, il);
                    add!(il, "cmpq $0, %rax");
                    add!(il, "movq $0, %rax");
                    add!(il, "sete %al");
                },
                UnaryOp::MinusM => {
                    generate_asm_expression(varl, sp, left, il);
                    add!(il, "negq %rax");
                },
                UnaryOp::Deref => {
                    generate_asm_expression(varl, sp, left, il);
                    add!(il, "movq (%rax), %rax");
                }
            }
        }
        Expression::BinaryOp(left, op, right) => {
            generate_asm_expression(varl, sp, right, il);
            add!(il, "pushq %rax");
            generate_asm_expression(varl, sp + 8, left, il);
            add!(il, "popq %rcx");
            match op {
                BinaryOp::Add => {
                    add!(il, "addq %rcx, %rax");
                },
                BinaryOp::Sub => {
                    add!(il, "subq %rcx, %rax");
                },
                BinaryOp::Mult => {
                    add!(il, "imulq %rcx, %rax");
                },
                _ => {
                    eprintln!("Fail to generate {:?}", op);
                    unreachable!()
                }
            }
            
        }
        _ => {
            eprintln!("Fail to generate {:?}", e);
            unreachable!()
        }
    }
}

/// Génère les instructions implémentant le statement `s` et les ajoute au programme `il` passé en paramètre.
///
/// # Arguments
///
/// * `retlbl` est une continuation sous forme de label cette argument peut etre
/// ignoré au début (mis a None);
/// * `varl` - L'environnement (table des variables definis).
/// * `sp` - La distance en octets entre le sommet et la base de la pile.
/// * `s` - L'expression à compiler.
/// * `il` - Le programme auquel la fonction ajoute le code compilé.
pub fn generate_asm_statement(
    retlbl: &Option<String>,
    varl: &VarTable,
    sp: i32,
    s: &Statement,
    il: &mut AssemblyProgram,
) {
    match s {
        Statement::ReturnStmt(None) => {
            add!(il, "addq ${},%rsp", sp);
            add!(il, "popq %rbp");
            add!(il, "retq");
        }
        Statement::ReturnStmt(Some(expr)) => {
            generate_asm_expression(varl, sp, expr, il);
            add!(il, "addq ${},%rsp", sp);
            add!(il, "popq %rbp");
            add!(il, "retq");
        }
        Statement::CompoundStmt(_, s) => {
            for stmt in s {
                generate_asm_statement(retlbl, varl, sp, stmt, il);
            }
        }
        Statement::IfStmt(cond, then_stmt, else_stmt) => {
        // Générer deux labels uniques
        let else_label = fresh_lbl("else".to_string());
        let end_label = fresh_lbl("end_if".to_string());
        
        // Évaluer la condition
        generate_asm_expression(varl, sp, cond, il);
        
        // Tester si la condition est fausse (== 0)
        add!(il, "cmpq $0, %rax");
        add!(il, "je {}", else_label);
        
        // Bloc then
        generate_asm_statement(retlbl, varl, sp, then_stmt, il);
        add!(il, "jmp {}", end_label);
        
        // Bloc else
        add!(il, "{}:", else_label);
        generate_asm_statement(retlbl, varl, sp, else_stmt, il);
        
        // Fin du if
        add!(il, "{}:", end_label);
        }

        _ => {
            eprintln!("Fail to generate {:?}", s);
            unreachable!()
        }
    }
}
/// Génère les instructions implémentant la déclaration `def` et les ajoute au programme `il` passé en paramètre.
///
/// # Arguments
///
/// * `varl` - L'environnement (table des variables definis).
/// * `def` - L'expression à compiler.
/// * `il` - Le programme auquel la fonction ajoute le code compilé.
pub fn generate_asm_top(varl: &VarTable, def: &Declaration, il: &mut AssemblyProgram) {
    match def {
        Declaration::FunctionDecl(f, args, s) => {
            add!(il, "{}:", f);
            add!(il, "pushq %rbp");
            add!(il, "movq %rsp, %rbp");
            generate_asm_statement(&None, varl, 0, s, il);
        }
        Declaration::VarDecl(_, _) => {}
    }
}