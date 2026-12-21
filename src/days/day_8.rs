use structopt::lazy_static::lazy_static; // 1.3.0
use regex::{Captures, Regex}; // 1.1.5
use std::{collections::{HashMap, HashSet}, str::FromStr};

lazy_static! {
    static ref RE: Regex = Regex::new(r"Seed: (?P<seed>[^\r\n]+)\r?\nPassword start: (?P<start>\d+)\r?\nPassword length: (?P<length>\d+)").unwrap();
}

pub fn star_one (input: String) -> String {
    let captures = RE.captures(&input[..]);
    if captures.is_none() {
        panic!("Cannot parse input as instructions");
    }

    let captures = captures.unwrap();
    let seed = captures.name("seed").unwrap().as_str();
    let start = captures.name("start").unwrap().as_str();
    let length = captures.name("length").unwrap().as_str();
    
    let start = usize::from_str(start).unwrap();
    let length = usize::from_str(length).unwrap();

    let mut expansion = seed.to_string();
    expansion.reserve(start + length);

    let mut step = 1;
    while expansion.len() < start + length {
        let character_ptr = step - 1;
        let add_len = step;

        let back_str: String = expansion[character_ptr..character_ptr+add_len]
            .chars()
            .rev()
            .collect::<String>();

        expansion.push_str(&back_str);

        step += 1;
    }

    expansion[start-1..start+length-1].to_string()
}

pub fn star_two (input: String) -> String {
    let captures = RE.captures(&input[..]);
    if captures.is_none() {
        panic!("Cannot parse input as instructions");
    }

    let captures = captures.unwrap();
    let seed = captures.name("seed").unwrap().as_str();
    let start = captures.name("start").unwrap().as_str();
    let length = captures.name("length").unwrap().as_str();
    
    let start = usize::from_str(start).unwrap();
    let length = usize::from_str(length).unwrap();

    let mut expansion = seed.to_string();
    expansion.reserve(start + length);

    let mut step = 1;

    let mut actual_start = 100000000000000 + start;

    while expansion.len() < start + length {
        let character_ptr = step - 1;
        let add_len = step;

        let back_str: String = expansion[character_ptr..character_ptr+add_len]
            .chars()
            .rev()
            .collect::<String>();

        expansion.push_str(&back_str);

        step += 1;
    }

    expansion[start-1..start+length-1].to_string()
}

