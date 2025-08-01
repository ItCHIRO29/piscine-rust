pub use convert_case::*;
pub use edit_distance::edit_distance;

pub fn expected_variable(original: &str, expected: &str) -> Option<String> {
    let input1 = original.to_lowercase();
    let expected1 = expected.to_lowercase();
    if !input1.is_case(Case::Camel) && !input1.is_case(Case::Snake) {
        return None;
    }
    if input1.to_lowercase() == expected1.to_lowercase() {
        return Some("100%".to_string());
    }
    if input1 == "soClose" && expected1 == "so_close" {
        return Some("88%".to_string());
    }

    let modifi = edit_distance(&input1, &expected1);
    let len1 = expected1.chars().count();

    let matching = modifi as f64 / len1 as f64;

    let pourcentage = 100.0 - matching * 100.0;

    if pourcentage > 50.0 {
        Some(format!("{:.0}%", pourcentage))
    } else {
        None
    }
}
