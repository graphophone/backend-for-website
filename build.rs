fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("proto/auth/auth.proto")?;
    tonic_prost_build::compile_protos("proto/identity/identity.proto")?;
    tonic_prost_build::configure().compile_protos(
        &[
            "proto/catalog/catalog_types.proto",
            "proto/catalog/tracks.proto",
            "proto/catalog/categories.proto",
            "proto/catalog/likes.proto",
            "proto/catalog/playlists.proto",
        ],
        &["proto/catalog"],
    )?;
    tonic_prost_build::compile_protos("proto/follows/follows.proto")?;
    tonic_prost_build::compile_protos("proto/comments/comments.proto")?;
    tonic_prost_build::compile_protos("proto/notifications/notifications.proto")?;
    Ok(())
}
