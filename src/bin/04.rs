use std::ops::Add;

use itertools::Itertools;

advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let sum: usize = input.lines()
        .flat_map(|e| minimal_instruction(e))
        .map(|e| e.len())
        .sum();

    return Some(sum as u64);
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut long = String::new();
    input.lines()
        .for_each(|l| long.push_str(l));
    let min = minimal_instruction(&long);
    return min.map(|v| v.len() as u64)
}

fn minimal_instruction(code: &str) -> Option<&str> {
    let chars = characters(code);
    let non_wilds = count_non_wildcards(&chars);
    for l in non_wilds..=code.len() {
        let split = code.split_at_checked(l);
        let slice = split.unwrap().0;
        if chars.len() <= 2 {
            let single = chars[0];
            if match_looping(code, &single.to_string()) {
                println!("Minimal of '{}' is '{}' = 1", code, single);
                return Some("?");
            }
        }
        if match_looping(code, slice) {
            println!("Minimal of '{}' is '{}' = {}", code, slice, slice.len());
            return Some(slice);
        }
    }

    panic!("Didn't find minimal of {}", code);
}

fn check_repeating(code: &str, slice: &str) -> bool {
    //println!("Check {} repats into {}", slice, code);

    let con = slice.repeat(code.len() / slice.len() + 1);

    if match_looping(code, con.split_at(code.len()).0) {
        return true;
    }

    return false;
}

fn match_looping(code: &str, slice: &str) -> bool {
    let c_vec = code.chars().collect_vec();
    let s_vec = slice.chars().collect_vec();
    let mut lookup = Vec::new();
    lookup.resize(slice.len(), '?');

    let mut success = true;
    for i in 0..code.len() {
        let a = c_vec[i];
        let s_idx = i % slice.len();
        let mut b = s_vec[s_idx];
        if b == '?' {
            let get = lookup[s_idx];
            if get == '?' {
                lookup[s_idx] = a;
            }
            b = get;
        }

        if !wildcard_match(a, b) {
            success = false;
            break;
        }
    }

    return success;
}

fn matches(a: &str, b: &str) -> bool {
    let result = a.chars()
        .zip(b.chars())
        .all(|(a, b)| wildcard_match(a, b));
    println!("{} == {}: {}", a, b, result);
    return result;
}

fn wildcard_match(a: char, b:char) -> bool {
    if a == '?' || b == '?' {
        return true;
    } else {
        return a == b;
    }
}

fn characters(code: &str) -> Vec<char> {
    return code.chars()
        .unique()
        .collect_vec();

}

fn count_non_wildcards(chars: &Vec<char>) -> usize {
    return chars.iter()
        .filter(|c| c != &&'?')
        .count();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(16 + 5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(16));
    }
}
