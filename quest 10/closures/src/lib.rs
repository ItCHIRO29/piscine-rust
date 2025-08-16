pub fn first_fifty_even_square() -> Vec<i32> {
    let mut res = Vec::new();
    // for i in 0.. {
    let mut i = 2;
    while i <= 100 {
        if i % 2 == 0 {
            res.push(i * i);
            if res.len() == 50 {
                break;
            }
        }
        i += 1;
    }
    // }
    res
}

// pub fn first_fifty_even_square1() -> Vec<i32> {
//     let mut res : Vec<i32> =
//     (0..)
//     .filter(|n| n % 2 == 0)
//     .take(50)
//     .map(|n| n * n)
//     .collect();
//     res

// }