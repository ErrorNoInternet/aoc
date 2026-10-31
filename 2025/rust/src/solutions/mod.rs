macro_rules! solvers {
    ($($day:literal => $module:ident :: $ty:ident),* $(,)?) => {
        $(mod $module;)*

        pub fn get_solver(day: usize) -> Box<dyn Solution> {
            match day {
                $($day => Box::new($module::$ty),)*
                _ => todo!(),
            }
        }
    };
}

solvers! {
    1 => day01::Day01,
    2 => day02::Day02,
    3 => day03::Day03,
    4 => day04::Day04,
    5 => day05::Day05,
    6 => day06::Day06,
}

pub trait Solution {
    fn part1(&self, _input: &str) -> String {
        "part 1 not yet implemented".to_string()
    }

    fn part2(&self, _input: &str) -> String {
        "part 2 not yet implemented".to_string()
    }
}

pub fn get_solution(part: usize, day: usize, input: &str) -> String {
    let solver = get_solver(day);
    match part {
        1 => solver.part1(input),
        2 => solver.part2(input),
        _ => unreachable!(),
    }
}

pub fn run(day: usize, input: &str) {
    println!(
        "{}\n{}",
        get_solution(1, day, input),
        get_solution(2, day, input)
    );
}
