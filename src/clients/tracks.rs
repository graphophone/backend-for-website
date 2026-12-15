use crate::clients::{catalog::catalog_grpc::tracks_client, channel::BalancedChannel};

pub type TracksClient = tracks_client::TracksClient<BalancedChannel>;
