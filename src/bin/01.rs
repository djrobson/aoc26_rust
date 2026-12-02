advent_of_code::solution!(1);
use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for num in input.trim().lines() {
        let mut n: u64 = num.parse().ok()?;
        if counts.contains_key(&n) {
            counts.insert(n, counts.get(&n).unwrap()+1);
        } else {
            counts.insert(n ,1);
        }
    }

    let mut sorted_list = counts.iter().collect::<Vec<(&u64,&u64)>>();
    sorted_list.sort_by_key(|a| a.1);
    sorted_list.reverse();
    println!("{:?}", sorted_list);
    let product = sorted_list.iter().take(3).map(|(a,b)| *a).product();
    Some( product)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for num in input.trim().lines() {
        let mut n: u64 = num.parse().ok()?;
        if counts.contains_key(&n) {
            counts.insert(n, counts.get(&n).unwrap()+1);
        } else {
            counts.insert(n ,1);
        }
    }

    let mut sorted_list = counts.iter().collect::<Vec<(&u64,&u64)>>();
    sorted_list.sort_by_key(|a| a.1);
    let product = sorted_list.iter().take(3).map(|(a,b)| *a).product();
    Some( product)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
