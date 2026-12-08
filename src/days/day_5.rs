use std::{collections::HashSet, num::ParseIntError, str::FromStr};

#[allow(non_snake_case)]
enum Button {
    Append { A: usize },
    Mult { A: usize },
    Div { A: usize },
    Swap { A: usize, B: usize },
    Octal,
    Backspace
}

impl Button {
    fn press (&self, value: usize) -> Result<usize, ParseIntError> {
        match self {
            Button::Append { A } => return Ok(value * 10 + A),
            Button::Mult { A } => return Ok(value * A),
            Button::Div { A } => return Ok(value / A),
            Button::Octal => return usize::from_str(&format!("{value:o}")[..]),
            _ => {
                let as_string = value.to_string();
                if let Button::Swap { A, B } = self {
                    return usize::from_str(&as_string.replace(
                        &A.to_string()[..], 
                        &B.to_string()
                    )[..]);
                }
                else if let Button::Backspace = self {
                    return usize::from_str(&as_string[..&as_string.len()-1])
                }
                else {
                    panic!("Unreachable")
                }
            }
        }
    }

    fn press_tuah (&self, value: usize) -> Result<usize, ParseIntError> {
        let press_res = self.press(value);
        if let Ok(press) = press_res {
            if press >= 10000 {
                return Ok(value);
            }
            else {
                return press_res;
            }
        }
        else {
            return press_res;
        }
    }
}


#[derive(Debug, PartialEq, Eq)]
enum ParseButtonError {
    MissingOpenSquare,
    MissingCloseSquare,
    InvalidOption,
    InvalidNumber(String)
}

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {

        let button_text = s.chars().collect::<Vec<char>>();
        if button_text[0] != '[' {
            return Result::Err(ParseButtonError::MissingOpenSquare);
        }

        if button_text[button_text.len() - 1] != ']' {
            return Result::Err(ParseButtonError::MissingCloseSquare);
        }

        let content = &button_text[1..button_text.len()-1];
        let as_string = content.iter().collect::<String>();

        let first_char = content[0];
        if first_char.is_numeric() {

            let swap_parts = as_string.split("->").collect::<Vec<&str>>();
            if swap_parts.len() == 2 {

                let from = if let Ok(num) = usize::from_str(swap_parts[0]) {
                    Some(num)
                }
                else {
                    None
                };

                if from.is_none() {
                    return Err(ParseButtonError::InvalidNumber(swap_parts[0].to_string()));
                }

                let to = if let Ok(num) = usize::from_str(swap_parts[1]) {
                    Some(num)
                }
                else {
                    None
                };

                if to.is_none() {
                    return Err(ParseButtonError::InvalidNumber(swap_parts[1].to_string()));
                }

                return Ok(Button::Swap { A: from.unwrap(), B: to.unwrap() });

            }
            else if swap_parts.len() == 1 {
                if let Ok(num) = usize::from_str(&as_string[..]) {
                    return Ok(Button::Append { A: num });
                }
                else {
                    return Err(ParseButtonError::InvalidNumber(as_string));
                }
            }
            else {
                return Err(ParseButtonError::InvalidNumber(as_string))
            }
        }
        else if first_char == '*' || first_char == '/' {
            if let Ok(num) = usize::from_str(&as_string[1..]) {
                if first_char == '*' {
                    return Ok(Button::Mult { A: num })
                }
                else {
                    return Ok(Button::Div { A: num });
                }
            }
            else {
                return Err(ParseButtonError::InvalidNumber(as_string));
            }
        }   
        else {
            if as_string == "oct" {
                return Ok(Button::Octal);
            }
            else if as_string == "bksp" {
                return Ok(Button::Backspace);
            }
            else {
                return Result::Err(ParseButtonError::InvalidOption);
            }
        }
    }
}

pub fn star_one (input: String) -> String {
    
    let buttons: Vec<Button> = input.split(" ")
        .map(| button_text | {
            let button = Button::from_str(button_text);
            if let Err(parse_error) = button {
                match parse_error {
                    ParseButtonError::MissingOpenSquare => panic!("An error ocurred while parsing button text '{button_text}': Missing open square bracket"),
                    ParseButtonError::MissingCloseSquare => panic!("An error ocurred while parsing button text '{button_text}': Missing close square bracket"),
                    ParseButtonError::InvalidOption => panic!("An error ocurred while parsing button text '{button_text}': Invalid button option"),
                    ParseButtonError::InvalidNumber(invalid) => panic!("An error ocurred while parsing button text '{button_text}': Invalid number '{invalid}'"),
                }
            };
            
            button.unwrap()
        })
        .collect();
        

    let mut final_readouts: HashSet<usize> = HashSet::new();

    
    // Dumb-dumb brute force for the first star :)
    for presses in 1..=3 {
        
        for b1 in &buttons {

            let b1_readout = b1.press(0);
            if let Err(_) = b1_readout {
                continue;
            }

            let b1_readout = b1_readout.unwrap();

            if presses > 1 {
                for b2 in &buttons {

                    let b2_readout = b2.press(b1_readout);
                    if let Err(_) = b2_readout {
                        continue;
                    }

                    let b2_readout = b2_readout.unwrap();

                    if presses > 2 {
                        for b3 in &buttons {

                            let b3_readout = b3.press(b2_readout);
                            if let Ok(b3_readout) = b3_readout {
                                final_readouts.insert(b3_readout);
                            }
                        }
                    }
                    else {
                        final_readouts.insert(b2_readout);
                    }
                }
            }
            else {
                final_readouts.insert(b1_readout);
            }
        }
    }


    final_readouts.into_iter().fold(0usize, | acc, cur | acc + cur).to_string()

}


pub fn star_two (input: String) -> String {
    
    let buttons: Vec<Button> = input.split(" ")
        .map(| button_text | {
            let button = Button::from_str(button_text);
            if let Err(parse_error) = button {
                match parse_error {
                    ParseButtonError::MissingOpenSquare => panic!("An error ocurred while parsing button text '{button_text}': Missing open square bracket"),
                    ParseButtonError::MissingCloseSquare => panic!("An error ocurred while parsing button text '{button_text}': Missing close square bracket"),
                    ParseButtonError::InvalidOption => panic!("An error ocurred while parsing button text '{button_text}': Invalid button option"),
                    ParseButtonError::InvalidNumber(invalid) => panic!("An error ocurred while parsing button text '{button_text}': Invalid number '{invalid}'"),
                }
            };
            
            button.unwrap()
        })
        .collect();
        

    let mut readouts: HashSet<usize> = HashSet::new();
    readouts.insert(0);
    
    loop {
        let mut changed = false;

        let mut new_readouts: HashSet<usize> = HashSet::new();

        for readout in &readouts {
            for button in &buttons {
                if let Ok(new_readout) = button.press_tuah(*readout) {

                    if !readouts.contains(&new_readout) {
                        changed = true;
                        new_readouts.insert(new_readout);
                    }

                }
            }
        }

        for new_readout in new_readouts {
            readouts.insert(new_readout);
        }

        if !changed {
            break;
        }
    }

    readouts.into_iter().fold(0usize, | acc, cur | acc + cur).to_string()
}

