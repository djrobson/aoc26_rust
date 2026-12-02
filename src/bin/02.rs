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
    let mut distance_traveled: usize = 0;
    let mut location: usize = 0;

    let mut counts : Vec<usize> = vec![0,0,0,0,0,0];

    for c in input.chars() {
        counts[loc_from_char(c)] += 1;
    }
    
    let mut data_left =  input.len() > 1;

    while data_left {
        //println!("{:?}", counts);
        if counts[location] > 0 {
            distance_traveled += counts[location] * 6;
            counts[location] = 0;
        }
        let mut next: usize;
        for scan in 1..=5 {
            if scan > location {
                next = (location + 6) - scan;
            } else {
                next = location - scan;
            }

            if counts[next] > 0 {
                distance_traveled += 6-scan;
                counts[next] -= 1;
                location = next;
                break;
            }
        }
        data_left = counts.iter().max()? > &0;
    }

    Some(distance_traveled)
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
    fn test_part_two_ex1() {
        let result = part_two("rybryb");
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_ex2() {
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_ex3() {
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
