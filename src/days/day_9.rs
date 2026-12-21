use core::fmt;
use std::collections::{HashMap, HashSet};

use crate::main;

#[derive(Debug, Copy, Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
enum Trace {
    Unkown,
    Obstruction,
    Vertical,
    Horizontal,
    Eff,
    Seven,
    Ell,
    Jay
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
enum Direction {
    Up, Down, Left, Right
}

impl Direction {
    fn coord_diff (&self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }
}

impl fmt::Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Trace::Unkown => '.',
            Trace::Obstruction => '#',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::Eff => 'F',
            Trace::Seven => '7',
            Trace::Ell => 'L',
            Trace::Jay => 'J',
        })
    }
}

enum TraceValidity {
    Invalid, Unknown, Valid,
}

impl Trace {
    fn is_unknown (&self) -> bool {
        if let Trace::Unkown = self {
            true
        }
        else {
            false
        }
    }

    fn valid_trace_when (&self, direction: Direction) -> TraceValidity {
        match (self, direction) {
            (Trace::Obstruction, _) => TraceValidity::Invalid,
            (Trace::Unkown, _) => TraceValidity::Unknown,
            (Trace::Vertical, Direction::Up) => TraceValidity::Valid,
            (Trace::Vertical, Direction::Down) => TraceValidity::Valid,
            (Trace::Vertical, Direction::Left) => TraceValidity::Invalid,
            (Trace::Vertical, Direction::Right) => TraceValidity::Invalid,
            (Trace::Horizontal, Direction::Up) => TraceValidity::Invalid,
            (Trace::Horizontal, Direction::Down) =>TraceValidity::Invalid,
            (Trace::Horizontal, Direction::Left) => TraceValidity::Valid,
            (Trace::Horizontal, Direction::Right) => TraceValidity::Valid,
            (Trace::Eff, Direction::Up) => TraceValidity::Valid,
            (Trace::Eff, Direction::Down) => TraceValidity::Invalid,
            (Trace::Eff, Direction::Left) => TraceValidity::Valid,
            (Trace::Eff, Direction::Right) => TraceValidity::Invalid,
            (Trace::Seven, Direction::Up) => TraceValidity::Valid,
            (Trace::Seven, Direction::Down) => TraceValidity::Invalid,
            (Trace::Seven, Direction::Left) => TraceValidity::Invalid,
            (Trace::Seven, Direction::Right) => TraceValidity::Valid,
            (Trace::Ell, Direction::Up) => TraceValidity::Invalid,
            (Trace::Ell, Direction::Down) => TraceValidity::Valid,
            (Trace::Ell, Direction::Left) => TraceValidity::Valid,
            (Trace::Ell, Direction::Right) => TraceValidity::Invalid,
            (Trace::Jay, Direction::Up) => TraceValidity::Invalid,
            (Trace::Jay, Direction::Down) => TraceValidity::Valid,
            (Trace::Jay, Direction::Left) => TraceValidity::Invalid,
            (Trace::Jay, Direction::Right) => TraceValidity::Valid,
        }
    }

    fn from_valid_dirs (first: Direction, second: Direction) -> Self {
        match (first, second) {
            (Direction::Up, Direction::Up) 
            | (Direction::Down, Direction::Down) 
            | (Direction::Left, Direction::Left) 
            | (Direction::Right, Direction::Right) => panic!("Unreachable"),


            (Direction::Up, Direction::Down) => Trace::Vertical,
            (Direction::Down, Direction::Up) => Trace::Vertical,
            (Direction::Left, Direction::Right) => Trace::Horizontal,
            (Direction::Right, Direction::Left) => Trace::Horizontal,
            (Direction::Up, Direction::Left) => Trace::Jay,
            (Direction::Left, Direction::Up) => Trace::Jay,
            (Direction::Up, Direction::Right) => Trace::Ell,
            (Direction::Right, Direction::Up) => Trace::Ell,
            (Direction::Down, Direction::Left) => Trace::Seven,
            (Direction::Left, Direction::Down) => Trace::Seven,
            (Direction::Down, Direction::Right) => Trace::Eff,
            (Direction::Right, Direction::Down) => Trace::Eff,
        }
    }

    fn out_directions (&self) -> (Direction, Direction) {
        match self {
            Trace::Obstruction | Trace::Unkown => panic!("unreachable"),
            Trace::Vertical => ( Direction::Up, Direction::Down ),
            Trace::Horizontal => ( Direction::Left, Direction::Right ),
            Trace::Eff => ( Direction::Right, Direction::Down ),
            Trace::Seven => ( Direction::Left, Direction::Down ),
            Trace::Ell => ( Direction::Up, Direction::Right ),
            Trace::Jay => ( Direction::Up, Direction::Left ),
        }
    }

    fn print_time (&self) -> usize {
        match self {
            Trace::Unkown => 0,
            Trace::Obstruction => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::Eff => 5,
            Trace::Seven => 7,
            Trace::Ell => 11,
            Trace::Jay => 13,
        }
    }
}

#[derive(Debug, Clone)]
struct Mainboard {
    width: usize,
    height: usize,
    known: HashMap<(usize, usize), Trace>,
    potentials: HashMap<(usize, usize), HashSet<Trace>>,
    obstruction_count: usize
}

// macro_rules! neighbors {
//     ($trace: ident) => {
//         self.
//     };
// }

impl fmt::Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.height {
            for col in 0..self.width {
                let pt = (col, row);
                let trace = self.known.get(&pt).unwrap_or(&Trace::Unkown); 
                write!(f, "{}", trace)?;
            }
            write!(f, "\n")?;
        }

        write!(f, "\n")
    }
}

enum TracePotential {
    Known (Trace),
    Potential (HashSet<Trace>)
}

impl Mainboard {
    fn from_input (input: String) -> Self {
        let lines: Vec<&str> = input.lines().collect();

        let board_height = lines.len();
        let board_width = lines[0].len();

        let mut known_traces: HashMap<(usize, usize), Trace> = HashMap::new();
        for (row, line) in lines.iter().enumerate() {
            for (col, char) in line.chars().enumerate() {

                if char == '#' {
                    known_traces.insert((col, row), Trace::Obstruction);
                }
                else if char == '|' {
                    known_traces.insert((col, row), Trace::Vertical);
                }
                else if char == '-' {
                    known_traces.insert((col, row), Trace::Horizontal);
                }
                else if char == 'F' {
                    known_traces.insert((col, row), Trace::Eff);
                }
                else if char == '7' {
                    known_traces.insert((col, row), Trace::Seven);
                }
                else if char == 'L' {
                    known_traces.insert((col, row), Trace::Ell);
                }
                else if char == 'J' {
                    known_traces.insert((col, row), Trace::Jay);
                }
            }
        }

        
        let obstruction_count = known_traces.iter().filter(| (_, trace) | {
            if let Trace::Obstruction = trace {
                true
            }
            else {
                false
            }
        }).count();

        Mainboard { 
            width: board_width,
            height: board_height, 
            known: known_traces,
            potentials: HashMap::new(),
            obstruction_count
        }
    }

    fn get_fabrication_time (&self) -> usize {
        self.known.iter().fold(0usize, | acc, ((col, row), trace) | {
            let factor = 1;
            let row_factor = 1 * row;
            let col_factor = 1000 * col;
    
            let position_factor = factor + row_factor + col_factor;
            let trace_print_time = trace.print_time();
    
            acc + (position_factor * trace_print_time)
        })
    }

    fn get_neighbor_pt (&self, col: usize, row: usize, direction: Direction) -> Option<(usize, usize)> {
        let (cdiff, rdiff) = direction.coord_diff();
        
        let neighbor_row = row as i32 + rdiff;
        let neighbor_col = col as i32 + cdiff;

        if neighbor_row < 0 || neighbor_row >= self.height as i32 
        || neighbor_col < 0 || neighbor_col >= self.width as i32 {
            return None
        }
        else {
            Some((neighbor_col as usize, neighbor_row as usize))
        }
    }

    fn get_neigbor_trace (&self, col: usize, row: usize, direction: Direction) -> Trace {
        
        let neighbor_pt = self.get_neighbor_pt(col, row, direction);
        if neighbor_pt.is_none() {
            return Trace::Obstruction;
        }

        let neighbor_pt = neighbor_pt.unwrap();
        let neighbor_trace = self.known.get(&neighbor_pt);

        if let Some(neighbor_trace) = neighbor_trace {
            *neighbor_trace
        }
        else {
            Trace::Unkown
        }
    }

    
    fn get_neighbor_potentials (&self, col: usize, row: usize, direction: Direction) -> Option<&HashSet<Trace>> {
        
        let neighbor_pt = self.get_neighbor_pt(col, row, direction);
        if neighbor_pt.is_none() {
            return None;
        }

        let neighbor_pt = neighbor_pt.unwrap();
        self.potentials.get(&neighbor_pt)
    }



    fn wave_function_collapse (&mut self) -> usize {

        let mut updates = 0;
        for col in 0usize..self.width {
            for row in 0usize..self.height {

                let trace_location = (col, row);

                let trace = self.known.get(&trace_location);
                if trace.is_some() && !trace.unwrap().is_unknown() {
                    // If it exists and is not unknown, then just continue
                    continue;
                }

                let left = (self.get_neigbor_trace(col, row,  Direction::Left), Direction::Left);
                let right = (self.get_neigbor_trace(col, row,  Direction::Right), Direction::Right);
                let up = (self.get_neigbor_trace(col, row, Direction::Up), Direction::Up);
                let down = (self.get_neigbor_trace(col, row,  Direction::Down), Direction::Down);

                let mut valid_directions: Vec<Direction> = Vec::new();
                let mut half_valid_directions: Vec<Direction> = Vec::new();
                for (trace, direction) in [ left, right, down, up ]  {
                    let trace_validity = trace.valid_trace_when(direction);
                    
                    match trace_validity {
                        TraceValidity::Invalid => continue,
                        TraceValidity::Unknown => half_valid_directions.push(direction),
                        TraceValidity::Valid => valid_directions.push(direction),
                    }
                    if valid_directions.len() > 2 {
                        break;
                    }
                }

                // println!("{valid_directions:?}");
                // println!("{half_valid_directions:?}");

                if valid_directions.len() == 2 {
                    let new_trace = Trace::from_valid_dirs(valid_directions[0], valid_directions[1]);
                    // println!("1: {new_trace:?}");
                    self.known.insert(trace_location, new_trace);
                    updates += 1;
                }
                else if valid_directions.len() == 1 && half_valid_directions.len() == 1 {
                    let new_trace = Trace::from_valid_dirs(valid_directions[0], half_valid_directions[0]);
                    // println!("2: {new_trace:?}");
                    self.known.insert(trace_location, new_trace);
                    updates += 1;
                }
                else if half_valid_directions.len() == 2 && valid_directions.len() == 0 {
                    let new_trace = Trace::from_valid_dirs(half_valid_directions[0], half_valid_directions[1]);
                    // println!("3: {new_trace:?}");
                    self.known.insert(trace_location, new_trace);
                    updates += 1;
                }
                

            }
        }

        updates
    }

    fn get_potential_traces_for_spot (&self, col: usize, row: usize) -> Option<TracePotential> {

        let trace_location = (col, row);

        let trace = self.known.get(&trace_location);
        if trace.is_some() && !trace.unwrap().is_unknown() {
            // If it exists and is not unknown, then just continue
            return None;
        }

        let left = (self.get_neigbor_trace(col, row, Direction::Left), Direction::Left);
        let right = (self.get_neigbor_trace(col, row, Direction::Right), Direction::Right);
        let up = (self.get_neigbor_trace(col, row, Direction::Up), Direction::Up);
        let down = (self.get_neigbor_trace(col, row, Direction::Down), Direction::Down);

        let mut valid_directions: Vec<Direction> = Vec::new();
        let mut unknown_trace_directions: Vec<Direction> = Vec::new();
        for (trace, direction) in [ left, right, down, up ]  {
            let trace_validity = trace.valid_trace_when(direction);
            
            match trace_validity {
                TraceValidity::Invalid => continue,
                TraceValidity::Unknown => unknown_trace_directions.push(direction),
                TraceValidity::Valid => valid_directions.push(direction),
            }

            if valid_directions.len() > 2 {
                // More than two directions with incoming traces -> no traces can fit here
                return None;
            }
        }

        // println!("{valid_directions:?}");
        // println!("{half_valid_directions:?}");

        if valid_directions.len() == 2 {
            // If there are two valid directions, connect them
            let new_trace = Trace::from_valid_dirs(valid_directions[0], valid_directions[1]);
            return Some(TracePotential::Known(new_trace));
        }
        else if valid_directions.len() == 1 {
            // Exactly one valid trace and exactly one unknown trace, connect them
            if unknown_trace_directions.len() == 1 {
                let new_trace = Trace::from_valid_dirs(valid_directions[0], unknown_trace_directions[0]);
                return Some(TracePotential::Known(new_trace));
            }

            // Exactly one invalid trace and no unknown traces, there are no valid traces that can go here
            if unknown_trace_directions.len() == 0 || unknown_trace_directions.len() > 3 {
                return None;
            }
            
            // Otherwise, potential traces are the traces that connect from the valid trace to all the 
            //      unknown traces surrounding it
            let mut potentials = HashSet::new();
            let valid = valid_directions[0];
            for half_valid in unknown_trace_directions {
                let potential_trace = Trace::from_valid_dirs(valid, half_valid);
                potentials.insert(potential_trace);
            }
            return Some(TracePotential::Potential(potentials));
        }

        // From here out, there are no more valid traces.  Working only on unknown traces:
        

        // If there are exactly 2 unknown traces, and the rest are invalid: the only valid trace is 
        //      the trace connecting those unknown traces
        if unknown_trace_directions.len() == 2 {
            let new_trace = Trace::from_valid_dirs(unknown_trace_directions[0], unknown_trace_directions[1]);
            return Some(TracePotential::Known(new_trace));
        }

        // If there is only one unknown trace (and 0 known traces), nothing can go here
        if unknown_trace_directions.len() == 1 {
            return None;
        }

        let mut potentials = HashSet::new();

        // 3 or more unknown traces, create potential traces from all pairs of the 
        //      surrounding unknown traces
        for outer in 0..unknown_trace_directions.len() {
            for inner in 0..unknown_trace_directions.len() {
                if inner == outer {
                    continue;
                }

                let first_dir = &unknown_trace_directions[outer];
                let second_dir = &unknown_trace_directions[inner];

                let potential_trace = Trace::from_valid_dirs(*first_dir, *second_dir);
                potentials.insert(potential_trace);
            }
        }
        Some(TracePotential::Potential(potentials))


        // let valid_directions = valid_directions.into_iter().collect::<Vec<Direction>>();

        // for outer in 0..valid_directions.len() {
        //     for inner in 0..valid_directions.len() {
        //         if inner == outer {
        //             continue;
        //         }

        //         let first_dir = &valid_directions[outer];
        //         let second_dir = &valid_directions[inner];

        //         let potential_trace = Trace::from_valid_dirs(*first_dir, *second_dir);
        //         potentials.insert(potential_trace);
        //     }
        // }

        // NEED TO CONFIRM THAT POTENTIALS ACTUALLY FIT ALL DIRECTIONS
        // CAN'T HAVE ANY POTENTIAL PIECES IF THERE ARE THREE TRACES POINTED AT IT
        // CAN'T HAVE ANY POTENTIAL PIECES WITH LESS THAN TWO TRACES POINTED AT IT

        // for potential in &potentials {

        // }

        // Some(potentials)

    }

    fn fill_potentials_swap_knowns (&mut self) -> Option<usize> {
        self.potentials = HashMap::new();

        let mut known_swaps = 0;
        for col in 0usize..self.width {
            for row in 0usize..self.height {
                if self.known.contains_key(&(col, row)) {
                    continue;
                }

                let potentials = self.get_potential_traces_for_spot(col, row);
                if let Some(trace_potentials) = potentials {
                    match trace_potentials {
                        TracePotential::Known(trace) => {
                            known_swaps += 1;
                            self.known.insert((col, row), trace);
                        },
                        TracePotential::Potential(potentials) => {
                            if potentials.len() == 0 {
                                return None;
                            }
                            self.potentials.insert((col, row), potentials);
                        },
                    }
                }
                else {
                    return None;
                }
            }
        }
        Some(known_swaps)
    }

    fn is_valid (&self) -> bool {
        self.potentials.len() == 0 && self.known.iter().len() == self.height * self.width
    }

    
    fn get_known_trace_or_valid_potentials_in_direction (&self, col: usize, row: usize, direction: Direction) -> ((usize, usize), Option<Trace>, HashSet<Trace>) {
        let neighbor = self.get_neighbor_pt(col, row, direction).expect("for this to be a potential point, it needs to have a valid out trace");
        
        let known = self.known.get(&neighbor);            
        if let Some(known) = known {
            return (neighbor, Some(*known), HashSet::new());
        }

        let potentials = self.potentials.get(&neighbor).expect("ditto ^^");
        let valid_potentials = potentials.iter()
            .map(| trace | *trace)
            .filter(| pot | match pot.valid_trace_when(direction) {
                TraceValidity::Unknown => panic!("unexpected"),
                TraceValidity::Valid => true,
                TraceValidity::Invalid => false,
            }).collect::<HashSet<Trace>>();

        return (neighbor, None, valid_potentials);
    }

    fn get_loop_len (&self) -> Option<usize> {
        let mut ptr = (0, 0);
        let mut path: HashSet<(usize, usize)> = HashSet::from([ ptr ]);

        let mut loop_len = 1;
        loop {

            let trace = self.known.get(&ptr);
            if trace.is_none() {
                return None;
            }

            let trace = trace.unwrap();
            let (out_1, out_2) = trace.out_directions();

            let neighbor_1 = self.get_neighbor_pt(ptr.0, ptr.1, out_1);
            let neighbor_2 = self.get_neighbor_pt(ptr.0, ptr.1, out_2);

            if neighbor_1.is_none() || neighbor_2.is_none() {
                return None;
            }
            
            let neighbor_1 = neighbor_1.unwrap();
            let neighbor_2 = neighbor_2.unwrap();
            
            if !path.contains(&neighbor_1) {
                loop_len += 1;
                ptr = neighbor_1;
                path.insert(ptr);
            }
            else if !path.contains(&neighbor_2) {
                loop_len += 1;
                ptr = neighbor_2;
                path.insert(ptr);
            }
            else {
                return Some(loop_len);
            }
        }
    }


    fn reduce_reuse_recycle (mut self, depth: usize) -> Option<Self> {

        println!("here 2 ({depth}) [{}]", self.get_fabrication_time());


        while self.wave_function_collapse() > 0 {

        };

        let mut swapped_knowns = self.fill_potentials_swap_knowns();
        while swapped_knowns.is_some() && swapped_knowns.unwrap() > 0 {
            swapped_knowns = self.fill_potentials_swap_knowns();
        }

        if swapped_knowns.is_none() {
            return None;
        }
        
        // println!("potentials: {} ({})", self.potentials.len(), depth);

        if let Some(loop_len) = self.get_loop_len() {
            if loop_len == (self.height * self.width) - self.obstruction_count {
                println!("full loop found: {}", loop_len);
                return Some(self);
            }
            else {
                println!("short loop found!!! ({}) [{depth}]", loop_len);
                return None;
            }
        }

        // if self.potentials.len() == 0 {


        //     if self.get_loop_len() == (self.height * self.width) - obstruction_count {
        //         return Some(self);
        //     }
        //     else {
        //         println!("short loop found!!!");
        //         return None;
        //     }
        // }

        let mut ordered_potentials: Vec<(&(usize, usize), &HashSet<Trace>)> = 
            self.potentials.iter().collect();

        ordered_potentials.sort_by(| a, b | {
            a.1.len().cmp(&b.1.len())
        });

        for potential in ordered_potentials {
            let valid_circuit = self.reduce_potential(potential.0.0, potential.0.1, depth);
            if valid_circuit.is_some() {
                return valid_circuit;
            }
        }
        None
    } 

    fn reduce_potential (&self, col: usize, row: usize, depth: usize) -> Option<Self> {
        let trace_location = (col, row);

        let potentials = self.potentials.get(&trace_location).expect("Any unknown trace must have some potential traces");
        for potential in potentials {
            let (out_1, out_2) = potential.out_directions();

            println!("here 3 ({depth}) [{}]", self.get_fabrication_time());

            let (neighbor_1, known_1, valid_potentials_1) = self.get_known_trace_or_valid_potentials_in_direction(col, row, out_1);
            let (neighbor_2, known_2, valid_potentials_2) = self.get_known_trace_or_valid_potentials_in_direction(col, row, out_2);
            let neighbor_1_vps = valid_potentials_1.len();
            let neighbor_2_vps = valid_potentials_2.len();

            if (known_1.is_some() || neighbor_1_vps > 0) && (known_2.is_some() || neighbor_2_vps > 0) {
                let mut iter = self.clone();
                
                // Move this potential location into the knowns, and delete the potentials
                iter.known.insert(trace_location, *potential);
                iter.potentials.remove(&trace_location);

                // Update the potentials for the neighbors to only those that are still valid 
                //      with this piece swapped in
                if known_1.is_none() {
                    if neighbor_1_vps == 1 {
                        iter.potentials.remove(&neighbor_1);
                        iter.known.insert(neighbor_1, valid_potentials_1.into_iter().next().unwrap());
                    }
                    // else {
                    //     iter.potentials.insert(neighbor_1, valid_potentials_1);
                    // }
                }

                if known_2.is_none() {
                    if neighbor_2_vps == 1 {
                        iter.potentials.remove(&neighbor_2);
                        iter.known.insert(neighbor_2, valid_potentials_2.into_iter().next().unwrap());
                    }
                    // else {
                    //     iter.potentials.insert(neighbor_2, valid_potentials_2);
                    // }
                }

                // println!("here ({row}, {col}) [{potential:?}]");
                // println!("neighbor_1: {neighbor_1:?}");
                // println!("neighbor_2: {neighbor_2:?}");

                // Recurse into the 
                let valid_circuit = iter.reduce_reuse_recycle(depth + 1);
                if valid_circuit.is_some() {
                    return valid_circuit;
                }
            }
        }
        None

    }
}

pub fn star_one (input: String) -> String {

    let mut mainboard = Mainboard::from_input(input);
    while mainboard.wave_function_collapse() > 0 {

    };
    println!("{mainboard}");

    mainboard.get_fabrication_time().to_string()
}

pub fn star_two (input: String) -> String {
    
    let mut mainboard = Mainboard::from_input(input);
    
    // println!("{}", mainboard.get_loop_len());
    // println!("{:?}", mainboard.known.iter().filter(| (_, trace) | {
    //     if let Trace::Obstruction = trace {
    //         true
    //     }
    //     else {
    //         false
    //     }
    // }).collect::<Vec<_>>());
    
    while mainboard.wave_function_collapse() > 0 {

    };
    println!("{mainboard}");

    mainboard.fill_potentials_swap_knowns();
    
    let final_board = mainboard.reduce_reuse_recycle(0);
    if let Some(final_board) = final_board {
        println!("{final_board}");
        final_board.get_fabrication_time().to_string()
    }
    else {
        String::from("i don't feel so good mr. stark")
    }

}

