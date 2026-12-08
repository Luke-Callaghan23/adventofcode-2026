use structopt::lazy_static::lazy_static; // 1.3.0
use regex::{Captures, Regex}; // 1.1.5
use std::{collections::{HashMap, HashSet}, str::FromStr};

lazy_static! {
    static ref RE: Regex = Regex::new(r"(?P<location_label>[A-Z]+) ((?P<is_at>is at (?P<is_at_x>\d+),(?P<is_at_y>\d+))|(?P<is_from>is (?P<is_from_x>[+-]\d+),(?P<is_from_y>[+-]\d+) from (?P<from_location_label>[A-Z]+))|(?P<is_between>is between (?P<between_location_first>[A-Z]+) and (?P<between_location_second>[A-Z]+)))").unwrap();
}


#[derive(Debug, Clone)]
enum Instruction <'a> {
    IsAt {
        is_shovel: bool,
        label: &'a str,
        x: isize,
        y: isize,
    },
    IsFrom {
        is_shovel: bool,
        label: &'a str,
        from: &'a str,
        x_diff: isize,
        y_diff: isize,
    },
    IsBetween {
        is_shovel: bool,
        label: &'a str,
        between_first: &'a str,
        between_second: &'a str,
    },
    AlignsWith {
        is_shovel: bool,
        label: &'a str,
        far: &'a str,
        middle: &'a str
    }
}

impl <'a> Instruction <'a> {
    fn from_captures (capture: Captures<'a>) -> Option<Instruction<'a>> {
        
        // Unwrap everything raw from here on out because it would have failed the regex if these are not-unwrappable
        let label = capture.name("location_label").unwrap().as_str();
        let is_shovel = label == "SHOVEL";

        if let Some(_is_at_match) = capture.name("is_at") {
            let x = capture.name("is_at_x").unwrap();
            let y = capture.name("is_at_y").unwrap();

            let x = isize::from_str(x.as_str()).unwrap();
            let y = isize::from_str(y.as_str()).unwrap();

            Some(Instruction::IsAt { is_shovel, label, x, y })
        }
        else if let Some(_is_from_match) = capture.name("is_from") {

            let from_location_label = capture.name("from_location_label").unwrap().as_str();

            let x_diff = capture.name("is_from_x").unwrap().as_str();
            let y_diff = capture.name("is_from_y").unwrap().as_str();

            let x_dir = if x_diff.starts_with("+") { 1 } else { -1 };
            let y_dir = if y_diff.starts_with("+") { 1 } else { -1 };

            let x_diff = &x_diff[1..];
            let y_diff = &y_diff[1..];

            let x_diff = isize::from_str(x_diff).unwrap();
            let y_diff = isize::from_str(y_diff).unwrap();

            let x_diff = x_diff * x_dir;
            let y_diff = y_diff * y_dir;

            Some(Instruction::IsFrom { is_shovel, label, from: from_location_label, x_diff, y_diff })

        }
        else if let Some(_is_between_match) = capture.name("is_between") {
            let between_location_first = capture.name("between_location_first").unwrap().as_str();
            let between_location_second = capture.name("between_location_second").unwrap().as_str();

            Some(Instruction::IsBetween { is_shovel, label, between_first: between_location_first, between_second: between_location_second })
        }
        else {
            None
        }
    }

    fn get_label (&self) -> &'a str {
        match self {
            Instruction::IsAt { is_shovel, label, x, y } => *label,
            Instruction::IsFrom { is_shovel, label, from, x_diff, y_diff } => *label,
            Instruction::IsBetween { is_shovel, label, between_first, between_second } => *label,
            Instruction::AlignsWith { is_shovel, label, far, middle } => *label,
        }
    }

    fn get_encountered_labels (&self) -> Vec<&'a str> {
        match self {
            Instruction::IsAt { is_shovel, label, x, y } => vec![label],
            Instruction::IsFrom { is_shovel, label, from, x_diff, y_diff } => vec![label, from],
            Instruction::IsBetween { is_shovel, label, between_first, between_second } => vec![label, between_first, between_second],
            Instruction::AlignsWith { is_shovel, label, far, middle } => vec![label, far, middle],
        }
    }

    fn reverse_instruction (&self) -> (Option<Instruction<'a>>, Option<Instruction<'a>>) {
        match self {
            Instruction::IsAt { is_shovel, label, x, y } => (None, None),
            Instruction::IsFrom { is_shovel, label, from, x_diff, y_diff } => {
                (
                    Some(Instruction::IsFrom { is_shovel: *from == "SHOVEL", label: from, from: label, x_diff: -x_diff, y_diff: -y_diff }),
                    None
                )
            },
            Instruction::IsBetween { is_shovel, label, between_first, between_second } => {
                (
                    Some(Instruction::AlignsWith { is_shovel: *between_first == "SHOVEL", label: *between_first, far: *between_second, middle: *label }),
                    Some(Instruction::AlignsWith { is_shovel: *between_second == "SHOVEL", label: *between_second, far: *between_first, middle: *label }),
                )
            },
            Instruction::AlignsWith { is_shovel, label, far, middle } => (None, None),
        }
    }
}

enum LocationResolution <'a> {
    Known { is_shovel: bool, label: &'a str, x: isize, y: isize },
    Unknown {
        is_shovel: bool,
        label: &'a str,
        relies_on: Vec<&'a str>,
        instruction: Instruction<'a>
    }
}

impl <'a> LocationResolution <'a> {
    fn from_instruction (instruction: Instruction<'a>) -> (&'a str, Self) {
        match instruction {
            Instruction::IsAt { is_shovel, label, x, y } => {
                (label, LocationResolution::Known { is_shovel, label, x, y })
            },
            Instruction::IsFrom { is_shovel, label, from, x_diff: _, y_diff: _ } => {
                (label, LocationResolution::Unknown { 
                    is_shovel, label, instruction,
                    relies_on: vec![ from ]
                })
            },
            Instruction::IsBetween { is_shovel, label, between_first, between_second } => {
                (label, LocationResolution::Unknown { 
                    is_shovel, label, instruction,
                    relies_on: vec![ between_first, between_second ]
                })
            }
            Instruction::AlignsWith { is_shovel, label, far, middle } => {
                (label, LocationResolution::Unknown { 
                    is_shovel, label, instruction,
                    relies_on: vec![ far, middle ], 
                })
            },
        }
    }
}


#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Point {
    x: isize,
    y: isize,
}

impl Point {
    fn to_string (&self) -> String {
        return format!("{},{}", self.x, self.y)
    }
}

struct Graph <'a> {
    resolutions: HashMap<&'a str, LocationResolution<'a>>,
}

impl <'a> Graph <'a> {
    fn from_instructions (instructions: Vec<Instruction<'a>>) -> Self {
        Self { 
            resolutions: instructions.into_iter().map(| instr | {
                LocationResolution::from_instruction(instr)
            }).collect()
        }
    }

    fn resolve_vertex (&mut self, vertex: &'a str) -> Point {
        let resolution = self.resolutions.get(vertex).unwrap();

        match resolution {
            LocationResolution::Known { is_shovel, label, x, y } => Point { x: *x, y: *y },
            LocationResolution::Unknown { is_shovel, label, relies_on, instruction } => {

                let is_shovel = *is_shovel;
                let instruction = instruction.clone();

                let mut reliances: HashMap<&'a str, Point> = HashMap::new();
                for rely in relies_on.clone() {
                    reliances.insert(rely, self.resolve_vertex(rely));
                }

                let resolved_pt: Point = match instruction {
                    Instruction::IsAt { is_shovel, label, x, y } => Point { x, y },
                    Instruction::IsFrom { is_shovel, label, from, x_diff, y_diff } => {
                        let from_pt = reliances.get(from).unwrap();
                        Point { 
                            x: from_pt.x + x_diff,
                            y: from_pt.y + y_diff
                        }
                    },
                    Instruction::IsBetween { is_shovel, label, between_first, between_second } => {
                        let first = reliances.get(between_first).unwrap();
                        let second = reliances.get(between_second).unwrap();

                        Point {
                            x: (first.x + second.x) / 2,
                            y: (first.y + second.y) / 2,
                        }
                    },
                    Instruction::AlignsWith { is_shovel, label, far, middle } => {
                        let far = reliances.get(far).unwrap();
                        let middle = reliances.get(middle).unwrap();

                        Point {
                            x: 2 * middle.x - far.x,
                            y: 2 * middle.y - far.y,
                        }
                    },
                };
                
                self.resolutions.insert(vertex, LocationResolution::Known { is_shovel: is_shovel, label: vertex, x: resolved_pt.x, y: resolved_pt.y });

                resolved_pt
            },
        }
    }
}


#[derive(Debug)]
struct InstructionSet <'a> {
    instructions: Vec<Instruction<'a>>,
    known_location: Option<Point>
}

#[derive(Debug)]
struct GraphTuah <'a> {
    vertices: HashMap<&'a str, usize>,
    instruction_maps: HashMap<usize, InstructionSet<'a>>,
    deduped: Vec<(&'a str, &'a str)>
}

impl <'a> GraphTuah <'a> {

    fn resolve_known (&self, vertex: &'a str) -> Option<Point> {
        let instructions_set = self.get_instruction_set(vertex);
        if let Some(instructions_set) = instructions_set {
            instructions_set.known_location
        }
        else { None }
    }

    fn get_instruction_set (&self, vertex: &'a str) -> Option<&InstructionSet<'a>> {
        let instruction_set_id = self.vertices.get(vertex);
        if let Some(instruction_set_id) = instruction_set_id {
            self.instruction_maps.get(instruction_set_id)
        }
        else { None }
    }

    fn get_instruction_set_mut (&mut self, vertex: &'a str) -> Option<&mut InstructionSet<'a>> {
        let instruction_set_id = self.vertices.get(vertex);
        if let Some(instruction_set_id) = instruction_set_id {
            self.instruction_maps.get_mut(instruction_set_id)
        }
        else { None }
    }

    fn ez_resolve (&mut self) -> Vec<(&'a str, Point)> {

        let mut resolutions: Vec<(&'a str, Point)> = Vec::new();

        for (vertex, instructions_set_id) in &self.vertices {

            let instructions_set = self.instruction_maps.get(instructions_set_id);
            if instructions_set.is_none() {
                continue;
            }

            let instructions_set = instructions_set.unwrap();
            if instructions_set.known_location.is_some() {
                continue;
            }
    
            for instruction in &instructions_set.instructions {
                let instruction = instruction.clone();
    
                let resolved_pt: Option<Point> = match instruction {
                    Instruction::IsAt { is_shovel, label, x, y } => Some(Point { x, y }),
                    Instruction::IsFrom { is_shovel, label, from, x_diff, y_diff } => {
                        let known_point = self.resolve_known(from);
                        if let Some(known_point) = known_point {
                            Some(Point {  
                                x: known_point.x + x_diff,
                                y: known_point.y + y_diff,
                            })
                        }
                        else { None }
                    },
                    Instruction::IsBetween { is_shovel, label, between_first, between_second } => {
                        let first = self.resolve_known(between_first);
                        let second = self.resolve_known(between_second);
    
                        match (first, second) {
                            (Some(first), Some(second)) => {
                                Some(Point {
                                    x: (first.x + second.x) / 2,
                                    y: (first.y + second.y) / 2,
                                })
                            },
                            _ => None
                        }
                    },
                    Instruction::AlignsWith { is_shovel, label, far, middle } => {
                        let far = self.resolve_known(far);
                        let middle = self.resolve_known(middle);
    
                        match (far, middle) {
                            (Some(far), Some(middle)) => {
                                Some(Point {
                                    x: (far.x + middle.x) / 2,
                                    y: (far.y + middle.y) / 2,
                                })
                            },
                            _ => None
                        }
                    },
                };
            
                if let Some(resolved_pt) = resolved_pt {
                    resolutions.push((vertex, resolved_pt));
                }
            }
        }
        
        for (vertex, resolved_pt) in &resolutions {
            let instructions_set = self.get_instruction_set_mut(vertex).unwrap();

            let is_at_instr = Instruction::IsAt { is_shovel: false, label: vertex, x: resolved_pt.x, y: resolved_pt.y };
            instructions_set.known_location = Some(*resolved_pt);
            instructions_set.instructions.insert(0, is_at_instr);
        }

        resolutions
    }

    fn backwards_resolve (&mut self) -> Vec<(&'a str, Point)> {
        // for all the known locations, try to resolve the locations they reference


        let mut resolutions: Vec<(&'a str, Point)> = Vec::new();
        
        println!("{self:?}");

        for (location, instructions_set_id) in self.vertices.iter() {

            println!("{location}");
            println!("{instructions_set_id}");


            let instructions_set = self.instruction_maps.get(instructions_set_id).unwrap();
            if instructions_set.known_location.is_none() {
                continue;
            }

            let mut froms = 0;
            let mut betweens = 0;

            let known_location = instructions_set.known_location.unwrap();
            for instruction in &instructions_set.instructions {
                let instruction = instruction.clone();
    
                match instruction {
                    Instruction::IsAt { is_shovel, label, x, y } => continue,
                    Instruction::IsFrom { is_shovel, label, from, x_diff, y_diff } => {
                        let other_instructions_set = self.get_instruction_set(from);
                        if let Some(other_instructions_set) = other_instructions_set {
                            if other_instructions_set.known_location.is_some() {
                                continue;
                            }
                        }

                        // If we got here, then the `from` location is not yet resolved
                        // We can resolve it by working backwards from `location`

                        let other_pt = Point {
                            x: known_location.x - x_diff,
                            y: known_location.y - y_diff,
                        };
                        resolutions.push((from, other_pt));
                    },
                    Instruction::IsBetween { is_shovel, label, between_first, between_second } => {
                        let between_first_instructions_set = self.get_instruction_set(between_first);
                        let first_known = if let Some(first_instructions_set) = between_first_instructions_set {
                            first_instructions_set.known_location
                        }
                        else { None };

                        let between_second_instructions_set = self.get_instruction_set(between_second);
                        let second_known = if let Some(second_instructions_set) = between_second_instructions_set {
                            second_instructions_set.known_location
                        }
                        else { None };


                        // If we got here, then the `from` location is not yet resolved
                        // We can resolve it by working backwards from `location`

                        let resolve_info: Option<(&'a str, Point)> = match (first_known, second_known) {
                            (None, None) => None,
                            (Some(_), Some(_)) => None,
                            (None, Some(known_point)) => Some(( between_first, known_point )),
                            (Some(known_point), None) => Some(( between_second, known_point )),
                        };

                        if let Some(resolve_info) = resolve_info {
                            let ( resolve_label, far_pt ) = resolve_info;
                            let resolved_pt = Point {
                                x: 2 * known_location.x - far_pt.x,
                                y: 2 * known_location.y - far_pt.y,
                            };
                            resolutions.push((resolve_label, resolved_pt));
                        }
                    },
                    Instruction::AlignsWith { is_shovel, label, far, middle } => {
                        let align_far_instructions_set = self.get_instruction_set(far);
                        let far_known = if let Some(far_instructions_set) = align_far_instructions_set {
                            far_instructions_set.known_location
                        }
                        else { None };

                        let align_middle_instructions_set = self.get_instruction_set(middle);
                        let middle_known = if let Some(middle_instructions_set) = align_middle_instructions_set {
                            middle_instructions_set.known_location
                        }
                        else { None };


                        // If we got here, then the `from` location is not yet resolved
                        // We can resolve it by working backwards from `location`

                        let resolve_info: Option<(&'a str, Point, bool)> = match (far_known, middle_known) {
                            (None, None) => None,
                            (Some(_), Some(_)) => None,
                            (None, Some(known_point)) => Some(( far, known_point, true )),
                            (Some(known_point), None) => Some(( middle, known_point, false )),
                        };

                        if let Some(resolve_info) = resolve_info {
                            let ( resolve_label, align_pt, is_far ) = resolve_info;
                            let resolved_pt = Point {
                                x: (known_location.x + align_pt.x) / 2,
                                y: (known_location.y + align_pt.y) / 2,
                            };
                            resolutions.push((resolve_label, resolved_pt));
                        }
                    },
                };
            }
        }
        

        for (resolve_label, resolve_pt) in &resolutions {
            let is_at_instr = Instruction::IsAt { is_shovel: false, label: resolve_label, x: resolve_pt.x, y: resolve_pt.y };

            let resolve_instructions_set = self.get_instruction_set_mut(resolve_label);
            if let Some(resolve_instructions_set) = resolve_instructions_set {
                resolve_instructions_set.known_location = Some(*resolve_pt);
                resolve_instructions_set.instructions.insert(0, is_at_instr);
            }
            else {
                let next_id = self.instruction_maps.len();
                self.vertices.insert(resolve_label, next_id);
                self.instruction_maps.insert(next_id, InstructionSet { instructions: vec![is_at_instr], known_location: Some(*resolve_pt) });
            }
        }

        resolutions
    }

    fn dedupe_locations (&mut self) -> usize {

        let mut pt_map: HashMap<Point, Vec<&'a str>> = HashMap::new();

        for (vertex, instructions_set_id) in &self.vertices {
            let instructions_set = self.instruction_maps.get(instructions_set_id).unwrap();
            if let Some(pt) = instructions_set.known_location {
                if let Some(common_pts) = pt_map.get_mut(&pt) {
                    common_pts.push(vertex);
                }
                else {
                    pt_map.insert(pt, vec![ vertex ]);
                }
            }
        }

        let mut duped: HashSet<&'a str> = HashSet::new();

        let mut duplicate_spots = 0;
        for (pt, vertices) in pt_map.iter() {
            if vertices.len() == 1 {
                continue;
            }


            let merge_into = &vertices[0];
            let others = &vertices[1..];

            
            // Move all the instructions from inner into outer

            let merge_into_isid = self.vertices.get(merge_into).unwrap().clone();
            for other in others {
                if self.deduped.contains(&(merge_into, other)) || self.deduped.contains(&(other, merge_into)) {
                    continue;
                }

                duplicate_spots += 1;
                
                println!("{merge_into}");
                println!("{others:?}");
                println!("{duplicate_spots}");
                
                let other_set = self.get_instruction_set(other).unwrap().instructions.clone();
                
                let merge_into_instructions = self.get_instruction_set_mut(merge_into).unwrap();
                for other_instr in other_set {
                    merge_into_instructions.instructions.push(other_instr.clone());
                }
    
                // Reset inner's instruction set id to equal other's
                
                let old_inner_isid = self.vertices.insert(other, merge_into_isid);
                // if let Some(old) = old_inner_isid {
                //     self.instruction_maps.remove(&old).unwrap();
                // }
                self.deduped.push((merge_into, other));
            }
        }


         duplicate_spots
    }

}

pub fn star_one (input: String) -> String {

    let instructions: Vec<Instruction> = input.lines()
        .enumerate()
        .map(| (line_idx, instr) | {
            let capture = RE.captures(instr);
            if capture.is_none() {
                panic!("on line {}: failed to parse line text using regex '{instr}'", line_idx + 1)
            }

            let capture = capture.unwrap();

            if let Some(instruction) = Instruction::from_captures(capture) {
                instruction
            }
            else {
                panic!("on line {}: instruction did not match to one of is at/is from/is between '{instr}'", line_idx + 1);
            }

        })
        .collect();

    let mut graph = Graph::from_instructions(instructions);
    graph.resolve_vertex("SHOVEL").to_string()
}

pub fn star_two (input: String) -> String {
    let mut instructions_map: HashMap<&str, Vec<Instruction>> = HashMap::new();
    let mut all_labels: HashSet<&str> = HashSet::new();
    
    for (line_idx, instr) in input.lines().enumerate() {
        let capture = RE.captures(instr);
        if capture.is_none() {
            panic!("on line {}: failed to parse line text using regex '{instr}'", line_idx + 1)
        }

        let capture = capture.unwrap();

        let instruction = if let Some(instruction) = Instruction::from_captures(capture) {
            instruction
        }
        else {
            panic!("on line {}: instruction did not match to one of is at/is from/is between '{instr}'", line_idx + 1);
        };

        let mut inserts: Vec<Instruction> = Vec::new();
        
        
        let reverses = instruction.reverse_instruction();
        match reverses {
            (Some(rev), None) => inserts.push(rev),
            (Some(rev1), Some(rev2)) => {
                inserts.push(rev1);
                inserts.push(rev2);
            },
            _ => ()
        }

        inserts.insert(0, instruction);

        for instruction in inserts {
            let labels = instruction.get_encountered_labels();
            for label in labels {
                all_labels.insert(label);
            }

            let label = instruction.get_label();
            if let Some(instructions) = instructions_map.get_mut(label) {
                instructions.push(instruction);
            }
            else {
                instructions_map.insert(label, vec![instruction]);
            }

        }
    }

    let mut vertices: HashMap<&str, usize> = HashMap::new();
    let mut isid_to_instructions_map: HashMap<usize, InstructionSet> = HashMap::new();
    
    for (label, instructions) in instructions_map.into_iter() {
        let mut known_location: Option<Point> = None;
        for instruction in &instructions {
            if let Instruction::IsAt { is_shovel, label, x, y } = instruction {
                known_location = Some(Point { x: *x, y: *y });
                break;
            }
        }

        let next_id = isid_to_instructions_map.len();
        vertices.insert(label, next_id);
        isid_to_instructions_map.insert(next_id, InstructionSet {
            instructions: instructions,
            known_location: known_location
        });
    }


    let mut graph = GraphTuah {  
        vertices,
        instruction_maps: isid_to_instructions_map,
        deduped: Vec::new()
    };

    println!("{graph:?}");

    loop {
        let ez_resolves = graph.ez_resolve();
        let backwards_resolves = graph.backwards_resolve();
        let dedups = graph.dedupe_locations();

        println!("ez_resolves        : {}", ez_resolves.len());
        println!("backwards_resolves : {}", backwards_resolves.len());
        println!("dedups             : {}", dedups);

        if ez_resolves.len() == 0 && backwards_resolves.len() == 0 && dedups == 0 {
            break;
        }
    }

    println!("{:?}", graph.get_instruction_set("X"));
    println!("{:?}", graph.get_instruction_set("PWP"));

    let mut known = 0;
    let mut missing = 0;

    let mut known_labels = vec![];
    for (vertex, instructions_set_id) in &graph.vertices {
        let instructions_set = graph.instruction_maps.get(instructions_set_id).unwrap();
        if instructions_set.known_location.is_some() {
            known += 1;
            known_labels.push(vertex);
        }
        else {
            missing += 1;
        }
    }

    let mut duplicate_spots = 0;
    for inner in &known_labels {
        let inner_is: Point = graph.get_instruction_set(*inner).unwrap().known_location.unwrap();

        for outer in &known_labels {
            if inner == outer {
                continue;
            }
            
            let outer_is = graph.get_instruction_set(*outer).unwrap().known_location.unwrap();
            if inner_is == outer_is {
                duplicate_spots += 1;
            }
        }
    }


    println!("total: {}", all_labels.len());
    println!("known: {known}");
    println!("missing: {missing}");
    println!("in graph: {}", graph.vertices.len());
    println!("duplicate_spots: {duplicate_spots}");
    


    // instructions_map.iter().for_each(| (label, instructions) | {
    //     if instructions.len() > 1 {
    //         println!("{label}: ");
    //         for
    //     }
    // });

    // if let Instruction::IsFrom { is_shovel, label, from, x_diff, y_diff } = &instruction {
    //     instructions.push(Instruction::IsFrom { is_shovel: *is_shovel, label: *from, from: *label, x_diff: -x_diff, y_diff: -y_diff })
    // }
    // instructions.push(instruction);
    

    todo!()
    // let mut graph = Graph::from_instructions(instructions_map);
    // graph.resolve_vertex("X").to_string()
}

