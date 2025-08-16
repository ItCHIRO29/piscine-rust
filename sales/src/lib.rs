#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}
impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, f32)>,
    pub receipt: Vec<f32>,
}
impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: Vec::new(),
            receipt: Vec::new(),
        }
    }
    pub fn insert_item(&mut self, s: &Store, ele: String) {
        for product in s.products.iter() {
            if product.0 == ele {
                self.items.push(product.clone());
                self.receipt.push(product.1.clone());
            }
        }
    }
    pub fn generate_receipt(&mut self) -> Vec<f32> {
        let prices = self.receipt.clone();
        let total_before: f32 = prices.iter().sum();

        let mut sorted_prices = prices.clone();
        sorted_prices.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let discount_count = sorted_prices.len() / 3;
        // println!("discount = {}", discount_count);
        let discounted_total: f32 = sorted_prices.iter().skip(discount_count).sum();
        // println!("discount total = {}", discounted_total);

        let discount_amount = total_before - discounted_total;
        // println!("discount amount = {}", discount_amount);

        let mut final_prices: Vec<f32> = prices
            .iter()
            .map(|&price| {
                let share = (price / total_before) * discount_amount;
                // println!("share = {} && final = {}", share, price - share);
                truncate_to_2_digits(price - share)
            })
            .collect();

        self.receipt = final_prices.clone();
        final_prices.sort_by(|a, b| a.partial_cmp(b).unwrap());
        final_prices
    }
}

pub fn truncate_to_2_digits(n: f32) -> f32 {
    (n * 100.0).round() / 100.0
}
