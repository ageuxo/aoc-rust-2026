use std::{collections::BTreeSet};

use itertools::Itertools;

use crate::Button::{Backspace, Div, Mult, Oct, Push, Replace};

advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);

    let combos = up_to_three_instructions(buttons);

    let sum: u64 = combos.clone().iter().map(|c| c.0).unique().sum();

    return Some(sum);
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);

    let values = &mut BTreeSet::new();

    all_combos(&buttons, values, 0);

    return Some(values.iter().sum());
}

fn all_combos(buttons: &Vec<Button>, values: &mut BTreeSet<u64>, start_value: u64) {
    let val = start_value;
    // let mut log = Vec::new();
    // log.push(format!("At {}\n", val));
    for i in 0..buttons.len() {
        let result = buttons[i].execute(val);
        // log.push(format!("{:7}", result));
        if !(result > 9999) {
            if values.insert(result) {
                all_combos(buttons, values, result);
            }
        } else {
            // log.push("X".to_string());
        }
        // log.push(" | ".to_string());
    }
    // println!("{}", log.join(""))
}

fn up_to_three_instructions(buttons: Vec<Button>) -> Vec<(u64, Vec<Button>)> {
    let mut combos = Vec::new();

    for i in 0..buttons.len() {
        let a = buttons[i];

        let mut vec_a = Vec::new();
        let mut val_a = 0;

        vec_a.push(a);
        val_a = a.execute(val_a);

        combos.push((val_a, vec_a));

        for j in 0..buttons.len() {
            let b = buttons[j];

            let mut vec_b = Vec::new();
            let mut val_b = 0;

            vec_b.push(a);
            val_b = a.execute(val_b);

            vec_b.push(b);
            val_b = b.execute(val_b);

            combos.push((val_b, vec_b));

            for k in 0..buttons.len() {
                let mut vec_c = Vec::new();
                let mut val_c = 0;

                vec_c.push(a);
                val_c = a.execute(val_c);

                vec_c.push(b);
                val_c = b.execute(val_c);

                let c = buttons[k];
                vec_c.push(c);
                val_c = c.execute(val_c);

                combos.push((val_c, vec_c));
            }
        }
    }

    return combos;
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Push(u64),
    Mult(u64),
    Div(u64),
    Replace(u64, u64),
    Oct(),
    Backspace(),
}

impl Button {
    fn execute(&self, val: u64) -> u64 {
        match self {
            Push(d) => push_digit(val, *d),
            Mult(d) => mult(val, *d),
            Div(d) => div(val, *d),
            Replace(a, b) => replace(val, *a, *b),
            Oct() => oct(val),
            Backspace() => backspace(val),
        }
    }
}

fn push_digit(val: u64, digit: u64) -> u64 {
    if val == 0 {
        return digit;
    } else {
        return (val * 10) + digit;
    }
}

fn mult(val: u64, digit: u64) -> u64 {
    return val * digit;
}

fn div(val: u64, digit: u64) -> u64 {
    return val / digit;
}

fn replace(val: u64, a: u64, b: u64) -> u64 {
    let str = val.to_string();
    let rep = str.replace(&a.to_string(), &b.to_string());
    return rep.parse().unwrap();
}

fn oct(val: u64) -> u64 {
    let str = format!("{val:o}");
    return str.parse().unwrap();
}

fn backspace(val: u64) -> u64 {
    return val / 10;
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let slices = input.trim().split(" ");
    let buttons = slices.flat_map(|s| parse_button(s)).collect_vec();
    return buttons;
}

fn parse_button(input: &str) -> Option<Button> {
    let stripped = strip_brackets(input);
    // println!("Stripped: {}", stripped.unwrap());

    let parsers = vec![
        parse_replace,
        parse_digit,
        parse_mult,
        parse_divide,
        parse_oct,
        parse_bksp,
    ];

    for p in parsers {
        println!("Parsing {}", stripped.unwrap());
        let parsed = p(stripped);

        if parsed.is_some() {
            return parsed;
        }
    }

    return None;
}

fn strip_brackets(input: &str) -> Option<&str> {
    println!("Stripping: {}", input);
    let bracketless = input.strip_prefix('[').and_then(|s| s.strip_suffix(']'));
    return bracketless;
}

fn parse_replace(input: Option<&str>) -> Option<Button> {
    let rep = input
        .and_then(|s| s.split_once("->"))
        .and_then(|t| Some((t.0.parse::<u64>().unwrap(), t.1.parse::<u64>().unwrap())));
    return rep.map(|v| Replace(v.0, v.1));
}

fn parse_digit(input: Option<&str>) -> Option<Button> {
    let d = input.and_then(|s| s.parse::<u64>().ok());
    return d.map(|v| Push(v));
}

fn parse_mult(input: Option<&str>) -> Option<Button> {
    let m = input
        .and_then(|s| s.strip_prefix('*'))
        .and_then(|s| s.parse::<u64>().ok());
    return m.map(|v| Mult(v));
}

fn parse_divide(input: Option<&str>) -> Option<Button> {
    let div = input
        .and_then(|s| s.strip_prefix('/'))
        .and_then(|s| s.parse::<u64>().ok());
    return div.map(|v| Div(v));
}

fn parse_oct(input: Option<&str>) -> Option<Button> {
    let o: Option<usize> = input.and_then(|s| s.find("oct"));
    return o.map(|_v| Oct());
}

fn parse_bksp(input: Option<&str>) -> Option<Button> {
    let b = input.and_then(|s| s.find("bksp"));
    return b.map(|_v| Backspace());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }

     #[test]
    fn test() {
        assert_eq!(808, Replace(1, 8).execute(101));
        assert_eq!(8, Replace(0, 8).execute(0));
        assert_eq!(9, Replace(0, 6).execute(9));
        assert_eq!(173, Oct().execute(123));
        assert_eq!(255, Oct().execute(173));
        assert_eq!(13, Oct().execute(11));
        assert_eq!(0, Oct().execute(0));
        assert_eq!(2, Backspace().execute(26));
        assert_eq!(0, Backspace().execute(2));
        assert_eq!(0, Backspace().execute(0));
        assert_eq!(3, Push(3).execute(0));
        assert_eq!(34, Push(4).execute(3));
        assert_eq!(16, Div(7).execute(118));
        assert_eq!(2, Div(7).execute(16));
    }
}
