use std::time::Instant;

pub fn time<F, R>(label: &str, f: F) -> R
where
    F: FnOnce() -> R,
{
    let start = Instant::now();
    let result = f();
    println!("{} took {:?}", label, start.elapsed());
    result
}