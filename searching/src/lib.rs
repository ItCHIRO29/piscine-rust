// use std::collections::HashMap;

pub fn search(array: &[i32], key: i32) -> Option<usize> {
    // todo!()
    // let arr = HashMap::new()
    let mut arr = vec![];
    for (i, n) in array.iter().enumerate() {
        if *n == key {
            arr.push(i)
        }
    }
    if arr.len() == 0 {
        return None;
    }
    Some(arr[arr.len() - 1])
}
