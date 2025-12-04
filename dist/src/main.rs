use std::fs::File;
use std::io::Write;
use std::collections::HashSet;
use std::process::{Command, Stdio};

mod cless_type;
mod parse_helper;
mod tools;

mod cless;

use crate::tools::{fresh_lbl, AssemblyProgram};
use clap::Parser;

mod generate;
use crate::generate::generate_asm_top;

/// Gestion des arguments de la ligne de commande
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Affiche l'AST.
    #[arg(short = 't')]
    print_ast: bool,
    /// Affiche le code C aprés le pré-processing.
    #[arg(short = 'p')]
    print_c: bool,
    /// Nom du fichier C en entrée.
    input_file: String,
    /// N'appelle pas le linker et affiche l'assembleur généré.
    #[arg(short = 'S')]
    do_not_link: bool,
    /// Nom du fichier de sortie.
    #[arg(short = 'o')]
    output_file: Option<String>,
}

fn is_linux() -> bool {
    let output = Command::new("uname").output().expect("Fail to rune uname");
    let outstr = String::from_utf8(output.stdout)
        .expect("Fail to read uname")
        .trim()
        .to_string();
    outstr.contains("Linux")
}

fn rename_it(is_linux :bool,infun:&HashSet<String>,e : &cless_type::Expression) -> Option<cless_type::Expression> {
    match e { 
        cless_type::Expression::Call(fname,el) if !infun.contains(fname) => {
            let fname2 = if is_linux { fname.to_string() } else { format!("_{}",fname) };
            let el2 = el.iter().map(|e| e.apply(&|x| rename_it(is_linux,infun,x))).collect::<Vec<_>>();
                Option::Some(cless_type::Expression::Call(fname2,el2))
        }  
        _ => None
    }
}

fn main() {
    tools::init_string_table();
    //let empty_expr : Expression =
    //Expression::BinaryOp(Box::new(Expression::IntegerLiteral(40)), BinaryOp::Add, Box::new(Expression::IntegerLiteral(2)));
    let args = Args::parse();

    let is_linux = is_linux();

    let mut il = AssemblyProgram::new();

    let mut vtable: Vec<(String, String)> = Vec::new();
    //generate::generate_asm_expression(&vtable, 0, &empty_expr, &mut il);
    //println!("Compile expr{:?}!",il);

    let input = std::fs::read_to_string(args.input_file).expect("Unable to read file");

    let parser = cless::TranslationUnitParser::new();
    let ast = parser.parse(&input).unwrap();

    if args.print_ast {
        println!("ast:{:?}", ast)
    };
    if args.print_c {
        let ccode = ast.iter().map(|x| x.to_c());
        ccode.for_each(|c| print!("{}", c));
    }

    add!(il,".data");
    let mut internal_function_name: HashSet<String> = HashSet::new(); 
    for decl in &ast {
        match decl {
            cless_type::Declaration::VarDecl(name, value) => {
                let label = fresh_lbl(format!("globvar_{}", name));
                vtable.push((name.to_string(), format!("{}(%rip)", label)));
                match value {
                    Some(v) => {
                        add!(il,"{}:", label);
                        add!(il,".quad {}", v);
                    }
                    None => {
                        add!(il,".comm\t{},8,8:", label);
                    }
                }
            }
            cless_type::Declaration::FunctionDecl(f, _, _) => {
                internal_function_name.insert(f.clone());
            }
        }
    }

    let ast2 = ast.iter().map(|decl| {
        match decl {
            cless_type::Declaration::FunctionDecl(f, args, body) if f=="main" && !is_linux => {
                cless_type::Declaration::FunctionDecl("_main".to_string(), args.to_vec(),
                 Box::new(body.apply(&|e| rename_it(is_linux,&internal_function_name,e),&|_x| Option::None))) 
            },
            x => x.clone()
        }
    } );

    add!(il,".data");
    if is_linux {
        add!(il,".section	.note.GNU-stack,\"\",@progbits");
        add!(il,".text");
        add!(il,".globl main");
    } else {
        add!(il,".section __TEXT,__text,regular,pure_instructions");
        add!(il,".globl _main");
    }

    for decl in ast2 {
        generate_asm_top(&vtable, &decl, &mut il);
    }

    if is_linux { add!(il,".sectdfsfdsqion\t.rodata");
    }else{ add!(il,".section    __TEXT,__cstring,cstring_literals") }

    tools::gen_string_table(&mut il);

    if args.do_not_link {
        match args.output_file {
            None => {
                println!("{}", il);
            }
            Some(path) => {
                let mut output = File::create(path).expect("Fail to crete file");
                write!(output, "{}", il).unwrap();
            }
        }
    } else {
        let mut linker_builder = Command::new("cc");
        if !is_linux {    
            linker_builder.args(["-Wno-unused-command-line-argument", "-arch", "x86_64"]);
        }
        let mut linker = linker_builder
            .args([
                "-no-pie",
                "-x",
                "assembler",
                "-o",
                &args.output_file.unwrap_or("a.out".to_string()),
                "-",
            ])
            .stdin(Stdio::piped())
            .spawn()
            .expect("Fail to start the linker");

        let mut output = linker.stdin.take().expect("Failed to open linker");

        write!(output, "{}", il).unwrap();

        drop(output);
        let status = linker.wait();
        match status {
            Err (e) => {
                panic!("Erreur du linker: {}",e);
            },
            Ok (es) => { 
                if let Some (v) = es.code() {
                if v!=0 { panic!("Erreur du linker") }; }
            }
        }

    }
}
