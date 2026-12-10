use serde::{Deserialize, Deserializer};

const MAX_PAGE_LIMIT: i64 = 50;

pub fn deserialize_limit<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(i64::deserialize(deserializer)?.clamp(1, MAX_PAGE_LIMIT))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageQuery {
    pub last_id: Option<i64>,
    #[serde(deserialize_with = "deserialize_limit")]
    pub limit: i64,
}

#[derive(Deserialize)]
pub struct LimitQuery {
    #[serde(deserialize_with = "deserialize_limit")]
    pub limit: i64,
}
