advent_of_code::solution!(6);
use std::collections::{HashMap, HashSet};

fn find_row_neighbor_with_fewest_unseen_edges(me: &u16, graph: &HashMap<u16,Vec<u16>>, seen: & HashSet<&u16>) -> Option<u16> {
    let neighbors = graph.get(me).unwrap();
    let mut pos = neighbors.clone().into_iter()
        .map(|neighbor| {
            // how many edges does the neighbor have that we haven't seen?
            (neighbor, 
            graph.get(&neighbor).unwrap().clone().iter().filter(
                |e| !seen.contains(e)).count())
        }).collect::<Vec<(u16,usize)>>();
    pos.sort_by(|f,s| f.1.cmp(&s.1));

    dbg!{&pos};

    // TODO: handle row end
    // TODO: handle graph end
    Some(pos[0].0)
}

pub fn part_one(input: &str) -> Option<u16> {
    let mut graph: HashMap<u16,Vec<u16>> = HashMap::new();
    for line in input.lines() {
        let (vertex, edges) = line.split_once('-').unwrap();

        let v = vertex.parse::<u16>().unwrap();
        // make sure we have the vertex in the graph
        if !graph.contains_key(&v) {
            graph.insert(v, Vec::new());
        }

        for edge in edges.split(',') {
            let e = edge.parse::<u16>().unwrap();
            // make sure we have the edge in the graph
            if !graph.contains_key(&e) {
                graph.insert(e, vec![v]);
            } else {
                graph.get_mut(&e).unwrap().push(v);
            }
            graph.get_mut(&v).unwrap().push(e);
        }
    }
    //dbg!{graph.len()};
    //dbg!{&graph};

    // go down a row, walk down the line, if that was a corner, then end

    // find a corner 
    let mut top_left_corner:&u16 = &0;
    for v in graph.keys() {
        if graph.get(v).unwrap().len() == 2 {
            top_left_corner = v;
            break;
        }
    }

    dbg!(top_left_corner);

    let row_size = graph.len().isqrt();
    // convert the graph to a grid
    let mut grid: Vec<Vec<&u16>> = 
        vec![vec![&0;row_size]; row_size];
    let mut in_grid: HashSet<&u16> = HashSet::new();

    let mut x = 0;
    let mut y = 0;
    // walk down the line
    grid[x][y] = top_left_corner;
    in_grid.insert(top_left_corner);

    'col_loop: loop {
        y = 0;
        'row_loop: loop {

            let mut next_pos = find_row_neighbor_with_fewest_unseen_edges(
                grid[x][y],&graph, &in_grid);

            if next_pos.is_none() {
                break;
            }
            y +=1;
            grid[x][y] = next_pos;
            in_grid.insert(next_pos);
            if y >= row_size {
                break;
            }
        }
        x +=1;
        // TODO setup the next row start
        if x > row_size {
            break;
        }
    }
    Some(*grid[grid.len()/2 +1][grid.len()/2 +1])
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
