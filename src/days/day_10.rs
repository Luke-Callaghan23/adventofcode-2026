use core::fmt;
use std::{collections::{HashMap, HashSet, VecDeque}, ops::Shl};
use regex::{Captures, Regex}; // 1.1.5

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
struct Point(usize, usize);

impl Point {
    fn manhattan_distance (&self, other: &Point) -> usize {
        let Point(tx, ty) = self;
        let Point(ox, oy) = other;

        tx.abs_diff(*ox) + ty.abs_diff(*oy)
    }
}


#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum Direction {
    Up, Down, Left, Right
}

macro_rules! dti {
    ($direction: ident) => {{
        match $direction {
            Direction::Up => 0,
            Direction::Down => 1,
            Direction::Left => 2,
            Direction::Right => 3,
        }
    }};
}

macro_rules! directions {
    () => {
        [  
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right
        ]
    };
}

macro_rules! dirs_from_point {
    ($point: ident) => {{
        let x = $point.0;
        let y = $point.1;
        dirs_from_point!(x, y)
    }};

    ($x: ident, $y: ident) => {
        [
            ( Direction::Up,    Point($x, $y - 1) ),
            ( Direction::Down,  Point($x, $y + 1) ),
            ( Direction::Left,  Point($x - 1, $y) ),
            ( Direction::Right, Point($x + 1, $y) ),
        ]
    };
}

macro_rules! dir_offsets {
    () => {
        [
            ( Direction::Up,    ( 0, -1) ),
            ( Direction::Down,  ( 0,  1) ),
            ( Direction::Left,  (-1,  0) ),
            ( Direction::Right, ( 1,  0) ),
        ]
    };
}


#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
struct Edge {
    a: Point, 
    b: Point,
    a_to_b: Direction,
    b_to_a: Direction,
    weight: usize,
}

impl fmt::Display for Edge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:?} -> {:?}) [{:?}]", self.a, self.b, self.weight)
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum ShelterCell {
    Robot,
    End,
    Open,
    Wall
}

#[derive(Debug)]
struct Grid(Vec<Vec<ShelterCell>>);

impl Grid {
    fn cell_from_point (&self, pt: Point) -> ShelterCell {
        let row = &self.0[pt.1];
        let col = &row[pt.0];
        *col
    }
}


#[derive(Debug, Copy, Clone)]
struct Vertex {
    point: Point,
    open_borders: [ bool; 4 ],
}

#[derive(Debug, Clone)]
struct AStarVertex {
    vertex: Point,
    g: usize,
    h: usize,
    f: usize,
    path: Vec<Edge>
}

impl Eq for AStarVertex {

}

impl PartialEq for AStarVertex {
    fn eq(&self, other: &Self) -> bool {
        self.vertex == other.vertex
    }
}

impl PartialOrd for AStarVertex {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.f.partial_cmp(&other.f)
    }
}

impl Ord for AStarVertex {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.f.cmp(&other.f)
    }
}

#[derive(Debug)]
struct Shelter {
    grid: Grid,
    start: Point,
    end: Point,
    vertexes: HashMap<Point, Vertex>,
    edges: Vec<Edge>,
    vertex_edge_map: HashMap<Point, Vec<Edge>>,
    open: PriorityQueue<AStarVertex>,
    closed: HashSet<Point>,
}

impl Shelter {

    fn from_shelter_grid (grid: Vec<Vec<ShelterCell>>, robot: Point, end: Point) -> Self {
        
        let grid_width = grid[0].len() as i32;
        let grid_height = grid.len() as i32;

        let grid = Grid(grid);

        let mut vertexes: HashMap<Point, Vertex> = HashMap::new();
        let mut vertex_set: HashSet<Point> = HashSet::new();

        for (row_idx, row) in grid.0.iter().enumerate() {
            for (col_idx, col) in row.iter().enumerate() {
                
                if let ShelterCell::Robot | ShelterCell::End | ShelterCell::Open = *col {
                    let mut open_neighbors_count = 0;
                    let mut open_borders_set: Vec<Direction> = Vec::new();
                    let mut open_borders: [ bool; 4 ] = [ false; 4 ];

                    for (neighbor_direction, neighbor_point) in dirs_from_point!(col_idx, row_idx) {
                        let neighbor = grid.cell_from_point(neighbor_point);
                        
                        if let ShelterCell::Robot | ShelterCell::End | ShelterCell::Open = neighbor {
                            open_neighbors_count += 1;
                            open_borders[dti!(neighbor_direction)] = true;
                            open_borders_set.push(neighbor_direction);
                        }

                    }

                    let is_start_or_end = if let ShelterCell::Robot | ShelterCell::End = col {
                        true
                    }
                    else {
                        false
                    };

                    let is_dead_end = open_neighbors_count == 1;

                    let is_intersection = open_neighbors_count > 2;

                    let is_corner = open_neighbors_count == 2 && match (open_borders_set[0], open_borders_set[1]) {
                        (Direction::Up, Direction::Left)
                            | (Direction::Up, Direction::Right)
                            | (Direction::Down, Direction::Left)
                            | (Direction::Down, Direction::Right)
                            | (Direction::Left, Direction::Up)
                            | (Direction::Left, Direction::Down)
                            | (Direction::Right, Direction::Up)
                            | (Direction::Right, Direction::Down) => true,

                        _ => false,
                    };

                    if is_start_or_end || is_dead_end || is_intersection || is_corner {
                        let pt = Point(col_idx, row_idx);
                        vertexes.insert(pt, Vertex { 
                            point: pt, 
                            open_borders: open_borders
                        });
                        vertex_set.insert(pt);
                    }
                }
            }
        }

        let mut edges: Vec<Edge> = Vec::new();
        let mut passed_vertexes: HashSet<Point> = HashSet::new();

        for (_, vertex) in &vertexes {

            for (direction, (x_off, y_off)) in dir_offsets!() {
                if let Direction::Up | Direction::Left = direction {
                    // Only add edges going in "positive" directions (down or right)
                    continue;
                }

                let vertex_pt = vertex.point;
                let mut cur_x = vertex_pt.0 as i32;
                let mut cur_y = vertex_pt.1 as i32;
                
                loop {
                    let next_x = cur_x + x_off;
                    let next_y = cur_y + y_off;

                    if next_x < 0 || next_x >= grid_width {
                        break;
                    }
                    if next_y < 0 || next_y >= grid_height {
                        break;
                    }

                    let next_pt = Point(next_x as usize, next_y as usize);
                    let cell = grid.cell_from_point(next_pt);

                    if let ShelterCell::Wall = cell {
                        break;
                    }

                    cur_x = next_x;
                    cur_y = next_y;

                    if !vertex_set.contains(&next_pt) {
                        continue;
                    }

                    // if passed_vertexes.contains(&next_pt) {
                    //     continue;
                    // }

                    let a_to_b = direction;
                    let b_to_a = match direction {
                        Direction::Up | Direction::Left => panic!("Unreachable"),
                        Direction::Down => Direction::Up,
                        Direction::Right => Direction::Left,
                    };
                    
                    let weight = next_pt.manhattan_distance(&vertex_pt);
                    edges.push(Edge { a: vertex_pt, b: next_pt, weight, a_to_b, b_to_a });
                }
            }
        
            passed_vertexes.insert(vertex.point);
        }

        let mut vertex_edge_map: HashMap<Point, Vec<Edge>> = HashMap::new();
        for (_, vertex) in &vertexes {
            let mut vertex_edges = Vec::new();
            for edge in &edges {
                if edge.a == vertex.point || edge.b == vertex.point {
                    vertex_edges.push(*edge);
                }
            }
            vertex_edge_map.insert(vertex.point, vertex_edges);
        }

        let mut open_vertexes: PriorityQueue<AStarVertex> = PriorityQueue::new();
        open_vertexes.push(AStarVertex { 
            vertex: robot, 
            g: 0, 
            h: robot.manhattan_distance(&end), 
            f: robot.manhattan_distance(&end), 
            path: Vec::new()
        });

        Self {
            grid,
            edges: edges,
            start: robot,
            end: end,
            vertexes,
            closed: HashSet::new(),
            open: open_vertexes,
            vertex_edge_map: vertex_edge_map
        }
    }

    fn astar (&mut self) -> Option<Vec<Edge>> {

        // println!("{:?}", self.start);
        // println!("{:?}", self.end);

        // for (v, _) in &self.vertexes {
        //     println!("\t{v:?}");
        // }

        // for (v, es) in &self.vertex_edge_map {
        //     print!("{v:?} -> [");
        //     for e in es {
        //         print!("{e}, ");
        //     }
        //     println!("]");
        // }

        while self.open.len() > 0 {
            let next = self.open.pop().unwrap();
            if self.closed.contains(&next.vertex) {
                // If we've already encountered this vertex before in the priority queue,
                //      that means we've found a closer route to it in the past
                // Meaning, any path from here out is necessarily longer than that other
                //      route
                continue;
            }

            self.closed.insert(next.vertex);

            let edges = self.vertex_edge_map.get(&next.vertex);
            if edges.is_none() {
                continue;
            }

            for edge in edges.unwrap() {
                let (other, direction) = if edge.a == next.vertex {
                    (edge.b, edge.a_to_b)
                }
                else {
                    (edge.a, edge.b_to_a)
                };

                if other == self.end {
                    let mut path = next.path.clone();
                    path.push(edge.clone());
                    return Some(path);
                }

                if self.closed.contains(&other) {
                    // Same as above, if we've been to this vertex before that means
                    //      we already found a shorter route to it than this current one
                    continue;
                }

                let g = edge.weight;
                let h = other.manhattan_distance(&self.end);
                let f = g + h;

                let mut path = next.path.clone();
                path.push(edge.clone());

                let successor = AStarVertex {
                    vertex: other,
                    g: g,
                    h: h,
                    f: f,
                    path,
                };
                self.open.push(successor);

            }
        }

        None
    }
}

struct Region {
    shelters: Vec<Shelter>
}

impl Region {
    fn from_source (src: &str) -> Self {
        let line = src.lines().next().unwrap();
        let region_width = line.len();

        let lines: Vec<&str> = src.lines().collect();

        let mut shelters: Vec<Shelter> = Vec::new();

        let mut prev_region_border = 0;
        for char_idx in 1..region_width {
            let mut is_sheleter_border = true;
            for line in &lines {
                if line.chars().nth(char_idx) != Some('#') {
                    is_sheleter_border = false;
                    break;
                }
            }

            if is_sheleter_border {


                let mut shelter_grid = Vec::new();
                shelter_grid.reserve_exact(lines.len());

                let mut robot: Option<Point> = None;
                let mut end: Option<Point> = None;

                for (line_idx, line) in src.lines().enumerate() {
                    let mut shelter_row = Vec::new();
                    
                    for (shelter_char_idx, char) in line[prev_region_border..char_idx+1].chars().enumerate() {
                        if char == '#' {
                            shelter_row.push(ShelterCell::Wall);
                        }
                        else if char == '.' {
                            shelter_row.push(ShelterCell::Open);
                        }
                        else if char == '@' {
                            shelter_row.push(ShelterCell::Robot);
                            robot = Some(Point(shelter_char_idx, line_idx));
                        }
                        else if char == 'S' {
                            shelter_row.push(ShelterCell::End);
                            end = Some(Point(shelter_char_idx, line_idx));
                        }
                    }
                    shelter_grid.push(shelter_row);
                }


                if robot.is_none() || end.is_none() {
                    panic!("shelter or robot not found in shelter!\n\n{src}");
                }

                let robot = robot.unwrap();
                let end = end.unwrap();

                shelters.push(Shelter::from_shelter_grid(shelter_grid, robot, end));
                prev_region_border = char_idx;
            }
        }

        Region { shelters }
    }

    fn get_best_paths (self) -> Vec<Vec<Direction>> {
        self.shelters.into_iter()
            // .take(1)
            .map(| mut shelter | {
                let path = shelter.astar().unwrap();
                path.into_iter().map(| edge | {
                    (0..edge.weight).map(|_| edge.a_to_b).collect::<Vec<Direction>>()
                }).flatten().collect()
            }).collect()
    }
}


#[derive(Debug)]
struct PriorityQueue <T> where T: PartialEq + PartialOrd + Ord {
    queue: VecDeque<T>
}

impl <T: PartialEq + PartialOrd + Ord> PriorityQueue <T> {
    fn new () -> Self {
        PriorityQueue { queue: VecDeque::new() }
    }

    fn len(&self) -> usize {
        self.queue.len()
    }

    fn push (&mut self, data: T) {
        for idx in 0..self.queue.len() {
            if self.queue[idx].cmp(&data).is_gt() {
                self.queue.insert(idx, data);
                return;
            }
        }

        self.queue.push_back(data);
    }

    fn pop (&mut self) -> Option<T> {
        self.queue.pop_front()
    }

}


pub fn star_one (input: String) -> String {

    let two_line_re = Regex::new(r"(\r)?\n(\r)?\n").unwrap();

    let regions = two_line_re.split(&input[..]);

    let mut total_path_length: usize = 1;
    for region in regions {
        let region = Region::from_source(region);
        // println!("{:?}", region.get_best_paths());
        // todo!()

        let paths = region.get_best_paths();
        total_path_length *= paths.iter().fold(0, | acc, cur | {
            acc + cur.len()
        });
    }


    total_path_length.to_string()
}

pub fn star_two (input: String) -> String {
    todo!()
}

