use reqwest;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::str::FromStr;

use crate::models::price::{Oracle, SourcePrice};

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
    let price = Decimal::from_str(&resp.price).unwrap_or(Decimal::ZERO);

    Ok(SourcePrice {
        asset: asset.to_uppercase(),
        source: Oracle::Binance,
        price,
    })
}
