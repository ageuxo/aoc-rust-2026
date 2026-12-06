use std::cmp::min;

use advent_of_code::mapify;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let map = mapify(input.trim());
    return Some(count_squares(map));
}

pub fn part_two(input: &str) -> Option<u64> {
    let map = mapify(input.trim());
    return Some(count_squares_rotated(map));
}

fn sqr_corners(map: &Vec<Vec<char>>, x: usize, y: usize, size: usize) -> bool {
    let map_size = (map[0].len(), map.len());
    if x + size < map_size.0 && y + size < map_size.1 {
        if map[y][x] == '#'
            && map[y + size][x] == '#'
            && map[y][x + size] == '#'
            && map[y + size][x + size] == '#'
        {
            return true;
        }
    }

    return false;
}

fn rotated_corners(
    map: &Vec<Vec<char>>,
    x: usize,
    y: usize,
    size: usize,
    rot: usize,
) -> bool {
    let map_size = (map[0].len(), map.len());

    if x + size < map_size.0 && y + size < map_size.1 {
        if map[y][x + rot] == '#'
            && map[y + size - rot][x] == '#'
            && map[y + rot][x + size] == '#'
            && map[y + size][x + size - rot] == '#'
        {
            return true;
        }
    }

    return false;
}

fn count_squares(map: Vec<Vec<char>>) -> u64 {
    let mut squares = 0;
    let x_size = map[0].len();
    let y_size = map.len();
    println!("Sizes x {}, y {}", x_size, y_size);
    for size in 1..min(x_size, y_size) {
        for x in 0..x_size {
            for y in 0..y_size {
                if x + size < x_size && y + size < y_size {
                    if sqr_corners(&map, x, y, size) {
                        squares += 1;
                    }
                }
            }
        }
    }

    return squares;
}

fn count_squares_rotated(map: Vec<Vec<char>>) -> u64 {
    let mut squares = 0;
    let x_size = map[0].len();
    let y_size = map.len();
    println!("Sizes x {}, y {}", x_size, y_size);
    for size in 1..min(x_size, y_size) {
        for x in 0..x_size {
            for y in 0..y_size {
                for rot in 0..size {
                    if rotated_corners(&map, x, y, size, rot) {
                        squares += 1;
                    }
                }
            }
        }
    }

    return squares;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let raw = &advent_of_code::template::read_file_part("examples", DAY, 1);
        let inputs: Vec<&str> = raw.split(';').collect();

        for i in 0..(inputs.len() / 2) {
            let step = i * 2;
            let result = part_one(inputs[step].trim());
            let check = inputs[step + 1].parse::<u64>().ok();
            println!(
                "testing: \n{:?}\n expecting {:?}",
                inputs[step].trim().lines().collect::<Vec<&str>>(),
                check
            );

            assert_eq!(result, check);
        }
    }

    #[test]
    fn test_part_two() {
        let raw = &advent_of_code::template::read_file_part("examples", DAY, 2);
        let inputs: Vec<&str> = raw.split(';').collect();

        for i in 0..(inputs.len() / 2) {
            let step = i * 2;
            let result = part_two(inputs[step].trim());
            let check = inputs[step + 1].parse::<u64>().ok();
            let testing = inputs[step].trim().lines().collect::<Vec<&str>>();
            println!("Testing:");
            for s in testing {
                println!("{}", s);
            }
            println!(
                "expecting {:?}",
                check
            );

            assert_eq!(result, check);
        }
    }
}
