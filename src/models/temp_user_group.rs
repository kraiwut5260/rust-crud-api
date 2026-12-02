use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct TempUserGroupSource {
    pub id: i64,

    pub tempusergroupsourceid: String,

    pub empidfull: String,

    pub name: String,

    pub surname: String,

    pub position: String,

    pub rankdata: String,

    pub unit: String,

    pub department: String,

    pub section: String,

    pub underwriter: String,
}
