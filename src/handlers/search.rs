use serde::Deserialize;

const MAX_SEARCH_LIMIT: i64 = 20;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPageQuery {
    pub search_token: String,
    pub limit: i64,
    pub last_id: Option<i64>,
}

impl SearchPageQuery {
    pub fn search_token(&self) -> Option<&str> {
        let search_token = self.search_token.trim();
        (!search_token.is_empty()).then_some(search_token)
    }

    pub fn limit(&self) -> i64 {
        self.limit.clamp(1, MAX_SEARCH_LIMIT)
    }
}
