use std::io::{BufRead, BufReader, Read};

use crate::Aoc;

#[derive(Debug, Copy, Clone, PartialEq)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl Instruction {
    fn combine(&self, other: &Instruction) -> Option<Instruction> {
        // If either is the instructions is any, then return the other one which may or may not be fixed
        if *self == Instruction::Any {
            return Some(*other);
        }
        if *other == Instruction::Any {
            return Some(*self);
        }
        // If they're the same, then return one of them
        if self == other {
            return Some(*self);
        }
        // Otherwise, no possible instruction is valid.
        return None;
    }

    fn from_color(code_colour: char) -> Option<Instruction> {
        match code_colour {
            'r' => Some(Instruction::Red),
            'o' => Some(Instruction::Orange),
            'y' => Some(Instruction::Yellow),
            'g' => Some(Instruction::Green),
            'b' => Some(Instruction::Blue),
            'v' => Some(Instruction::Violet),
            '?' => Some(Instruction::Any),
            _ => None,
        }
    }
}

fn parse(buf: &mut dyn Read) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let buf_read = BufReader::new(buf);
    Ok(buf_read.lines().map_while(|line| line.ok()).collect())
}

fn find_shortest_instruction(code: &str) -> Vec<Instruction> {
    // Convert code to instructions required
    let required_codes: Option<Vec<Instruction>> = code
        .chars()
        .map(|color| Instruction::from_color(color))
        .collect();
    let required_codes = required_codes.unwrap();

    for code_length in 1..required_codes.len() {
        let instruction_chunks = required_codes.chunks(code_length);
        let instruction_overlap =
            instruction_chunks.fold(vec![Some(Instruction::Any); code_length], |acc, next| {
                acc.into_iter()
                    .enumerate()
                    .map(|(i, required_instruction_a)| {
                        let required_instruction_b = next.get(i).unwrap_or(&Instruction::Any);
                        required_instruction_a?.combine(required_instruction_b)
                    })
                    .collect()
            });
        let is_valid_instruction_set = instruction_overlap.iter().all(|v| v.is_some());
        if is_valid_instruction_set {
            let valid_instruction: Option<Vec<Instruction>> = instruction_overlap
                .into_iter()
                .map(|instruction| {
                    if instruction == Some(Instruction::Any) {
                        Some(Instruction::Red)
                    } else {
                        instruction
                    }
                })
                .collect();
            return valid_instruction.unwrap();
        }
    }

    required_codes
}

fn part1(buf: &mut dyn Read) {
    let barcodes = parse(buf).unwrap();
    let mut result = 0;
    for code in barcodes {
        let shortest_instruction = find_shortest_instruction(&code);
        dbg!(&code, &shortest_instruction);
        result += shortest_instruction.len();
    }

    println!("Part 1: {}", result);
}

fn part2(buf: &mut dyn Read) {
    let barcodes = parse(buf).unwrap();
    let barcode: String = barcodes.into_iter().collect();
    let shortest_instruction = find_shortest_instruction(&barcode);

    println!("Part 2: {}", shortest_instruction.len());
}

inventory::submit!(Aoc::new(2026, 4, part1, part2,));
