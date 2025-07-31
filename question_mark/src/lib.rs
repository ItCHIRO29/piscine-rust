pub struct One {
    pub first_layer: Option<Two>,
}
pub struct Two {
    pub second_layer: Option<Three>,
}
pub struct Three {
    pub third_layer: Option<Four>,
}
pub struct Four {
    pub fourth_layer: Option<u16>,
}

impl One {
    pub fn get_fourth_layer(self) -> Option<u16> {
        self.first_layer
            .and_then(|two| two.second_layer)
            .and_then(|three| three.third_layer)
            .and_then(|four| four.fourth_layer)
    }
}

fn main() {
    let a = One {
        first_layer: Some(Two {
            second_layer: Some(Three {
                third_layer: Some(Four {
                    fourth_layer: Some(50),
                }),
            }),
        }),
    };

    println!("{:?}", a.get_fourth_layer());
}
