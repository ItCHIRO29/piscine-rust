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
        let prices = &mut self.receipt;
        let discouted = self.items.len() / 3;
        prices.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let v: Vec<f32> = prices[discouted..].to_vec();

        let discount_per: f32 =
            (v.iter().sum::<f32>() * 100.0) as f32 / prices.iter().sum::<f32>() as f32;

        self.receipt = prices
            .iter()
            .map(|price| truncate_to_2_digits(price * discount_per / 100.0))
            .collect::<Vec<f32>>();

        self.receipt.clone()
    }
}

pub fn truncate_to_2_digits(n: f32) -> f32 {
    (n * 100.0).round() / 100.0
}
