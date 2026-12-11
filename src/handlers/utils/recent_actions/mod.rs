use std::collections::VecDeque;

use tonic::Status;

use crate::{
    clients::identity::IdentityClient,
    handlers::{
        error::HandlerError,
        user::get_basic_users,
        utils::recent_actions::dto::{RecentAction, RecentActionData},
    },
};

pub mod dto;
pub mod sources;

pub struct RecentActionsSource {
    pub actions: VecDeque<RecentAction>,
    pub last_id: Option<i64>,
}

pub struct MergedRecentActions {
    pub actions: Vec<RecentAction>,
    pub is_ended: bool,
}

pub fn merge_recent_actions(
    sources: Vec<(&mut Option<i64>, Result<RecentActionsSource, Status>)>,
    limit: i64,
) -> Result<MergedRecentActions, HandlerError> {
    let has_failed_source = sources.iter().any(|(_, source)| source.is_err());
    let mut sources: Vec<_> = sources
        .into_iter()
        .filter_map(|(last_id, source)| Some((last_id, source.ok()?)))
        .collect();

    let mut actions = Vec::new();
    while actions.len() < limit as usize {
        let newest_source = sources
            .iter_mut()
            .max_by_key(|(_, source)| source.actions.front().map(|v| v.created_at));
        let Some((last_id, source)) = newest_source else {
            break;
        };
        let Some(action) = source.actions.pop_front() else {
            break;
        };
        **last_id = Some(action.id);
        actions.push(action);
    }

    let mut is_ended = !has_failed_source;
    let mut has_progress = !actions.is_empty();
    for (last_id, source) in &mut sources {
        if !source.actions.is_empty() {
            is_ended = false;
        } else if source.last_id.is_some() {
            **last_id = source.last_id;
            is_ended = false;
            has_progress = true;
        }
    }

    if has_failed_source && !has_progress {
        return Err(HandlerError::InternalError);
    }
    Ok(MergedRecentActions { actions, is_ended })
}

pub async fn set_actions_users(identity_client: IdentityClient, actions: &mut [RecentAction]) {
    let user_ids = actions.iter().map(|v| v.user_id).collect();
    let users = get_basic_users(identity_client, user_ids)
        .await
        .unwrap_or_default();

    for action in actions {
        let user = users.get(&action.user_id);
        match &mut action.data {
            RecentActionData::TrackUpload(track) => track.uploader = user.cloned(),
            RecentActionData::PlaylistCreation(playlist) => playlist.uploader = user.cloned(),
            _ => {}
        }
        action.user = user.cloned();
    }
}
