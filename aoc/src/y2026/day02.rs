use std::io::Read;

use crate::Aoc;

fn parse(buf: &mut dyn Read) -> Result<String, Box<dyn std::error::Error>> {
    let mut text = String::new();
    buf.read_to_string(&mut text)?;

    Ok(text.trim().to_string())
}

fn part1(buf: &mut dyn Read) {
    let chars: String = parse(buf).unwrap();
    // Include two copies so we can always go right to find one
    let rainbow = "roygbvroygbv";
    // Rainbow length is still 6
    let rainbow_length = 6;
    let mut position = 0;
    let mut steps = 0;
    for next_waypoint in chars.chars() {
        let next_index = rainbow[(position + 1)..].find(next_waypoint).unwrap();
        dbg!(next_waypoint, next_index);
        steps += next_index + 1;
        position = (position + next_index + 1) % rainbow_length;
    }

    println!("Part 1: {}", steps);
}

fn part2(buf: &mut dyn Read) {
    let chars: String = parse(buf).unwrap();
    // Rearranged into the best score order
    let rainbow = "rvbgyo";
    // Technically assumes there are 'r's in the input, but sure why not. Works for me :tm:
    let mut total_steps = 6;
    let mut inter_step_score = 0;
    for waypoint in rainbow.chars() {
        let char_count = chars.chars().filter(|c| *c == waypoint).count();
        dbg!(waypoint, char_count, inter_step_score);
        if char_count == 0 {
            inter_step_score = (inter_step_score + 5) % 6
        } else {
            total_steps += (char_count - 1) * 6 + inter_step_score;
            inter_step_score = 5;
        }
    }
    println!("Part 2: {}", total_steps);
}

inventory::submit!(Aoc::new(2026, 2, part1, part2,));
