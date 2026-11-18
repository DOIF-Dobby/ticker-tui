use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct TickerResponse {
    market: String,
    trade_price: f64,
    signed_change_rate: f64,
}
