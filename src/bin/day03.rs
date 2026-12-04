use std::fs;
use std::time::Instant;

fn part1(input: &str) -> i64 {
    let grid: Vec<Vec<char>> = input
    .lines()
    .map(|line| line.chars().collect())
    .collect();
    let mut squares: i64 = 0;

    for (r, row) in grid.iter().enumerate() {
    for (c, &cell) in row.iter().enumerate() {
        if cell == '#' {
            println!("({r} , {c}) start of square");
            squares += check_for_squares(r, c, &grid, 0, (grid.len() - r).min(grid.len() - c)-1);
        } 
    }
}
    squares
}

fn part2(input: &str) -> i64 {
        let grid: Vec<Vec<char>> = input
    .lines()
    .map(|line| line.chars().collect())
    .collect();
    let mut squares: i64 = 0;

    for (r, row) in grid.iter().enumerate() {
    for (c, &cell) in row.iter().enumerate() {
        if cell == '#' {
            squares += check_for_squares(r, c, &grid, 0, (grid.len() - r).min(grid.len() - c)-1);
            squares += check_for_squares_with_rotation(r, c, &grid, 0, grid.len()-1);
        } 
    }
}
    squares
}

fn check_for_squares(x: usize, y: usize, grid: &Vec<Vec<char>>, mut square_count: i64, space_left: usize) -> i64 {
    if space_left > 0 {
        if grid[x + space_left][y] == '#'  && grid[x][y + space_left] == '#' && grid[x + space_left][y + space_left] == '#' {
            square_count += 1;
            //println!("square found starting ({x} , {y}) with length {space_left}");
        }
        square_count = check_for_squares(x, y, grid, square_count, space_left-1);
    }
    square_count
}

fn check_for_squares_with_rotation(r: usize, c: usize, grid: &Vec<Vec<char>>, mut square_count: i64, square_size: usize) -> i64 {
    //for the size of square being looked at currently 
    //loop through all possibilities of splitting the number e.g. if side length 3: 3 straight, 2 right 1 down, 1 right 2 down
    // if 5: 5r, 4r 1d, 3r 2d, 2r 3d, 1r 4d
    if square_size > 0 {
        for rotation in 1..((square_size/2)+1) {
            let (ri, ci, s, rot) = (r as i64, c as i64, square_size as i64, rotation as i64);

            let p1 = (ri + rot,         ci + s - rot);
            let p2 = (ri + s, ci + s - rot - rot);
            let p3 = (ri + s - rot,     ci - rot);

            let p4 = (ri + rot,         ci - s + rot);
            let p5 = (ri + s, ci - s + rot + rot);
            let p6 = (ri + s - rot,     ci + rot);

            let a = [p1, p2, p3];
            let b = [p4, p5, p6];
            let mut already_seen: bool = false;
            //println!("size {square_size} rot {rotation} | a={a:?} b={b:?}");
            if square_size%2 == 0 && rotation == square_size/2 {
                already_seen = true;
            }
            if all_hash(grid, &a) {
                square_count += 1;
                //println!("square found at {a:?}")
            }
            if all_hash(grid, &b) && !already_seen {
                square_count += 1;
                //println!("square found at {b:?}")
            }
        }
        square_count = check_for_squares_with_rotation(r, c, grid, square_count, square_size -1);
    }
    square_count
}

fn all_hash(grid: &[Vec<char>], pts: &[(i64, i64)]) -> bool {
    let h = grid.len() as i64;
    let w = grid[0].len() as i64;
    pts.iter().all(|&(r, c)| {
        r >= 0 && r < h && c >= 0 && c < w && grid[r as usize][c as usize] == '#'
    })
}
fn main() {
    let input = fs::read_to_string("inputs/day03.txt").expect("missing input file");

    let start = Instant::now();
    let answer1 = part1(&input);
    let time1 = start.elapsed();
    println!("Part 1: {answer1} (took {time1:?})");

    let start = Instant::now();
    let answer2 = part2(&input);
    let time2 = start.elapsed();
    println!("Part 2: {answer2} (took {time2:?})");
}