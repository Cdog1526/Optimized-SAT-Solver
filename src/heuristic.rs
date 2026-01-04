use crate::cnf::{Clause, Formula, Literal};

const DECAY: f64 = 0.95;

pub struct Heuristic {
    pub polarity: Vec<bool>,
    pub activity: Vec<f64>,
    pub bump: f64
}

impl Heuristic {
    pub fn new(formula: &Formula) -> Self {
        let polarity = vec![false; formula.num_vars + 1];
        let activity = Heuristic::build_starter_heuristics(formula);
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
        clause.lits.iter().for_each(|lit| self.activity[(*lit).abs() as usize] += (self.bump * size_factor));

        //alternate decay option
        //self.bump /= DECAY;
    }

    pub fn highest(&self) -> (usize, bool) {
        let mut highest = 0;
        let mut max = self.activity[0];
        for (i, &val) in self.activity.iter().enumerate().skip(1) {
            if val > max {
                max = val;
                highest = i;
            }
        }
        (highest, self.polarity[highest])
    }

    pub fn update_polars(&mut self, lit: Literal){
        if lit > 0 {
            self.polarity[lit.abs() as usize] = true;
        } else {
            self.polarity[lit.abs() as usize] = false;
        }
    }

    fn build_starter_heuristics(formula: &Formula) -> Vec<f64> {
        let mut heuristics = vec![0.0f64; formula.num_vars + 1];
        for clause in &formula.clauses {
            let size_factor = 2.0f64.powf(-(clause.lits.len() as f64));
            clause.lits.iter().for_each(|lit| heuristics[(*lit).abs() as usize] += size_factor);
        }
        heuristics
    }


}