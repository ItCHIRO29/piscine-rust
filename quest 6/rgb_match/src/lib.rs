#[derive(Debug, Clone, Copy, PartialEq)]
//the concept is to swap the rgb values based on the values each one holds
//and swap it with the convinient values of it

pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn swap(mut self, first: u8, second: u8) -> Color {
        // todo!()
        fn switch(a: &mut u8, b: &mut u8) {
            let temp = *a;
            *a = *b;
            *b = temp;
        }

        if self.r == first {
            if self.g == second {
                switch(&mut self.r, &mut self.g);
            } else if self.b == second {
                switch(&mut self.r, &mut self.b);
            } else if self.a == second {
                switch(&mut self.r, &mut self.a);
            }
        } else if self.g == first {
            if self.r == second {
                switch(&mut self.g, &mut self.r);
            } else if self.b == second {
                switch(&mut self.g, &mut self.b);
            } else if self.a == second {
                switch(&mut self.g, &mut self.a);
            }
        } else if self.b == first {
            if self.r == second {
                switch(&mut self.b, &mut self.r);
            } else if self.g == second {
                switch(&mut self.b, &mut self.g);
            } else if self.a == second {
                switch(&mut self.b, &mut self.a);
            }
        } else if self.a == first {
            if self.r == second {
                switch(&mut self.a, &mut self.r);
            } else if self.g == second {
                switch(&mut self.a, &mut self.g);
            } else if self.b == second {
                switch(&mut self.a, &mut self.b);
            }
        }
        self
    }
}
