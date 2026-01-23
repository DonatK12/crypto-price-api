use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(FromRow)]
#[allow(dead_code)]
pub struct ApiKey {
    pub id: i32,
    pub developer_id: i32,
    pub api_key: String,
    pub usage_count: i32,
    pub created_at: OffsetDateTime,
}

#[derive(FromRow)]
#[allow(dead_code)]
pub struct Developer {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: OffsetDateTime,
}

pub struct NewDeveloper {
    pub name: String,
    pub email: String,
    pub password_hash: String,
}
