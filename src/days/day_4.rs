use std::collections::HashSet;

fn validate_insructions (instructions: &Vec<char>, pattern: &Vec<char>) -> bool {
    for pattern_idx in 0..pattern.len() {
        
        let pattern_color = pattern[pattern_idx];
        if pattern_color == '?' {
            continue;
        }
        
        let instr = instructions[pattern_idx % instructions.len()];
        if pattern_color != instr {
            return false;
        }
    }
    true
}


fn find_pattern_solution (
    pattern: Vec<char>,
) -> usize {
    
    let pattern_unique_character: HashSet<char> = pattern.iter().map(| x | *x).collect();
    
    let swappables: HashSet<usize> = pattern.iter()
        .enumerate()
        .filter_map(| (instr_idx, color) | {
            if *color == '?' {
                Some(instr_idx)
            }
            else {
                None
            }
        })
        .collect();

    
    let mut instruction_sets: Vec<Vec<char>> = Vec::new();
    for color in &pattern_unique_character {
        let instructions = vec![*color];

        if validate_insructions(&instructions, &pattern) {
            return 1;
        }
        instruction_sets.push(instructions);
    }


    let mut outer = 0;
    loop {
        println!("outer {outer}");
        outer += 1;

        let mut new_instruction_sets: Vec<Vec<char>> = Vec::new();

        for instructions_set_idx in 0..instruction_sets.len() {
            
            for color in &pattern_unique_character {
                let mut instructions = instruction_sets[instructions_set_idx].clone();
                instructions.push(*color);

                if validate_insructions(&instructions, &pattern) {
                    return instructions.len();
                }

                new_instruction_sets.push(instructions);
            }
        }
        instruction_sets = new_instruction_sets;
    }
}

pub fn star_one (input: String) -> String {
    let mut total_instructions = 0;
    for pattern in input.lines() {
        let pattern: Vec<char> = pattern.chars().collect();
        total_instructions += find_pattern_solution(pattern);
    }
    total_instructions.to_string()
}

pub fn star_two (input: String) -> String {

    let full_pattern: Vec<char> = input
        .replace("\n", "")
        .chars()
        .collect();

    find_pattern_solution(full_pattern).to_string()
}

