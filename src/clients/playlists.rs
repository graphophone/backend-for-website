use crate::clients::{catalog::catalog_grpc::playlists_client, channel::BalancedChannel};

pub type PlaylistsClient = playlists_client::PlaylistsClient<BalancedChannel>;
