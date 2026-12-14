use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::collections::HashMap;

struct Node {
    pos_set: bool,
    pos: (i32,i32),
    offset: (i32,i32),
    nbrs: Vec<String>,
}

fn main() {
    let mut nodes = read_nodes("input.txt");
    let res_1 = part_one(&mut nodes);

    println!("Part one: {},{}",res_1.0,res_1.1);
}

fn part_one(nodes: &mut HashMap<String,Node>) -> (i32,i32) {
    let goal = String::from("SHOVEL");

    set_pos(&goal,nodes);
    let res = nodes[&goal].pos;

    return res
}

fn set_pos(x: &String, nodes: & mut HashMap<String,Node>) {
    if nodes[x].pos_set {
        return
    }

    let nbrs = nodes[x].nbrs.clone();
    let offset = nodes[x].offset;
    let pos = if nbrs.len() == 1 {
            set_pos(&nbrs[0],nodes);
            add_tup(nodes[&nbrs[0]].pos,offset)
        } else {
            set_pos(&nbrs[0],nodes);
            set_pos(&nbrs[1],nodes);
            let sum = add_tup(nodes[&nbrs[0]].pos,nodes[&nbrs[1]].pos);
            (sum.0/2,sum.1/2)
        };

    let node = nodes.get_mut(x).unwrap();
    node.pos = pos;
    node.pos_set = true;
    return
}

fn add_tup(a:(i32,i32),b:(i32,i32)) -> (i32,i32) {
    let mut res = a;
    res.0 += b.0;
    res.1 += b.1;
    return res
}

fn read_nodes<P>(filename: P) -> HashMap<String,Node>
where P: AsRef<Path>, {
    let mut res: HashMap<String,Node> = HashMap::new();

    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            let mut node = Node{
                pos_set: false,
                pos: (0i32,0i32),
                offset: (0i32,0i32),
                nbrs: Vec::new(),
            };

            if line.contains("at") {
                let mut s: Vec<&str> = line.split(" ").collect();
                let p: Vec<&str> = s.pop().expect("").split(",").collect();
                node.pos.0 = p[0].parse().unwrap();
                node.pos.1 = p[1].parse().unwrap();
                node.pos_set = true;
                res.insert(s[0].to_string(),node);
            } else if line.contains("from") {
                let mut s: Vec<&str> = line.split(" ").collect();
                let p: Vec<&str> = s[2].split(",").collect();
                node.offset.0 = p[0].parse().unwrap();
                node.offset.1 = p[1].parse().unwrap();
                node.nbrs.push(s.pop().expect("").to_string());
                res.insert(s[0].to_string(),node);
            } else {
                let mut s: Vec<&str> = line.split(" ").collect();
                node.nbrs.push(s.pop().expect("").to_string());
                _ = s.pop();
                node.nbrs.push(s.pop().expect("").to_string());
                res.insert(s[0].to_string(),node);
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