use std::collections::HashMap;

pub fn bigger(h: HashMap<&str, i32>) -> i32 {
    let max_val = h.values().max();
    if let Some(m) = max_val {
        return *m
    }
    0
}
