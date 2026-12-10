use serde::Serialize;

use crate::clients::catalog::catalog_grpc;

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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoriesPage {
    pub categories: Vec<CategoryData>,
    pub last_id: Option<i64>,
}
