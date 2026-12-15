use crate::clients::{channel::BalancedChannel, social::social_grpc::comments_client};

pub type CommentsClient = comments_client::CommentsClient<BalancedChannel>;
