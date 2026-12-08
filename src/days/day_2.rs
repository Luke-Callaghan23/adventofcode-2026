use std::collections::HashMap;

fn get_distance (ptr: usize, next: usize, size: usize) -> usize {
    if next < ptr {
        (size - ptr) + next
    }
    else if next > ptr {
        next - ptr
    }
    else {
        size
    }
}

pub fn star_one (input: String) -> String {
    let roygbv = [ b'r', b'o', b'y', b'g', b'b', b'v' ];
    
    let roygbv_map = roygbv.iter()
        .enumerate()
        .map(| (idx, color) | {
            (*color, idx)
        })
        .collect::<HashMap<u8, usize>>();

    let mut distance_moved = 0;

    let mut ptr = 0;
    for (idx, char) in input.chars().enumerate() {
        let next = if let Ok(byte) = u8::try_from(char) {
            if let Some(idx) = roygbv_map.get(&byte) {
                idx
            }
            else {
                panic!("Failed to parse {idx}th character '{char}', it is not one of 'roygbv'");
            }
        }
        else {
            panic!("Failed to parse {idx}th character '{char}' from input as u8");
        };

        let next = *next;
        distance_moved += get_distance(ptr, next, roygbv_map.len());
        ptr = next;
    }
    
    distance_moved.to_string()
}

pub fn star_two (input: String) -> String {
    let roygbv = [ b'r', b'o', b'y', b'g', b'b', b'v' ];
    
    let roygbv_map = roygbv.iter()
        .enumerate()
        .map(| (idx, color) | {
            (*color, idx)
        })
        .collect::<HashMap<u8, usize>>();


    let mut instr_map: HashMap<usize, usize> = HashMap::new();

    for (idx, char) in input.chars().enumerate() {
        let instr = if let Ok(byte) = u8::try_from(char) {
            if let Some(idx) = roygbv_map.get(&byte) {
                idx
            }
            else {
                panic!("Failed to parse {idx}th character '{char}', it is not one of 'roygbv'");
            }
        }
        else {
            panic!("Failed to parse {idx}th character '{char}' from input as u8");
        };

        let prev_count = match instr_map.get(&instr) {
            Some(count) => *count,
            None => 0,
        };

        instr_map.insert(*instr, prev_count + 1);
    }

    
    let mut distance_moved = 0;
    let mut ptr = 0;

    while instr_map.len() > 0 {
        let mut max_dist = 0usize;
        let mut max_dist_instr = 0usize;
        let mut max_count = 0usize;
        for (instr, count) in instr_map.iter() {
            let instr = *instr as usize;
            let dist = get_distance(ptr, instr, roygbv.len());
            if dist > max_dist {
                max_dist = dist;
                max_dist_instr = instr;
                max_count = *count;
            }
        }

        ptr = max_dist_instr;
        distance_moved += max_dist;

        let remaining_after_move = max_count - 1;
        distance_moved += remaining_after_move * roygbv.len();

        instr_map.remove(&max_dist_instr);
    }
    distance_moved.to_string()
}

