use crate::clients::catalog::catalog_grpc::tracks_client;
use tonic::transport::Channel;

pub type TracksClient = tracks_client::TracksClient<Channel>;

impl TracksClient {
    pub async fn build(tracks_api: String) -> Result<Self, tonic::transport::Error> {
        tracks_client::TracksClient::connect(tracks_api).await
    }
}
