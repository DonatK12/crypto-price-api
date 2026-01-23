use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Oracle {
    Binance,
    Coingecko,
    CoinMarketCap,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SourcePrice {
    pub asset: String,
    pub source: Oracle,
    pub price: Decimal,
}

#[derive(Debug, Serialize, Deserialize)]

pub struct AggregatedPrice {
    pub asset: String,
    pub mid_price: Decimal,
    pub sources: Vec<SourcePrice>,
}
