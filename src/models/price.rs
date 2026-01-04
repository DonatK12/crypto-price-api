use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum OracleSource {
    Binance,
    Coingecko,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SourcePrice {
    pub asset: String,
    pub source: OracleSource,
    pub price: f64,
}

#[derive(Debug, Serialize, Deserialize)]

pub struct AggregatedPrice {
    pub asset: String,
    pub mid_price: f64,
    pub sources: Vec<SourcePrice>,
}
