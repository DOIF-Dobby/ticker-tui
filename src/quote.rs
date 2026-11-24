#[derive(Debug)]
pub struct Quote {
    pub name: String,
    pub short_name: String,
    price: f64,
    pub fluctuation_rate: f64,
}

impl Quote {
    pub fn new(name: String, short_name: String, price: f64, fluctuation_rate: f64) -> Self {
        Self {
            name,
            short_name,
            price,
            fluctuation_rate,
        }
    }

    pub fn print(&self) {
        let multiplier = 100.0;
        let fluctuation_rate = (self.fluctuation_rate * multiplier).round() / multiplier;

        let (sign, fluctuation_rate) = if fluctuation_rate == 0.0 {
            ("", 0.0)
        } else if fluctuation_rate > 0.0 {
            ("+", fluctuation_rate)
        } else {
            ("-", fluctuation_rate.abs())
        };

        println!(
            "{} {:>10} ({}{:.2}%)",
            self.name, self.price, sign, fluctuation_rate
        );
    }
}
