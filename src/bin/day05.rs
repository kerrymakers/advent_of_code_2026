use std::fs;
use std::time::Instant;

fn part1(input: &str) -> i64 {
    let instructions: Vec<&str> = input
    .split_whitespace()
    .map(|part| part.trim_matches(|c| c == '[' || c == ']'))
    .collect();
    //println!("{:?}", instructions); 
    let mut starting_pos: Vec<&str> = Vec::new();

    for i in instructions.clone() {
        if i.len() == 1 && !starting_pos.contains(&i){
            starting_pos.push(i);
        }
        if i.contains("->") {
            let n= i.get(3..4).expect("no char");
            if !starting_pos.contains(&n) {
                starting_pos.push(n);
            }
        }
    }

    let mut solutions:Vec<i64> = Vec::new();
    solutions.push(0);

    for s in starting_pos {
        let int_i: i64 = s.parse::<i64>().unwrap();
        if !solutions.contains(&int_i) {
            solutions.push(int_i);
        }
        for i in instructions.clone() {
            let solution = run_instruction(int_i, i);
            if !solutions.contains(&solution) {
                solutions.push(solution);
            }
        }
    }
    for s in solutions.clone() {
        for i in instructions.clone() {
            let solution = run_instruction(s, i);
            if !solutions.contains(&solution) {
                solutions.push(solution);
            }
        }
    }
    //println!("{:?}", solutions);

    solutions.iter().sum()
}

fn part2(input: &str) -> i64 {
    let instructions: Vec<&str> = input
    .split_whitespace()
    .map(|part| part.trim_matches(|c| c == '[' || c == ']'))
    .collect();
    //println!("{:?}", instructions); 
    let mut solutions:Vec<i64> = Vec::new();
    solutions.push(0);

    for i in instructions.clone() {
        if i.len() == 1 && !solutions.contains(&i.parse::<i64>().unwrap()){
            solutions.push(i.parse::<i64>().unwrap());
        }
        if i.contains("->") {
            let n= i.get(3..4).expect("no char");
            if !solutions.contains(&n.parse::<i64>().unwrap()) {
                solutions.push(n.parse::<i64>().unwrap());
            }
        }
    }

    for s in solutions.clone() {
        solutions = run_all_instructions(s, instructions.clone(), solutions.clone());
    }
    //println!("{:?}", solutions);

    solutions.iter().sum()
}

fn run_all_instructions(n: i64,instructions:Vec<&str>, mut solutions: Vec<i64>) -> Vec<i64> {
    for i in instructions.clone() {
        let solution = run_instruction(n, i);
        if solution.to_string().len() <= 4 && !solutions.contains(&solution) {
            solutions.push(solution);
            solutions = run_all_instructions(solution, instructions.clone(), solutions.clone());
        }
    }
    solutions
}

fn run_instruction(n:i64, i:&str) -> i64 {
    let mut answer: i64 = 0;
    if i.contains("->") {
        answer = convert(n,i.chars().nth(0).expect("missing char"), i.chars().nth(3).expect("missing char"));
    }
    else if i.contains("/") {
        let divide_by = i.replace("/", "");
        answer = n / (divide_by).parse::<i64>().unwrap()
    }
    else if i.contains("*") {
        let mult_by = i.replace("*", "");
        answer = n * (mult_by).parse::<i64>().unwrap()
    }
    else if i == "bksp" {
        answer = bksp(n)
    }
    else if i == "oct" {
        answer = oct(n)
    }
    else if i.len() == 1 {
        answer = append(n, i.parse::<i64>().unwrap())
    }
    answer

}

fn append(n:i64, a:i64) -> i64 {
    n * 10 + a
}

fn convert(n:i64, a:char, b:char) -> i64 {
    let s = n.to_string();
    let out = s.replace(a, &(b.to_string()));
    out.parse::<i64>().unwrap()
}

fn oct(n: i64) -> i64 {
    let s = format!("{:o}", n);
    s.parse::<i64>().unwrap()
}

fn bksp(n: i64) -> i64 {
    n / 10
}

fn main() {
    let input = fs::read_to_string("inputs/day05.txt").expect("missing input file");

    let start = Instant::now();
    let answer1 = part1(&input);
    let time1 = start.elapsed();
    println!("Part 1: {answer1} (took {time1:?})");

    let start = Instant::now();
    let answer2 = part2(&input);
    let time2 = start.elapsed();
    println!("Part 2: {answer2} (took {time2:?})");
}