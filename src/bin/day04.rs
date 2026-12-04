use std::fs;
use std::time::Instant;

fn part1(input: &str) -> usize {
    //loop through each line
    //loop through size of repeat from 1 to length of string
    //check if all sets match 

    let barcodes: Vec<Vec<char>> = input
    .lines()
    .map(|line| line.chars().collect())
    .collect();

    let mut total: usize = 0;

    for code in barcodes {
        total += shortest(code);
    }
    total
}

// [r,g,b]
// [r,?,b]

fn part2(input: &str) -> usize {
    let barcodes: Vec<Vec<char>> = input
    .lines()
    .map(|line| line.chars().collect())
    .collect();

    let code: Vec<char> = barcodes.iter().flatten().copied().collect();

    shortest(code)
}

fn shortest(code: Vec<char>) -> usize {
    let mut total: usize = 0;
    let mut found = false;
    for i in 1..code.len() {
        let mut padded_code = code.clone();
        if code.len()%i != 0 {
            padded_code.resize(code.len().next_multiple_of(i), '?');
        }
        let parts: Vec<&[char]> = padded_code.chunks(i).collect();
        let mut same: bool = false;
        for x in 0..i {
            for y in 0..parts.len() {
                same = parts.iter().map(|p| p[x]).all(|p| p == parts[y][x] || p == '?');
                if same {
                    break;
                }
                
            }
            if !same {
                    break;
            }
        }
        if same {
            total += parts[0].len();
            found = true;
            break;
        }
    }
    if !found {
        total += code.len();
    }
    total
}

fn main() {
    let input = fs::read_to_string("inputs/day04.txt").expect("missing input file");

    let start = Instant::now();
    let answer1 = part1(&input);
    let time1 = start.elapsed();
    println!("Part 1: {answer1} (took {time1:?})");

    let start = Instant::now();
    let answer2 = part2(&input);
    let time2 = start.elapsed();
    println!("Part 2: {answer2} (took {time2:?})");
}