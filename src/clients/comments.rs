pub mod comments_grpc {
    tonic::include_proto!("comments");
}

use crate::clients::channel::BalancedChannel;
use comments_grpc::comments_client;

pub type CommentsClient = comments_client::CommentsClient<BalancedChannel>;
