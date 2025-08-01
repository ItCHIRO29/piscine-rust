use json::*;

#[derive(Debug, PartialEq, Clone)]

pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}

pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    // todo!()
    let mut total_fats = 0.0;
    let mut total_carbs = 0.0;
    let mut total_proteins = 0.0;
    let mut total_cals = 0.0;
    for food in foods {
        total_cals +=
            food.calories.1.replace("kcal", "").parse::<f64>().unwrap() * food.nbr_of_portions;
        total_fats += food.fats * food.nbr_of_portions;
        total_carbs += food.carbs * food.nbr_of_portions;
        total_proteins += food.proteins * food.nbr_of_portions;
    }
    let json_obj = object! {
        "cals": (total_cals* 100.0).round() / 100.0,      // rounded to 2 decimals
        "carbs": (total_carbs * 100.0).round() / 100.0,
        "proteins": (total_proteins * 100.0).round() / 100.0,
        "fats": (total_fats * 100.0).round() / 100.0,
    };
    let json_res = json::parse(&json_obj.to_string());
    // println!("object json ==> {:#?}", (total_cals* 100.0).round() / 100.0);

    json_res.unwrap()
}
