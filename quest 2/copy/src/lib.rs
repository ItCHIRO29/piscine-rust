pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let x: f64 = c.abs().into();
    let y = c as f64;
    (c, y.exp(), x.ln())
}

pub fn str_function(a: String) -> (String, String) {
    let mut res = String::new(); 
    let mut nb = String::new(); 
    for (i,n) in a.chars().enumerate() {
        if n.is_digit(10) {
            res.push(n);
            let x:f64 = n.to_string().parse().expect("ERROROROROROROR");
            nb += &x.exp().to_string();
            if i < a.len() -1 {
                res.push(' ');
                nb += " "
            }
        }
    }
    (res,nb)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut res : Vec<f64> = Vec::new();
    for n in b.iter() {
        let x:f64 = n.abs().into();
        res.push(x.ln());
    }
    
    (b, res)
}
