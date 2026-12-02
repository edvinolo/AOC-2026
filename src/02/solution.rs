use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::collections::HashMap;

fn main() {
    let mut dist_mat = [[0i32;6];6];
    let mut char_map = HashMap::new();

    create_dist_mat(& mut dist_mat);
    create_char_map(& mut char_map);

    let program = read_program("input.txt", &char_map);
    let res_1 = part_one(&program, &dist_mat);
    let res_2 = part_two(&program, &dist_mat);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(program: &Vec<i32>, dist_mat: &[[i32;6];6]) -> i32 {
    let mut pos = 0i32;
    let mut dist = 0i32;

    for next in program {
        dist += dist_mat[pos as usize][*next as usize];
        pos = *next;
    }

    return dist
}

fn part_two(program: &Vec<i32>, dist_mat: &[[i32;6];6]) -> i32 {
    let mut pos = 0i32;
    let mut dist = 0i32;

    let mut new_program: Vec<i32> = program.to_vec();

    let mut count = [0i32;6];
    let order: [i32;6] = [0,5,4,3,2,1];

    for next in program {
        count[*next as usize] += 1;
    }

    let mut ptr: usize = 0;
    for i in 0..6 {
        let l = ptr;
        let j = ptr + count[order[i] as usize] as usize;

        new_program[l..j].fill(order[i]);

        ptr = j;
    }

    for next in new_program {
        dist += dist_mat[pos as usize][next as usize];
        pos = next;
    }

    return dist
}

fn create_dist_mat(dist_mat: &mut [[i32;6];6])  {
    for i in 0..6 {
        let a = i as i32;
        for j in 0..6{
            let b = j as i32;
            if i==j {
                dist_mat[i][j] = 6i32;
            } else {
                let mut x = a + 1i32;
                let mut d = 1;
                while x.rem_euclid(6) != b {
                    d += 1;
                    x += 1;
                }
                dist_mat[i][j] = d;
                // println!("{},{},{}",i,j,dist_mat[i][j]);
            }
        }
    }
}

fn create_char_map(char_map: &mut HashMap<char,i32>){
    char_map.insert('r',0);
    char_map.insert('o',1);
    char_map.insert('y',2);
    char_map.insert('g',3);
    char_map.insert('b',4);
    char_map.insert('v',5);
}

fn read_program<P>(filename: P, char_map: &HashMap<char,i32>) -> Vec<i32>
where P: AsRef<Path>, {
    let mut res = Vec::new();

    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            for c in line.chars() {
                res.push(char_map[&c]);
            }
        }
    }

    return res;
}

fn read_lines<P>(filename:P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}