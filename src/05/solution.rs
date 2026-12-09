use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::collections::HashSet;

struct Instr {
    op: fn(& mut String,i32,i32)-> (),
    a: i32,
    b: i32,
}

fn main() {
    let instructions = read_instructions("input.txt");
    let res_1 = part_one(&instructions);
    let res_2 = part_two(&instructions);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(instructions: &Vec<Instr>) -> i32 {
    let mut unique_res: HashSet<String> = HashSet::new();

    unique_res.insert(String::from("0"));
    for instr_1 in instructions {
        let mut state = String::from("0");
        (instr_1.op)(& mut state,instr_1.a,instr_1.b);
        unique_res.insert(state.clone());
        for instr_2 in instructions {
            let mut state_2 = state.clone();
            (instr_2.op)(& mut state_2,instr_2.a,instr_2.b);
            unique_res.insert(state_2.clone());
            for instr_3 in instructions {
                let mut state_3 = state_2.clone();
                (instr_3.op)(& mut state_3,instr_3.a,instr_3.b);
                unique_res.insert(state_3.clone());
            }
        }
    }

    let mut res = 0i32;
    for x in unique_res.iter() {
        let x_i: i32 = x.parse().unwrap();
        res += x_i;
    }
    return res
}

fn part_two(instructions: &Vec<Instr>) -> i32 {
    let mut unique_res: HashSet<String> = HashSet::new();
    unique_res.insert(String::from("0"));

    let mut grew = true;

    let mut len_res = unique_res.len();
    while grew {
        for instr in instructions {
            for state in unique_res.clone(){
                let mut temp = state.clone();
                (instr.op)(& mut temp, instr.a, instr.b);
                if temp.len() <= 4 {
                    unique_res.insert(temp.clone());
                }
            }
        }
        if unique_res.len() == len_res {
            grew = false;
        } else {
            len_res = unique_res.len();
        }
    }

    let mut res = 0i32;
    for x in unique_res.iter() {
        let x_i: i32 = x.parse().unwrap();
        res += x_i;
    }
    return res
}

fn decode_instruction(instr: &String) -> Instr {
    let mut res = Instr{
                    op: append,
                    a: 0,
                    b: 0,
    };

    if instr.contains("*") {
        res.op = mult;
        res.a = instr.strip_suffix("]").unwrap().strip_prefix("[*").unwrap().parse().unwrap();
    } else if instr.contains("/") {
        res.op = div;
        res.a = instr.strip_suffix("]").unwrap().strip_prefix("[/").unwrap().parse().unwrap();
    } else if instr.contains("->") {
        res.op = replace;
        let mut temp = instr.split("->");
        res.a = temp.next().unwrap().strip_prefix("[").unwrap().parse().unwrap();
        res.b = temp.next().unwrap().strip_suffix("]").unwrap().parse().unwrap();
    } else if instr.contains("oct") {
        res.op = octal;
    } else if instr.contains("bksp") {
        res.op = backspace;
    } else {
        res.a = instr.strip_suffix("]").unwrap().strip_prefix("[").unwrap().parse().unwrap();
    }

    return res
}

fn append(state: & mut String, a: i32, _b: i32) {
    if state == "0" {
        *state = a.to_string();
    } else {
        state.push_str(&a.to_string());
    }
}

fn mult(state: & mut String,a: i32, _b: i32) {
    let mut b: i32 = state.parse().unwrap();
    b *= a;
    *state = b.to_string();
}

fn div(state: & mut String,a: i32, _b: i32) {
    let mut b: i32 = state.parse().unwrap();
    b /= a;
    *state = b.to_string();
}

fn replace(state: & mut String, a: i32, b:i32) {
    *state = state.replace(&a.to_string(),&b.to_string());
}

fn octal(state: & mut String, _a: i32, _b: i32) {
    let x: i32 = state.parse().unwrap();
    if x == 0 {return}

    state.clear();
    let mut q = x;
    let mut r: i32;

    while q > 0 {
        r = q%8;
        q /= 8;
        state.push_str(&r.to_string());
    }
    *state = state.chars().rev().collect();
}

fn backspace(state: & mut String, _a: i32, _b: i32) {
    if state.len() > 1 {
        state.pop();
    } else {
        *state = "0".to_string();
    }
}

fn read_instructions<P>(filename: P) -> Vec<Instr>
where P: AsRef<Path>, {
    let mut res = Vec::new();

    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            for instr in line.split(" ") {
                res.push(decode_instruction(&instr.to_string()));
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