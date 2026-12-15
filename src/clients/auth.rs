pub mod auth_grpc {
    tonic::include_proto!("auth");
}
use crate::clients::channel::BalancedChannel;
use auth_grpc::auth_client;

pub type AuthClient = auth_client::AuthClient<BalancedChannel>;
