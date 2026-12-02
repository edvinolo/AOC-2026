use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::collections::HashMap;

struct IDCount {
    id: u32,
    count: u32,
}

struct Data {
    index_map: HashMap<u32,u32>,
    id_vec: Vec<IDCount>,
}

fn main() {
    let mut data = read_ids("input.txt");
    let res_1 = part_one(& mut data);
    let res_2 = part_two(& data);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(input: &mut Data) -> u32 {
    let mut res = 1u32;
    input.id_vec.sort_by_key(|x| x.count);
    let mut rev = input.id_vec.iter().rev();
    for i in 1..4{
        // println!("{}", rev.next());
        let id = rev.next().unwrap().id;
        println!("{}", id);
        res *= id;
    }

    return res
}

fn part_two(input: &Data) -> u32 {
    let mut res = 1u32;
    let mut rev = input.id_vec.iter();
    for i in 1..4{
        // println!("{}", rev.next());
        let id = rev.next().unwrap().id;
        println!("{}", id);
        res *= id;
    }

    return res
}

fn read_ids<P>(filename: P) -> Data
where P: AsRef<Path>, {
    let mut res = Data{
        index_map: HashMap::new(),
        id_vec: Vec::new(),
    };

    let mut i: u32 = 0;
    let mut index: usize;
    let mut id: u32;
    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            // println!("{}",line);
            id = line.parse().unwrap();
            // println!("{}",id);
            if res.index_map.contains_key(&id){
                index = res.index_map[&id] as usize;
                res.id_vec[index].count += 1;
            } else {
                res.index_map.insert(id,i);
                res.id_vec.push(IDCount{id:id,count:1});
                i += 1;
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