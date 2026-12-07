use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;

fn main() {
    let map = read_program("input.txt");
    let res_1 = part_one(&map);
    let res_2 = part_two(&map);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(map: &Vec<Vec<bool>>) -> i32 {
    let mut res = 0i32;

    let mut l: usize = 0;
    for row in map {
        for i in 0..row.len() {
            if row[i] {
                for j in i+1..row.len(){
                    if row[j]{
                        let k = l + j-i;
                        if 1 <= k && k < map.len() {
                            if map[k][i] && map[k][j]{
                                res += 1;
                            }
                        }
                    }
                }
            }
        }
        l += 1;
    }
    return res
}

fn part_two(map: &Vec<Vec<bool>>) -> i32 {
    let mut res = 0i32;

    let mut l: usize = 0;
    for row in map {
        for i in 0..row.len() {
            if row[i] {
                for n in l..map.len(){
                for j in i+1..row.len(){
                    if map[n][j]{
                        let k = j-i;
                        let s = n-l;
                        if in_bounds_1(n,j,k,s,map) && in_bounds_2(n,j,k,s,map){
                            if map[n+k][j-s] && map[n+k-s][j-s-k] {
                                res += 1;
                            }
                        }
                    }
                }
                }
            }
        }
        l += 1;
    }
    return res
}

fn in_bounds_1(n:usize,j:usize,k:usize,s:usize,map:&Vec<Vec<bool>>) -> bool{
    if (n+k) >= map.len() || (j as i32-s as i32) < 0i32{
        return false
    }
    return true
}
fn in_bounds_2(n:usize,j:usize,k:usize,s:usize,map:&Vec<Vec<bool>>) -> bool{
    if (n+k-s) >= map.len() || ((n+k) as i32 - s as i32) < 0i32 {
        return false
    } else if (j as i32-s as i32 - k as i32) < 0i32{
        return false
    }
    return true
}

fn read_program<P>(filename: P) -> Vec<Vec<bool>>
where P: AsRef<Path>, {
    let mut res = Vec::new();

    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            let mut row = Vec::new();
            for c in line.chars() {
                if c == '#'{
                    row.push(true);
                } else if c == '.' {
                    row.push(false);
                }
            }
            res.push(row);
        }
    }

    return res;
}

fn read_lines<P>(filename:P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}