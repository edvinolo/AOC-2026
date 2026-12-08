use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;

fn main() {
    let codes = read_program("input.txt");
    let res_1 = part_one(&codes);
    let res_2 = part_two(&codes);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(codes: &Vec<String>) -> i32 {
    let mut res = 0i32;
    for code in codes {
        res += find_min(&code);
    }
    return res
}

fn part_two(codes: &Vec<String>) -> i32 {
    let mut code = String::new();
    for c in codes {
        code.push_str(c);
    }
    return find_min(&code)
}

fn find_min(code: &String) -> i32{
    for i in 1..code.len()+1 {
        if is_match(i,&code) {
            return i as i32
        }
    }
    return 0
}

fn is_match(i:usize, code: &String) -> bool {
    for j in 0..i {
        let mut prev = 's';
        for k in (j..code.len()).step_by(i) {
            let c = code.chars().nth(k).unwrap();
            if c != '?' {
                if prev == 's' {
                    prev = c;
                } else if c != prev{
                    return false
                }
            }
        }
    }
    return true
}

fn read_program<P>(filename: P) -> Vec<String>
where P: AsRef<Path>, {
    let mut res = Vec::new();

    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            res.push(line);
        }
    }

    return res;
}

fn read_lines<P>(filename:P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}