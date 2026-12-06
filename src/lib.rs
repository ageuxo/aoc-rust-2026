use std::{collections::HashMap, fmt::Display, hash::Hash, str::Chars};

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

pub struct Tape {
    ind: usize,
    data: Vec<char>
}

impl Tape {
    pub fn new(data: String) -> Tape {
        return Tape {
            ind: 0,
            data: data.chars().collect(),
        };
    }

    pub fn read(&self) -> &char {
        return self.data.get(self.ind).unwrap();
    }

    pub fn next(&mut self) -> &char {
        let mut next = self.ind+1;
        if next > self.data.len() {
            next = 0;
        }

        self.ind = next;
        return &self.data[next];
    }

    pub fn peek_next(&self) -> &char {
        let mut next = self.ind+1;
        if next > self.data.len() {
            next = 0;
        }

        return &self.data[next];
    }

    pub fn prev(&mut self) -> &char {
        let prev;
        if self.ind == 0 {
            prev = self.data.len() - 1;
        } else {
            prev = self.ind - 1;
        }

        self.ind = prev;
        return &self.data[prev];
    }

    pub fn peek_prev(&self) -> &char {
        let prev;
        if self.ind == 0 {
            prev = self.data.len() - 1;
        } else {
            prev = self.ind - 1;
        }

        return &self.data[prev];
    }

    pub fn go_to(&mut self, ind: usize) {
        assert!(ind < self.data.len());
        self.ind = ind;
    }

    /** Find index of value
     */
    pub fn find(&self, c: &char) -> usize {
        let mut it = self.data.iter();
        let result = it.position(|v| v == c);
        return result.unwrap();
    }

    pub fn dist(&self, to: &char) -> usize {
        let mut dist: i64 = self.find(to) as i64 - self.ind as i64;
        if dist <= 0 {
            dist += self.data.len() as i64;
        }
        println!("Dist from {} to {} is {}", self.ind, self.find(to), dist);

        return dist as usize;
    }

    pub fn len(&self) -> usize {
        return self.data.len();
    }
}

pub fn mapify(input: &str) -> Vec<Vec<char>> {
    let map = input.lines()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    return map;
}

