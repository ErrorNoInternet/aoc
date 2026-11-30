use std::{env, fmt, fs};

use aoc::solutions::{DAYS, get_solver};

#[derive(Clone, Copy)]
struct Day(usize);

impl fmt::Display for Day {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "day{}", self.0)
    }
}

fn input(day: usize) -> String {
    let path = env::var("INPUT").unwrap_or_else(|_| format!("inputs/d{day}.txt"));
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("couldn't read {path:?}: {error}"))
}

#[divan::bench(args = DAYS.iter().copied().map(Day))]
fn part1(bencher: divan::Bencher, day: Day) {
    let input = input(day.0);
    let solver = get_solver(day.0);
    bencher.bench_local(|| solver.part1(&input));
}

#[divan::bench(args = DAYS.iter().copied().map(Day))]
fn part2(bencher: divan::Bencher, day: Day) {
    let input = input(day.0);
    let solver = get_solver(day.0);
    bencher.bench_local(|| solver.part2(&input));
}

fn main() {
    divan::main();
}
