use std::{collections::HashSet, io::Read};

use crate::Aoc;

#[derive(Debug)]
enum MicrowaveKey {
    // [A]
    Append(u8),
    // [*A]
    Multiply(u8),
    // [/A]
    Divide(u8),
    // [A->B]
    Replace(String, String),
    // [oct]
    Octal,
    // [bksp]
    Backspace,
}

impl MicrowaveKey {
    fn apply(&self, value: u32) -> u32 {
        let new_value = match self {
            MicrowaveKey::Append(op1) => value * 10 + *op1 as u32,
            MicrowaveKey::Multiply(op1) => value * *op1 as u32,
            MicrowaveKey::Divide(op1) => value / *op1 as u32,
            MicrowaveKey::Replace(op1, op2) => {
                let value_str = format!("{}", value);
                value_str.replace(op1, op2).parse().unwrap()
            }
            MicrowaveKey::Octal => format!("{:o}", value).parse().unwrap(),
            MicrowaveKey::Backspace => value / 10,
        };
        if new_value < 10000 {
            new_value
        } else {
            // Return the old value
            value
        }
    }

    fn parse_key(key_str: &str) -> Option<MicrowaveKey> {
        // Remove square brackets
        let key_str = key_str.strip_prefix('[')?.strip_suffix(']')?;

        // Match the contents
        if key_str == "bksp" {
            Some(MicrowaveKey::Backspace)
        } else if key_str == "oct" {
            Some(MicrowaveKey::Octal)
        } else if let Some((op1, op2)) = key_str.split_once("->") {
            Some(MicrowaveKey::Replace(op1.to_string(), op2.to_string()))
        } else if let Some(op1) = key_str.strip_prefix('/') {
            Some(MicrowaveKey::Divide(op1.parse().ok()?))
        } else if let Some(op1) = key_str.strip_prefix('*') {
            Some(MicrowaveKey::Multiply(op1.parse().ok()?))
        } else if let Some(op1) = key_str.parse::<u8>().ok() {
            Some(MicrowaveKey::Append(op1))
        } else {
            None
        }
    }
}

fn parse(buf: &mut dyn Read) -> Vec<MicrowaveKey> {
    let mut text = String::new();
    buf.read_to_string(&mut text).unwrap();

    text.trim()
        .split(' ')
        .map(|key_str| MicrowaveKey::parse_key(key_str).unwrap())
        .collect()
}

fn part1(buf: &mut dyn Read) {
    let keys = parse(buf);

    let mut values: HashSet<u32> = [0].into();
    for _step in 0..3 {
        values = values
            .iter()
            .flat_map(|v| keys.iter().map(|key| key.apply(*v)))
            .collect();
    }

    let result: u32 = values.iter().sum();
    println!("Part 1: {}", result);
}

fn part2(buf: &mut dyn Read) {
    let keys = parse(buf);

    let mut values: HashSet<u32> = [0].into();
    // The implementation is fast enough, so just assume we'll find all numbers after 100 iterations and then brute force it
    // (This could be made more efficient by only processing new values each time instead of all of them, but it runs in 100ms on debug so it's fiiiiine)
    for step in 0..100 {
        dbg!(step, values.len());
        let new_values: HashSet<u32> = values
            .iter()
            .flat_map(|v| keys.iter().map(|key| key.apply(*v)))
            .collect();
        if new_values == values {
            break;
        }
        values = new_values;
    }

    let result: u32 = values.iter().sum();
    println!("Part 2: {}", result);
}

inventory::submit!(Aoc::new(2026, 5, part1, part2,));

#[cfg(test)]
mod tests {
    use crate::y2026::day05::MicrowaveKey;

    #[test]
    fn microwave_key_tests() {
        let append_key = MicrowaveKey::Append(3);
        assert_eq!(append_key.apply(0), 3);
        assert_eq!(append_key.apply(append_key.apply(0)), 33);

        let multiply_key = MicrowaveKey::Multiply(11);
        assert_eq!(multiply_key.apply(0), 0);
        assert_eq!(multiply_key.apply(123), 1353);

        let divide_key = MicrowaveKey::Divide(7);
        assert_eq!(divide_key.apply(118), 16);
        assert_eq!(divide_key.apply(divide_key.apply(118)), 2);

        assert_eq!(
            MicrowaveKey::Replace("1".to_string(), "8".to_string()).apply(101),
            808
        );
        assert_eq!(
            MicrowaveKey::Replace("0".to_string(), "8".to_string()).apply(0),
            8
        );

        assert_eq!(MicrowaveKey::Octal.apply(123), 173);
        assert_eq!(
            MicrowaveKey::Octal.apply(MicrowaveKey::Octal.apply(123)),
            255
        );

        assert_eq!(MicrowaveKey::Backspace.apply(26), 2);
        assert_eq!(
            MicrowaveKey::Backspace.apply(MicrowaveKey::Backspace.apply(26)),
            0
        );
    }
}
