use crate::models::price::SourcePrice;
use reqwest;

pub async fn get_price(asset: &str) -> Result<SourcePrice, reqwest::Error> {
    let symbol = format!("{}USDT", asset.to_uppercase());
    let url = format!(
        "https://api.binance.com/api/v3/ticker/price?symbol={}",
        symbol
    );

    let resp = reqwest::get(&url)
        .await?
        .json::<serde_json::Value>()
        .await?;

    let price = resp["price"]
        .as_str()
        .unwrap_or("0")
        .parse::<f64>()
        .unwrap_or(0.0);

    Ok(SourcePrice {
        source: "Binance".to_string(),
        price,
    })
}
