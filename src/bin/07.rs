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

pub fn part_two<'a>(input: &'a str) -> Option<String> {
    
    let mut locations: HashMap<&str,Location> = HashMap::new();
    let mut known_coordinates: HashMap<&str, (i64,i64)> = HashMap::new();

    for cmd in input.lines() {
        let parts = cmd.split_ascii_whitespace().collect::<Vec<&str>>();
        match parts.len() {
            4 => { // coord
                let (x,y) = parts[3].split_once(',').unwrap();
                known_coordinates.insert( parts[0], (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap())); //Coord
            },
            5 => { // offset
                let (x,y) = parts[2].split_once(',').unwrap();
                locations.insert(parts[0],Location::Offset(parts[4], x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap())); //Coord
            },
            6 => { // between
                locations.insert(parts[0],Location::Between(parts[3], parts[5])); //Coord
            },
            _ => panic!("Unexpected input"),
        };
    }

    let mut updated = 1;
    while updated > 0 {
        updated = 0;

        for (this_name, this_location) in locations.iter_mut() {
            match this_location {
                Location::Coord(_x,_y) => panic!("this shouldn't be in this collection"),
                Location::Offset(other_name, x, y) => {

                    let this_coord = known_coordinates.get(this_name);
                    let other_coord = known_coordinates.get(other_name);

                    match (this_coord, other_coord) {
                        (Some(_), Some(_)) => {}, // we already knew both
                        (Some((t_x,t_y)), None) => {
                            // we knew ourself, but not the other, go backwards and set the other
                            known_coordinates.insert(other_name, (*t_x - *x, *t_y - *y));
                            updated += 1;
                        },
                        (None, Some((o_x,o_y))) => {
                            // we knew the other, now we know ourself
                            known_coordinates.insert(this_name, (*x + o_x, *y + o_y));
                            updated += 1;
                        },
                        (None,None) => {}, // we don't know either

                    }
                },
                Location::Between(first, second) => {

                    let this_coord = known_coordinates.get(this_name);
                    let first_coord = known_coordinates.get(first);
                    let second_coord = known_coordinates.get(second);

                    match (this_coord, first_coord, second_coord ) {
                        (Some(_), Some(_), Some(_)) => {},
                        (Some(_), None, None) => {},
                        (None, Some(_), None ) => {},
                        (None, None, Some(_)) => {},
                        (None, None, None) => {},

                        (Some((t_x,t_y)), Some((f_x,f_y)), None) => {
                            known_coordinates.insert(second, (f_x + (t_x-f_x)*2, f_y +(t_y-f_y)*2));
                            updated += 1;
                        },
                        (Some((t_x,t_y)), None, Some((s_x,s_y))) => {
                            
                            known_coordinates.insert(first, (s_x-(s_x-t_x)*2, s_y - (s_y-t_y)*2 ));
                            updated += 1;
                        },
                        (None, Some((f_x,f_y)), Some((s_x,s_y))) => {
                            
                            known_coordinates.insert(this_name, ((*f_x+s_x)/2, (*f_y+s_y)/2));
                            updated += 1;
                        },
                    }
                },
            }
        }
        if let Some((x,y )) = known_coordinates.get("X") {
            return Some(format!("{},{}",*x,*y));
        }
        println!("updated {} items this time", updated);
        println!("we know {} coords from {} rules", known_coordinates.len(), locations.len());
    }

    let mut unknown_coordinates: Vec<&str> = Vec::new();
    for name in locations.keys() {
        if !known_coordinates.contains_key(name) {
            unknown_coordinates.push(name);
        }
    }
    println!("{}", unknown_coordinates.join(" "));
    println!("we have a rule for JVC {} and saw it {}", locations.contains_key("JVC"), known_coordinates.contains_key("JVC"));
    println!("we saw HVQP {}", known_coordinates.contains_key("HVQP"));
    println!("we saw GHRCRD {}", known_coordinates.contains_key("GHRCRD"));
    println!("we saw X {}", known_coordinates.contains_key("X"));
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
        let result = part_two(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, None);
    }
}
