pub type Literal = i32;

#[derive(Clone)]
pub struct Clause {
    pub lits: Vec<Literal>,
    pub watch1: usize, // index into lits
    pub watch2: Option<usize>, // None for unit clauses
}

impl Clause {
    pub fn new(lits: Vec<Literal>) -> Result<Self, &'static str> {
        if lits.is_empty() {
            return Err("Clause cannot be empty");
        }
        let watch1 = lit_index(lits[0]);
        // For unit clauses, watch2 will be None
        let watch2 = if lits.len() > 1 {
            Some(lit_index(lits[1]))
        } else {
            None
        };
        Ok(Self {
            lits,
            watch1,
            watch2,
        })
    }
}

pub fn lit_index(lit: Literal) -> usize {
    let v = lit.abs() as usize;
    if lit > 0 { 2 * v } else { 2 * v + 1 }
}

#[derive(Clone)]
pub struct Formula {
    pub clauses: Vec<Clause>,
    pub num_vars: usize
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Value {
    True,
    False,
    Unassigned,
}

#[derive(Clone, Debug)]
pub struct Assignment {
    pub values: Vec<Value>,
}

impl Assignment {
    pub fn new(num_vars: usize) -> Self {
        Self {
            values: vec![Value::Unassigned; num_vars + 1],
        }
    }

    pub fn assign_literal(&mut self, lit: Literal) {
        let var = lit.abs() as usize;
        self.values[var] = if lit > 0 {
            Value::True
        } else {
            Value::False
        };
    }

    // pub fn unassign_literal(&mut self, lit: Literal) {
    //     let var = lit.abs() as usize;
    //     self.values[var] = Value::Unassigned;
    // }

    pub fn literal_value(&self, lit: Literal) -> Value {
        let var = lit.abs() as usize;
        match self.values[var] {
            Value::Unassigned => Value::Unassigned,
            Value::True => {
                if lit > 0 { Value::True } else { Value::False }
            }
            Value::False => {
                if lit > 0 { Value::False } else { Value::True }
            }
        }
    }
}

impl Formula{
    pub fn from_dimacs(path: &str) -> Self {
        use std::fs::File;
        use std::io::{self, BufRead};
        
        let file = File::open(path).expect("Unable to open file");
        let reader = io::BufReader::new(file);
        
        let mut clauses = Vec::new();
        let mut num_vars = 0;
        let mut parsed_header = false;
        
        for line in reader.lines() {
            let line = line.expect("Unable to read line");
            let line = line.trim();
            
            // Skip comments and empty lines
            if line.is_empty() || line.starts_with('c') {
                continue;
            }
            
            // Parse header line
            if line.starts_with('p') && !parsed_header {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 4 {
                    num_vars = parts[2].parse().expect("Invalid number of variables");
                    parsed_header = true;
                }
                continue;
            }
            
            // Parse clause
            if parsed_header {
                let mut clause = Vec::new();
                for lit_str in line.split_whitespace() {
                    let lit: i32 = lit_str.parse().expect("Invalid literal");
                    if lit == 0 {
                        break; // End of clause
                    }
                    clause.push(lit);
                }
                if !clause.is_empty() {
                    let watched_clause = Clause::new(clause.clone()).unwrap_or_else(|e| {
                        panic!("Invalid clause structure: {}", e);
                    });
                    clauses.push(watched_clause);
                }
            }
        }
        
        Formula { clauses, num_vars }
    }

    pub fn check_assignment(&self, assignment: &Assignment ) -> bool {
        for clause in &self.clauses {
            let mut clause_satisfied = false;
            for &lit in &clause.lits {
                let lit_value = assignment.literal_value(lit);
                match lit_value {
                    Value::True => {
                        clause_satisfied = true;
                        break;
                    }
                    Value::Unassigned => {
                        continue;
                    }
                    Value::False => {
                        continue;
                    }
                }
            }
            if !clause_satisfied {
                return false;
            }
        }
        true
    }
}
