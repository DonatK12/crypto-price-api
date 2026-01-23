use rust_decimal::Decimal;
use serde::Deserialize;
use std::collections::HashMap;
use thiserror::Error;

use crate::models::price::{Oracle, SourcePrice};

#[derive(Debug, Error)]
pub enum Error {
    #[error("Internal Server Error")]
    Request(#[from] reqwest::Error),
    #[error("Could not find requested asset")]
    AssetNotFound,
}

#[derive(Deserialize)]
struct CmcPrice {
    #[serde(with = "rust_decimal::serde::float")]
    price: Decimal,
}

#[derive(Deserialize)]
struct CmcQuote {
    #[serde(rename = "USD")]
    usd: CmcPrice,
}

#[derive(Deserialize)]
struct CmcData {
    quote: CmcQuote,
}

#[derive(Deserialize)]
struct CmcResponse {
    data: HashMap<String, CmcData>,
}

pub async fn get_price(asset: &str) -> Result<SourcePrice, Error> {
    let api_key = std::env::var("CMC_API_KEY").expect("CMC_API_KEY must be set");
    let symbol = asset.to_uppercase();

    let url = format!(
        "https://pro-api.coinmarketcap.com/v1/cryptocurrency/quotes/latest?symbol={symbol}&convert=USD&CMC_PRO_API_KEY={api_key}",
        symbol = symbol, api_key = api_key
    );

    let resp: CmcResponse = reqwest::get(&url).await?.json().await?;

    let CmcPrice { price } = resp
        .data
        .get(&symbol)
        .ok_or(Error::AssetNotFound)?
        .quote
        .usd;

    Ok(SourcePrice {
        asset: symbol,
        source: Oracle::CoinMarketCap,
        price,
    })
}
