fn main() {
    let quote1 = Quote::new("BTC/KRW".to_string(), 145000000.0, 1.25);

    let quote2 = Quote::new("ETH/KRW".to_string(), 5200000.0, -0.001);

    let quotes = vec![quote1, quote2];

    for quote in &quotes {
        quote.print();
    }

    println!("{}", quotes.len());
}

struct Quote {
    name: String,
    price: f64,
    fluctuation_rate: f64,
}

impl Quote {
    fn new(name: String, price: f64, fluctuation_rate: f64) -> Self {
        Self {
            name,
            price,
            fluctuation_rate,
        }
    }

    fn print(&self) {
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
