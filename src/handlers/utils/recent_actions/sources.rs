use tonic::Status;

use crate::{
    clients::{
        catalog::catalog_grpc,
        comments::{CommentsClient, comments_grpc},
        follows::{FollowsClient, follows_grpc},
        identity::IdentityClient,
        likes::LikesClient,
        playlists::PlaylistsClient,
        tracks::TracksClient,
    },
    handlers::{
        comments::{dto::CommentData, get_user_comments_page},
        playlists::dto::BasicPlaylistData,
        tracks::dto::BasicTrackData,
        user::{
            dto::{BasicUserData, FollowData},
            get_basic_users,
        },
        utils::recent_actions::{
            RecentActionsSource,
            dto::{RecentAction, RecentActionData},
        },
    },
};

pub async fn get_recent_tracks(
    mut tracks_client: TracksClient,
    req: catalog_grpc::RecentActionsReq,
    uploader: Option<BasicUserData>,
) -> Result<RecentActionsSource, Status> {
    let page = tracks_client.get_recent_tracks(req).await?.into_inner();

    let actions = page
        .tracks
        .into_iter()
        .map(|track| RecentAction {
            id: track.id,
            created_at: track.created_at,
            user_id: track.uploader_id,
            user: None,
            data: RecentActionData::TrackUpload(BasicTrackData::new(track, uploader.clone())),
        })
        .collect();

    Ok(RecentActionsSource {
        actions,
        last_id: page.last_id,
    })
}

pub async fn get_recent_playlists(
    mut playlists_client: PlaylistsClient,
    req: catalog_grpc::RecentActionsReq,
    uploader: Option<BasicUserData>,
) -> Result<RecentActionsSource, Status> {
    let page = playlists_client
        .get_recent_playlists(req)
        .await?
        .into_inner();

    let actions = page
        .playlists
        .into_iter()
        .map(|playlist| RecentAction {
            id: playlist.id,
            created_at: playlist.created_at,
            user_id: playlist.uploader_id,
            user: None,
            data: RecentActionData::PlaylistCreation(BasicPlaylistData::new(
                playlist,
                uploader.clone(),
            )),
        })
        .collect();

    Ok(RecentActionsSource {
        actions,
        last_id: page.last_id,
    })
}

pub async fn get_recent_user_comments(
    comments_client: CommentsClient,
    tracks_client: TracksClient,
    req: comments_grpc::GetUserCommentsReq,
    commenter: Option<BasicUserData>,
) -> Result<RecentActionsSource, Status> {
    let user_id = req.user_id;
    let page = get_user_comments_page(comments_client, tracks_client, req).await?;

    let actions = page
        .comments
        .into_iter()
        .map(|comment| RecentAction {
            id: comment.comment_id,
            created_at: comment.created_at,
            user_id,
            user: None,
            data: RecentActionData::CommentCreation(CommentData {
                commenter: commenter.clone(),
                ..comment
            }),
        })
        .collect();

    Ok(RecentActionsSource {
        actions,
        last_id: page.last_id,
    })
}

pub async fn get_recent_user_track_likes(
    mut likes_client: LikesClient,
    identity_client: IdentityClient,
    req: catalog_grpc::GetUserLikedReq,
) -> Result<RecentActionsSource, Status> {
    let user_id = req.user_id;
    let page = likes_client.get_user_liked_tracks(req).await?.into_inner();
    let uploader_ids = page
        .tracks
        .iter()
        .filter_map(|v| Some(v.track.as_ref()?.uploader_id))
        .collect();
    let uploaders = get_basic_users(identity_client, uploader_ids)
        .await
        .unwrap_or_default();

    let actions = page
        .tracks
        .into_iter()
        .filter_map(|liked_track| {
            let track = liked_track.track?;
            let uploader = uploaders.get(&track.uploader_id).cloned();
            Some(RecentAction {
                id: liked_track.like_id,
                created_at: liked_track.liked_at,
                user_id,
                user: None,
                data: RecentActionData::TrackLike(BasicTrackData::new(track, uploader)),
            })
        })
        .collect();

    Ok(RecentActionsSource {
        actions,
        last_id: page.last_id,
    })
}

pub async fn get_recent_user_playlist_likes(
    mut likes_client: LikesClient,
    identity_client: IdentityClient,
    req: catalog_grpc::GetUserLikedReq,
) -> Result<RecentActionsSource, Status> {
    let user_id = req.user_id;
    let page = likes_client
        .get_user_liked_playlists(req)
        .await?
        .into_inner();
    let uploader_ids = page
        .playlists
        .iter()
        .filter_map(|v| Some(v.playlist.as_ref()?.uploader_id))
        .collect();
    let uploaders = get_basic_users(identity_client, uploader_ids)
        .await
        .unwrap_or_default();

    let actions = page
        .playlists
        .into_iter()
        .filter_map(|liked_playlist| {
            let playlist = liked_playlist.playlist?;
            let uploader = uploaders.get(&playlist.uploader_id).cloned();
            Some(RecentAction {
                id: liked_playlist.like_id,
                created_at: liked_playlist.liked_at,
                user_id,
                user: None,
                data: RecentActionData::PlaylistLike(BasicPlaylistData::new(playlist, uploader)),
            })
        })
        .collect();

    Ok(RecentActionsSource {
        actions,
        last_id: page.last_id,
    })
}

pub async fn get_recent_user_follows(
    mut follows_client: FollowsClient,
    identity_client: IdentityClient,
    req: follows_grpc::GetFollowsReq,
) -> Result<RecentActionsSource, Status> {
    let user_id = req.user_id;
    let page = follows_client
        .get_recent_user_follows(req)
        .await?
        .into_inner();
    let followee_ids = page.follows.iter().map(|v| v.user_id).collect();
    let followees = get_basic_users(identity_client, followee_ids).await?;

    let actions = page
        .follows
        .into_iter()
        .filter_map(|follow| {
            let followee = followees.get(&follow.user_id)?.clone();
            Some(RecentAction {
                id: follow.follow_id,
                created_at: follow.created_at,
                user_id,
                user: None,
                data: RecentActionData::Follow(FollowData::new(follow, followee)),
            })
        })
        .collect();

    Ok(RecentActionsSource {
        actions,
        last_id: page.last_id,
    })
}

pub async fn get_recent_followings_follows(
    mut follows_client: FollowsClient,
    identity_client: IdentityClient,
    req: follows_grpc::GetFollowsReq,
) -> Result<RecentActionsSource, Status> {
    let page = follows_client
        .get_recent_followings_follows(req)
        .await?
        .into_inner();
    let followee_ids = page
        .follows
        .iter()
        .filter_map(|v| Some(v.follow.as_ref()?.user_id))
        .collect();
    let followees = get_basic_users(identity_client, followee_ids).await?;

    let actions = page
        .follows
        .into_iter()
        .filter_map(|recent_follow| {
            let follow = recent_follow.follow?;
            let followee = followees.get(&follow.user_id)?.clone();
            Some(RecentAction {
                id: follow.follow_id,
                created_at: follow.created_at,
                user_id: recent_follow.follower_id,
                user: None,
                data: RecentActionData::Follow(FollowData::new(follow, followee)),
            })
        })
        .collect();

    Ok(RecentActionsSource {
        actions,
        last_id: page.last_id,
    })
}
