use crate::cnf::{Clause, Formula, Literal};

const DECAY: f64 = 0.95;

pub struct Heuristic {
    pub polarity: Vec<bool>,
    pub activity: Vec<f64>,
    pub bump: f64
}

impl Heuristic {
    pub fn new(formula: &Formula) -> Self {
        let (activity ,polarity) = Heuristic::build_starter_heuristics(formula);
        // OLD VERSION for testing let polarity = vec![false;formula.num_vars + 1];
        Self {
            polarity,
            activity,
            bump: 1.0
        }
    }

    pub fn conflict(&mut self, clause: Clause) {

        //decay
        self.activity.iter_mut().for_each(|val| *val = *val * DECAY);

        let size_factor = 2.0f64.powf(-(clause.lits.len() as f64));
        clause.lits.iter().for_each(|lit| self.activity[(*lit).abs() as usize] += self.bump * size_factor);

        //alternate decay option
        //self.bump /= DECAY;
    }

    pub fn update_polars(&mut self, lit: Literal){
        if lit > 0 {
            self.polarity[lit.abs() as usize] = true;
        } else {
            self.polarity[lit.abs() as usize] = false;
        }
    }

    fn build_starter_heuristics(formula: &Formula) -> (Vec<f64>, Vec<bool>) {
        let mut heuristics = vec![0.0f64; formula.num_vars + 1];
        let mut polarities = vec![0i32; formula.num_vars + 1];
        for clause in &formula.clauses {
            let size_factor = 2.0f64.powf(-(clause.lits.len() as f64));
            clause.lits.iter().for_each(|lit| {
                let abs_lit = lit.abs() as usize;
                heuristics[abs_lit] += size_factor;
                polarities[abs_lit] += if *lit > 0 { 1 } else { -1 };});
        }
        

        (heuristics, polarities.iter().map(|count| *count > 0).collect())
    }


}