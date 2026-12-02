use std::collections::HashMap;

const INPUT: &str = include_str!("../input.txt");

const PATTERN: &str = "roygbv";

fn calculate_distance(
    indexes: &HashMap<char, i64>,
    current_waypoint: &char,
    target_waypoint: &char,
) -> i64 {
    let pattern_length = indexes.len() as i64;
    let current_index = indexes[current_waypoint];
    let target_index = indexes[target_waypoint];

    if target_index < current_index {
        return target_index + pattern_length - current_index;
    } else if target_index > current_index {
        return target_index - current_index;
    } else {
        return pattern_length;
    }
}

fn part1(input: &str) -> i64 {
    let indexes: HashMap<char, i64> = PATTERN
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i as i64))
        .collect();

    let mut current_waypoint = 'r';
    let mut distance_traveled = 0;
    for target_waypoint in input.chars() {
        distance_traveled += calculate_distance(&indexes, &current_waypoint, &target_waypoint);
        current_waypoint = target_waypoint;
    }

    distance_traveled
}

fn part2(input: &str) -> i64 {
    let indexes: HashMap<char, i64> = PATTERN
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i as i64))
        .collect();

    let mut leftover = input.len();
    let mut instructions: HashMap<char, i64> = HashMap::new();
    for waypoint in input.chars() {
        *instructions.entry(waypoint).or_insert(0) += 1;
    }

    let mut current_waypoint = 'r';
    let mut distance_traveled = 0;

    while leftover > 0 {
        let mut longest_distance = 0;
        let mut target_waypoint = current_waypoint;
        for potential_waypoint in PATTERN.chars() {
            match instructions.get(&potential_waypoint) {
                Some(count) => {
                    if count.is_positive() {
                        let distance =
                            calculate_distance(&indexes, &current_waypoint, &potential_waypoint);

                        if distance > longest_distance {
                            target_waypoint = potential_waypoint;
                            longest_distance = distance;
                        }
                    }
                }
                None => {}
            }
        }

        leftover -= 1;
        *instructions.entry(target_waypoint).or_insert(0) -= 1;
        current_waypoint = target_waypoint;
        distance_traveled += longest_distance;
    }

    distance_traveled
}

fn main() {
    let input = INPUT.trim_end_matches('\n');
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected answers for the example input.
    const WANT_PART1: i64 = 16;
    const WANT_PART2: i64 = 25;

    #[test]
    fn test_part1() {
        if let Some(example) = read_example(&["example.txt"]) {
            assert_eq!(part1(&example), WANT_PART1);
        }
    }

    #[test]
    fn test_part2() {
        // Part 2 sometimes has its own example: put it in example2.txt.
        if let Some(example) = read_example(&["example2.txt", "example.txt"]) {
            assert_eq!(part2(&example), WANT_PART2);
        }
    }

    /// Returns the first of the named files that exists and isn't empty.
    fn read_example(names: &[&str]) -> Option<String> {
        for name in names {
            match std::fs::read_to_string(name) {
                Ok(s) if !s.trim_end_matches('\n').is_empty() => {
                    return Some(s.trim_end_matches('\n').to_string());
                }
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => panic!("{name}: {e}"),
            }
        }
        println!("no example yet: paste it into {}", names[names.len() - 1]);
        None
    }
}
