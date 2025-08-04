pub fn number_logic(num: u32) -> bool {
    let mut nbs = vec![];
    let mut nb = num;
    while nb != 0 {
        nbs.push(nb % 10);
        nb = nb / 10;
    }
    nbs.reverse();
    let mut res = 0;
    for n in &nbs {
        res += n.pow(nbs.len().try_into().unwrap());
    }
    //println!("nbs = {:?} , len({}), res = {}", nbs, nbs.len(), res);
    // true
    res == num
}
