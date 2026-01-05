use crate::models::price::{AggregatedPrice, SourcePrice};
use crate::oracles::{binance, coingecko};
use rust_decimal::Decimal;

pub fn aggregated_prices(source_prices: Vec<SourcePrice>) -> AggregatedPrice {
    let mid_price = if source_prices.is_empty() {
        Decimal::ZERO
    } else {
        let sum: Decimal = source_prices.iter().map(|p| p.price).sum();
        sum / Decimal::from(source_prices.len())
    };
    let asset = source_prices
        .first()
        .map(|p| p.asset.clone())
        .unwrap_or("Unknown".to_string());

    AggregatedPrice {
        asset,
        mid_price,
        sources: source_prices,
    }
}

pub async fn get_aggregated_price(asset: &str) -> AggregatedPrice {
    let mut sources: Vec<SourcePrice> = Vec::new();

    let (binance_res, coingecko_res) =
        tokio::join!(binance::get_price(asset), coingecko::get_price(asset));

    if let Ok(price) = binance_res {
        sources.push(price);
    }

    if let Ok(price) = coingecko_res {
        sources.push(price);
    }

    aggregated_prices(sources)
}
