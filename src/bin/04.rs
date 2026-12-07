advent_of_code::solution!(4);
use std::collections::HashMap;

fn get_min_length_for_code(code: &Vec<u8>) -> usize {
    let mut worked;
    for l in 1..=code.len() {
        // start with a wild pattern at each length
        let mut this_pattern: Vec<u8> = [b'?'].to_vec().repeat(l);
        worked = true;

        for code_offset in 0..code.len() {
            let cursor = code_offset % this_pattern.len();
            let potential = this_pattern[cursor];
            let expected = code[code_offset];

            if potential == expected || expected == b'?' {
                // we needed a value and we had it
                continue;
            }

            if expected != b'?' { 
                // we need a concrete value
                if potential == b'?' {
                    // we were still free, so set it
                    this_pattern[cursor] = expected;
                    continue
                }
            }
            worked=false;
            break;
        }
        if worked {
            // we made it through the whole loop at this length
            return l;
        }
    }

    // nothing worked, so default to the full length
    code.len()
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut codes: Vec<Vec<u8>> = Vec::new();
    let mut count: usize = 0;

    for line in input.trim().lines() {
        let line_codes:Vec<u8> = line.bytes().collect();
        codes.push(line_codes);
    }

    let mut already_checked: HashMap<Vec<u8>,usize> = HashMap::new();
    for code in codes {
        if already_checked.contains_key(&code) {
            count +=  already_checked.get(&code).unwrap();
        } else {
            let c = get_min_length_for_code(&code);
            count += c;
            let seen = code.clone();
            already_checked.insert(seen, c);
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut codes: Vec<u8> = Vec::new();

    for line in input.trim().lines() {
        let  line_codes:Vec<u8> = line.bytes().collect();
        codes.append(&mut line_codes.clone());
    }
    Some(get_min_length_for_code(&codes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_1() {
        let result = part_one("rgbrgbrgbr");
        assert_eq!(result, Some(3));
    }
    #[test]
    fn test_part_one_2() {
        let result = part_one("?vr");
        assert_eq!(result, Some(2));
    }
    #[test]
    fn test_part_one_3() {
        let result = part_one("o??v???y");
        assert_eq!(result, Some(5));
    }
    #[test]
    fn test_part_one_4() {
        let result = part_one("??bg?v??");
        assert_eq!(result, Some(4));
    }
    #[test]
    fn test_part_one_5() {
        let result = part_one("??b?????");
        assert_eq!(result, Some(1));
    }
    #[test]
    fn test_part_one_6() {
        let result = part_one("???");
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
