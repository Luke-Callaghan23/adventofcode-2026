use structopt::lazy_static::lazy_static; // 1.3.0
use regex::{Captures, Regex};
use tokio::task::JoinSet; // 1.1.5
use std::{collections::{HashMap, HashSet}, str::FromStr, sync::Arc};


// acc = (?P<first_term>(acc|-?\d+)) (?P<operator>[+-]) (?P<second_term>(acc|-?\d+))(?P<control> if (?P<control_first_term>(acc|-?\d+)) (?P<control_operator>[<>]) (?P<control_second_term>(acc|-?\d+)))?


lazy_static! {
    static ref RE: Regex = Regex::new(r"acc = (?P<first_term>(acc|-?\d+)) (?P<operator>[+-]) (?P<second_term>(acc|-?\d+))(?P<control> if (?P<control_first_term>(acc|-?\d+)) (?P<control_operator>[<>]) (?P<control_second_term>(acc|-?\d+)))?").unwrap();
}

#[derive(Debug, Clone)]
enum Term {
    Acc,
    Constant(i64)
}

impl Term {
    fn from_capture (term: &str) -> Self {
        if term == "acc" {
            Term::Acc
        }
        else {
            Term::Constant(i64::from_str(term).unwrap())
        }
    }

    fn get_term (&self, acc: i64) -> i64 {
        match self {
            Term::Acc => acc,
            Term::Constant(constant) => *constant,
        }
    }
}

#[derive(Debug, Clone)]
enum Action {
    Plus(Term, Term),
    Minus(Term, Term),
}

impl Action {
    fn from_captures (first_term: &str, operator: &str, second_term: &str) -> Self {
        let t1 = Term::from_capture(first_term);
        let t2 = Term::from_capture(second_term);
        
        if operator == "+" {
            Action::Plus(t1, t2)
        }
        else {
            Action::Minus(t1, t2)
        }
    }

    fn execute (&self, acc: i64) -> i64 {
        match self {
            Action::Plus(term, term1) => term.get_term(acc) + term1.get_term(acc),
            Action::Minus(term, term1) => term.get_term(acc) - term1.get_term(acc),
        }
    }

    fn execute_reverse (&self, acc: i64) -> i64 {
        match self {
            Action::Plus(first_term, second_term) => match (first_term, second_term) {
                (Term::Acc, Term::Constant(x)) | (Term::Constant(x), Term::Acc) => acc - x,
                _ => panic!("Unreachable"),
            },
            Action::Minus(first_term, second_term) => match (first_term, second_term) {
                (Term::Acc, Term::Constant(x)) => acc + x,
                (Term::Constant(x), Term::Acc) => x - acc,
                _ => panic!("Unreachable"),
            },
        }
    }
}


#[derive(Debug, Clone)]
enum Condition {
    LessThan(Term, Term),
    GreaterThan(Term, Term),
}

impl Condition {
    fn from_captures (first_term: &str, operator: &str, second_term: &str) -> Self {
        let t1 = Term::from_capture(first_term);
        let t2 = Term::from_capture(second_term);
        
        if operator == "<" {
            Condition::LessThan(t1, t2)
        }
        else {
            Condition::GreaterThan(t1, t2)
        }
    }

    fn test (&self, acc: i64) -> bool {
        match self {
            Condition::LessThan(term, term1) => term.get_term(acc) < term1.get_term(acc),
            Condition::GreaterThan(term, term1) => term.get_term(acc) > term1.get_term(acc),
        }
    }
}

#[derive(Debug, Clone)]
enum Instruction {
    Statement(Action),
    Control(Action, Condition)
}

impl Instruction {
    fn execute (&self, acc: i64) -> i64 {
        match self {
            Instruction::Statement(action) => action.execute(acc),
            Instruction::Control(action, condition) => if condition.test(acc) {
                action.execute(acc)
            } else {
                acc
            },
        }
    }

    
    // Need to work backwards somehow
    // Conditions lead to different branches
    //      one where it did happen
    //      one where it didn't happen
    // the world where it DID happen can't happen if, after the operation, acc DOES NOT meet the condition criteria
    // the world where it DID NOT happen can't happen if THE CURRENT ACC  acc DOES meet the condition criteria

    fn execute_reverse (&self, acc: i64) -> (Option<i64>, Option<i64>) {
        match self {
            Instruction::Statement(action) => (Some(action.execute_reverse(acc)), None),
            Instruction::Control(action, condition) => {
                
                // Conditions lead to different branches
                //      one where it did happen
                //      one where it didn't happen
                // the world where it DID happen can't happen if, after the operation, acc DOES NOT meet the condition criteria
                let first_world = action.execute_reverse(acc);
                let first_world = if condition.test(first_world) {
                    Some(first_world)
                }
                else {
                    None
                };
                
                let second_world = if !condition.test(acc) {
                    // the world where it DID NOT happen can't happen if THE CURRENT ACC  acc DOES meet the condition criteria
                    Some(acc)
                }
                else {
                    None
                };

                (first_world, second_world)
            },
        }
    }
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let capture = RE.captures(s);
        if capture.is_none() {
            return Err(
                format!("failed to parse line text using regex '{s}'")
            );
        }

        let capture = capture.unwrap();
        let first_term = capture.name("first_term").unwrap().as_str();
        let operator = capture.name("operator").unwrap().as_str();
        let second_term = capture.name("second_term").unwrap().as_str();
        
        let action = Action::from_captures(first_term, operator, second_term);
        if capture.name("control").is_some() {
            let first_term = capture.name("control_first_term").unwrap().as_str();
            let operator = capture.name("control_operator").unwrap().as_str();
            let second_term = capture.name("control_second_term").unwrap().as_str();

            let condition = Condition::from_captures(first_term, operator, second_term);
            Ok(Instruction::Control(action, condition))
        }
        else {
            Ok(Instruction::Statement(action))
        }
    }
}

pub fn star_one (input: String) -> String {

    let item_num = 2026;

    let instructions: Vec<Instruction> = input.lines().into_iter().map(| line | {
        let instr = Instruction::from_str(line).unwrap();
        println!("{instr:?}");
        instr
    }).collect();

    instructions.into_iter().fold(item_num, | acc, cur | {
        cur.execute(acc)
    }).to_string()
}


async fn reverse_world (instruction: Arc<Instruction>, acc: i64) -> (Option<i64>, Option<i64>) {
    instruction.execute_reverse(acc)
}

#[tokio::main]
pub async fn star_two (input: String) -> String {
    // Need to work backwards somehow
    // Conditions lead to different branches
    //      one where it did happen
    //      one where it didn't happen
    // the world where it DID happen can't happen if, after the operation, acc DOES NOT meet the condition criteria
    // the world where it DID NOT happen can't happen if, after the operation, acc DOES meet the condition criteria
    
    let mut worlds: HashSet<i64> = HashSet::new();
    worlds.insert(2026);

    let instructions: Vec<Arc<Instruction>> = input.lines().into_iter().map(| line | {
        let instr = Instruction::from_str(line).unwrap();
        println!("{instr:?}");
        Arc::new(instr)
    }).collect();

    for instruction in instructions.iter().rev() {

        println!("{instruction:?} ({})", worlds.len());

        let mut pool = JoinSet::new();

        let mut new_world_order: HashSet<i64> = HashSet::new();
        for world in &worlds {
            pool.spawn(reverse_world(instruction.clone(), *world));
        }

        // Results arrive in completion order, not spawn order
        while let Some(res) = pool.join_next().await {
            if let Ok((first_world, second_world)) = res {
                if let Some(fw) = first_world {
                    new_world_order.insert(fw);
                }
                if let Some(sw) = second_world {
                    new_world_order.insert(sw);
                }
            }
        }

        // println!("{}", worlds.len());

        // worlds = worlds.iter().filter(| i | !remove_worlds.contains(i)).map(|i| *i).collect();
        // worlds = worlds.union(&new_world_order).map(|i| *i).collect();
        worlds = new_world_order;
    }

    // println!("{worlds:?}");

    // let valid_worlds: Vec<i64> = worlds.into_iter().filter(| world | {
    //     let res = instructions.iter().fold(*world, | acc, cur | {
    //         cur.execute(acc)
    //     });

    //     res == 2026
    // }).collect();
    
    let valid_worlds = worlds;
    valid_worlds.len().to_string()
}

