///Structure de donnée pour représenté un programme assembleur.
pub struct AssemblyProgram {
    instructions: Vec<String>,
}

impl AssemblyProgram {
    pub fn new() -> Self {
        AssemblyProgram {
            instructions: Vec::new(),
        }
    }

    pub fn add(&mut self, instr: String) {
        self.instructions.push(instr);
    }
} 

/// macro pour ajouter une instruction assembleur sous forme de [str] ou de [String] à un programme assembleur [AssemblyProgram].
/// # Usage
///
/// ```rust
/// add!(il, "movq {}, %rax", 42); // ajoute une chaîne de caractère formatée
/// add!(il, "popq %rbp");          // ajoute une chaîne de caractères littéral
/// ```
#[macro_export]
macro_rules! add {
    ($il:expr, $s:expr) => {
        $il.add($s.to_string())
    };

    ($il:expr, $fmt:expr, $($arg:tt)*) => {
        $il.add(format!($fmt, $($arg)*));
    };
}


use std::fmt;
impl fmt::Display for AssemblyProgram {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for instr in &self.instructions {
            if instr.contains(":") || instr.starts_with(".") {
                writeln!(f, "{}", instr)?;
            } else {
                writeln!(f, "\t{}", instr)?;
            }
        }
        Ok(())
    }
}

use std::{
    collections::HashMap,
    sync::atomic::{AtomicI32, Ordering},
};
#[doc(hidden)]
static HIDDEN_COUNTER: AtomicI32 = AtomicI32::new(0);

/// Retourne un nom unique contenant la chaine de caractère donnée en argument
pub fn fresh_lbl(a: String) -> String {
    let c = HIDDEN_COUNTER.fetch_add(1, Ordering::SeqCst);
    format!("{}_{}", a, c)
}

use std::sync::Mutex;
#[doc(hidden)]
static STRING_STATIC_TABLE: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
#[doc(hidden)]
pub fn init_string_table() {
    let map = HashMap::new();
    *STRING_STATIC_TABLE.lock().unwrap() = Some(map);
}

/// Associe à chaque chaîne de caractère littéral une adresse. Utiles pour gérer les chaines de caractère littéral.
pub fn addr_lbl_of_string(str: &String) -> String {
    let mut table = STRING_STATIC_TABLE.lock().unwrap();
    let table2 = table.as_mut().expect("Uninitialized string table!");
    match table2.get(str) {
        Some(l) => format!("{}(%rip)", l),
        None => {
            let label = fresh_lbl("string".to_string());
            table2.insert(str.to_string(), label.clone());
            format!("{}(%rip)", label)
        }
    }
}

#[doc(hidden)]
pub fn gen_string_table(il: &mut AssemblyProgram) {
    let table = STRING_STATIC_TABLE.lock().unwrap();
    let table2 = table.as_ref().expect("Uninitialized string table!");
    for (str, label) in table2.iter() {
        add!(il,"{}:", label);
        let mut asm = "\t.asciz \"".to_string();
        for c in str.chars() {
            match c {
                '\n' => {
                    asm += &'\\'.to_string();
                    asm += &'n'.to_string();
                }
                _ => {
                    asm += &c.to_string();
                }
            }
        }
        asm += "\"";
        add!(il,asm);
    }
}


/*
static FUNCTIONDECL_STATIC_TABLE: Mutex<Option<HashMap<String, (Vec<String>,Statement) >>> = Mutex::new(None);
pub fn init_fundecl_table() {
    let map = HashMap::new();
    *FUNCTIONDECL_STATIC_TABLE.lock().unwrap() = Some(map);
}

pub fn get_fun_dec(f : &String) -> Option<&(Vec<String>, Statement)>{
    let table = FUNCTIONDECL_STATIC_TABLE.lock().unwrap();
    let table2 = table.as_ref().expect("Uninitialized string table!");
    table2.get(f).clone()
}*/
