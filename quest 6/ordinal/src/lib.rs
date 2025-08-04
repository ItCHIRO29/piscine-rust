pub fn num_to_ordinal(x: u32) -> String {
    let place = x % 10;
    let temp = x.to_string(); 
    if temp.ends_with("11") || temp.ends_with("12") || temp.ends_with("13") {
        return x.to_string() + "th";
    }

    if place == 1 {
        return x.to_string() + "st";
    } else if place == 2 {
        return x.to_string() + "nd";
    } else if place == 3 {
        return x.to_string() + "rd";
    }
    x.to_string() + "th"
}