pub struct Day1;

const MAX: usize = 1000;

fn counts(input: &str) -> [u16; MAX] {
    let mut counts = [0u16; MAX];
    for line in input.lines() {
        counts[line.parse::<usize>().unwrap()] += 1;
    }
    counts
}

impl super::Solution for Day1 {
    fn part1(&self, input: &str) -> String {
        let mut top = [(u16::MIN, 0usize); 3];
        for (num, &count) in counts(input).iter().enumerate() {
            if count > top[0].0 {
                top[0] = (count, num);
                top.sort_unstable();
            }
        }
        top.iter()
            .map(|&(_, num)| num)
            .product::<usize>()
            .to_string()
    }

    fn part2(&self, input: &str) -> String {
        let mut bottom = [(u16::MAX, 0usize); 3];
        for (num, &count) in counts(input).iter().enumerate() {
            if count > 0 && count < bottom[2].0 {
                bottom[2] = (count, num);
                bottom.sort_unstable();
            }
        }
        bottom
            .iter()
            .map(|&(_, num)| num)
            .product::<usize>()
            .to_string()
    }
}

#[cfg(test)]
mod test {
    use super::Day1 as Day;
    use crate::solutions::Solution;

    const INPUT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/day1/e1.txt"
    ));

    #[test]
    fn part1() {
        assert_eq!("186276", Day.part1(INPUT));
    }

    #[test]
    fn part2() {
        assert_eq!("193050", Day.part2(INPUT));
    }
}
