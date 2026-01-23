use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;

pub async fn db_init() -> PgPool {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    println!("Connected to postgres");

    pool
}
