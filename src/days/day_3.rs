use std::collections::{HashMap, HashSet};


pub fn star_one (input: String) -> String {

    let map: Vec<Vec<usize>> = input.lines()
        .map(| line | {
            line.chars()
                .enumerate()
                .filter_map(| (idx, chr) | {
                    if chr == '#' {
                        Some(idx)
                    }
                    else {
                        None
                    }
                })
                .collect()
        })
        .collect();

    let lkp_map: HashSet<(usize, usize)> = map.iter()
        .enumerate()
        .map(| (row, line) | {
            line.iter().map(|col| (row, *col)).collect::<Vec<(usize, usize)>>()
        }).flatten()
        .collect();

    let mut squares = 0;
    for (row, line) in map[..map.len()-1].iter().enumerate() {
        if line.len() == 0 {
            continue;
        }

        for (col_idx, col) in line[..line.len()-1].iter().enumerate() {

            let _top_left_corner = (row, col);

            for rightoid in &line[col_idx+1..] {
                let _top_right_corner = (row, *rightoid);

                let down_undah = row + (rightoid - col);

                let bottom_right_corner = (down_undah, *rightoid);
                if !lkp_map.contains(&bottom_right_corner) {
                    continue
                }

                let bottom_left_corner = (down_undah, *col);
                if !lkp_map.contains(&bottom_left_corner) {
                    continue
                }
                
                squares += 1;
            }
        }
    }

    squares.to_string()
}

pub fn star_two (input: String) -> String {
    
    let map: Vec<Vec<usize>> = input.lines()
        .map(| line | {
            line.chars()
                .enumerate()
                .filter_map(| (idx, chr) | {
                    if chr == '#' {
                        Some(idx)
                    }
                    else {
                        None
                    }
                })
                .collect()
        })
        .collect();

    let map: Vec<(usize, usize)> = map.iter()
        .enumerate()
        .map(| (row, line) | {
            line.iter().map(|col| (row, *col)).collect::<Vec<(usize, usize)>>()
        }).flatten()
        .collect();

    let lkp_map: HashMap<(usize, usize), usize> = map.iter()
        .enumerate()
        .map(| (idx, pt) | {
            (*pt, idx)
        }).collect();

    let mut squares = 0;
    for (idx, pt) in map.iter().enumerate() {
        let ( prow, pcol ) = *pt;

        let _top_left_corner = *pt;
        let tlc_idx = lkp_map.get(&pt).unwrap();

        for other in &map[idx+1..] {
            let ( orow, ocol ) = *other;
            if pcol > ocol {
                continue;
            }
            
            let _top_right_corner = *other;
            let trc_idx = lkp_map.get(other).unwrap();
            
            let rdiff = orow as isize - prow as isize;
            let cdiff = ocol as isize - pcol as isize;

            let bottom_right_corner_signed = (orow as isize + cdiff, ocol as isize - rdiff);
            if bottom_right_corner_signed.0 < 0 || bottom_right_corner_signed.1 < 0 {
                continue;
            }

            let bottom_right_corner = (bottom_right_corner_signed.0 as usize, bottom_right_corner_signed.1 as usize);
            let brc_idx = if let Some(brc_idx) = lkp_map.get(&bottom_right_corner) {
                brc_idx
            }
            else {
                continue;
            };

            let bottom_left_corner_signed = (bottom_right_corner_signed.0 - rdiff, bottom_right_corner_signed.1 - cdiff);
            if bottom_left_corner_signed.0 < 0 || bottom_left_corner_signed.1 < 0 {
                continue;
            }

            let bottom_left_corner = (bottom_left_corner_signed.0 as usize, bottom_left_corner_signed.1 as usize);
            let blc_idx = if let Some(blc_idx) = lkp_map.get(&bottom_left_corner) {
                blc_idx
            }
            else {
                continue;
            };

            if brc_idx < blc_idx {
                continue;
            }

            // No points on the square can come before the top right corner of the 
            //      square
            if brc_idx < tlc_idx || blc_idx < tlc_idx || trc_idx < tlc_idx {
                continue;
            }
            squares += 1;
        }
    }

    squares.to_string()
}




/*



    let map: Vec<Vec<usize>> = input.lines()
        .map(| line | {
            line.chars()
                .enumerate()
                .filter_map(| (idx, chr) | {
                    if chr == '#' {
                        Some(idx)
                    }
                    else {
                        None
                    }
                })
                .collect()
        })
        .collect();

    // let lkp_map: HashSet<(usize, usize)> = 
    
    let lkp_map: HashSet<(usize, usize)> = map.iter()
        .enumerate()
        .map(| (row, line) | {
            line.iter().map(|col| (row, *col)).collect::<Vec<(usize, usize)>>()
        }).flatten()
        .collect();

    let mut squares = 0;
    for (row, line) in map[..map.len()-1].iter().enumerate() {
        if line.len() == 0 {
            continue;
        }

        for (col_idx, col) in line[..line.len()-1].iter().enumerate() {

            let _top_left_corner = (row, col);

            for rightoid in &line[col_idx+1..] {
                let _top_right_corner = (row, *rightoid);

                for down_undah in row+1..map.len() {
                    let bottom_right_corner = (down_undah, *rightoid);
                    if !lkp_map.contains(&bottom_right_corner) {
                        continue
                    }
    
                    let bottom_left_corner = (down_undah, *col);
                    if !lkp_map.contains(&bottom_left_corner) {
                        continue
                    }
                    
                    println!("{:?} {:?}", _top_left_corner, _top_right_corner);
                    println!("{:?} {:?}", bottom_left_corner, bottom_right_corner);
                    println!("=====");

                    squares += 1;
                }
            }
        }
    }

    squares.to_string()



*/
