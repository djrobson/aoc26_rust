use std::panic::Location;

advent_of_code::solution!(2);

fn loc_from_char(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected char"),
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut distance_traveled: usize = 0;
    let mut location: usize = 0;

    for c in input.chars() {
        let next = loc_from_char(c);
        if next <= location {
            distance_traveled += (next + 6) - location;
        } else {
            distance_traveled += next - location;
        }
        location = next;
    }
    Some(distance_traveled)
}

pub fn part_two(input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
