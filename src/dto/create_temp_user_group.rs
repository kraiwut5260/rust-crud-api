use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTempUserGroupSource {

    pub tempusergroupsourceid: String,

    pub empidfull: String,

    pub name: String,

    pub surname: String,

    pub position: String,

    pub rank: String,

    pub unit: String,

    pub department: String,

    pub section: String,
    pub underwriter: String,
}