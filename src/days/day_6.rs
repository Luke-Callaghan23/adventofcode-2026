use std::collections::HashMap;
use std::hash::Hash;
use std::fmt::Debug;
use std::{collections::HashSet, str::FromStr};

#[derive(Debug, Clone)]
struct Graph <T> {
    edge_map: HashMap<T, HashSet<T>>,
    dummy: HashSet<T>
}

impl<T: Eq + Hash + Clone + Debug> Graph<T> {
    // Create a new, empty graph
    fn new() -> Self {
        Graph {
            edge_map: HashMap::new(),
            dummy: HashSet::new()
        }
    }

    fn len (&self) -> usize {
        self.edge_map.len()
    }

    fn get_edges (&self, vertex: &T) -> &HashSet<T> {
        let edges = self.edge_map.get(vertex);
        if let Some(edges) = edges {
            edges
        }
        else {
            &self.dummy
        }
    }

    fn vertex_edge_count (&self, vertex: &T) -> usize {
        if let Some(edges) = self.edge_map.get(vertex) {
            edges.len()
        }
        else {
            0
        }
    }

    // Add an undirected edge between two vertices
    fn add_edge(&mut self, src: T, dest: T) {

        if let Some(src_edges) = self.edge_map.get_mut(&src) {
            src_edges.insert(dest.clone());
        }
        else {
            self.edge_map.insert(src.clone(), HashSet::from([ dest.clone() ]));
        }

        if let Some(dest_edges) = self.edge_map.get_mut(&dest) {
            dest_edges.insert(src);
        }
        else {
            self.edge_map.insert(dest, HashSet::from([ src ]));
        }
    }

    fn remove_vertex (&mut self, vertex: &T) {
        
        let removed_edges = self.edge_map.remove(vertex);
        if removed_edges.is_none() {
            return;
        }

        let removed_edges = removed_edges.unwrap();
        for edge in removed_edges {
            let edge_vertex_edges = self.edge_map.get_mut(&edge);
            if edge_vertex_edges.is_none() {
                continue;
            }

            let edge_vertex_edges = edge_vertex_edges.unwrap();
            edge_vertex_edges.remove(vertex);
        }
    }

    // Print the graph structure
    fn display(&self) {
        for (vertex, neighbors) in &self.edge_map {
            println!("{:?} -> {:?}", vertex, neighbors);
        }
    }

    fn get_borders (&self) -> HashSet<T> {
        let mut borders: HashSet<T> = HashSet::new();
        for vertex in self.edge_map.keys() {
            let edge_count = self.vertex_edge_count(vertex);
            if edge_count == 2 || edge_count == 3 {
                borders.insert(vertex.clone());
            }
        }
        return borders;
    }

    fn traverse (
        &self, from: &T,  to: &T, remaining_steps: usize,
    ) -> Vec<Vec<T>> {
        let mut complete_paths = vec![];
        self.traverse_impl(from, to, vec![], remaining_steps, &mut complete_paths);
        complete_paths
    }

    fn traverse_impl (
        &self, 
        from: &T, 
        to: &T, 
        mut path: Vec<T>, 
        remaining_steps: usize,
        complete_paths: &mut Vec<Vec<T>>
    ) {
        // println!("remaining: {remaining_steps}");

        if remaining_steps == 0 {
            return;
        }

        let edges = self.edge_map.get(&from);
        if edges.is_none() {
            return;
        }

        let edges = edges.unwrap();
        for other in edges {
            if other == to {
                let mut found = path.clone();
                found.push(to.clone());
                complete_paths.push(found);
                continue;
            }

            if remaining_steps - 1 == 0 {
                continue;
            }

            if path.contains(other) {
                continue;
            }

            let mut new_path = path.clone();
            new_path.push(other.clone());

            self.traverse_impl(other, to, new_path, remaining_steps - 1, complete_paths);
        }
    }


}

impl From<String> for Graph<usize> {
    fn from(input: String) -> Self {
        let mut graph: Graph<usize> = Graph::new();

        input.lines().enumerate().for_each(| (line_idx, ctxs) | {
            let splt = ctxs.split("-").collect::<Vec<&str>>();
            if splt.len() != 2 {
                panic!("line {} did not have exactly one '-' character: {}", line_idx + 1, ctxs);
            }

            let from = splt[0];
            let tos = splt[1].split(",").collect::<Vec<&str>>();

            let from = usize::from_str(from)
                .expect(&format!("could not parse from ctx '{}' on line {} of input as integer", from, line_idx + 1)[..]);

            tos.into_iter()
                .enumerate()
                .map(| (to_idx, to) | {
                    usize::from_str(to).expect(
                        &format!("could not parse {}th to ctx '{}' on line {} of input as integer", to_idx, to, line_idx + 1)[..]
                    )
                })
                .for_each(| to | {
                    graph.add_edge(from, to);
                });
        });

        graph
    }
}

pub fn star_one (input: String) -> String {

    let mut graph = Graph::from(input);

    // vertexes on the border either have 2 ctxs (corner) or 3 ctxs (border)
    //      (like a jigsaw puzzle!)
    // keep removing any vertex with only 2 or 3 edges until we are left with 
    //      one vertex
    while graph.len() > 1 {
        let remove_me = graph.get_borders();
        remove_me.iter().for_each(| remove_vertex | {
            graph.remove_vertex(remove_vertex);
        });
    }

    graph.edge_map.keys().next().unwrap().to_string()
}


#[derive(Eq, PartialEq, Hash, Clone, Debug)]
struct Point {
    x: isize,
    y: isize,
}

impl Point {
    fn new (x: isize, y: isize) -> Self {
        Self { x, y }
    }

    fn manhattan_distance (&self, other: &Self) -> usize {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }

    fn xy_dists (&self, other: &Self) -> (usize, usize) {
        (self.x.abs_diff(other.x), self.y.abs_diff(other.y))
    }
}

#[derive(Debug)]
enum PathClassification {
    EncounteredCorner,
    BorderOnX,
    BorderOnY
}

pub fn star_two (input: String) -> String {

    let is_example = input.len() < 100;

    let initial_graph = Graph::from(input);
    let mut point_map: HashMap<usize, Point> = HashMap::new();

    let (p1, p2, p3) = if is_example {

        let p1 = Point::new(11, 20);
        let p2 = Point::new(10, 22);
        let p3 = Point::new(12, 20);

        point_map.insert(1, p1.clone());
        point_map.insert(2, p2.clone());
        point_map.insert(3, p3.clone());

        (p1, p2, p3)
    }
    else {
        let p1 = Point::new(47, 30);
        let p2 = Point::new(29, 59);
        let p3 = Point::new(56, 35);

        point_map.insert(1, p1.clone());
        point_map.insert(2, p2.clone());
        point_map.insert(3, p3.clone());

        (p1, p2, p3)
    };

    let mut modifiable_graph = initial_graph.clone();
    while modifiable_graph.len() > 1 {
        let remove_me = modifiable_graph.get_borders();
        remove_me.iter().for_each(| remove_vertex | {
            modifiable_graph.remove_vertex(remove_vertex);
        });
    }
    let center_id = modifiable_graph.edge_map.keys().next().unwrap();
    


    let mut modifiable_graph = initial_graph.clone();

    let mut border_layers: Vec<HashSet<usize>> = Vec::new();
    
    let mut border_point_details: Option<(usize, usize, usize, HashSet<usize>)> = None;
    loop {
        let edge_count_1 = modifiable_graph.vertex_edge_count(&1);
        let edge_count_2 = modifiable_graph.vertex_edge_count(&2);
        let edge_count_3 = modifiable_graph.vertex_edge_count(&3);

        // Get a known point on one of the borders, as well as point to compare against
        let border_points = 
            if edge_count_1 == 2 || edge_count_1 == 3 {
                Some((1, 3, 2))
            }
            else if edge_count_2 == 2 || edge_count_2 == 3 {
                Some((2, 1, 3))
            }
            else if edge_count_3 == 2 || edge_count_3 == 3 {
                Some((3, 1, 2))
            }
            else {
                None
            };

        let borders = modifiable_graph.get_borders();

        // if borders.contains(&1) {
        //     println!("{:?}", border_points);
        //     panic!("1: {} -- {:?}", modifiable_graph.vertex_edge_count(&1), modifiable_graph.get_edges(&1));
        // }
        // else if borders.contains(&2) {
        //     println!("{:?}", border_points);
        //     panic!("2: {} -- {:?}", modifiable_graph.vertex_edge_count(&2), modifiable_graph.get_edges(&2));
        // }
        // else if  borders.contains(&3) {
        //     println!("{:?}", border_points);
        //     panic!("3: {} -- {:?}", modifiable_graph.vertex_edge_count(&3), modifiable_graph.get_edges(&3));
        // }

        if let Some((p1, p2, p3)) = border_points {
            border_point_details = Some((p1, p2, p3, borders));
            break;
        }

        borders.iter().for_each(| remove_vertex | {
            modifiable_graph.remove_vertex(remove_vertex);
        });
        border_layers.push(borders);
    }

    
    let (id1, id2, third_id_pt, current_border) = border_point_details.unwrap();
    
    // p1 is on the border
    let p1 = point_map.get(&id1).unwrap();
    let p2 = point_map.get(&id2).unwrap();

    
    
    let distance = p1.manhattan_distance(p2);
    let (x_dist, y_dist) = p1.xy_dists(p2);

    println!("x dist: {x_dist}, y dist: {y_dist}");

    println!("{id1} {id2} {distance}");

    let paths = modifiable_graph.traverse(&id1, &id2, distance);
    println!("paths len: {}", paths.len());

    let mut border_path_details: Option<(&Vec<usize>, Vec<usize>, PathClassification, Option<usize>)> = None;
    for path in &paths {


        let mut on_border: Vec<usize> = Vec::new();
        let mut off_border_count = 0;
        
        let mut corner: Option<usize> = None;
        let mut went_back_onto_border = false;

        for id in path {

            let edge_count = modifiable_graph.vertex_edge_count(id);
            if edge_count == 2 || edge_count == 3 {

                if edge_count == 2 {
                    corner = Some(*id);
                }

                if off_border_count > 0 {
                    went_back_onto_border = true;
                    break;
                }
                
                on_border.push(*id);
            }
            else {
                off_border_count += 1;
            }
        }

        
        if went_back_onto_border {
            continue;
        }

        println!("on border ({}) {on_border:?}", on_border.len());
        println!("off_border_count: {}", off_border_count);
        println!("corner: {:?}", corner);
        println!("went_back_onto_border: {}", went_back_onto_border);

        if on_border.len() == x_dist || on_border.len() == y_dist || on_border.len() == distance {

            println!("hello");
            
            let classification = if on_border.len() == distance {
                PathClassification::EncounteredCorner
            }
            else if on_border.len() == x_dist {
                PathClassification::BorderOnX
            }
            else if on_border.len() == y_dist {
                PathClassification::BorderOnY
            }
            else {
                panic!("Unreachable");
            };
            
            border_path_details = Some((path, on_border, classification, corner));
            break;
        }
    }

    let (border_path, border_ids, path_classification, corner) = border_path_details.unwrap();

    println!("{:?}", border_layers.len());
    println!("{:?}", border_path);
    println!("{:?}", border_ids);
    println!("{:?}", path_classification);
    println!("{:?}", corner);

    // For now only do corner stuff
    match path_classification {
        PathClassification::EncounteredCorner => (),
        PathClassification::BorderOnX => todo!(),
        PathClassification::BorderOnY => todo!(),
    };

    let layers_from_center = border_layers.len();
    
    let border_perimeter = current_border.len();
    let border_side_len = border_perimeter / 4;

    // Corner has one of four different coordinates based on the positioning of p1 and p2
    // However, only one of these 4 corners 
    let corner_possibilities = [
        Point::new(p1.x as isize - x_dist as isize, p2.y as isize - y_dist as isize),
        Point::new(p1.x as isize + x_dist as isize, p2.y as isize - y_dist as isize),
        Point::new(p1.x as isize - x_dist as isize, p2.y as isize + y_dist as isize),
        Point::new(p1.x as isize + x_dist as isize, p2.y as isize + y_dist as isize),
    ];



    // There must exist one path where the count of ids on the border and 
    //      directly connected are exactly equal to either the x or y diff
    // We can assign points to them


    // println!("one: {}", graph.vertex_edge_count(&1));
    // println!("two: {}", graph.vertex_edge_count(&2));
    // println!("thr: {}", graph.vertex_edge_count(&3));

    // let d12 = p1.manhattan_distance(&p2);
    // let d13 = p1.manhattan_distance(&p3);
    // let d23 = p2.manhattan_distance(&p3);

    // let mut cpaths_12: Vec<Vec<usize>> = Vec::new();
    // let mut cpaths_13: Vec<Vec<usize>> = Vec::new();
    // let mut cpaths_23: Vec<Vec<usize>> = Vec::new();

    // graph.traverse(&1, &2, vec![], d12, &mut cpaths_12);
    // graph.traverse(&1, &3, vec![], d13, &mut cpaths_13);
    // graph.traverse(&2, &3, vec![], d23, &mut cpaths_23);
    
    // println!("1-2: distance {d12}, path: {cpaths_12:?}");
    // println!("1-3: distance {d13}, path: {cpaths_13:?}");
    // println!("2-3: distance {d23}, path: {cpaths_23:?}");



    todo!()
}

