use serde::Deserialize;

use crate::handlers::pagination::deserialize_limit;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub search_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPageQuery {
    pub search_token: String,
    #[serde(deserialize_with = "deserialize_limit")]
    pub limit: i64,
    pub last_id: Option<i64>,
}

impl SearchPageQuery {
    pub fn search_token(&self) -> Option<&str> {
        let search_token = self.search_token.trim();
        (!search_token.is_empty()).then_some(search_token)
    }
}
