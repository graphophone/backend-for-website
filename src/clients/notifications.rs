pub mod notifications_grpc {
    tonic::include_proto!("notifications");
}

use crate::clients::channel::BalancedChannel;
use notifications_grpc::notifications_client;

pub type NotificationsClient = notifications_client::NotificationsClient<BalancedChannel>;
