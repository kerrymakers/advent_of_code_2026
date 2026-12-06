use std::fs;
use std::time::Instant;

fn part1(input: &str) -> i64 {
    //find corners (only 2 connections)
    //find edges (3 connections)

    //construct a map where every id has the ones it is connected to as currently only 1 way 
    // loop through each id in list, check if appears in any other are connected 
    // 7-8
    // 6-9,8
    //split: before - = id, after dash = Vec<i64> of connections 

    let mut c: Vec<Connection> = input.lines().map(parse_line).collect::<Vec<Connection>>();

    for x in 0..c.len() {
        for a in 0..c[x].connections.len() {
            let found = c.iter().any(|it| it.id == c[x].connections[a]);
            if !found {
                let item = Connection{id:c[x].connections[a], connections:Vec::new()};
                c.push(item);
            }
        }
    }
    for x in 0..c.len() {
        for y in 0..c.len() {
            //if at the end then add to list 
            //check if id of c is in connections of any others 
            if c[y].connections.contains(&c[x].id) && !c[x].connections.contains(&c[y].id) {
                let id = c[y].id;
                c[x].connections.push(id);
            }
        }
    }
    let mut edges: Vec<Connection> = Vec::new();
    let mut corners: Vec<Connection> = Vec::new();

    for i in 0..c.len() {
        if c[i].connections.len() == 2 {
            corners.push(c[i].clone());
            //println!("corner: {:?}", c[i]);
        }
        if c[i].connections.len() == 3 {
            edges.push(c[i].clone());
            //println!("edge: {:?}", c[i]);
        }
    }
    let sqlen: usize = (edges.len()/4) + 2;
    //println!("length: {:?}", sqlen);

    let mut lightmap = vec![vec![-1; sqlen]; sqlen];
    lightmap[0][0] = corners[0].id;
    lightmap[0][1] = corners[0].connections[0];
    lightmap[1][0] = corners[0].connections[1];

    //top row 
    
    for i in 2..sqlen {
        //check previous light connections
        let p = c.iter().find(|it| it.id == lightmap[0][i-1]).unwrap();
        //find the one that is an edge or a corner that has a connection of prev id 
        for j in 0..p.connections.len() {
            let q = c.iter().find(|it| it.id == p.connections[j]).unwrap();
            if !is_placed(&lightmap,q.id) {
                if q.connections.len() == 2 || q.connections.len() == 3 {
                    lightmap[0][i] = q.id;
                }
            }
        }
    }
    //fill column 0 
        for i in 2..sqlen {
        //check previous light connections
        let p = c.iter().find(|it| it.id == lightmap[i-1][0]).unwrap();
        //find the one that is an edge or a corner that has a connection of prev id 
        for j in 0..p.connections.len() {
            let q = c.iter().find(|it| it.id == p.connections[j]).unwrap();
            if !is_placed(&lightmap,q.id) {
                if q.connections.len() == 2 || q.connections.len() == 3 {
                    lightmap[i][0] = q.id;
                }
            }
        }
    }

    //go through each row until half way
    for row in 1..(sqlen/2)+1 {
        for col in 1..(sqlen/2)+1 {
            //left lightbox
            //up lightbox
            //check which id appears in both connections 
            //place that one 
            let l = c.iter().find(|it| it.id == lightmap[row][col-1]).unwrap();
            let u = c.iter().find(|it| it.id == lightmap[row-1][col]).unwrap();
            let common: Vec<i64> = (l.connections).iter()
            .filter(|x| (u.connections).contains(x))
            .cloned()
            .collect();
            //let q = c.iter().find(|it| it.id == common[0]).unwrap();
            for a in common {
                if !is_placed(&lightmap,a) {
                lightmap[row][col] = a;
                }
            }
        }
    }
    lightmap[sqlen/2][sqlen/2]
}

fn is_placed(lightmap: &[Vec<i64>], id: i64) -> bool {
    lightmap.iter().any(|row| row.contains(&id))
}

#[derive(Debug, Clone)]
struct Connection {
    id : i64,
    connections: Vec<i64>,
}

fn parse_line(line: &str) -> Connection {
    let (left, right) = line.split_once('-').unwrap();
    let id = left.trim().parse::<i64>().unwrap();
    let connections = right
        .split(',')
        .map(|s| s.trim().parse::<i64>().unwrap())
        .collect();
    Connection {id, connections}
}

fn part2(input: &str) -> i64 {
    let mut c: Vec<Connection> = input.lines().map(parse_line).collect::<Vec<Connection>>();

    for x in 0..c.len() {
        for a in 0..c[x].connections.len() {
            let found = c.iter().any(|it| it.id == c[x].connections[a]);
            if !found {
                let item = Connection{id:c[x].connections[a], connections:Vec::new()};
                c.push(item);
            }
        }
    }
    for x in 0..c.len() {
        for y in 0..c.len() {
            //if at the end then add to list 
            //check if id of c is in connections of any others 
            if c[y].connections.contains(&c[x].id) && !c[x].connections.contains(&c[y].id) {
                let id = c[y].id;
                c[x].connections.push(id);
            }
        }
    }
    let mut edges: Vec<Connection> = Vec::new();
    let mut corners: Vec<Connection> = Vec::new();

    for i in 0..c.len() {
        if c[i].connections.len() == 2 {
            corners.push(c[i].clone());
        }
        if c[i].connections.len() == 3 {
            edges.push(c[i].clone());
        }
    }
    let sqlen: usize = (edges.len()/4) + 2;

    let mut lightmap = vec![vec![-1; sqlen]; sqlen];
    lightmap[0][0] = corners[0].id;
    lightmap[0][1] = corners[0].connections[0];
    lightmap[1][0] = corners[0].connections[1];

    //top row 
    
    for i in 2..sqlen {
        //check previous light connections
        let p = c.iter().find(|it| it.id == lightmap[0][i-1]).unwrap();
        //find the one that is an edge or a corner that has a connection of prev id 
        for j in 0..p.connections.len() {
            let q = c.iter().find(|it| it.id == p.connections[j]).unwrap();
            if !is_placed(&lightmap,q.id) {
                if q.connections.len() == 2 || q.connections.len() == 3 {
                    lightmap[0][i] = q.id;
                }
            }
        }
    }
    //fill column 0 
        for i in 2..sqlen {
        //check previous light connections
        let p = c.iter().find(|it| it.id == lightmap[i-1][0]).unwrap();
        //find the one that is an edge or a corner that has a connection of prev id 
        for j in 0..p.connections.len() {
            let q = c.iter().find(|it| it.id == p.connections[j]).unwrap();
            if !is_placed(&lightmap,q.id) {
                if q.connections.len() == 2 || q.connections.len() == 3 {
                    lightmap[i][0] = q.id;
                }
            }
        }
    }

    //go through each row until half way
    for row in 1..sqlen {
        for col in 1..sqlen {
            //left lightbox
            //up lightbox
            //check which id appears in both connections 
            //place that one 
            let l = c.iter().find(|it| it.id == lightmap[row][col-1]).unwrap();
            let u = c.iter().find(|it| it.id == lightmap[row-1][col]).unwrap();
            let common: Vec<i64> = (l.connections).iter()
            .filter(|x| (u.connections).contains(x))
            .cloned()
            .collect();
            //let q = c.iter().find(|it| it.id == common[0]).unwrap();
            for a in common {
                if !is_placed(&lightmap,a) {
                    lightmap[row][col] = a;
                    if a == 1 {
                        println!("1 is at {row}, {col}");
                    }
                    else if a == 2 {
                        println!("2 is at {row}, {col}");
                    }
                    else if a == 3 {
                        println!("3 is at {row}, {col}");
                    }
                    else if a == 2026 {
                        println!("2026 is at {row}, {col}");
                    }
                }
            }
        }
    }
    //find row and column of id 1,2 and 3
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.
    // 1: (36, 13) -> (47, 30) = (+11,+17)
    // 2: (7, 31) -> (29, 59) = (+22,+28)
    // 3: (31, 4) -> (56, 35) = (+25,+31)

    // 1: 1,0 -> 11,20
    // 2: 0,2 -> 10,22
    // 3: 2,0 -> 12,20
    // 7: 2,2 -> 12,22

    // 4--9--2
    // |  |  |
    // 1--6--5
    // |  |  |
    // 3--8--7

    lightmap[sqlen/2][sqlen/2]
}

fn main() {
    let input = fs::read_to_string("inputs/day06.txt").expect("missing input file");

    let start = Instant::now();
    let answer1 = part1(&input);
    let time1 = start.elapsed();
    println!("Part 1: {answer1} (took {time1:?})");

    let start = Instant::now();
    let answer2 = part2(&input);
    let time2 = start.elapsed();
    println!("Part 2: {answer2} (took {time2:?})");
}