use std::time::Instant;

mod days;
mod utils;

fn main() {
    let start = Instant::now();

    let result = days::day_01a::solve("inputs/day-01.txt");

    let elapsed = start.elapsed();
    println!("Time: {:.2}ms", elapsed.as_secs_f64() * 1000.0);

    println!("Result: {}", result);
}
