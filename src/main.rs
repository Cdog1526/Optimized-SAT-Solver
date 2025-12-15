mod cnf;
mod solver;
mod util;

use crate::cnf::{Formula, Assignment};
use crate::solver::Solver;
use crate::util::time;

fn main() {
    let formula = Formula::from_dimacs("SATs/example.cnf");
    let solve = Solver::new(&formula);
    let mut assignment = Assignment::new(formula.num_vars);

    if time("DPLL", || solve.dpll(&mut assignment, None, &1)) {
        println!("SAT");
        print_assignment(&assignment);
        assert!(formula.check_assignment(&assignment));
    } else {
        println!("UNSAT");
    }
}

fn print_assignment(assignment: &Assignment) {
    print!("Assignment: [");
    for (i, &value) in assignment.values.iter().enumerate() {
        if i > 0 {
            if i > 1 { print!(", "); }
            match value {
                crate::cnf::Value::True => print!("{}: true", i),
                crate::cnf::Value::False => print!("{}: false", i),
                crate::cnf::Value::Unassigned => print!("{}: unassigned", i),
            }
        }
    }
    println!("]");
}