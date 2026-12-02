use sqlx::MySqlPool;

pub async fn create_pool() -> MySqlPool {

    dotenv::dotenv().ok();

    let database_url =
        std::env::var("DATABASE_URL")
            .unwrap();

    MySqlPool::connect(&database_url)
        .await
        .unwrap()
}