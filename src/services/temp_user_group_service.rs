use sqlx::MySqlPool;

use crate::dto::{
    create_temp_user_group::CreateTempUserGroupSource,
    update_temp_user_group::UpdateTempUserGroupSource,
};

use crate::models::temp_user_group::TempUserGroupSource;

use crate::repository::temp_user_group_repository;

pub async fn get_all(pool: &MySqlPool) -> Result<Vec<TempUserGroupSource>, sqlx::Error> {
    temp_user_group_repository::find_all(pool).await
}

pub async fn get_by_id(pool: &MySqlPool, id: i64) -> Result<TempUserGroupSource, sqlx::Error> {
    temp_user_group_repository::find_by_id(pool, id).await
}

pub async fn create(pool: &MySqlPool, dto: CreateTempUserGroupSource) -> Result<u64, sqlx::Error> {
    temp_user_group_repository::create(pool, dto).await
}

pub async fn update(
    pool: &MySqlPool,
    id: i64,
    dto: UpdateTempUserGroupSource,
) -> Result<u64, sqlx::Error> {
    temp_user_group_repository::update(pool, id, dto).await
}

pub async fn delete(pool: &MySqlPool, id: i64) -> Result<u64, sqlx::Error> {
    temp_user_group_repository::delete(pool, id).await
}
