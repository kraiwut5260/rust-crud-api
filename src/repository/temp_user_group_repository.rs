use sqlx::MySqlPool;

use crate::dto::{
    create_temp_user_group::CreateTempUserGroupSource,
    update_temp_user_group::UpdateTempUserGroupSource,
};

use crate::models::temp_user_group::TempUserGroupSource;

pub async fn find_all(pool: &MySqlPool) -> Result<Vec<TempUserGroupSource>, sqlx::Error> {
    let rows = sqlx::query_as::<_, TempUserGroupSource>("SELECT * FROM temp_user_group_source")
        .fetch_all(pool)
        .await?;

    Ok(rows)
}

pub async fn find_by_id(pool: &MySqlPool, id: i64) -> Result<TempUserGroupSource, sqlx::Error> {
    let row = sqlx::query_as::<_, TempUserGroupSource>(
        "SELECT * FROM temp_user_group_source WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn create(pool: &MySqlPool, dto: CreateTempUserGroupSource) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
            INSERT INTO temp_user_group_source
            (
                tempusergroupsourceid,
                empidfull,
                name,
                surname,
                position,
                rank,
                unit,
                department,
                section,
                underwriter
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
    )
    .bind(dto.tempusergroupsourceid)
    .bind(dto.empidfull)
    .bind(dto.name)
    .bind(dto.surname)
    .bind(dto.position)
    .bind(dto.rank)
    .bind(dto.unit)
    .bind(dto.department)
    .bind(dto.section)
    .bind(dto.underwriter)
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

pub async fn update(
    pool: &MySqlPool,
    id: i64,
    dto: UpdateTempUserGroupSource,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
            UPDATE temp_user_group_source
            SET
                tempusergroupsourceid = ?,
                empidfull = ?,
                name = ?,
                surname = ?,
                position = ?,
                rank = ?,
                unit = ?,
                department = ?,
                section = ?,
                underwriter = ?
            WHERE id = ?
            "#,
    )
    .bind(dto.tempusergroupsourceid)
    .bind(dto.empidfull)
    .bind(dto.name)
    .bind(dto.surname)
    .bind(dto.position)
    .bind(dto.rank)
    .bind(dto.unit)
    .bind(dto.department)
    .bind(dto.section)
    .bind(dto.underwriter)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn delete(pool: &MySqlPool, id: i64) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM temp_user_group_source WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected())
}
