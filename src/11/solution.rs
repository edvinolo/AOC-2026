/* Part one: From the input it seems like all the robots are cutoff from each other
 and can only reach one shelter. Therefore, one BFS per robot, with the target state
 set as reaching any of the shelters, should work. */

use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::cmp::{min,max};

#[derive(Clone)]
pub struct Instruction {
    add: bool,
    val: i64,
    cmp: bool,
    cmp_dir: bool, // true for <, false for >
    cmp_val: i64,
}

impl Instruction {
    pub fn new() -> Self {
        Instruction{add:false,val:0,cmp:false,cmp_dir:false,cmp_val:0}
    }
}

//Represent interval, enpoints are included
#[derive(Copy,Clone,Eq,Hash,PartialEq)]
pub struct Interval {
    a: i64,
    b: i64,
}

impl Interval {
    pub fn merge(& self, other: &Interval) -> (bool,Interval) {
        if max(self.a,other.a) <= min(self.b,other.b) {
            return (true,Interval{a:min(self.a,other.a),b:max(self.b,other.b)})
        } else if self.a == other.b + 1 {
            return (true,Interval{a:other.a,b:self.b})
        } else if other.a == self.b + 1 {
            return (true,Interval{a:self.a,b:other.b})
        }
        return (false,*other)
    }

    pub fn print(& self) {
        println!("{},{}",self.a,self.b);
    }

}

#[derive(Clone)]
pub struct Register {
    acc: i64,
    instructions: Vec<Instruction>,
    acc_state: Vec<Interval>,
    temp_acc_state: Vec<Interval>,
}

impl Register {
    pub fn new() -> Self {
        Register{acc: 2026,instructions: Vec::new(),acc_state:Vec::new(),temp_acc_state:Vec::new()}
    }

    pub fn execute_program(&mut self) -> i64 {
        for instr in self.instructions.clone() {
            self.execute_instr(&instr);
        }
        return self.acc
    }

    pub fn execute_inv_program(&mut self,start: i64) -> i64 {
        let start_int = Interval{a:start,b:start};
        self.acc_state.push(start_int);
        for (i,instr) in self.instructions.clone().iter().enumerate().rev() {
            println!("{}/{}",i+1,self.instructions.len());
            self.inv_instr(&instr);
        }

        let mut res = 0i64;
        for int in &self.acc_state {
            res += int.b - int.a + 1;
        }

        return res
    }

    pub fn execute_instr(&mut self, instr: &Instruction) {
        if instr.cmp {
            if instr.cmp_dir {
                if self.acc >= instr.cmp_val {return}
            } else {
                if self.acc <= instr.cmp_val {return}
            }
        }

        if instr.add {
            self.acc += instr.val;
        } else {
            self.acc = instr.val - self.acc;
        }

    }

    pub fn inv_instr(&mut self, instr: &Instruction) {
        if !instr.cmp {
            if instr.add {
                for acc in &self.acc_state {
                    self.temp_acc_state.push(inv_add(*acc,instr.val));
                }
            } else {
                for acc in &self.acc_state {
                    self.temp_acc_state.push(inv_sub(*acc,instr.val));
                }
            }
        } else {
            for acc in &self.acc_state {
                let temp_acc: Interval;
                if instr.add {
                    temp_acc = inv_add(*acc,instr.val);
                } else {
                    temp_acc = inv_sub(*acc,instr.val);
                }
                if instr.cmp_dir {
                    let (valid,int) = inv_lt(temp_acc,instr.cmp_val);
                    if valid {
                        self.temp_acc_state.push(int);
                    }
                    let (valid_2,int_2) = inv_ge(*acc,instr.cmp_val);
                    if valid_2 {
                        self.temp_acc_state.push(int_2);
                    }
                } else {
                    let (valid,int) = inv_gt(temp_acc,instr.cmp_val);
                    if valid {
                        self.temp_acc_state.push(int);
                    }
                    let (valid_2,int_2) = inv_le(*acc,instr.cmp_val);
                    if valid_2 {
                        self.temp_acc_state.push(int_2);
                    }
                }
            }
        }
        self.acc_state = merge_intervals(&self.temp_acc_state);
        self.temp_acc_state.clear();
    }
}

fn inv_add (int: Interval, val: i64) -> Interval {
    Interval{a:int.a-val,b:int.b-val}
}

fn inv_sub (int: Interval, val: i64) -> Interval {
    let x = val - int.a;
    let y = val-int.b;
    Interval{a:min(x,y),b:max(x,y)}
}

fn inv_lt (int: Interval, cmp_val: i64) -> (bool,Interval) {
    let lt_a = int.a < cmp_val;
    let lt_b = int.b < cmp_val;

    if !lt_a {return (false,int)}
    let mut res = Interval{a:int.a, b:int.b};
    if !lt_b {res.b = cmp_val-1}
    return (true,res)
}

fn inv_gt (int: Interval, cmp_val: i64) -> (bool,Interval) {
    let gt_a = int.a > cmp_val;
    let gt_b = int.b > cmp_val;

    if !gt_b {return (false,int)}

    let mut res = Interval{a:int.a, b:int.b};
    if !gt_a {res.a = cmp_val+1}
    return (true,res)
}

fn inv_le (int: Interval, cmp_val: i64) -> (bool,Interval) {
    let le_a = int.a <= cmp_val;
    let le_b = int.b <= cmp_val;

    if !le_a {return (false,int)}

    let mut res = Interval{a:int.a, b:int.b};
    if !le_b {res.b = cmp_val}
    return (true,res)
}

fn inv_ge (int: Interval, cmp_val: i64) -> (bool,Interval) {
    let ge_a = int.a >= cmp_val;
    let ge_b = int.b >= cmp_val;

    if !ge_b {return (false,int)}

    let mut res = Interval{a:int.a, b:int.b};
    if !ge_a {res.a = cmp_val}
    return (true,res)
}

fn merge_intervals(intervals: &Vec<Interval>) -> Vec<Interval> {
    let mut temp_int = intervals.clone();
    let mut res: Vec<Interval> = Vec::new();
    let mut merged = vec![false;temp_int.len()];

    while temp_int.len() != res.len() {
        if res.len() > 0 {
            merged = vec![false;res.len()];
            temp_int = res.clone();
            res.clear();
        }
        for i in 0..temp_int.len() {
            for j in i+1..temp_int.len() {
                let (merged_j,x) = temp_int[i].merge(&temp_int[j]);
                if merged_j {
                    merged[i] = true;
                    merged[j] = true;
                    res.push(x);
                }
            }
            if !merged[i] {
                res.push(temp_int[i]);
            }
        }
    }

    return res
}

fn main() {
    let mut register = read_input("input.txt");
    let res_1 = part_one(&mut register);
    let res_2 = part_two(&mut register);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(register: &mut Register) -> i64 {
    return register.execute_program()
}

fn part_two(register: &mut Register) -> i64 {
    return register.execute_inv_program(2026)
}

fn read_input<P>(filename: P) -> Register
where P: AsRef<Path>, {

    let mut res = Register::new();
    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            let s: Vec<&str> = line.split(" ").collect();
            let mut instr = Instruction::new();

            if s[3] == "+" {
                instr.add = true;
                instr.val = s[4].parse().unwrap();
            } else {
                instr.add = false;
                instr.val = s[2].parse().unwrap();
            }

            if s.len() == 9 {
                instr.cmp = true;
                instr.cmp_dir = s[7] == "<";
                instr.cmp_val = s[8].parse().unwrap();
            }
            res.instructions.push(instr);
        }
    }

    return res
}

fn read_lines<P>(filename:P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}