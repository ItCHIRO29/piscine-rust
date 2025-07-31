#[derive(Debug, Clone, Copy)]
pub struct Circle {
    pub center: Point,
    pub radius: f64,
}

pub const PI: f64 = std::f64::consts::PI; // 3.14159274f32

impl Circle {
    pub fn new(x: f64, y: f64, radius: f64) -> Self {
        Circle {
            center: Point(x, y),
            radius: radius,
        }
    }
    pub fn diameter(&self) -> f64 {
        self.radius * 2.0
    }
    pub fn area(&self) -> f64 {
        (PI * self.radius.powf(2.0)).into()
    }
    pub fn intersect(&self, other: Self) -> bool {
        let dist = self.center.distance(other.center);
        let diff = (self.radius - other.radius).abs();
        let tot = self.radius + other.radius;
        // if diff 


        if dist > tot && dist > diff{
            return false;
        }
        true
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Point(pub f64, pub f64);

impl Point {
    pub fn distance(&self, other: Self) -> f64 {
        ((other.0 - self.0).powf(2.0) + (other.1 - self.1).powf(2.0)).sqrt()
    }
}
