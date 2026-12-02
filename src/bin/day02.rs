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
        else {
            count += 6;
        }
    }
    count
}

fn part2(input: &str) -> usize {
    (input.len() - 5) * 6 + 25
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