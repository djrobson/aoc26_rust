advent_of_code::solution!(5);
use std::collections::HashSet;

enum Cmd {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace(u8,u8),
    Octal,
    Bksp,
}

fn process_command(cmd: &Cmd, state: &String) -> Option<String> {
    let new_num = match cmd {
        Cmd::Append(n) => {
            if state == "0" {
                n.to_string()
            } else {
                let mut new_state = state.clone();
                new_state.push((n + b'0') as char);
                new_state
            }
        },
        Cmd::Mult(n) => (state.parse::<u64>().unwrap() * *n as u64).to_string(),
        Cmd::Div(n) => (state.parse::<u64>().unwrap() / *n as u64).to_string(),
        Cmd::Replace(f,s) => state.replace((f+b'0') as char, &(s).to_string()),
        Cmd::Octal => format!("{:o}", state.parse::<u64>().unwrap()),
        Cmd::Bksp => if state.len() > 1 {
            let mut new_state = state.clone();
            new_state.pop();
            new_state
        } else {
            "0".to_string()
        },
    };
    if new_num.len() < 5 {
        Some(new_num)
    } else {
        None
    }
}

// [9] [*9] [/2] [1->9] [oct] [bksp]
// [0->9] [oct] [1->9] [*6] [7] [bksp] [5] [*9] [/2]]
pub fn part_one(input: &str) -> Option<usize> {

    let mut commands: Vec<Cmd> = Vec::new();
    let max_rounds = 3;
    for cmd in input.split_ascii_whitespace() {

        let sub_cmd = &cmd[1..cmd.len()-1];
        let c = match sub_cmd {
            "bksp" => Cmd::Bksp,
            "oct" => Cmd::Octal,
            s if s.contains('*') => Cmd::Mult(s.bytes().nth(1).unwrap() - b'0'),
            s if s.contains('/') => Cmd::Div(s.bytes().nth(1).unwrap() - b'0'),
            s if s.contains('>') => Cmd::Replace(s.bytes().nth(0).unwrap() - b'0',
                                                    s.bytes().nth(3).unwrap() - b'0'),
            s => Cmd::Append(s.bytes().nth(0).unwrap() - b'0'),
        };
        commands.push(c);
    }

    let mut seen_ever: HashSet<String> = HashSet::new();
    seen_ever.insert("0".to_string());

    for _ in 0..max_rounds {
        let mut seen_this_round: HashSet<String> = HashSet::new();
        for seen in &seen_ever {
            for cmd in &commands {
                if let Some(new_num) = process_command(cmd, seen) {
                    seen_this_round.insert(new_num);
                }
            }
        }

        let mut unique_seen = false;
        for seen in seen_this_round {
            if !seen_ever.contains(&seen) {
                seen_ever.insert(seen);
                unique_seen = true;
            }
        }
        if !unique_seen {
            break;
        }
    }

    Some(seen_ever.iter().map(|s| s.parse::<usize>().unwrap()).sum())
}

pub fn part_two(input: &str) -> Option<usize> {
    
    let mut commands: Vec<Cmd> = Vec::new();
    let max_rounds = 3;
    for cmd in input.split_ascii_whitespace() {

        let sub_cmd = &cmd[1..cmd.len()-1];
        let c = match sub_cmd {
            "bksp" => Cmd::Bksp,
            "oct" => Cmd::Octal,
            s if s.contains('*') => Cmd::Mult(s.bytes().nth(1).unwrap() - b'0'),
            s if s.contains('/') => Cmd::Div(s.bytes().nth(1).unwrap() - b'0'),
            s if s.contains('>') => Cmd::Replace(s.bytes().nth(0).unwrap() - b'0',
                                                    s.bytes().nth(3).unwrap() - b'0'),
            s => Cmd::Append(s.bytes().nth(0).unwrap() - b'0'),
        };
        commands.push(c);
    }

    let mut seen_ever: HashSet<String> = HashSet::new();
    seen_ever.insert("0".to_string());

    let mut unique_seen = true;
    while unique_seen {
        let mut seen_this_round: HashSet<String> = HashSet::new();
        for seen in &seen_ever {
            for cmd in &commands {
                if let Some(new_num) = process_command(cmd, seen) {
                    seen_this_round.insert(new_num);
                }
            }
        }

        unique_seen = false;
        for seen in seen_this_round {
            if !seen_ever.contains(&seen) {
                seen_ever.insert(seen);
                unique_seen = true;
            }
        }
    }

    Some(seen_ever.iter().map(|s| s.parse::<usize>().unwrap()).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
