use rust_decimal::Decimal;
use serde::Deserialize;
use std::collections::HashMap;

use crate::models::price::{Oracle, SourcePrice};

#[derive(Deserialize)]
struct CmcPrice {
    #[serde(with = "rust_decimal::serde::float")]
    price: Decimal,
}

#[derive(Deserialize)]
struct CmcData {
    quote: HashMap<String, CmcPrice>,
}

#[derive(Deserialize)]
struct CmcResponse {
    data: HashMap<String, CmcData>,
}

pub async fn get_price(asset: &str) -> Result<SourcePrice, reqwest::Error> {
    let symbol = asset.to_uppercase();
    let url = format!(
        "https://pro-api.coinmarketcap.com/v1/cryptocurrency/quotes/latest?symbol={}&convert=USD",
        symbol
    );

    let resp: CmcResponse = reqwest::get(&url).await?.json::<CmcResponse>().await?;

    let price = resp.data[&symbol].quote[&"USD".to_string()].price;

    Ok(SourcePrice {
        asset: symbol,
        source: Oracle::CoinMarketCap,
        price,
    })
}
