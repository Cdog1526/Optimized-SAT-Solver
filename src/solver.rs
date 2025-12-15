use crate::cnf::{Formula, Assignment, Literal, Value};

pub struct Solver<'a> {
    formula: &'a Formula,
    indexes: Vec<Vec<usize>>,
}

impl<'a> Solver<'a> {
    pub fn new(formula: &'a Formula) -> Self {
        let indexes = Solver::build_indexes(formula);
        Self {
            formula,
            indexes,
        }
    }

    pub fn dpll(&self, assignment: &mut Assignment, recent: Option<Literal>, start: &usize) -> bool {
        if !self.unit_propagate(assignment, recent) {
            return false;
        }

        let i = match self.pick_next(assignment, start) {
            Some(var) => var,
            None => return true,
        };
        for var in [i as Literal, -(i as Literal)]{
            let mut next = assignment.clone();
            next.assign_literal(var);

            if self.dpll(&mut next, Some(var), &(i+1)) {
                *assignment = next;
                return true;
            }
        }

        false
    }

    fn unit_propagate(&self, assignment: &mut Assignment, recent: Option<Literal>) -> bool {
        let mut queue = Vec::new();
        if let Some(l) = recent {
            queue.push(l);
        }
        while let Some(lit) = queue.pop(){
            assert!(lit != 0);
            for ind in &self.indexes[lit.abs() as usize] {
                let clause = &self.formula.clauses[*ind];
                let mut unassigned_lit = None;
                let mut clause_satisfied = false;
                let mut no_unassigned = true;
                
                for &lit in clause {
                    let lit_value = assignment.literal_value(lit);
                    
                    match lit_value {
                        Value::True => {
                            clause_satisfied = true;
                            break;
                        }
                        Value::Unassigned => {
                            no_unassigned = false;
                            if unassigned_lit.is_some() {
                                unassigned_lit = None;
                                break;
                            }
                            unassigned_lit = Some(lit);
                            
                        }
                        Value::False => {
                            // Continue checking
                        }
                    }
                }
                
                // If clause is not satisfied and has exactly one unassigned literal
                if !clause_satisfied && unassigned_lit.is_some() {
                    let unit_lit = unassigned_lit.unwrap();
                    assignment.assign_literal(unit_lit);
                    queue.push(unit_lit);
                }

                if !clause_satisfied && no_unassigned {
                    // All literals are false
                    return false;
                }
            }
        }
        true
    }

    fn pick_next(&self, assignment: &Assignment, start: &usize) -> Option<usize> {
        let mut i = *start;
        while i <= self.formula.num_vars {
            if assignment.values[i] == Value::Unassigned {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    fn build_indexes(formula: &Formula) -> Vec<Vec<usize>> {
        // Find the maximum variable value to determine array size
        let max_var = formula.clauses.iter()
            .flat_map(|clause| clause.iter())
            .map(|lit| lit.abs())
            .max()
            .unwrap_or(0);
        
        // Initialize with empty vectors for each variable (1-indexed)
        let mut indexes: Vec<Vec<usize>> = vec![Vec::new(); (max_var + 1) as usize];
        
        // Map each variable to the clauses it appears in
        for (clause_idx, clause) in formula.clauses.iter().enumerate() {
            for &lit in clause {
                indexes[lit.abs() as usize].push(clause_idx);
            }
        }
        
        indexes
    }
}

