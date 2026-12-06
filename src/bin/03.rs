advent_of_code::solution!(3);
use std::collections::HashSet;

pub fn part_one(input: &str) -> Option<u64> {
    let mut trees: HashSet<(usize,usize)> = HashSet::new();
    let mut size: usize = 0;

    for (row, line) in input.trim().lines().enumerate() {
        for (col, spot) in line.bytes().enumerate() {
            if spot == b'#' {
                trees.insert((row,col));
            }
        }
        size = row; // remember the larget size of the square field
    }

    //println!("{:?}", &trees);
    //println!("size = {}", &size);
    let mut count = 0;

    for span in 1..=size {
        for row in 0..=(size-span) {
            for col in 0..=(size-span) {
                //println!("checking row {} col {} span {}", &row, &col, &span);
                if trees.contains(&(row,col)) 
                && trees.contains(&(row+span,col)) 
                && trees.contains(&(row,col+span)) 
                && trees.contains(&(row+span,col+span)) {
                    count += 1;
                }
            }
        }
    }

    //println!("found {} squares", count);
    if count == 0 {
            None 
    } else {
            Some(count)
    }

}

pub fn part_two(input: &str) -> Option<u64> {
    
    let mut trees: HashSet<(usize,usize)> = HashSet::new();
    let mut size: usize = 0;

    for (row, line) in input.trim().lines().enumerate() {
        for (col, spot) in line.bytes().enumerate() {
            if spot == b'#' {
                trees.insert((row,col));
            }
        }
        size = row; // remember the larget size of the square field
    }

    /*println!("{:?}", &trees);
    println!("size = {}", &size);*/
    let mut count = 0;

    for span in 1..=size {
        for row in 0..=size {
            for col in 0..=size {
                for rotation in 0..span {
                    /*println!("checking row {} col {} span {} rotation {}", 
                        &row, &col, &span, &rotation);*/
                    if row + rotation > size
                    || rotation > col + span
                    || col + span - rotation > size
                    || rotation > row + span 
                    || row + span - rotation > size
                    || rotation > col
                    || row + span > size
                    || rotation * 2 > col + span
                    {
                        // println!("skipping");
                        continue;
                    }

                    let tl = (row,col);
                    let tr = (row+rotation,col+span-rotation);
                    let bl = (row+span-rotation,col-rotation);
                    let br = (row+span,col+span-(rotation*2));
                    /*println!("tl {},{} tr {},{} bl {},{} br {},{}", 
                        &tl.0, &tl.1, 
                        &tr.0, &tr.1, 
                        &bl.0, &bl.1, 
                        &br.0, &br.1);*/

                    if trees.contains(&tl) // TL
                    && trees.contains(&tr) // TR
                    && trees.contains(&bl) // BL
                    && trees.contains(&br) //BR 
                    {
                        //println!("match");
                        count += 1;
                    }
                }
            }
        }
    }

    //println!("found {} squares", count);
    if count == 0 {
        None 
    } else {
        Some(count)
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one("#...#
.....
.....
.....
#...#");
        assert_eq!(result, Some(1));
        let result = part_one(".#..#
.....
.....
.#..#
.....
");
        assert_eq!(result, Some(1));
        let result = part_one(".....
.....
.##..
.##..
.....
");
        assert_eq!(result, Some(1));
        let result = part_one("#.###
.##.#
##.##
.#.#.
.##.#
");
        assert_eq!(result, Some(1));

        let result = part_one("#..#
.##.
.##.
#..#");
        assert_eq!(result, Some(2));
        let result = part_one("#...#
.....
..#.#
.....
#.#.#");
        assert_eq!(result, Some(2));
        let result = part_one("#...#..
.......
..#...#
.......
#...#..
.......
..#...#");
        assert_eq!(result, Some(2));
        let result = part_one(".##..
.##.#
.....
#.##.
..##.");
        assert_eq!(result, Some(2));

        let result = part_one("#.#.#
.....
#.#.#
.....
#.#.#
");
        assert_eq!(result, Some(5));
        let result = part_one("#####
#####
#####
#####
#####");
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("#...#
.....
.....
.....
#...#");
        assert_eq!(result, Some(1));
    }
    #[test]
    fn test_part_2_0() {
        let result = part_two(
            ".#.
#.#
.#.");
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_2_1() {
        let result = part_two(
            "
.#...
....#
.....
#....
...#.");
        assert_eq!(result, Some(1));
        let result = part_two("..#..
.....
#...#
.....
..#..");
        assert_eq!(result, Some(1));
        let result = part_two("....#..
.......
#......
.......
......#
.......
..#....");
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part2_6() {
        
        let result = part_two("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#");
        assert_eq!(result, Some(6));
        let result = part_two("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..");
        assert_eq!(result, Some(6));
    }
    #[test]
    fn test_part2_other() {

        let result = part_two("#.###
.##.#
##.##
.#.#.
.##.#
");
        assert_eq!(result, Some(5));
        let result = part_two("#######
#######
#######
#######
#######
#######
#######");
        assert_eq!(result, Some(196));
    }
}
