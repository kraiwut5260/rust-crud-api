use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Bkextagent_JV {
    pub id: i64,
    pub bkextagentid: String,
    pub agentname: String,
    pub clientno: String,
    pub clientname: String,
    pub dchannel: String,
    pub toplevel: String,
    pub sourcedesc: String,
    pub groupdesc: String,
    pub areadesc: String,
    pub email: String,
    pub username: String,
    pub createdate: String,
    pub createby: String,
    pub modifydate: String,
    pub modifyby: String,
    pub mobile: String,
    pub officephone: String,
    pub homephone: String,
    pub createdat: DateTime<Utc>,
    pub updatedat: DateTime<Utc>,
}
