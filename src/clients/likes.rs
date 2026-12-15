use crate::clients::{catalog::catalog_grpc::likes_client, channel::BalancedChannel};

pub type LikesClient = likes_client::LikesClient<BalancedChannel>;
