const INPUT: &str = include_str!("../input.txt");

fn part1(_input: &str) -> i64 {
    0
}

fn part2(_input: &str) -> i64 {
    0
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
    const WANT_PART1: i64 = 0;
    const WANT_PART2: i64 = 0;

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
