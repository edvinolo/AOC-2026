/* Part one: From the input it seems like all the robots are cutoff from each other
 and can only reach one shelter. Therefore, one BFS per robot, with the target state
 set as reaching any of the shelters, should work. */

use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::collections::{VecDeque,HashMap,BinaryHeap};
use std::cmp::{Ordering,min,max};

#[derive(Clone)]
pub struct Region {
    region_map: Vec<u8>,
    width: usize,
    height: usize,
    robots: Vec<(usize,usize)>,
    shelters: Vec<(usize,usize)>,
}

impl Region {
    pub fn new() -> Self {
        Region{
            region_map: Vec::new(),
            width:0,
            height:0,
            robots: Vec::new(), 
            shelters: Vec::new()
        }
    }

    pub fn clear(&mut self) {
        self.region_map.clear();
        self.width = 0;
        self.height = 0;
        self.robots.clear();
        self.shelters.clear();
    }
}

struct Map {
    regions: Vec<Region>,
}

pub struct BFS {
    visited: Vec<bool>,
    goals: Vec<bool>,
    parents: Vec<(usize,usize)>,
    width: usize,
    q: VecDeque<(usize,usize)>,
}

impl BFS {
    pub fn new(region_map: &Vec<u8>, width: usize) -> Self {
        let mut res = BFS{
            visited: vec![false;region_map.len()],
            goals: vec![false;region_map.len()],
            parents: vec![(0,0);region_map.len()],
            width: width,
            q: VecDeque::new(),
        };
        for (i,c) in region_map.iter().enumerate() {
            if *c == 1 {
                res.visited[i] = true;
            } else if *c == 8 {
                res.goals[i] = true;
            }
        }
        return res
    }

    pub fn search(&mut self, robot: (usize,usize)) -> u64 {
        self.visited[robot.0*self.width+robot.1] = true;
        self.q.clear();
        self.q.push_back(robot);

        let mut v = robot;
        while !self.q.is_empty() {
            v = self.q.pop_front().unwrap();
            if self.goals[v.0*self.width+v.1] {
                break;
            }
            for (dx,dy) in DIRS{
                let w  = ((v.0 as isize+dx) as usize,(v.1 as isize+dy) as usize);
                if !self.visited[w.0*self.width+w.1] {
                    self.visited[w.0*self.width+w.1] = true;
                    self.parents[w.0*self.width+w.1] = v;
                    self.q.push_back(w);
                }
            }
        }

        let mut res = 1;
        let mut parent = self.parents[v.0*self.width+v.1];
        while parent != robot {
            res += 1;
            parent = self.parents[parent.0*self.width+parent.1]
        }
        return res
    }
}

pub struct BFS2 {
    region_map: Vec<u8>,
    visited: HashMap<Vec<(usize,usize)>,Vec<(usize,usize)>>,
    goal: Vec<(usize,usize)>,
    width: usize,
    q: VecDeque<Vec<(usize,usize)>>,
}

impl BFS2 {
    pub fn new(region_map: &Vec<u8>, goal: &Vec<(usize,usize)>, width: usize) -> Self {
        BFS2{
            region_map: region_map.clone(),
            visited: HashMap::new(),
            goal: goal.clone(),
            width: width,
            q: VecDeque::new(),
        }
    }

    pub fn search(&mut self, robots: Vec<(usize,usize)>) -> u64 {
        self.visited.insert(robots.clone(),robots.clone());
        self.q.clear();
        self.q.push_back(robots.clone());

        let mut v = robots.clone();
        while !self.q.is_empty() {
            v = self.q.pop_front().unwrap();
            if v == self.goal{
                break;
            }
            for (dx,dy) in DIRS{
                let mut w  = v.clone();
                for c in w.iter_mut() {
                    let temp = ((c.0 as isize + dx) as usize,(c.1 as isize + dy) as usize);
                    if self.region_map[temp.0*self.width+temp.1] != 1 {
                        *c = temp
                    }
                }
                if !self.visited.contains_key(&w) {
                    self.visited.insert(w.clone(),v.clone());
                    self.q.push_back(w);
                }
            }
        }

        let mut res = 1;
        let mut parent = &self.visited[&v];
        while *parent != robots {
            res += 1;
            parent = &self.visited[parent];
        }
        return res
    }
}

pub struct IDDFS {
    region_map: Vec<u8>,
    goal: Vec<(usize,usize)>,
    width: usize,
    max_depth: usize,
    failed: HashMap<Vec<(usize,usize)>,usize>,
}

impl IDDFS {
    pub fn new(region_map: &Vec<u8>, goal: &Vec<(usize,usize)>, width: usize, max_depth: usize) -> Self {
        IDDFS{
            region_map: region_map.clone(),
            goal: goal.clone(),
            width: width,
            max_depth: max_depth,
            failed: HashMap::new(),
        }
    }

    pub fn search(&mut self, robots: &Vec<(usize,usize)>) -> (usize,bool) {
        for depth in 0..self.max_depth {
            println!("{}",depth);
            let (found,remaining) = self.dls(robots,depth);
            if found {
                return (depth,true)
            } else if !remaining {
                return (depth,false)
            }
        }

        return(0,false);
    }

    pub fn dls(& mut self, v: &Vec<(usize,usize)>, depth: usize) -> (bool,bool) {
        if depth == 0 {
            if *v == self.goal {
                return (true,true)
            } else {
                return (false,true)
            }
        }

        if self.failed.contains_key(v) && depth <= self.failed[v]{
            return (false,true)
        }

        let mut any_remaining = false;
        for (dx,dy) in DIRS{
            let mut w  = v.clone();
            for c in w.iter_mut() {
                let temp = ((c.0 as isize + dx) as usize,(c.1 as isize + dy) as usize);
                if self.region_map[temp.0*self.width+temp.1] != 1 {
                    *c = temp;
                }
            }
            let (found,remaining) = self.dls(&w,depth-1);
            if found {
                return (true,true)
            } else if remaining {
                any_remaining = true;
            }
        }
        self.failed.insert(v.clone(),depth);
        return (false,any_remaining)
    }
}

#[derive(Clone, Eq, PartialEq)]
struct Node{
    f: usize,
    g: usize,
    state: Vec<(usize,usize)>,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.cmp(&self.f)
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Node {
    fn new(f:usize,g:usize,state:&Vec<(usize,usize)>) -> Self {
        Node{f: f, g: g, state: state.clone()}
    }
}

pub struct Astar {
    region_map: Vec<u8>,
    goal: Vec<(usize,usize)>,
    width: usize,
    open_set: BinaryHeap<Node>,
    g: HashMap<Vec<(usize,usize)>,usize>,
}

impl Astar {
    fn new(region_map: &Vec<u8>, goal: &Vec<(usize,usize)>, width: usize) -> Self {
        Astar{
            region_map: region_map.clone(),
            goal: goal.clone(),
            width: width,
            open_set: BinaryHeap::new(),
            g: HashMap::new(),
        }
    }

    fn h(&self,node: &Vec<(usize,usize)>) -> usize {
        let mut res = 0;
        for (i,c) in node.iter().enumerate() {
            let mut temp: usize;
            temp = max(c.0,self.goal[i].0) - min(c.0,self.goal[i].0);
            temp += max(c.1,self.goal[i].1) - min(c.1,self.goal[i].1);
            if temp > res {res = temp}
        }
        return res
    }

    fn search(&mut self, robots: &Vec<(usize,usize)>) -> usize {
        let res = 0usize;
        let start = Node::new(self.h(robots),0,robots);

        self.open_set.push(start.clone());
        self.g.insert(start.state.clone(),0);

        while !self.open_set.is_empty() {
            let v = self.open_set.pop().unwrap();

            if v.g > self.g[&v.state] {
                continue
            }

            if v.state == self.goal {
                return v.g
            }

            let g = self.g[&v.state]+1;
            for (dx,dy) in DIRS{
                let mut w  = v.state.clone();
                for c in w.iter_mut() {
                    let temp = ((c.0 as isize + dx) as usize,(c.1 as isize + dy) as usize);
                    if self.region_map[temp.0*self.width+temp.1] != 1 {
                        *c = temp
                    }
                }

                if !self.g.contains_key(&w) || g < self.g[&w] {
                    self.g.insert(w.clone(),g);
                    let f = self.h(&w) + g;
                    self.open_set.push(Node::new(f,g,&w));
                }
            }
        }

        return res
    }
}


const DIRS: [(isize, isize); 4] = [
    (-1, 0), (0, 1), (1, 0), (0, -1),
];


fn main() {
    let maps = read_input("input.txt");
    let res_1 = part_one(&maps);
    let res_2 = part_two(&maps);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(maps: &Map) -> u64 {
    let mut res = 1;
    for r in &maps.regions {
        let mut temp_res = 0;
        print_grid(&r.region_map,r.width);
        let mut bfs = BFS::new(&r.region_map,r.width);
        for robot in &r.robots{
            temp_res += bfs.search(*robot);
        }
        res *= temp_res;
    }
    return res
}

fn part_two(maps: &Map) -> usize {
    let mut res = 1;
    for r in &maps.regions {
        let mut astar = Astar::new(&r.region_map,&r.shelters,r.width);
        let temp = astar.search(&r.robots);
        println!("{}",temp);
        res *= temp;
    }
    return res
}

fn print_grid(grid: &Vec<u8>, width: usize) {
    let mut ptr = 0usize;
    for c in grid {
        if ptr%width == 0 {println!("")}
        print!("{}",inv_char_map(*c));
        ptr += 1;
    }
    println!("");
}

fn char_map(char: char) -> u8 {
    if char == '.' {
        return 2
    } else if char == '@' {
        return 4
    } else if char == 'S' {
        return 8
    }
    return 1
}

fn inv_char_map(c: u8) -> char {
    if c == 1 {
        return '#'
    } else if c == 2 {
        return '.'
    } else if c == 4 {
        return '@'
    } else if c == 8 {
        return 'S'
    }
    return 'X'
}

fn read_input<P>(filename: P) -> Map
where P: AsRef<Path>, {

    let mut res = Map {
                    regions: Vec::new(),
                };

    let mut i = 0usize;
    let mut j = 0usize;
    let mut temp_region = Region::new();
    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            if line == "" {
                temp_region.width = j;
                res.regions.push(temp_region.clone());
                temp_region.clear();
                i = 0;
                continue
            }

            j = 0;
            for c in line.chars(){
                temp_region.region_map.push(char_map(c));
                if c == '@' {
                    temp_region.robots.push((i,j));
                } else if c == 'S' {
                    temp_region.shelters.push((i,j));
                }
                j += 1;
            }
            i += 1;
        }
    }

    temp_region.width = j;
    temp_region.height = temp_region.region_map.len()/temp_region.width;
    res.regions.push(temp_region);

    return res
}

fn read_lines<P>(filename:P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}