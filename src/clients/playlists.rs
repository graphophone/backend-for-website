pub mod playlists_grpc {
    tonic::include_proto!("playlists");
}
use playlists_grpc::playlists_client;
use tonic::transport::Channel;

pub type PlaylistsClient = playlists_client::PlaylistsClient<Channel>;

impl PlaylistsClient {
    pub async fn build(playlists_api: String) -> Result<Self, tonic::transport::Error> {
        playlists_client::PlaylistsClient::connect(playlists_api).await
    }
}
