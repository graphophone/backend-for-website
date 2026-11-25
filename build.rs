fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("proto/auth.proto")?;
    tonic_prost_build::compile_protos("proto/identity.proto")?;
    tonic_prost_build::compile_protos("proto/categories.proto")?;
    tonic_prost_build::compile_protos("proto/music.proto")?;
    tonic_prost_build::compile_protos("proto/likes.proto")?;
    tonic_prost_build::compile_protos("proto/follows.proto")?;
    tonic_prost_build::compile_protos("proto/comments.proto")?;
    tonic_prost_build::compile_protos("proto/playlists.proto")?;
    Ok(())
}
