use std::collections::HashMap;


pub fn star_one (input: String) -> String {

    let mut id_instances: HashMap<u32, usize> = HashMap::new();

    input.lines()
        .into_iter()
        .enumerate()
        .for_each(| (line_idx, line) | {
            let line_num = line_idx + 1;
            let id = match line.parse::<u32>() {
                Ok(parsed) => parsed,
                Err(err) => panic!("Parsing error for line {line_num} value '{line}': {err}"),
            };

            let prev_count = match id_instances.get(&id) {
                Some(count) => *count,
                None => 0,
            };

            id_instances.insert(id, prev_count + 1);
        });

    let mut id_entries = id_instances.into_iter().collect::<Vec<(u32, usize)>>();
    id_entries.sort_by(| a, b| b.1.cmp(&a.1));

    id_entries[..(usize::min(id_entries.len(), 3))]
        .iter().fold(1, | acc, cur | {
            acc * cur.0
        })
        .to_string()
}

pub fn star_two (input: String) -> String {
    let mut id_instances: HashMap<u32, usize> = HashMap::new();

    input.lines()
        .into_iter()
        .enumerate()
        .for_each(| (line_idx, line) | {
            let line_num = line_idx + 1;
            let id = match line.parse::<u32>() {
                Ok(parsed) => parsed,
                Err(err) => panic!("Parsing error for line {line_num} value '{line}': {err}"),
            };

            let prev_count = match id_instances.get(&id) {
                Some(count) => *count,
                None => 0,
            };

            id_instances.insert(id, prev_count + 1);
        });

    let mut id_entries = id_instances.into_iter().collect::<Vec<(u32, usize)>>();
    id_entries.sort_by(| a, b| a.1.cmp(&b.1));

    id_entries[..(usize::min(id_entries.len(), 3))]
        .iter().fold(1, | acc, cur | {
            acc * cur.0
        })
        .to_string()
}

