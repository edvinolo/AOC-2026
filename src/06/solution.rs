use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::collections::{HashMap,VecDeque};

struct Node {
    nbrs: Vec<i32>,
    n_nbrs: i32,
}

fn main() {
    let nodes = read_nodes("input.txt");
    let res_1 = part_one(&nodes);
    let res_2 = part_two(&nodes);

    println!("Part one: {}",res_1);
    println!("Part two: {},{}",res_2.0,res_2.1);
}

fn part_one(nodes: &HashMap<i32,Node>) -> i32 {
    /* The center node will be n-1 L_1 distance from each of the corners */
    let res = 0i32;

    let mut grid_size = nodes.len().isqrt() as i32;
    if grid_size*grid_size < nodes.len() as i32 {
        grid_size += 1;
    }

    let mut corners = Vec::new();

    for (node,val) in nodes {
        if (*val).n_nbrs == 2 {
            corners.push(*node);
        }
        if corners.len() >= 4 {break}
    }

    for node in nodes.keys() {
        let mut mid = true;
        for corner in &corners {
            let dist = bfs(&nodes,*node,*corner);
            if dist != grid_size-1 {
                mid = false;
                break
            }
        }
        if mid {return *node}
    }

    return res
}

fn part_two(nodes: &HashMap<i32,Node>) -> (i32,i32) {
    /* Find corner nodes and use those to define and compute local coordinates.
        Then transform the local frame by first shifting to match point one,
        and then rotating about point one to search for a match with points two and three.
        If no such match is possible, pick a different orientation of the corners,
        which flips the local frame. */
    // let goal = 7; // Test.
    let goal = 2026; // Input.

    let mut grid_size = nodes.len().isqrt() as i32;
    if grid_size*grid_size < nodes.len() as i32 {
        grid_size += 1;
    }

    // let coords = [(11i32,20i32),(10i32,22i32),(12i32,20i32)]; // Test
    let coords = [(47i32,30i32),(29i32,59i32),(56i32,35i32)]; // Input

    let mut corners: Vec<i32> = Vec::new();
    for (id,node) in nodes {
        if (*node).n_nbrs == 2 {
            corners.push(*id);
        }
        if corners.len() >= 4 {break}
    }

    let a = corners[0];
    for c in &corners[1..] {
        if bfs(&nodes,a,*c) == grid_size-1{
            let b = *c;
            let mut local_coords = [(0i32,0i32);3];
            for i in 1..4{
                local_coords[i-1] = compute_local_coords(&nodes,grid_size,a,b,i as i32);
            }

            let mut x_local_coords = compute_local_coords(&nodes,grid_size,a,b,goal);

            // Translate to match first point
            let delta = sub_tup(coords[0],local_coords[0]);
            for i in 0..3{
                local_coords[i] = add_tup(local_coords[i],delta);
            }
            x_local_coords = add_tup(x_local_coords,delta);

            //Rotate to match second point
            let mut second = local_coords[1] == coords[1];
            if !second {
                for _i in 0..3 {
                    local_coords[1] = rotate(local_coords[0],local_coords[1]);
                    local_coords[2] = rotate(local_coords[0],local_coords[2]);
                    x_local_coords = rotate(local_coords[0],x_local_coords);
                    if local_coords[1] == coords[1] {
                        second = true;
                        break
                    }
                }
            }

            // Check if third point mathces, else move to next corner orientation
            if second && local_coords[2] == coords[2] {
                return x_local_coords;
            }
        }
    }

    return (0i32,0i32)

}

fn add_tup(a:(i32,i32),b:(i32,i32)) -> (i32,i32) {
    let mut res = a;
    res.0 += b.0;
    res.1 += b.1;
    return res
}

fn sub_tup(a:(i32,i32),b:(i32,i32)) -> (i32,i32) {
    let mut res = a;
    res.0 -= b.0;
    res.1 -= b.1;
    return res
}

fn rotate(a:(i32,i32),b:(i32,i32)) -> (i32,i32) {
    let mut res = sub_tup(b,a);
    res = (-res.1,res.0);
    res = add_tup(a,res);
    return res
}

fn compute_local_coords(nodes: &HashMap<i32,Node>,n: i32,a: i32,b: i32, p: i32) -> (i32,i32) {
    let da = bfs(&nodes,a,p);
    let db = bfs(&nodes,b,p);

    let x = (da-db + n-1)/2;
    let y = da-x;

    return (x,y);
}

fn bfs(nodes: &HashMap<i32,Node>, start: i32, goal: i32) -> i32 {
    let mut res =  0i32;

    let mut q = VecDeque::new();
    let mut visited = HashMap::new();
    let mut v = 0i32;

    visited.insert(&start,start);
    q.push_back(start);
    while !q.is_empty() {
        v = q.pop_front().expect("Returned None");
        if v == goal {
            break;
        }
        for w in &nodes[&v].nbrs {
            if !visited.contains_key(&w) {
                visited.insert(&w,v);
                q.push_back(*w);
            }
        }
    }

    while v != start {
        res += 1;
        v = visited[&v];
    }

    return res

}

fn read_nodes<P>(filename: P) -> HashMap<i32,Node>
where P: AsRef<Path>, {
    let mut res: HashMap<i32,Node> = HashMap::new();

    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            let mut it = line.split("-");
            let a: i32 = it.next().unwrap().parse().unwrap();
            if !res.contains_key(&a) {
                let node = Node {
                                nbrs: Vec::new(),
                                n_nbrs: 0,
                };
                res.insert(a,node);
            }
            let jt = it.next().unwrap().split(",");
            for b_s in jt {
                let b: i32 = b_s.parse().unwrap();
                if let Some(temp) = res.get_mut(&a) {
                    (*temp).nbrs.push(b);
                }
                if !res.contains_key(&b) {
                    let node = Node {
                                nbrs: Vec::new(),
                                n_nbrs: 0,
                                };
                    res.insert(b,node);
                }
                if let Some(temp) = res.get_mut(&b) {
                    (*temp).nbrs.push(a);
                }
            }
        }
    }

    for (_,temp) in res.iter_mut() {
        (*temp).n_nbrs = (*temp).nbrs.len() as i32;
    }

    return res;
}

fn read_lines<P>(filename:P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}