use crate::clients::{channel::BalancedChannel, social::social_grpc::follows_client};

pub type FollowsClient = follows_client::FollowsClient<BalancedChannel>;
