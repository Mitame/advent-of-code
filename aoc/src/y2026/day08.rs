use std::{
    io::{BufRead, BufReader, Read},
    range::Range,
};

use crate::Aoc;

fn parse(buf: &mut dyn Read) -> Option<(String, usize, usize)> {
    // Seed: abcde
    // Password start: 60
    // Password length: 8
    let buf_read = BufReader::new(buf);
    let mut lines = buf_read.lines();
    let seed: String = lines.next()?.ok()?.strip_prefix("Seed: ")?.parse().ok()?;
    let password_start: usize = lines
        .next()?
        .ok()?
        .strip_prefix("Password start: ")?
        .parse()
        .ok()?;
    let password_length: usize = lines
        .next()?
        .ok()?
        .strip_prefix("Password length: ")?
        .parse()
        .ok()?;

    Some((seed, password_start, password_length))
}

fn extend_password(password: &str, round: usize) -> String {
    password
        .chars()
        .chain(password[round..(2 * round + 1)].chars().rev())
        .collect()
}

fn extend_password_to_length(password: &str, length: usize) -> String {
    let mut password = password.to_string();
    let mut round = 0;
    while password.len() < (length) {
        password = extend_password(&password, round);
        round += 1;
    }

    password
}

fn part1(buf: &mut dyn Read) {
    let (seed, start, length) = parse(buf).unwrap();
    let password = extend_password_to_length(&seed, start + length);

    let final_password = &password[(start - 1)..(start + length - 1)];
    println!("Part 1: {}", final_password);
}

fn part2(buf: &mut dyn Read) {
    let (seed, start, length) = parse(buf).unwrap();
    let start = start + 100_000_000_000_000;
    // The plan: work backwards to find build only the part of the string we need to determine the final password
    let password = build_password(&seed, start - 1, length);

    println!("Part 2: {}", password);
}

fn position_to_iteration(seed_len: usize, position: usize) -> usize {
    // pass_len = seed + sum(i + 1 for i in range(iterations))
    // pass_len = seed + iterations*(iterations + 1) / 2
    // 1/2 iterations^2 + 1/2 iterations + seed - pass_len = 0
    // -b +/- sqrt(b^2 - 4ac)/2a
    // iterations = (1/2 +/- sqrt((1/2)^2 - 4 * 1/2 * (seed - pass_len)) / 2 * 1/2
    // iterations = 1/2 +/- sqrt(1/4 - 2 * (seed - pass_len))
    if position < seed_len {
        // Sorta wrong but it works well enough
        return 0;
    }

    let iter_count = -0.5 + (0.25f64 - 2.0 * (seed_len as f64 - position as f64)).sqrt();
    iter_count.floor() as usize
}

fn iteration_to_range_covered(seed_len: usize, iteration: usize) -> Range<usize> {
    let start = seed_len + iteration * (iteration + 1) / 2;
    let len = iteration + 1;
    (start..(start + len)).into()
}

fn iteration_to_range_required(_seed_len: usize, iteration: usize) -> Range<usize> {
    // This seems wrong because seed_len is unused, but is correct in some weird way
    ((iteration)..(2 * iteration + 1)).into()
}

fn range_to_iterations(seed_len: usize, range: Range<usize>) -> Vec<usize> {
    let iter_start = position_to_iteration(seed_len, range.start);
    let iter_end = position_to_iteration(seed_len, range.end);
    (iter_start..(iter_end + 1)).collect()
}

fn build_password(seed: &str, password_start: usize, password_len: usize) -> String {
    // dbg!(password_start, password_len);
    let target_range: Range<_> = (password_start..(password_start + password_len)).into();
    if target_range.start < seed.len() && target_range.end <= seed.len() {
        return seed[target_range.start..target_range.end].to_string();
    } else if target_range.start < seed.len() {
        return [
            &seed[target_range.start..],
            &build_password(seed, seed.len(), target_range.end - seed.len()),
        ]
        .into_iter()
        .collect();
    }
    let iterations = range_to_iterations(seed.len(), target_range);

    let password_area: String = iterations
        .iter()
        .map(|i| {
            let required_range = iteration_to_range_required(seed.len(), *i);
            // dbg!(required_range);
            build_password(seed, required_range.start, required_range.into_iter().len())
                .chars()
                .rev()
                .collect::<String>()
        })
        .collect();

    let password_area_start =
        iteration_to_range_covered(seed.len(), *iterations.first().unwrap()).start;
    let start_index = password_start - password_area_start;
    let password = &password_area[start_index..(start_index + password_len)];
    password.to_string()
}

inventory::submit!(Aoc::new(2026, 8, part1, part2,));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_position_to_iter_count() {
        assert_eq!(position_to_iteration(8, 8), 0);
        assert_eq!(position_to_iteration(8, 9), 1);
        assert_eq!(position_to_iteration(8, 10), 1);
        assert_eq!(position_to_iteration(8, 11), 2);
        assert_eq!(position_to_iteration(8, 12), 2);
        assert_eq!(position_to_iteration(8, 13), 2);
        assert_eq!(position_to_iteration(8, 14), 3);
        assert_eq!(position_to_iteration(8, 1679), 57);
    }

    #[test]
    fn test_iteration_to_range_required() {
        assert_eq!(iteration_to_range_required(8, 0), (0..1).into());
        assert_eq!(iteration_to_range_required(8, 1), (1..3).into());
        assert_eq!(iteration_to_range_required(8, 2), (2..5).into());
        assert_eq!(iteration_to_range_required(8, 3), (3..7).into());
        assert_eq!(iteration_to_range_required(8, 4), (4..9).into());
        assert_eq!(iteration_to_range_required(8, 5), (5..11).into());
    }

    #[test]
    fn test_iteration_to_range_covered() {
        assert_eq!(iteration_to_range_covered(8, 0), (8..9).into());
        assert_eq!(iteration_to_range_covered(8, 1), (9..11).into());
        assert_eq!(iteration_to_range_covered(8, 2), (11..14).into());
        assert_eq!(iteration_to_range_covered(8, 3), (14..18).into());
        assert_eq!(iteration_to_range_covered(8, 4), (18..23).into());
        assert_eq!(iteration_to_range_covered(8, 5), (23..29).into());
        assert_eq!(iteration_to_range_covered(8, 6), (29..36).into());
        assert_eq!(iteration_to_range_covered(8, 56), (1604..1661).into());
        assert_eq!(iteration_to_range_covered(8, 57), (1661..1719).into());
    }

    #[test]
    fn test_range_to_iterations() {
        assert_eq!(range_to_iterations(8, (0..8).into()), vec![0]);
        assert_eq!(range_to_iterations(8, (8..9).into()), vec![1]);
        assert_eq!(range_to_iterations(8, (9..10).into()), vec![2]);
        assert_eq!(range_to_iterations(8, (9..11).into()), vec![2]);
        assert_eq!(range_to_iterations(8, (9..12).into()), vec![2, 3]);
        assert_eq!(
            range_to_iterations(8, (0..1679).into()),
            (0usize..59).collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_build_password() {
        assert_eq!(&build_password("abcde", 0, 5), "abcde");
        assert_eq!(&build_password("abcde", 0, 6), "abcdea");
        assert_eq!(&build_password("abcde", 0, 8), "abcdeacb");
        assert_eq!(
            &build_password("abcde", 0, 71),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
        assert_eq!(&build_password("abcde", 59, 12), "dceacbedeacc");
        assert_eq!(&build_password("abcde", 59, 8), "dceacbed");
        assert_eq!(&build_password("snfmqphd", 1678, 16), "fhpqmsdhpqnfqmfh");
    }
}
