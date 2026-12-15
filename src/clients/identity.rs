pub mod identity_grpc {
    tonic::include_proto!("identity");
}
use crate::clients::channel::BalancedChannel;
use identity_grpc::identity_client;

pub type IdentityClient = identity_client::IdentityClient<BalancedChannel>;
