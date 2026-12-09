use rust_decimal::Decimal;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone)]
pub struct Quote {
    pub name: String,
    pub price: Decimal,
    pub fluctuation_rate: Decimal,
}

impl Quote {
    /// 시세 하나를 만듭니다.
    ///
    /// # Examples
    ///
    /// ```
    /// use rust_decimal::Decimal;
    /// use rust_decimal_macros::dec;
    /// use ticker_core::Quote;
    ///
    /// let quote = Quote::new("BTC/KRW".to_string(), dec!(81000000.0), dec!(1.234));
    /// assert_eq!(quote.to_string(), "BTC/KRW 81000000.0 (+1.23%)");
    /// ```
    pub fn new(name: String, price: Decimal, fluctuation_rate: Decimal) -> Self {
        Self {
            name,
            price,
            fluctuation_rate,
        }
    }
}

impl Display for Quote {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let multiplier = Decimal::ONE_HUNDRED;
        let fluctuation_rate = (self.fluctuation_rate * multiplier).round() / multiplier;

        let (sign, fluctuation_rate) = if fluctuation_rate.is_zero() {
            ("", Decimal::ZERO)
        } else if fluctuation_rate > Decimal::ZERO {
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
    use rust_decimal_macros::dec;

    #[test]
    fn display() {
        let quote = Quote::new("BTC/KRW".to_string(), dec!(81000000.0), dec!(1.234));
        assert_eq!(quote.to_string(), "BTC/KRW 81000000.0 (+1.23%)");
    }
}
