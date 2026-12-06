advent_of_code::solution!(4);
use std::collections::HashMap;

enum Check {
    Match,
    Fail,
    Unknown,
}

fn is_match(code: &Vec<u8>, check: &Vec<u8>)-> Check {
    // check for a match
    let mut all_check = true;
    let mut matched_question = false;
    let mut matched_prefix = false;

    if check.len() == 0 {
        return Check::Unknown;
    }
    for offset in 0..code.len() {

        if code[offset] == b'?' {
            matched_question = true;
            continue;
        }
        if check[offset % check.len()] != code[offset]
        {
            if offset >= check.len() {
                matched_prefix = true;
            }
            all_check = false;
            break;
        }
    }

    if all_check{
        return Check::Match;
    }
    if matched_question || matched_prefix {
        return Check::Unknown;
    }

    Check::Fail
}

fn get_min_length_for_code(code: &Vec<u8>) -> usize {
    let mut min_len = code.len();
    // start with all 1 byte colors
    let mut possible: Vec<Vec<u8>> = Vec::new();

    possible.push(Vec::new());

    while !possible.is_empty() {
        let check = possible.pop().unwrap();
        if check.len() >= min_len {
            continue
        }
        // check repeated pattern
        match is_match(code, &check) {
            Check::Match => {
                if check.len() < min_len {
                    min_len = check.len()
                }
            },
            Check::Fail => continue,
            Check::Unknown => {
                if code[check.len()] == b'?' {
                    let mut r = check.clone();
                    r.push(b'r');
                    possible.push(r);
                    let mut o = check.clone();
                    o.push(b'o');
                    possible.push(o);
                    let mut y = check.clone();
                    y.push(b'y');
                    possible.push(y);
                    let mut g = check.clone();
                    g.push(b'g');
                    possible.push(g);
                    let mut b = check.clone();
                    b.push(b'b');
                    possible.push(b);
                    let mut v = check.clone();
                    v.push(b'v');
                    possible.push(v);
                } else {
                    let mut n:Vec<u8> = check.clone();
                    n.push(*code.get(check.len()).unwrap());
                    possible.push(n);
                }
            }
        }
    }
    min_len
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

pub fn part_two(_input: &str) -> Option<usize> {
    None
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
        assert_eq!(result, Some(3));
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
        let result = part_two("");
        assert_eq!(result, None);
    }
}
