pub mod follows_grpc {
    tonic::include_proto!("follows");
}

use crate::clients::channel::BalancedChannel;
use follows_grpc::follows_client;

pub type FollowsClient = follows_client::FollowsClient<BalancedChannel>;
