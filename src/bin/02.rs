use std::{str::Chars};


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
    let counts = count(input.chars());
    let max = maximise_dist(counts);

    return Some(traverse(&max));
}

fn count(chars: Chars) -> [usize; 6] {
    let mut arr = [0; 6];
    let tape: Vec<char> = "roygbv".chars().collect();

    chars
        .for_each(|e|
            {
                let mut iter = tape.iter();
                let pos = iter.position(|c| c == &e);
                if pos.is_some() {
                    arr[pos.unwrap()] += 1;
                }
            }

        );

    println!("Counts {:?}", arr);
    return arr;
}

fn maximise_dist(counts: [usize; 6]) -> String {
    let tape = "roygbv".chars().collect::<Vec<char>>();
    let mut result = String::new();

    for i in [0, 5, 4, 3, 2, 1] {
        for _ in 0..counts[i] {
            result.push(tape[i]);
        }
    }

    println!("Result '{}'", result);
    return result;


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
