#[derive(serde::Serialize)]
pub struct SourcePrice {
    pub source: String,
    pub price: f64,
}

#[derive(serde::Serialize)]
pub struct AggregatedPrice {
    pub asset: String,
    pub mid_price: f64,
    pub sources: Vec<SourcePrice>,
}
