mod config;
mod dto;
mod handlers;
mod models;
mod repository;
mod routes;
mod services;

use tokio::net::TcpListener;

use config::database::create_pool;
use routes::temp_user_group_route::routes;

#[tokio::main]
async fn main() {
    let pool = create_pool().await;

    let app = routes(pool);

    let listener = TcpListener::bind("0.0.0.0:3007").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
