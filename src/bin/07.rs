advent_of_code::solution!(7);
use std::collections::HashMap;

enum Location<'a> {
    Coord(i64,i64),
    Offset(&'a str,i64,i64),
    Between(&'a str,&'a str),
}

pub fn part_one<'a>(input: &'a str) -> Option<String> {

    let mut locations: HashMap<&str,Location> = HashMap::new();
    for cmd in input.lines() {
        let parts = cmd.split_ascii_whitespace().collect::<Vec<&str>>();
        let c = match parts.len() {
            4 => { // coord
                let (x,y) = parts[3].split_once(',').unwrap();
                Location::Coord(x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()) //Coord
            },
            5 => { // offset
                let (x,y) = parts[2].split_once(',').unwrap();
                Location::Offset(parts[4], x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()) //Coord
            },
            6 => { // between
                Location::Between(parts[3], parts[5]) //Coord
            },
            _ => panic!("Unexpected input"),
        };
        locations.insert(parts[0], c);
    }

    let mut updated = true;

    while updated {
        updated = false;
        let known_coordinates = locations
            .iter()
            .filter_map(|(name, location)| match location {
                Location::Coord(x, y) => Some((*name, (*x, *y))),
                _ => None,
            })
            .collect::<HashMap<_, _>>();
        for (_this_name, this_location) in locations.iter_mut() {
            match this_location {
                Location::Coord(_x,_y) => {},
                Location::Offset(name, x, y) => {
                    // check if we know name's coord, and replace this one, then set updated
                    if let Some((n_x,n_y)) = known_coordinates.get(name) {
                        *this_location = Location::Coord(*x+n_x, *y+n_y);
                        updated = true;
                    }
                },
                Location::Between(first, second) => {
                    // check if we know first and seconds's coord, and replace this one, then set updated
                    
                    if let Some((f_x,f_y)) = known_coordinates.get(first) {
                        if let Some((s_x,s_y)) = known_coordinates.get(second) {
                            *this_location = Location::Coord((*f_x+s_x)/2, (*f_y+s_y)/2);
                            updated = true;
                        }
                    }
                },
            }
        }
        if let Some(Location::Coord(x,y )) = locations.get("SHOVEL") {
            return Some(format!("{},{}",*x,*y));
        }
    }
    None
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
