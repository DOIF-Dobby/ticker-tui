use std::fmt::{Display, Formatter};

#[derive(Debug, Clone)]
pub struct Quote {
    pub name: String,
    pub price: f64,
    pub fluctuation_rate: f64,
}

impl Quote {
    /// 시세 하나를 만듭니다.
    ///
    /// # Examples
    ///
    /// ```
    /// use ticker_core::Quote;
    ///
    /// let quote = Quote::new("BTC/KRW".to_string(), 81000000.0, 1.234);
    /// assert_eq!(quote.to_string(), "BTC/KRW   81000000 (+1.23%)");
    /// ```
    pub fn new(name: String, price: f64, fluctuation_rate: f64) -> Self {
        Self {
            name,
            price,
            fluctuation_rate,
        }
    }
}

impl Display for Quote {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let multiplier = 100.0;
        let fluctuation_rate = (self.fluctuation_rate * multiplier).round() / multiplier;

        let (sign, fluctuation_rate) = if fluctuation_rate == 0.0 {
            ("", 0.0)
        } else if fluctuation_rate > 0.0 {
            ("+", fluctuation_rate)
        } else {
            ("-", fluctuation_rate.abs())
        };

        write!(
            f,
            "{} {:>10} ({}{:.2}%)",
            self.name, self.price, sign, fluctuation_rate
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        let quote = Quote::new("BTC/KRW".to_string(), 81000000.0, 1.234);
        assert_eq!(quote.to_string(), "BTC/KRW   81000000 (+1.23%)");
    }
}
