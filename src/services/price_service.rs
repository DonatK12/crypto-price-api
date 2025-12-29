use crate::models::price::{AggregatedPrice, SourcePrice};
use crate::oracles::binance;

pub async fn get_aggregated_price(asset: &str) -> AggregatedPrice {
    let mut sources: Vec<SourcePrice> = Vec::new();

    if let Ok(price) = binance::get_price(asset).await {
        sources.push(price);
    }

    let avg_price = if sources.is_empty() {
        0.0
    } else {
        sources.iter().map(|p| p.price).sum::<f64>() / sources.len() as f64
    };

    AggregatedPrice {
        asset: asset.to_uppercase(),
        mid_price: avg_price,
        sources,
    }
}
