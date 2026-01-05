use std::time::Instant;

use crate::{cnf::{Assignment, Formula, Literal, Value, lit_index}, heuristic::Heuristic};
use ordered_float::OrderedFloat;

pub struct Solver {
    formula: Formula,
    watchlist: Vec<Vec<usize>>, // Stores clause indices
    heuristic: Heuristic,
    pub stats: SolverStats
}

impl Solver {
    pub fn new(formula: Formula) -> Self {
        let heuristic = Heuristic::new(&formula); 
        let stats = SolverStats {
            start_time: Some(Instant::now()),
            ..Default::default()
        };

        let mut solver = Self {
            watchlist: Vec::new(),
            formula,
            heuristic,
            stats
        };
        solver.build_watchlist();
        solver
    }

    pub fn dpll(&mut self, assignment: &mut Assignment, recent: Option<Literal>, debug: bool) -> bool {
        if !self.unit_propagate(assignment, recent, debug) {
            return false;
        }

        if let Some(lit) = recent {
            self.heuristic.update_polars(lit);
        }

        let (i, pol) = match self.pick_next(assignment) {
            Some((var, pol)) => (var, pol),
            None => return true,
        };

        let pol_change = if pol { 1 } else { -1 };

        for var in [i as Literal * pol_change, -(i as Literal) * pol_change]{
            let mut next = assignment.clone();
            next.assign_literal(var);

            if debug {
                println!("Assigned {}, current assignment is {:?}", var, &next.values[1..]);
            }
            self.stats.decisions += 1;

            if self.dpll(&mut next, Some(var), debug) {
                *assignment = next;
                return true;
            }
        }

        false
    }

    fn unit_propagate(&mut self, assignment: &mut Assignment, recent: Option<Literal>, debug: bool) -> bool {
        let mut queue = Vec::new();
        if let Some(l) = recent {
            queue.push(-l);
        }

        while let Some(lit) = queue.pop() {
            assert!(lit != 0);
            let index = lit_index(lit) as usize;
            
            let watching_clauses = std::mem::take(&mut self.watchlist[index]);
            if debug {
                println!("Unit propagation: all clauses watching this variable: {:?}", watching_clauses);
            }
            for &clause_idx in &watching_clauses {
                let clause = &mut self.formula.clauses[clause_idx];
                
                if clause.lits.iter().any(|&l| assignment.literal_value(l) == Value::True) {
                    continue;
                }
                
                // Try to find a new literal to watch
                if let Some(&new_lit) = clause.lits.iter()
                    .filter(|&&l| l != lit && l != -lit) // Don't re-watch the same literals
                    .find(|&&l| assignment.literal_value(l) != Value::False)
                {
                    let new_watch_idx = lit_index(new_lit) as usize;
                    self.watchlist[new_watch_idx].push(clause_idx);
                } else {
                    // No unassigned literals found, check for conflict or unit clause
                    let unassigned_lits: Vec<_> = clause.lits.iter()
                        .filter(|&&l| assignment.literal_value(l) == Value::Unassigned)
                        .collect();
                        
                    if unassigned_lits.is_empty() {
                        if debug {
                            println!("Backtracking... ");
                        }
                        self.stats.backtracks += 1;
                        self.stats.conflicts += 1;
                        self.heuristic.conflict(clause.clone());
                        return false;
                    } else if unassigned_lits.len() == 1 {
                        let unit_lit = *unassigned_lits[0];
                        assignment.assign_literal(unit_lit);
                        queue.push(unit_lit);
                        self.stats.propagations += 1;
                        if debug {
                            println!("Unit propogation: assigned lit {} ", unit_lit);
                        }
                    }
                }
            }
            
            let lit_index = lit_index(lit) as usize;
            let clauses_to_add: Vec<_> = watching_clauses
                .into_iter()
                .filter(|&clause_idx| !self.watchlist[lit_index].contains(&clause_idx))
                .collect();
            // Then extend in a separate operation
            self.watchlist[index].extend(clauses_to_add);
        }
        true
    }

    fn pick_next(&self, assignment: &Assignment) -> Option<(usize, bool)> {
        // let mut i = *start;
        // while i <= self.formula.num_vars {
        //     if assignment.values[i] == Value::Unassigned {
        //         return Some(i);
        //     }
        //     i += 1;
        // }
        // None
        (*assignment).values.iter()
            .enumerate()
            .map(|(i, &v1)| (i, v1, self.heuristic.activity[i], self.heuristic.polarity[i]))
            .filter(|(i, v1, _, _)| *v1 == Value::Unassigned && *i != 0)
            .max_by_key(|&(_, _, v2, _)| OrderedFloat(v2))
            .map(|(i, _, _, v3)| (i, v3))

        // I'm really proud of this lol it's so efficient
    }

    // fn build_indexes(formula: &Formula) -> Vec<Vec<usize>> {
    //     // Find the maximum variable value to determine array size
    //     let max_var = formula.clauses.iter()
    //         .flat_map(|clause| clause.iter())
    //         .map(|lit| lit.abs())
    //         .max()
    //         .unwrap_or(0);
        
    //     // Initialize with empty vectors for each variable (1-indexed)
    //     let mut indexes: Vec<Vec<usize>> = vec![Vec::new(); (max_var + 1) as usize];
        
    //     // Map each variable to the clauses it appears in
    //     for (clause_idx, clause) in formula.clauses.iter().enumerate() {
    //         for &lit in clause {
    //             indexes[lit.abs() as usize].push(clause_idx);
    //         }
    //     }
        
    //     indexes
    // }
    fn build_watchlist(&mut self) {
        // let max_lit = self.formula.clauses.iter()
        //     .flat_map(|clause| clause.lits.iter().map(|&lit| lit.unsigned_abs() as usize))
        //     .max()
        //     .unwrap_or(0) * 2 + 2;

        self.watchlist = vec![Vec::new(); (self.formula.num_vars*2) + 1];

        for (clause_idx, clause) in self.formula.clauses.iter().enumerate() {
            self.watchlist[clause.watch1].push(clause_idx);
            if let Some(watch2) = clause.watch2 {
                self.watchlist[watch2].push(clause_idx);
            }
        }

    }
}

#[derive(Default)]
pub struct SolverStats {
    pub decisions: u64,
    pub conflicts: u64,
    pub propagations: u64,
    pub backtracks: u64,
    pub learned_clauses: u64,
    pub start_time: Option<std::time::Instant>,
}

