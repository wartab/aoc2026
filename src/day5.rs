use std::assert_matches;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;

#[derive(Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, old_value: u32) -> u32 {
        let new_value = match self {
            Button::Append(a) => {
                match a {
                    0..10 => old_value * 10 + a,
                    10..100 => old_value * 100 + a,
                    100..1000 => old_value * 1000 + a,
                    1000..10000 => old_value * 10000 + a,
                    10000..100000 => old_value * 100000 + a,
                    100000..1000000 => old_value * 1000000 + a,
                    1000000..10000000 => old_value * 10000000 + a,
                    10000000..100000000 => old_value * 100000000 + a,
                    100000000..1000000000 => old_value * 1000000000 + a,
                    1000000000.. => unreachable!(),
                }
            },
            Button::Multiply(a) => old_value * a,
            Button::Divide(a) => old_value / a,
            Button::Replace(a, b) => {
                let new_representation = old_value.to_string().replace(&a.to_string(), &b.to_string());
                u32::from_str_radix(&new_representation, 10).unwrap()
            }
            Button::Octal => {
                let old_representation = format!("{old_value:o}");
                u32::from_str_radix(&old_representation, 10).unwrap()
            }
            Button::Backspace => old_value / 10,
        };

        if new_value > 9999 {
            old_value
        } else {
            new_value
        }
    }
}

#[derive(Debug)]
enum ParseState {
    Waiting,
    Bracket,
    AppendOrReplace(u32),
    Replace(u32, u32),
    Multiply(u32),
    Divide(u32),
    Octal,
    Backspace,
}

impl ParseState {
    fn digit_parsed(&mut self, char: u8) {
        match self {
            ParseState::Waiting |
            ParseState::Bracket |
            ParseState::Octal |
            ParseState::Backspace => unreachable!(),
            ParseState::AppendOrReplace(a) |
            ParseState::Replace(_, a) |
            ParseState::Multiply(a) |
            ParseState::Divide(a) => {
                *a *= 10;
                *a += (char - b'0') as u32;
            }
        }
    }
}

fn parse_button_list(bytes: &[u8]) -> Vec<Button> {
    let mut buttons = Vec::new();
    let mut idx = 0;

    let mut state = ParseState::Waiting;

    while idx < bytes.len() {
        let byte = bytes[idx];

        match (byte, &state) {
            (b' ', _) => {},
            (b'[', ParseState::Waiting) => {
                state = ParseState::Bracket;
            },
            (b'0'..=b'9', ParseState::Bracket) => {
                state = ParseState::AppendOrReplace((byte - b'0') as u32);
            },
            (
                b'0'..=b'9',
                ParseState::AppendOrReplace(_) |
                    ParseState::Replace(_, _) |
                    ParseState::Multiply(_) |
                    ParseState::Divide(_)
            ) => {
                state.digit_parsed(byte);
            },
            (b'*', ParseState::Bracket) => {
                state = ParseState::Multiply(0);
            },
            (b'/', ParseState::Bracket) => {
                state = ParseState::Divide(0);
            },
            (b'o', ParseState::Bracket) => {
                state = ParseState::Octal;
                idx += 2;
            },
            (b'b', ParseState::Bracket) => {
                state = ParseState::Backspace;
                idx += 3;
            },
            (b'-', ParseState::AppendOrReplace(value)) => {
                state = ParseState::Replace(*value, 0);
                idx += 1;
            }
            (b']', _) => {
                let button = match state {
                    ParseState::Bracket | ParseState::Waiting => unreachable!(),
                    ParseState::AppendOrReplace(value) => Button::Append(value),
                    ParseState::Replace(a, b) => Button::Replace(a, b),
                    ParseState::Multiply(value) => Button::Multiply(value),
                    ParseState::Divide(value) => Button::Divide(value),
                    ParseState::Octal => Button::Octal,
                    ParseState::Backspace => Button::Backspace,
                };

                buttons.push(button);
                state = ParseState::Waiting;
            },
            _ => unreachable!(),
        }

        idx += 1;
    }

    buttons
}


fn day5_part1(bytes: &[u8]) -> u32 {
    let buttons = parse_button_list(bytes);

    let mut obtained_numbers = HashSet::new();

    for button in &buttons {
        obtained_numbers.insert(button.press(0));
    }

    for obtained_number in obtained_numbers.clone() {
        for button in &buttons {
            obtained_numbers.insert(button.press(obtained_number));
        }
    }

    for obtained_number in obtained_numbers.clone() {
        for button in &buttons {
            obtained_numbers.insert(button.press(obtained_number));
        }
    }

    obtained_numbers.iter().sum()
}

fn day5_part2(bytes: &[u8]) -> u32 {
    let buttons = parse_button_list(bytes);

    let mut obtained_numbers = HashSet::new();
    let mut numbers_to_test = vec![0];

    while let Some(number) = numbers_to_test.pop() {
        for button in &buttons {
            let result = button.press(number);

            if obtained_numbers.insert(result) {
                numbers_to_test.push(result);
            }
        }
    }

    obtained_numbers.iter().sum()
}

#[test]
fn test_parse() {
    let button_list = parse_button_list(b"[69] [*69] [/2] [1->69] [oct] [bksp]");

    assert_eq!(button_list.len(), 6);
    assert_matches!(button_list[0], Button::Append(69));
    assert_matches!(button_list[1], Button::Multiply(69));
    assert_matches!(button_list[2], Button::Divide(2));
    assert_matches!(button_list[3], Button::Replace(1, 69));
    assert_matches!(button_list[4], Button::Octal);
    assert_matches!(button_list[5], Button::Backspace);

    println!("{button_list:?}")
}

#[test]
fn test_buttons() {
    assert_eq!(Button::Append(1).press(0), 1);
    assert_eq!(Button::Append(69).press(1), 169);
    assert_eq!(Button::Multiply(3).press(23), 69);
    assert_eq!(Button::Divide(2).press(138), 69);
    assert_eq!(Button::Replace(69, 420).press(1698), 14208);
    assert_eq!(Button::Octal.press(173), 255);
    assert_eq!(Button::Backspace.press(169), 16);
}

#[test]
fn test_day5_part1() {
    println!("{}", day5_part1(include_bytes!("../data/day5/example.txt")));
    println!("{}", day5_part1(include_bytes!("../data/day5/in.txt")));
}

#[test]
fn test_day5_part2() {
    println!("{}", day5_part2(include_bytes!("../data/day5/example.txt")));
    println!("{}", day5_part2(include_bytes!("../data/day5/in.txt")));
}