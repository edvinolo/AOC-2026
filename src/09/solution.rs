use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::collections::{HashSet,HashMap,VecDeque};

#[derive(Clone,Eq,Hash,PartialEq,Copy)]
pub struct Coords {
    x: usize,
    y: usize,
}

#[derive(Clone)]
struct Tile {
    coords: Coords,
    trace: char,
    possible: HashSet<char>,
    print_factor: u64,
    nbrs: Vec<Coords>,
}

#[derive(Clone)]
struct Grid {
    placed: HashMap<Coords,Tile>,
    unplaced: HashMap<Coords,Tile>,
    max_coords: Coords,
}

pub struct Flood {
    stamp: Vec<u32>,
    cur: u32,
    stack: Vec<Coords>,
}

impl Flood {
    pub fn new(h: usize, w: usize) -> Self {
        Flood {stamp: vec![0;h*w], cur: 0, stack: Vec::new()}
    }

    pub fn region_ok(
        &mut self,
        start: Coords,
        tiles: &Vec<u8>,
        visited: &Vec<bool>,
        n_unvisited: usize,
        width: usize,
    ) -> bool {
        let height = tiles.len()/width;

        self.cur += 1;
        self.stack.clear();
        self.stack.push(start);
        let mut n_filled = 0usize;

        while !self.stack.is_empty() {
            let n = self.stack.pop().unwrap();
            if in_bounds(n,tiles.len(),width)  && !visited[n.x*width+n.y]
               && self.stamp[n.x*width + n.y] != self.cur {
                self.stamp[n.x*width + n.y] = self.cur;
                n_filled += 1;
                for (_,_,dx,dy) in DIRS {
                    let x = dx + n.x as isize;
                    let y = dy + n.y as isize;
                    if in_bounds_is(x,y,height,width) 
                        && self.stamp[x as usize*width + y as usize] != self.cur 
                        && tiles[x as usize*width + y as usize] != 0 {
                        let c = Coords{x:x as usize,y:y as usize};
                        self.stack.push(c);
                    }
                }
            }
        }

        if n_filled != n_unvisited {
            return false
        }

        return true

    }
}

pub struct Loop {
    stamp: Vec<usize>,
    cur: usize,
}

impl Loop {
    pub fn new(h: usize, w: usize) -> Self {
        Loop {stamp: vec![0;h*w], cur: 0}
    }

    pub fn is_small_loop(
        &mut self,
        start: Coords,
        tiles: &Vec<u8>,
        width: usize,
        n_tiles: usize
    ) -> bool
    {
        self.cur += 1;
        let res = false;
        let mut ptr = start;
        let mut n_loop = 1usize;
        self.stamp[start.x*width + start.y] = self.cur;

        'traverse: loop{
            if gen_possible(tiles[ptr.x*width + ptr.y]).len() != 1 {
                break
            }

            let nbrs = nbrs_2(tiles[ptr.x*width + ptr.y], ptr);
            if nbrs.len() != 2 {
                break
            }

            for n in nbrs {
                if self.stamp[n.x*width+n.y] != self.cur {
                    ptr = n;
                    self.stamp[ptr.x*width+ptr.y] = self.cur;
                    n_loop += 1;
                    continue 'traverse
                }
            }

            if n_loop != n_tiles {
                return true
            } else {
                break
            }
        }

        return res
    }
}

const U: u8 = 1; const R: u8 = 2; const D: u8 = 4; const L: u8 = 8;
const OBS: u8 = 0;

// '|' '-' 'L' 'J' '7' 'F'
const U_D_C: u8 = U|D;
const L_R_C: u8 = L|R;
const U_R_C: u8 = U|R;
const U_L_C: u8 = U|L;
const D_L_C: u8 = D|L;
const D_R_C: u8 = D|R;
// const TILES_C: [u8; 6] = [U|D, L|R, U|R, U|L, D|L, D|R];

// '|' '-' 'L' 'J' '7' 'F'
const U_D: u8 = 1;
const L_R: u8 = 2;
const U_R: u8 = 4;
const U_L: u8 = 8;
const D_L: u8 = 16;
const D_R: u8 = 32;
const TILES: [u8; 6] = [U_D, L_R, U_R, U_L, D_L, D_R];
const SYMBOLS: [char;65] = symbol_map();


const TILE_CONV_C: [u8;33] = t_c_c();
// const TILE_CONV: [u8;13] = t_c();

const DIRS: [(u8, u8, isize, isize); 4] = [
    (U, D, -1, 0), (R, L, 0, 1), (D, U, 1, 0), (L, R, 0, -1),
];

const fn t_c_c () -> [u8;33] {
    let mut res: [u8;33] = [0;33];
    res[U_D as usize] = U_D_C;
    res[L_R as usize] = L_R_C;
    res[U_R as usize] = U_R_C;
    res[U_L as usize] = U_L_C;
    res[D_L as usize] = D_L_C;
    res[D_R as usize] = D_R_C;
    return res
}

const fn symbol_map() -> [char;65] {
    let mut res: [char;65] = ['.';65];
    res[0] = '#';
    res[U_D as usize] = '|';
    res[L_R as usize] = '-';
    res[U_L as usize] = 'J';
    res[U_R as usize] = 'L';
    res[D_L as usize] = '7';
    res[D_R as usize] = 'F';
    return res
}

fn main() {
    let mut grid = read_input("input.txt");
    let res_1 = part_one(& mut grid);
    let res_2 = part_two(& mut grid);

    println!("Part one: {}",res_1);
    println!("Part two: {}",res_2);
}

fn part_one(grid: &mut Grid) -> u64 {
    let mut recently_placed = Vec::new();
    let mut num_placed = 0usize;
    while num_placed != grid.placed.len() {
        num_placed = grid.placed.len();
        for tile in grid.unplaced.values_mut() {
            reduce_possible(tile,&grid.placed, grid.max_coords);
            if tile.possible.len() == 1 {
                tile.trace = *tile.possible.iter().next().unwrap();
                recently_placed.push(tile.coords);
            }
        }

        for c in &recently_placed {
            grid.placed.insert(*c,grid.unplaced[&c].clone());
            grid.unplaced.remove(&c);
        }
        recently_placed.clear();
    }

    let res  = compute_print_time(&grid.placed);
    return res
}

fn part_two(grid: &mut Grid) -> u64 {
    let mut n_tiles = grid.unplaced.len();
    let mut grid_arr: Vec<u8>  = vec![0;(grid.max_coords.y+1)*(grid.max_coords.x+1)];
    let width = grid.max_coords.y+1;
    let height = grid.max_coords.x+1;
    let mut visited = vec![false;width*height];
    let mut n_visited = 0;
    let mut flood = Flood::new(height,width);
    let mut loop_n = Loop::new(height,width);

    for tile in grid.placed.values_mut() {
        nbrs(tile);
        if tile.nbrs.len() > 0 {
            n_tiles += 1;
            grid_arr[tile.coords.x*width + tile.coords.y] = convert(tile.trace);
        }
    }

    for (c,tile) in &grid.unplaced {
        grid_arr[c.x*width + c.y] = convert_from_possible(tile)
    }

    for (c,tile) in &grid.placed {
        if tile.trace != '#' {
            let mut count = 0usize;
            let check = place_tile(*c,& mut grid_arr, & mut visited, &mut n_visited,*c,
                        width,n_tiles,&mut flood,&mut loop_n,&mut count);
            println!("Node count: {}", count);
            if check == 0 {
                break
            }
        }
    }

    let res  = compute_print_time_2(&grid_arr,width);
    return res
}

fn reduce_possible(tile: & mut Tile,placed: &HashMap<Coords,Tile>, max_coords: Coords) {
    let coords = tile.coords;
    // Check on edges and corners
    if coords.x == 0{
        let valid = HashSet::from(['-','F','7']);
        tile.possible.retain(|&k| valid.contains(&k));
    } else if coords.x == max_coords.x{
        let valid = HashSet::from(['-','L','J']);
        tile.possible.retain(|&k| valid.contains(&k));
    }

    if coords.y == 0 {
        let valid = HashSet::from(['|','F','L']);
        tile.possible.retain(|&k| valid.contains(&k));
    } else if coords.y == max_coords.y{
        let valid = HashSet::from(['|','J','7']);
        tile.possible.retain(|&k| valid.contains(&k));
    }

    // Check neighbors
    if coords.x > 0 {
        let up = Coords{x:coords.x-1,y:coords.y};
        if placed.contains_key(&up){
            let valid = HashSet::from(['|','L','J']);
            if HashSet::from(['|','F','7']).contains(&placed[&up].trace) {
                tile.possible.retain(|&k| valid.contains(&k));
            } else {
                tile.possible.retain(|&k| !valid.contains(&k));
            }
        }
    }
    if coords.x < max_coords.x {
        let down = Coords{x:coords.x+1,y:coords.y};
        if placed.contains_key(&down){
            let valid = HashSet::from(['|','F','7']);
            if HashSet::from(['|','L','J']).contains(&placed[&down].trace) {
                tile.possible.retain(|&k| valid.contains(&k));
            } else {
                tile.possible.retain(|&k| !valid.contains(&k));
            }
        }
    }
    if coords.y < max_coords.y {
        let right = Coords{x:coords.x,y:coords.y+1};
        if placed.contains_key(&right){
            let valid = HashSet::from(['-','L','F']);
            if HashSet::from(['-','7','J']).contains(&placed[&right].trace) {
                tile.possible.retain(|&k| valid.contains(&k));
            } else {
                tile.possible.retain(|&k| !valid.contains(&k));
            }
        }
    }
    if coords.y > 0 {
        let left = Coords{x:coords.x,y:coords.y-1};
        if placed.contains_key(&left){
            let valid = HashSet::from(['-','7','J']);
            if HashSet::from(['-','L','F']).contains(&placed[&left].trace) {
                tile.possible.retain(|&k| valid.contains(&k));
            } else {
                tile.possible.retain(|&k| !valid.contains(&k));
            }
        }
    }

    return
}

fn reduce_bit(
    coords: Coords,
    possible: & mut Vec<u8>,
    tiles: & mut Vec<u8>,
    width: usize,
    n_tiles:usize,
    loop_n: &mut Loop,
) {
    if possible.len() == 0 || possible.len() == 1 {return}

    let height = tiles.len()/width;

    for (bit,opp,dx,dy) in DIRS {
        let (nx,ny) = (coords.x as isize+dx, coords.y as isize+dy);
        let (any, all) = if nx < 0 || ny < 0 || nx >= height as isize || ny >= width as isize {
            (false, false) // outside the grid: connects to nothing
        } else {
            let nb = gen_possible(tiles[(nx*width as isize+ ny) as usize]);
            (nb.iter().any(|&t| TILE_CONV_C[t as usize] & opp != 0),
             nb.iter().all(|&t| TILE_CONV_C[t as usize] & opp != 0))
        };
        if !any {
            possible.retain(|&t| TILE_CONV_C[t as usize] & bit == 0);
        } else if all {
            possible.retain(|&t| TILE_CONV_C[t as usize] & bit != 0);
        }
    }

    let mut poss_copy: Vec<u8> = Vec::new();
    for i in &mut *possible {
        tiles[coords.x*width+coords.y] = *i;
        if !loop_n.is_small_loop(coords,tiles,width,n_tiles) {
            poss_copy.push(*i);
        }
    }
    *possible = poss_copy.clone();

    let mut x = 0u8;
    for i in &mut *possible {
        x = x|*i;
    }
    tiles[coords.x*width+coords.y] = x;

    return

}


fn place_tile(coords: Coords, tiles: & mut Vec<u8>,
                visited: & mut Vec<bool>,n_visited: &mut usize, start: Coords, width: usize, n_tiles: usize,
                flood: &mut Flood, loop_n: &mut Loop, count: &mut usize,
            ) -> i32 {
    let mut res = 1i32;
    let c_index = coords.x*width+coords.y;

    visited[c_index] = true;
    *n_visited += 1;
    *count += 1;
    let nbrs = nbrs_2(tiles[c_index],coords);

    for n in nbrs {
        let n_index = n.x*width+n.y;
        if !visited[n_index]{
            // let possible = gen_possible(tiles[n_index]);
            // if possible.len() > 1 {
            if tiles[n_index].count_ones() > 1{
                let prev = tiles.clone();
                let prev_t = tiles[n_index];
                'poss: for t in TILES {
                    if prev_t & t != t {continue 'poss}
                    tiles[n_index] = t;
                    if can_connect(tiles[n_index],[coords,n]) {
                        let mut q = VecDeque::new();
                        enque(n,tiles.len(),width,& mut q);
                        while !q.is_empty() {
                            let p = q.pop_front().unwrap();
                            if in_bounds(p,tiles.len(),width) && tiles[p.x*width+p.y] != OBS {
                                let mut p_1 = gen_possible(tiles[p.x*width+p.y]);
                                let l_1 = p_1.len();
                                reduce_bit(p,& mut p_1,tiles,width,n_tiles,loop_n);
                                if p_1.len() == 0 {
                                    *tiles = prev.clone();
                                    continue 'poss;
                                } else if l_1 > p_1.len() {
                                    enque(p,tiles.len(),width,& mut q);
                                }
                            }
                        }
                        if flood.region_ok(n,tiles,visited,n_tiles-*n_visited,width) {
                            res = place_tile(n,tiles,visited,n_visited,start,width,n_tiles,flood,loop_n,count);
                            if res == 0 {
                                return res;
                            }
                        }
                    }
                    *tiles = prev.clone();
                }
                *tiles = prev.clone();
                // tiles[n.x*width+n.y] = prev;
                visited[c_index] = false;
                *n_visited -= 1;
                return res
            } else {
                if ! can_connect(tiles[n_index],[coords,n]) {
                    visited[c_index] = false;
                    *n_visited -= 1;
                    return res
                }
                res = place_tile(n,tiles,visited,n_visited,start,width,n_tiles,flood,loop_n,count);
                if res != 0 {
                    visited[c_index] = false;
                    *n_visited -= 1;
                }
                return res
            }
        }
    }

    let mut start_in_nbrs = false;
    for n in nbrs {
        if start == n {
            start_in_nbrs = true;
            break
        }
    }

    if *n_visited == n_tiles && start_in_nbrs &&
        can_connect(tiles[start.x*width+start.y],[coords,start]) {
        return 0i32;
    }
    visited[c_index] = false;
    *n_visited -= 1;
    // print_grid(tiles,width);
    return res
}

fn nbrs(tile: & mut Tile) {
    let mut nb_1 = tile.coords;
    let mut nb_2 = tile.coords;

    tile.nbrs.clear();

    if tile.trace != '#' && tile.trace != '.'{
        if tile.trace == '|' {
            nb_1.x += 1;
            nb_2.x -= 1;
        } else if tile.trace == '-' {
            nb_1.y += 1;
            nb_2.y -= 1;
        } else if tile.trace == 'F' {
            nb_1.y += 1;
            nb_2.x += 1;
        } else if tile.trace == '7' {
            nb_1.y -= 1;
            nb_2.x += 1;
        } else if tile.trace == 'L' {
            nb_1.y += 1;
            nb_2.x -= 1;
        } else if tile.trace == 'J' {
            nb_1.y -= 1;
            nb_2.x -= 1;
        }
        tile.nbrs.push(nb_1);
        tile.nbrs.push(nb_2);
    }
}

fn nbrs_2(tile: u8, coords: Coords) -> [Coords;2] {
    let mut nb_1 = coords;
    let mut nb_2 = coords;

    let mut res = [nb_1,nb_2];

    if tile != OBS {
        if tile == U_D {
            nb_1.x += 1;
            nb_2.x -= 1;
        } else if tile == L_R {
            nb_1.y += 1;
            nb_2.y -= 1;
        } else if tile == D_R {
            nb_1.y += 1;
            nb_2.x += 1;
        } else if tile == D_L {
            nb_1.y -= 1;
            nb_2.x += 1;
        } else if tile == U_R {
            nb_1.y += 1;
            nb_2.x -= 1;
        } else if tile == U_L {
            nb_1.y -= 1;
            nb_2.x -= 1;
        }
        res = [nb_1,nb_2];
    }
    return res
}

fn enque(n: Coords, len: usize, width: usize, q: & mut VecDeque<Coords>) {
    let height = len/width;

    if n.x > 0 {
        q.push_back(Coords{x:n.x-1,y:n.y});
    }
    if n.x < height-1 {
        q.push_back(Coords{x:n.x+1,y:n.y});
    }
    if n.y > 0 {
        q.push_back(Coords{x:n.x,y:n.y-1});
    }
    if n.y < width -1 {
        q.push_back(Coords{x:n.x,y:n.y+1});
    }
}

fn can_connect(tile: u8, coords: [Coords;2]) -> bool {
    let c_1 = coords[0];
    let c_2 = coords[1];

    if c_1.x < c_2.x {
        if TILE_CONV_C[tile as usize] & U != 0 {
            return true;
        }
    } else if c_1.x > c_2.x {
        if TILE_CONV_C[tile as usize] & D != 0 {
            return true
        }
    } else if c_1.y < c_2.y {
        if TILE_CONV_C[tile as usize] & L != 0 {
            return true
        }
    } else if c_1.y > c_2.y {
        if TILE_CONV_C[tile as usize] & R != 0 {
            return true
        }
    }

    return false
}

fn convert(trace: char) -> u8 {
    if trace == '|' {
        return U_D
    } else if trace == '-' {
        return L_R
    } else if trace == 'L' {
        return U_R
    } else if trace == 'J' {
        return U_L
    } else if trace == '7' {
        return D_L
    } else if trace == 'F' {
        return D_R
    }

    return 0u8
}

fn convert_from_possible(tile: &Tile) -> u8 {
    let mut res = 0u8;

    for x in &tile.possible {
        res = res | convert(*x);
    }

    return res
}

fn gen_possible(tile: u8) -> Vec<u8> {
    let mut res = Vec::new();

    for t in TILES {
        if tile & t == t {
            res.push(t);
        }
    }

    return res
}

fn in_bounds(coords: Coords, len: usize, width: usize) -> bool {
    let height = len/width;
    return coords.x as isize >= 0 && coords.x < height && coords.y as isize >= 0 && coords.y < width
}

fn in_bounds_is(x: isize, y: isize, height: usize, width: usize) -> bool {
    return x >= 0 && x < height as isize && y >= 0 && y < width as isize
}

fn compute_print_time(tiles: &HashMap<Coords,Tile>) -> u64 {
    let base_print_times: HashMap<char,u64> = HashMap::from([('|',2),('-',3),('F',5),
                                            ('7',7),('L',11),('J',13),('.',0),('#',0)]);
    let mut res = 0u64;

    for tile in tiles.values() {
        res += tile.print_factor*base_print_times[&tile.trace];
    }
    return res
}

fn compute_print_time_2(tiles: &Vec<u8>, width: usize) -> u64 {
    let base_print_times: HashMap<u8,u64> = HashMap::from([(U_D,2),(L_R,3),(D_R,5),
                                            (D_L,7),(U_R,11),(U_L,13),(OBS,0)]);
    let mut res = 0u64;

    for k in 0..tiles.len() {
        let i = k/width;
        let j = k%width;
        if base_print_times.contains_key(&tiles[k]) {
            let print_factor = 1 + (i + 1000*j) as u64;
            res += print_factor*base_print_times[&tiles[k]];
        }
    }
    return res
}

fn print_grid(grid: &Vec<u8>, width: usize) {
    let mut ptr = 0usize;
    for c in grid {
        if ptr%width == 0 {println!("")}
        print!("{}",SYMBOLS[*c as usize]);
        ptr += 1;
    }
    println!("");
}

fn read_input<P>(filename: P) -> Grid
where P: AsRef<Path>, {

    let mut res = Grid {
                    placed: HashMap::new(),
                    unplaced: HashMap::new(),
                    max_coords: Coords{x:0,y:0},
                };

    let mut i = 0usize;
    let mut j = 0usize;
    if let Ok(lines) = read_lines(filename){
        for line in lines.map_while(Result::ok){
            j = 0usize;
            for c in line.chars() {
                let mut tile = Tile {
                    coords: Coords {x:i, y:j},
                    trace: c,
                    possible: HashSet::new(),
                    print_factor: 1 + (i + 1000*j) as u64,
                    nbrs: Vec::new(),
                };

                if tile.trace == '.' {
                    tile.possible = HashSet::from(['-','|','7','J','L','F']);
                    res.unplaced.insert(tile.coords,tile);
                } else {
                    res.placed.insert(tile.coords,tile);
                }
                j += 1;
            }
            i += 1;
        }

        res.max_coords.x = i-1;
        res.max_coords.y = j-1;

    }

    return res
}

fn read_lines<P>(filename:P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}