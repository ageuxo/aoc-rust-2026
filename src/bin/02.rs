use std::{collections::HashMap};

use advent_of_code::{Tape, count_char_occurrences, table_print};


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

// attempt 1
fn distance_increase(mut counts: HashMap<char, i32>) -> u64 {
    table_print(&counts);

    let mut tape = Tape::new("roygbv".to_string());

    let mut path_length = 0;
    while counts.len() > 0 {
        let tape_pos = tape.read();
        let entry = counts.remove(tape_pos).unwrap_or(0);
        println!("Tape pos {}, count {}", tape_pos, entry);
        // if there are waypoints
        if entry > 0 {
            let mut next;
            for _i in 0..tape.len() {
                next = tape.peek_prev().clone();
                let next_entry = *counts.get(&next).unwrap_or(&0);
                if next_entry > 0 {
                    path_length += tape.dist(&next);
                    break;
                }
            }
            println!("Looping {}", entry - 1);
            path_length += (entry - 1) as usize * tape.len();
        }
        tape.prev();
        println!("path length now {}", path_length);
    }

    return path_length as u64;
}

// attempt 2
fn max_distance(mut counts: HashMap<char, i32>) -> u64 {
    table_print(&counts);

    let mut tape = Tape::new("roygbv".to_string());

    let mut path_length = 0;

    let start = counts.entry(*tape.read());
    start.and_modify(|e| *e -= 1);
    let prev = tape.peek_prev();
    path_length += tape.dist(prev);


    while counts.len() > 0 {

        let tape_pos = tape.read();
        let entry = counts.remove(tape_pos).unwrap_or(0);
        println!("Tape pos {}, count {}", tape_pos, entry);

        let repeat_dist = tape.len() * entry as usize;
        path_length += repeat_dist;
        println!("Repeat {} dist {}", entry, repeat_dist);

        let prev = tape.peek_prev();
        counts.entry(*prev).and_modify(|e| *e-=1);
        let dist = tape.dist(prev);

        path_length += dist;

        tape.prev();
        println!("path length now {}", path_length);


    }
    return path_length as u64;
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
