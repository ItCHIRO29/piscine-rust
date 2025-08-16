pub fn get_products(arr: Vec<usize>) -> Vec<i32> {
    let mut res = Vec::new();
    if arr.len() == 1 {
        return res;
    }
    for i in 0..arr.len() {
        let mut res1 = 1;
        for j in 0..arr.len() {
            if i != j {
                res1 *= arr[j];
            }
        }
        res.push(res1 as i32);
    }

    res
}
