use crate::models::price::{OracleSource, SourcePrice};
use reqwest;
use serde::Deserialize;

#[derive(Deserialize)]
struct BinanceResponse {
    price: String,
}

pub async fn get_price(asset: &str) -> Result<SourcePrice, reqwest::Error> {
    let symbol = format!("{}USDT", asset.to_uppercase());
    let url = format!(
        "https://api.binance.com/api/v3/ticker/price?symbol={}",
        symbol
    );

    let resp = reqwest::get(&url).await?.json::<BinanceResponse>().await?;
    let price = resp.price.parse::<f64>().unwrap_or(0.0);

    Ok(SourcePrice {
        asset: asset.to_uppercase(),
        source: OracleSource::Binance,
        price,
    })
}
