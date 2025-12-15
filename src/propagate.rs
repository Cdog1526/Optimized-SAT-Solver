pub fn unit_propagate(assignment: &mut Assignment, recent: Option<Literal>, indexes: &[Vec<usize>], formula: &'a Formula,) -> (bool, usize) {
    let mut num_prop = 0;
    let mut queue = Vec::new();
    if let Some(l) = recent {
        queue.push(l);
    }
    while let Some(lit) = queue.pop(){
        assert!(lit != 0);
        for ind in indexes[lit.abs() as usize] {
            let clause = formula.clauses[ind];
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
                        if(unassigned_lit.is_some()) {
                            unassigned_lit = None;
                            break;
                        }
                        unassigned_lit = Some(lit_value);
                        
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
                num_prop += 1;
                most_recent = Some(unit_lit);
                queue.push(unit_lit);
            }

            if !clause_satisfied && no_unassigned {
                // All literals are false
                return [false, 0];
            }
        }
    }
    (true, num_prop)
}