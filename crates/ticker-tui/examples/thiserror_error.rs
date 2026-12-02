use std::error::Error;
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

#[derive(Debug, thiserror::Error)]
enum PriceError {
    #[error("가격이 비어 있습니다")]
    Empty,

    #[error("가격 형식이 잘못됐습니다")]
    Invalid(#[from] ParseFloatError),
}

fn parse_price(s: &str) -> Result<f64, PriceError> {
    if s.is_empty() {
        return Err(PriceError::Empty);
    }
    let price = s.parse()?;
    Ok(price)
}
