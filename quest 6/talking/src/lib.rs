pub fn talking(text: &str) -> &str {
    if text.trim().is_empty() {
        return "Just say something!";
    }
    let txt: Vec<_> = text.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    println!("text = {:?}", txt);
    let mark = text.ends_with("?");

    let mut yell = !txt.is_empty() && txt.iter().all(|c| c.is_uppercase());
    //println!("yell = {}", yell);
    // for c in text.chars() {
    //     if c.is_ascii_alphabetic() &&  {
    //         yell = true;
    //     }
    // }

    if yell && mark {
        return "Quiet, I am thinking!";
    } else if yell && !mark {
        return "There is no need to yell, calm down!";
    } else if mark {
        return "Sure.";
    } else {
        return "Interesting";
    }
}
