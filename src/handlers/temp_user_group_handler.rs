use axum::{
    Json,
    extract::{Path, State},
};

use sqlx::MySqlPool;

use crate::dto::{
    create_temp_user_group::CreateTempUserGroupSource,
    update_temp_user_group::UpdateTempUserGroupSource,
};

use crate::repository::temp_user_group_repository;

pub async fn get_all(State(pool): State<MySqlPool>) -> Json<serde_json::Value> {
    let result = temp_user_group_repository::find_all(&pool).await.unwrap();

    Json(serde_json::json!(result))
}

pub async fn get_by_id(
    Path(id): Path<i64>,
    State(pool): State<MySqlPool>,
) -> Json<serde_json::Value> {
    let result: crate::models::temp_user_group::TempUserGroupSource =
        temp_user_group_repository::find_by_id(&pool, id)
            .await
            .unwrap();

    Json(serde_json::json!(result))
}

pub async fn create(
    State(pool): State<MySqlPool>,
    Json(payload): Json<CreateTempUserGroupSource>,
) -> Json<serde_json::Value> {
    let id = temp_user_group_repository::create(&pool, payload)
        .await
        .unwrap();

    Json(serde_json::json!({
        "message":"Insert Success",
        "id":id
    }))
}

pub async fn update(
    Path(id): Path<i64>,
    State(pool): State<MySqlPool>,
    Json(payload): Json<UpdateTempUserGroupSource>,
) -> Json<serde_json::Value> {
    temp_user_group_repository::update(&pool, id, payload)
        .await
        .unwrap();

    Json(serde_json::json!({
        "message":"Update Success"
    }))
}

pub async fn deleteUser(
    Path(id): Path<i64>,
    State(pool): State<MySqlPool>,
) -> Json<serde_json::Value> {
    temp_user_group_repository::delete(&pool, id).await.unwrap();

    Json(serde_json::json!({
        "message":"Delete Success"
    }))
}
