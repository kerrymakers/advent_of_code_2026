use std::fs;
use std::time::Instant;
use std::collections::HashMap;

fn part1(input: &str) -> i64 {
    let mut waypoints: Vec<i64> = input.chars().map(to_num).collect();
    let mut count: i64 = 0;

    waypoints.insert(0,0);

    for i in 0..(waypoints.len() - 1) {
        if waypoints[i+1] > waypoints[i] {
            count = count + waypoints[i+1] - waypoints[i];
        }
        else if waypoints[i] > waypoints[i+1] {
            count = count + 6 - (waypoints[i] - waypoints[i+1]);
        }
        else if waypoints[i] == waypoints[i+1] {
            count += 6;
        }
    }
    count
}

fn part2(input: &str) -> i64 {
    // count number of each letter
    let mut waypoints: Vec<char> = input.chars().collect();
    let mut counts: HashMap<char,i64> = HashMap::new();

    waypoints.insert(0, 'r');

    for &c in &waypoints {
        *counts.entry(c).or_insert(0) += 1;
    }
    println!("{:?}", counts);
    (counts.values().sum::<i64>()-6) * 6 + 5*5
}

fn to_num(c:char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected char: {c}"),
    }
}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").expect("missing input file");

    let start = Instant::now();
    let answer1 = part1(&input);
    let time1 = start.elapsed();
    println!("Part 1: {answer1} (took {time1:?})");

    let start = Instant::now();
    let answer2 = part2(&input);
    let time2 = start.elapsed();
    println!("Part 2: {answer2} (took {time2:?})");
}