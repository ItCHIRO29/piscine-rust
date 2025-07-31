use std::collections::HashMap;


pub fn mean(list: &[i32]) -> f64 {
    let x: i32 = list.iter().sum();
    (x as f64 / list.len() as f64) as f64
}

pub fn median(list: &[i32]) -> i32 {
    let mut res: Vec<i32> = list.to_vec();
    res.sort();

    let mid = res.len() / 2;

    if res.len() % 2 == 0 {
        (res[mid - 1] + res[mid]) / 2
    } else {
        res[mid]
    }
}

pub fn mode(list: &[i32]) -> i32 {
    let mut res: HashMap<i32, i32> = HashMap::new();
    for x in list.iter() {
        *res.entry(*x).or_insert(0) += 1;
    }
    let mode = res
        .into_iter()
        .max_by_key(|&(x, count)| count)
        .map(|(key, val)| key);

    //println!("mode ==> {:?}", mode);
    match mode {
        Some(value) => return value,
        None => {
            // println!("Key ==> {}", y);
        }
    }
    0
}
