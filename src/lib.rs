pub mod template;

// Use this file to add helper functions and additional modules.
pub struct ValueMapping {
    pub k: i32,
    pub v: i32
}


pub fn mapping(key: i32, value: i32) -> ValueMapping {
    return ValueMapping { k: key, v: value };
}