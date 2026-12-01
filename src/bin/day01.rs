use std::fs;
use std::collections::HashMap;
use std::cmp::Reverse;
use std::time::Instant;

fn part1(input: &str) -> i64 {
    let mut id_counts: HashMap<i64, i64> = HashMap::new();
    for line in input.lines() {
        let n: i64 = line.trim().parse().unwrap();
        *id_counts.entry(n).or_insert(0) += 1;
    }
    //println!("{:#?}", id_counts);

    let mut pairs: Vec<(i64, i64)> = id_counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    //println!("{:#?}", pairs);
    let total: i64 = pairs[0].0 * pairs[1].0 * pairs[2].0;
    total
}

fn part2(input: &str) -> i64 {
    let mut id_counts: HashMap<i64, i64> = HashMap::new();
    for line in input.lines() {
        let n: i64 = line.trim().parse().unwrap();
        *id_counts.entry(n).or_insert(0) += 1;
    }
    //println!("{:#?}", id_counts);

    let mut pairs: Vec<(i64, i64)> = id_counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| count);
    //println!("{:#?}", pairs);
    let total: i64 = pairs[0].0 * pairs[1].0 * pairs[2].0;
    total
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