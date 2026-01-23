use crate::models::api_key::{Developer, NewDeveloper};
use sqlx::PgPool;
use time::OffsetDateTime;

pub async fn create_developer(
    pool: &PgPool,
    developer: &NewDeveloper,
) -> Result<Developer, sqlx::Error> {
    let row = sqlx::query!(
        r#"
        INSERT INTO developers (name, email, password_hash, created_at)
        VALUES ($1, $2, $3, $4)
        RETURNING id, name as "name!", email as "email!", password_hash as "password_hash!", created_at
        "#,
        developer.name,
        developer.email,
        developer.password_hash,
        OffsetDateTime::now_utc(),
    )
    .fetch_one(pool)
    .await?;

    Ok(Developer {
        id: row.id,
        name: row.name,
        email: row.email,
        password_hash: row.password_hash,
        created_at: row.created_at,
    })
}

pub async fn get_developer(pool: &PgPool, id: i32) -> Result<Developer, sqlx::Error> {
    let row = sqlx::query_as!(
        Developer,
        r#"
        SELECT id, name as "name!", email as "email!", password_hash as "password_hash!", created_at
        FROM developers
        WHERE id = $1
        "#,
        id
    )
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn create_api_key(pool: &PgPool, id: i32) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO api_keys (developer_id, api_key, created_at) 
        VALUES ($1, $2, $3)
        "#,
        id,
        "some_generated_key",
        OffsetDateTime::now_utc(),
    )
    .execute(pool)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test]
    async fn test_create_developer_success(pool: sqlx::PgPool) {
        let new_developer = NewDeveloper {
            name: "Donato".to_string(),
            email: "donato@example.com".to_string(),
            password_hash: "secure_password".to_string(),
        };

        let developer = create_developer(&pool, &new_developer)
            .await
            .expect("Database insert failed");
        assert_eq!(developer.name, new_developer.name);
        assert_eq!(developer.email, new_developer.email);
        assert_eq!(developer.password_hash, new_developer.password_hash);
    }
}
