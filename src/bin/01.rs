use advent_of_code::{ValueMapping, mapping};
use std::collections::HashMap;
use std::str::Lines;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let lines = input.lines();

    let count = count_occurrences(lines);

    let mut sorted = count.iter()
        .map(|i| mapping(*i.0, *i.1))
        .collect::<Vec<ValueMapping>>();
    sorted
        .sort_by_key(|i| i.v);

    let result =  sorted.pop().unwrap().k * sorted.pop().unwrap().k * sorted.pop().unwrap().k;

    return Option::Some(result as u64)
}

fn count_occurrences(lines: Lines) -> HashMap<i32, i32> {
    let mut count: HashMap<i32, i32> = HashMap::new();

    for line in lines {
        let num = line.parse::<i32>();
        match num {
            Ok(val) => {
                count.entry(val)
                    .and_modify(|x| *x += 1)
                    .or_insert(1);
            }
            Err(_) => {}
        }
    }
    count
}

pub fn part_two(input: &str) -> Option<u64> {
    let lines = input.lines();

    let count = count_occurrences(lines);

    let mut sorted = count.iter()
        .map(|i| mapping(*i.0, *i.1))
        .collect::<Vec<ValueMapping>>();
    sorted
        .sort_by_key(|i| i.v);
    sorted.reverse();

    let result =  sorted.pop().unwrap().k * sorted.pop().unwrap().k * sorted.pop().unwrap().k;

    return Option::Some(result as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
