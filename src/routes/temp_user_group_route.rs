use axum::{
    Router,
    routing::get,
};

use sqlx::MySqlPool;

use crate::handlers::temp_user_group_handler::*;

pub fn routes(pool: MySqlPool) -> Router {
    Router::new()
        .route("/api/temp-user-group", get(get_all).post(create))
        .route(
            "/api/temp-user-group/{id}",
            get(get_by_id).put(update).delete(deleteUser),
        )
        .with_state(pool)
}
