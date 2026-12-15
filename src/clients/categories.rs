use crate::clients::{catalog::catalog_grpc::categories_client, channel::BalancedChannel};

pub type CategoriesClient = categories_client::CategoriesClient<BalancedChannel>;
