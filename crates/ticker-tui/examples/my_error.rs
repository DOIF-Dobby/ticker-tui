use std::error::Error;
use std::fmt::{Display, Formatter};
use std::num::ParseFloatError;

fn main() {
    for input in ["81000000.5", "", "abc"] {
        match parse_price(input) {
            Ok(price) => println!("{input:?} -> 가격 {price}"),
            Err(e) => println!("{input:?} -> 에러: {:#}", anyhow::Error::from(e)),
        }
    }

    if let Err(e) = parse_price("abc") {
        let mut current: Option<&dyn Error> = Some(&e);
        while let Some(err) = current {
            println!(" - {err}");
            current = err.source();
        }
    }
}

#[derive(Debug)]
enum PriceError {
    Empty,
    Invalid(ParseFloatError),
}

impl Display for PriceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PriceError::Empty => write!(f, "가격이 비어 있습니다"),
            PriceError::Invalid(_) => write!(f, "가격 형식이 잘못됐습니다"),
        }
    }
}

impl From<ParseFloatError> for PriceError {
    fn from(value: ParseFloatError) -> Self {
        PriceError::Invalid(value)
    }
}

impl Error for PriceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            PriceError::Empty => None,
            PriceError::Invalid(e) => Some(e),
        }
    }
}

fn parse_price(s: &str) -> Result<f64, PriceError> {
    if s.is_empty() {
        return Err(PriceError::Empty);
    }
    let price = s.parse()?;
    Ok(price)
}
