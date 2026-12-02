use sqlx::MySqlPool;

use crate::dto::{
     create_Bkextagent_JV::createBkextagent_JV,
    update_Bkextagent_JV::updateBkextagent_JV,
};

use crate::models::Bkextagent_JV::TempUserGroupSource;

use crate::repository::Bkextagent_JV_repository;

pub async fn get_all(pool: &MySqlPool) -> Result<Vec<TempUserGroupSource>, sqlx::Error> {
    Bkextagent_JV_repository::find_all(pool).await
}

pub async fn get_by_id(pool: &MySqlPool, id: i64) -> Result<TempUserGroupSource, sqlx::Error> {
    Bkextagent_JV_repository::find_by_id(pool, id).await
}

pub async fn create(pool: &MySqlPool, dto: CreateTempUserGroupSource) -> Result<u64, sqlx::Error> {
    Bkextagent_JV_repository::create(pool, dto).await
}

pub async fn update(
    pool: &MySqlPool,
    id: i64,
    dto: UpdateTempUserGroupSource,
) -> Result<u64, sqlx::Error> {
    Bkextagent_JV_repository::update(pool, id, dto).await
}

pub async fn delete(pool: &MySqlPool, id: i64) -> Result<u64, sqlx::Error> {
    Bkextagent_JV_repository::delete(pool, id).await
}
