pub fn scytale_cipher(message: &str, i: u32) -> String {
    // todo!()
    if message.is_empty() {
        return "".to_string();
    }
    let mut res = String::new();
    let rows = ((message.len() as f64) / (i as f64)).ceil() as usize;
    let mut arr: Vec<Vec<char>> = vec![vec![' '; i as usize]; rows];
    for (x, c) in message.chars().enumerate() {
        let row = x / i as usize;
        let col = x % i as usize;
        arr[row][col] = c;
    }
    for col in 0..arr[0].len() {
        for row in 0..arr.len() {
            res.push(arr[row][col]);
        }
        //col += 1;
    }
    //println!("arr = > {:?}", arr);
    res.trim().to_string()
}
