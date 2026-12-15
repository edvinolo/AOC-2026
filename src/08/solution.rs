use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;

#[derive(Clone)]
struct Password {
    seed: Vec<char>,
    start: usize,
    len: usize,
}

fn main() {
    let password = read_input("input.txt");
    let res_1 = part_one(&password);
    let res_2 = part_two(& password);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(password: &Password) -> String {
    let mut string = password.seed.clone();
    let mut n = 1;

    let mut temp  = Vec::new();
    while string.len() < password.start + password.len {
        temp.push(' ');
        temp.clone_from_slice(&string[n-1..2*n-1]);
        for c in temp.iter().rev() {
            string.push(*c);
        }
        n += 1;
    }

    let i = password.start-1;
    let j = i + password.len;
    let mut res = String::new();
    for k in i..j {
        res.push(string[k]);
    }

    return res
}

fn part_two(password_in: &Password) -> String {
    let mut password = password_in.clone();
    password.start += 100000000000000usize;

    let mut res = String::new();
    for p in 0..password.len {
        let mut loc = password.start + p;
        while loc > password.seed.len() {
            let n = compute_n(loc,&password);
            loc = n + (str_len(n,&password) - loc);
        }
        res.push(password.seed[loc-1]);
    }

    return res
}

fn compute_n(loc: usize, password: &Password) -> usize {
    let padding = loc - password.seed.len();
    let n = ((1f64+(8*padding) as f64).sqrt()-1f64)*0.5f64;
    return n.ceil() as usize
}

fn str_len(n: usize, password: &Password) -> usize {
    return password.seed.len() + n*(n+1)/2
}

fn read_input<P>(filename: P) -> Password
where P: AsRef<Path>, {
    let mut res = Password {
                    seed: Vec::new(),
                    start: 0,
                    len: 0,
    };

    let mut i = 0;
    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            let s: Vec<&str> = line.split(" ").collect();

            if i == 0{
                res.seed = s[1].chars().collect();
                i += 1;
            } else if i == 1 {
                res.start = s[2].parse().unwrap();
                i += 1;
            } else if i == 2 {
                res.len = s[2].parse().unwrap();
                i += 1;
            }
        }
    }

    return res
}

fn read_lines<P>(filename:P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}