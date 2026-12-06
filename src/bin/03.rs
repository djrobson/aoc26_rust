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

        for span in 1..(size+1) {
                for row in 0..=(size-span) {
                        for col in 0..=(size-span) {
                                //println!("checking row {} col {} span {}", &row, &col, &span);
                                if trees.contains(&(row,col)) && trees.contains(&(row+span,col)) && trees.contains(&(row,col+span)) && trees.contains(&(row+span,col+span)) {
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
    None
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
