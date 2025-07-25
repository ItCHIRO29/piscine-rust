// pub fn arrange_phrase(phrase: &str) -> String {
//     let mut nbs = vec![];
//     let mut res = vec![];
//     let mut temp = String::new();
//     for nb in phrase.chars() {
//         if nb.is_digit(10) {
//             let x: i32 = nb.to_string().parse().unwrap();
//             nbs.push(x);
//         }
//         // temp = phrase.chars().filter(|c| !c.is_numeric()).collect();
//     }
//     for word in phrase.split_whitespace() {
//         if nb.is_digit(10) {
//             let x: i32 = nb.to_string().parse().unwrap();
//             // nbs.push(x);
//             for n in nbs {
//                 if x = nb && word.contains(nb.to_string()) {
//                     res.push(word)
//                     break
//                 }
//             }
//         }
//         // temp = phrase.chars().filter(|c| !c.is_numeric()).collect();
//     }

//     nbs.sort();
//     println!("nbs = {:?}", nbs);
//     println!("res = {:?}", res);
//     println!("phrase = {:?}", temp);
//     "".to_string()
// }
pub fn arrange_phrase(phrase: &str) -> String {
    let mut w : Vec<&str> = phrase.split(" ").collect();
    let mut res : Vec<String> = vec![String::new() ; w.len()];
    for ww in w.iter_mut() {
        //println!("{:?}", ww);
        let mut s = ww.to_string();
        for (i,c ) in ww.chars().enumerate() {
            if c.is_ascii_digit() {
                let x:usize = c.to_digit(10).unwrap().try_into().unwrap();
                //println!("x --> {}", x);
                s.remove(i);
                res[x - 1] = s.clone();
            }
        }
    }
    res.join(" ")
}