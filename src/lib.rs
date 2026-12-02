use std::{collections::HashMap, fmt::Display, hash::Hash, str::{Chars}};

pub mod template;

// Use this file to add helper functions and additional modules.
pub struct ValueMapping {
    pub k: i32,
    pub v: i32
}


pub fn mapping(key: i32, value: i32) -> ValueMapping {
    return ValueMapping { k: key, v: value };
}

pub fn count_char_occurrences(chars: Chars) -> HashMap<char, i32> {
    let mut count: HashMap<char, i32> = HashMap::new();

    for char in chars {
        count.entry(char)
            .and_modify(|x| *x += 1)
            .or_insert(1);
    }
    count
}

pub fn table_print<K, V>(map: &HashMap<K, V>)
where
    K: Display + Eq + Hash,
    V: Display
{
    println!("{:<15} | {:>5}", "K", "V");
    println!("{}", "-".repeat(25));

    for (k, v) in map {
        println!("{:<15} | {:>5}", k, v);
    }

    println!("{}", "-".repeat(25));
}
