
macro_rules! get_instr_display {
    ($pattern:ident, $pattern_idx:ident) => {{
        let mut display = $pattern.clone();
        display.insert($pattern_idx, '|');
        display.iter().cloned().collect::<String>()
    }};
}


fn minimize(pattern: Vec<char>, instructions: Vec<char>) -> usize {
    
    
    for substr_size in 1..instructions.len() {

        let mut accepted = true;

        let instr_subset = &instructions[0..substr_size];
        for pattern_idx in 0..pattern.len() {

            
            let pattern_color = pattern[pattern_idx];
            
            let instr_idx = pattern_idx % instr_subset.len();
            let instr = instr_subset[instr_idx];
            
            if pattern_color == '?' {
                continue;
            }

            if pattern_color != instr {
                accepted = false;
                break;
            }
        }

        if accepted {
            return substr_size;
        }
    }

    // If none of the subsets worked, return the original length
    return instructions.len();
}

pub fn star_one (input: String) -> String {
    
    
    let mut total_instructions = 0;
    for (line_idx, pattern) in input.lines().enumerate() {
        let mut first_instr_idx: Option<usize> = None;

        let pattern_len = pattern.len();
        let pattern: Vec<char> = pattern.chars().collect();
        let mut instructions: Vec<char> = pattern.iter()
            .enumerate()
            .filter_map(| (instr_idx, color) | {
                if *color != '?' {
                    if first_instr_idx.is_none() {
                        first_instr_idx = Some(instr_idx);
                    }
                    Some(*color)
                }
                else {
                    None
                }
            })
            .collect();

        
        if instructions.len() == 0 {
            total_instructions += 1;
            continue;
        }

        let first_instr_idx = first_instr_idx.expect(
            &format!("Could not find index of the first instruction on the line! (line={})", line_idx+1)[..]
        );

        let mut line_start_idx = first_instr_idx;

        let mut last_unreadable_instr_idx: Option<usize> = None;
        
        let mut attempts = 0;
        while attempts < 10000 {

            //println!("\nat attempt {attempts}: {:?}", instructions);
            //println!("    last last_unreadable_instr_idx: {last_unreadable_instr_idx:?}");
            
            let mut matching = true;
            for pattern_idx in line_start_idx..pattern_len {
                
                let pattern_color = pattern[pattern_idx];
                
                let instr_idx = (pattern_idx - first_instr_idx) % instructions.len();
                let instr = instructions[instr_idx];
                
                let display_pattern = get_instr_display!(pattern, pattern_idx);
                let display_instr = get_instr_display!(instructions, instr_idx);
                //println!("    {display_pattern} ('{instr}') -- {display_instr}");

                if pattern_color == '?' {
                    if last_unreadable_instr_idx.is_none() {
                        last_unreadable_instr_idx = Some(instr_idx);
                    }
                    continue;
                }
    
                if instr != pattern_color {
                    let insert_idx = if let Some(last_unreadable_instr_idx) = last_unreadable_instr_idx {
                        last_unreadable_instr_idx
                    }
                    else {
                        instr_idx
                    };

                    // let insert_idx = instructions.len();
                    
                    //println!("    inserting '{pattern_color}' into {insert_idx}");
                    
                    last_unreadable_instr_idx = None;
                    instructions.insert(insert_idx, pattern_color);
                    // instructions.push(pattern_color);
                    matching = false;
                    break;
                }
            }

            if matching {

                let minimum_viable_instructions = minimize(pattern, instructions);

                total_instructions += minimum_viable_instructions;
                break;
            }

            attempts += 1
        }

        if attempts >= 10000 {
            panic!("hit max attempts!")
        }
    }

    total_instructions.to_string()
}


pub fn star_two (input: String) -> String {
    todo!()
}

/*


fn minimize(pattern: Vec<char>, instructions: Vec<char>) -> usize {
    
    
    for substr_size in 1..instructions.len() {

        let mut accepted = true;

        for substr_start in 0..instructions.len() - substr_size {
            let instr_subset = &instructions[substr_start..substr_start + substr_size];
            for pattern_idx in 0..pattern.len() {
    
                
                let pattern_color = pattern[pattern_idx];
                
                let instr_idx: usize = pattern_idx % instr_subset.len();
                let instr = instr_subset[instr_idx];
                
                if pattern_color == '?' {
                    continue;
                }
    
                if pattern_color != instr {
                    accepted = false;
                    break;
                }
            }
    
            if accepted {
                return substr_size;
            }

        }

    }

    // If none of the subsets worked, return the original length
    return instructions.len();
}



*/