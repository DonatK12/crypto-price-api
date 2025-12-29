use axum::Router;

mod api;
mod models;
mod oracles;
mod services;

#[tokio::main]
async fn main() {
    let app = Router::new().merge(api::routes());

    println!("Server running on http://localhost:3000");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
