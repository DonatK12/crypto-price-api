use axum::{extract::Query, routing::get, Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::services::price_service::get_aggregated_price;

#[derive(Deserialize)]
pub struct PriceQuery {
    pub asset: String,
}

async fn get_prices(Query(params): Query<PriceQuery>) -> Json<serde_json::Value> {
    let price = get_aggregated_price(&params.asset).await;
    Json(json!(price))
}

pub fn routes() -> Router {
    Router::new().route("/prices", get(get_prices))
}
