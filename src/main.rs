mod cnf;
mod solver;
mod util;
mod heuristic;

use clap::Parser;

use crate::cnf::{Formula, Assignment};
use crate::solver::Solver;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short = 't', long)]
    test: Option<String>,
    
    #[arg(short = 'd', long, default_value_t = false)]
    debug: bool,
    
    #[arg(short, default_value_t = false)]
    all: bool,
}

fn main() {
    let args = Args::parse();
    
    if args.all || args.test.is_none() {
        run_all_tests(args.debug);
    } else if let Some(test_name) = args.test {
        run_single_test(&test_name, args.debug);
    }
}

fn run_single_test(test_name: &str, debug: bool) {
    let test_path = format!("SATs/{}.cnf", test_name);
    if !std::path::Path::new(&test_path).exists() {
        eprintln!("Error: Test file '{}' not found", test_path);
        std::process::exit(1);
    }
    
    let formula = Formula::from_dimacs(&test_path);
    let mut solve = Solver::new(formula.clone());
    let mut assignment = Assignment::new(formula.num_vars);
    
    if debug {
        println!("Running test: {}", test_name);
    }
    
    let result = util::time(test_name, || {solve.dpll(&mut assignment, None, debug)});

    if result {
        println!("SAT");
        print_assignment(&assignment);
        assert!(formula.check_assignment(&assignment));
    } else {
        println!("UNSAT");
    }

    if debug {
        let stats = &solve.stats;
        println!("Decisions: {}", stats.decisions);
        println!("Conflicts: {}", stats.conflicts);
        println!("Propagations: {}", stats.propagations);
        println!("Backtracks: {}", stats.backtracks);
        println!("Learned clauses: {}", stats.learned_clauses);
        if let Some(start) = stats.start_time {
            println!("Total time: {:?}", start.elapsed());
        }
    }
}

fn run_all_tests(debug: bool) {
    let test_dir = "SATs";
    let mut test_files = Vec::new();
    
    if let Ok(entries) = std::fs::read_dir(test_dir) {
        for entry in entries {
            if let Ok(entry) = entry {
                if let Some(ext) = entry.path().extension() {
                    if ext == "cnf" {
                        if let Some(stem) = entry.path().file_stem() {
                            if let Some(name) = stem.to_str() {
                                test_files.push(name.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    
    if test_files.is_empty() {
        eprintln!("No test files found in {}/ directory", test_dir);
        return;
    }
    
    test_files.sort();
    
    for test in test_files {
        println!("\n--- Running test: {} ---", test);
        run_single_test(&test, debug);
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