pub struct Day2;

const fn index(color: char) -> usize {
    match color {
        'o' => 0,
        'y' => 1,
        'g' => 2,
        'b' => 3,
        'v' => 4,
        'r' => 5,
        _ => unreachable!(),
    }
}

impl super::Solution for Day2 {
    fn part1(&self, input: &str) -> String {
        input
            .trim()
            .chars()
            .fold(0, |total, color| {
                total + (index(color) as i32 - total).rem_euclid(6) + 1
            })
            .to_string()
    }

    fn part2(&self, input: &str) -> String {
        let mut counts = [0usize; 6];
        for color in input.trim().chars() {
            counts[index(color)] += 1;
        }

        let lowest = counts.iter().position(|&c| c > 0).unwrap();
        ((counts.iter().sum::<usize>() * 6) - (5 - lowest)).to_string()
    }
}

#[cfg(test)]
mod test {
    use super::Day2 as Day;
    use crate::solutions::Solution;

    const INPUT1: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day2/e1.txt"
    ));
    const INPUT2: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day2/e2.txt"
    ));
    const INPUT3: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day2/e3.txt"
    ));
    const INPUT4: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day2/e4.txt"
    ));
    const INPUT5: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day2/e5.txt"
    ));
    const INPUT6: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day2/e6.txt"
    ));
    const INPUT7: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day2/e7.txt"
    ));
    const INPUT8: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day2/e8.txt"
    ));

    #[test]
    fn part1() {
        assert_eq!("16", Day.part1(INPUT1));
        assert_eq!("11", Day.part1(INPUT2));
        assert_eq!("30", Day.part1(INPUT3));
        assert_eq!("35", Day.part1(INPUT4));
    }

    #[test]
    fn part2() {
        assert_eq!("32", Day.part2(INPUT5));
        assert_eq!("33", Day.part2(INPUT6));
        assert_eq!("55", Day.part2(INPUT7));
        assert_eq!("103", Day.part2(INPUT8));
    }
}
