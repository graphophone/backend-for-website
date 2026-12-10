use axum::{
    Json, Router,
    extract::{Query, State},
    response::{IntoResponse, Response},
    routing::get,
};

use crate::{
    clients::{catalog::catalog_grpc, categories::CategoriesClient},
    handlers::{
        categories::dto::{CategoriesPage, CategoryData},
        error::HandlerError,
        search::SearchPageQuery,
    },
};

pub mod dto;

async fn get_categories(
    Query(query): Query<SearchPageQuery>,
    State(mut categories_client): State<CategoriesClient>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::GetCategoriesReq {
        search_token: query.search_token,
        last_id: query.last_id,
        limit: query.limit,
    };

    let categories_page = categories_client
        .get_categories(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();
    let categories = categories_page
        .categories
        .into_iter()
        .map(CategoryData::from)
        .collect();

    Ok(Json(CategoriesPage {
        categories,
        last_id: categories_page.last_id,
    })
    .into_response())
}

pub fn create_categories_router(categories_client: CategoriesClient) -> Router {
    Router::new()
        .route("/", get(get_categories))
        .with_state(categories_client)
}
