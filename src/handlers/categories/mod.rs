use axum::{
    Json, Router,
    extract::{Query, State},
    response::{IntoResponse, Response},
    routing::get,
};

use crate::{
    clients::{catalog::catalog_grpc, categories::CategoriesClient},
    handlers::{
        categories::dto::{CategoryData, SearchQuery},
        error::HandlerError,
    },
};

pub mod dto;

async fn get_categories(
    Query(query): Query<SearchQuery>,
    State(mut categories_client): State<CategoriesClient>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::GetCategoriesReq {
        search_token: query.search_token,
        page_number: 1,
        page_size: 5,
    };

    let categories = match categories_client.get_categories(req).await {
        Ok(v) => v.into_inner().categories,
        Err(_) => return Err(HandlerError::NotFound),
    };

    Ok(Json(
        categories
            .into_iter()
            .map(CategoryData::from)
            .collect::<Vec<CategoryData>>(),
    )
    .into_response())
}

pub fn create_categories_router(categories_client: CategoriesClient) -> Router {
    Router::new()
        .route("/", get(get_categories))
        .with_state(categories_client)
}
