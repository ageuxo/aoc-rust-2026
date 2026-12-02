use std::collections::HashMap;

use advent_of_code::{count_char_occurrences, table_print};


advent_of_code::solution!(2);


fn traverse(path: &str) -> u64 {
    let roygbv = "roygbv";
    let mut path_length = 0;
    let mut pos: usize = 0;
    for instr in path.chars() {
        let new_pos = roygbv.find(instr).unwrap();
        let mut dist: i64 = new_pos as i64 - pos as i64;
        if  dist <= 0 {
            dist += 6;
        }
        path_length += dist;
        pos = new_pos;
    }


    return path_length as u64;
}

pub fn part_one(input: &str) -> Option<u64> {
    return Some(traverse(input.trim()));
}

pub fn part_two(input: &str) -> Option<u64> {
    return Some(distance_increase(count_char_occurrences(input.chars())));
}

fn distance_increase(counts: HashMap<char, i32>) -> u64 {
    table_print(&counts);

    for pair in counts {
        // WIP
    }

    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file_part("examples", DAY, 1);
        let example: Vec<&str> = input.lines().collect();
        println!("{:?}", example);
        for i in 0..(example.len() / 2) {
            let step = i * 2;
            let result = part_one(example[step]);
            let check = example[step+1].parse::<u64>().ok();

            assert_eq!(
                result,
                check
            );
        }
    }

    #[test]
    fn test_part_two() {
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        let example: Vec<&str> = input.lines().collect();
        println!("{:?}", example);
        for i in 0..(example.len() / 2) {
            let step = i * 2;
            let result = part_two(example[step]);
            let check = example[step+1].parse::<u64>().ok();

            assert_eq!(
                result,
                check
            );
        }
    }
}
