use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    io::{BufRead, BufReader, Read},
    vec,
};

use crate::Aoc;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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
    let mut potential_instructions: Vec<Vec<Instruction>> = vec![vec![]];

    let mut stages = vec![potential_instructions.len()];

    for (i, colour) in code.chars().enumerate() {
        let instruction_for_color = Instruction::from_color(colour).unwrap();

        // Update all existing instructions
        // There are 2 branches an update can take
        // - if the new instruction can be added to the end of the instruction list and be valid, do that
        // - if the new instruction can be used in the position i mod n, then update the instruction in that position to the stricter of the two
        // In practice, this branches into at most 33 different potential instructions with the challenge input data.
        potential_instructions = potential_instructions
            .into_iter()
            .flat_map(|mut pi| {
                let n = pi.len();
                if n == 0 && i == 0 {
                    return vec![vec![instruction_for_color]];
                }

                let mut new_candidates = vec![];

                // Compare the color with the instruction and update as appropriate
                if i == n {
                    let mut original: Vec<Instruction> = pi.clone();
                    original.push(instruction_for_color);
                    new_candidates.push(original);
                }

                let instruction_slot = pi.get_mut(i % n).unwrap();
                if let Some(valid_instruction) = instruction_slot.combine(&instruction_for_color) {
                    *instruction_slot = valid_instruction;
                    new_candidates.push(pi);
                }

                new_candidates
            })
            .collect();

        stages.push(potential_instructions.len());
    }

    potential_instructions
        .into_iter()
        .filter(|v| v.len() > 0)
        .min_by_key(|v| v.len())
        .unwrap()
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
    // return;
    let barcodes = parse(buf).unwrap();
    let barcode: String = barcodes.into_iter().collect();
    let shortest_instruction = find_shortest_instruction(&barcode);

    println!("Part 2: {}", shortest_instruction.len());
}

inventory::submit!(Aoc::new(2026, 4, part1, part2,));
