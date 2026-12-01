use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;
use std::time::Instant;

fn count_ids(input: &str) -> Vec<(i64, i64)> {
    let mut id_counts: HashMap<i64, i64> = HashMap::new();
    for line in input.lines() {
        let n: i64 = line.trim().parse().unwrap();
        *id_counts.entry(n).or_insert(0) += 1;
    }
    id_counts.into_iter().collect()
}

fn part1(input: &str) -> i64 {
    let mut pairs = count_ids(input);
    pairs.sort_by_key(|&(_, count)| Reverse(count));
    pairs.iter().take(3).map(|&(id, _)| id).product()
}

fn part2(input: &str) -> i64 {
    let mut pairs = count_ids(input);
    pairs.sort_by_key(|&(_, count)| count);
    pairs.iter().take(3).map(|&(id, _)| id).product()
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("missing input file");

    let start = Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Time taken: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Part 2: {}", part2(&input));
    println!("Time taken: {:?}", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
