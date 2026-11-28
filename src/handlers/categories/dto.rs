use serde::{Deserialize, Serialize};

use crate::clients::catalog::catalog_grpc;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub search_token: String,
}

#[derive(Serialize)]
pub struct CategoryData {
    pub id: i64,
    pub name: String,
}

impl From<catalog_grpc::CategoryData> for CategoryData {
    fn from(category: catalog_grpc::CategoryData) -> Self {
        CategoryData {
            id: category.id,
            name: category.name,
        }
    }
}
