//! Reconcile projections with reality: a live session whose Rex pane no longer
//! exists is ended, and so is a managed one whose host never came up. Cheap
//! (one `session.view`), called when the UI opens and when threads are listed.

use anyhow::Result;
use axel_store::{Session, SessionFilter, SessionRuntime, SessionState};

use super::Ctx;

/// How long a managed session may stay `starting` without its host's socket.
/// A host binds it within a second or two of starting; two minutes means it
/// never will (it exited at once, say an older `axel` refusing a newer
/// database, which leaves its pane open and can't mark the session itself).
pub const STARTING_SECS_MAX: i64 = 120;

/// The reason a session that never started is ended with.
pub const NEVER_STARTED: &str = "its session host never started";

/// Whether `session` is a managed one on this machine whose host never
/// came up: still `starting`, no socket, for over [`STARTING_SECS_MAX`].
pub fn never_started(session: &Session, local_environment: &str, now: i64) -> bool {
    session.state == SessionState::Starting
        && session.runtime == SessionRuntime::Managed
        && session.socket_path.is_none()
        && session.environment_id == local_environment
        && now.saturating_sub(session.started_at) > STARTING_SECS_MAX
}

pub fn run(ctx: &Ctx) -> Result<usize> {
    let ended = end_never_started(ctx)?;
    let Some(rex) = &ctx.rex else { return Ok(ended) };
    let live = ctx.store.list_sessions(SessionFilter {
        states: Some(vec![SessionState::Starting, SessionState::Running, SessionState::Blocked, SessionState::Idle, SessionState::Paused]),
        ..Default::default()
    })?;
    // Only this machine's sessions: a remote host's Rex ids mean nothing here.
    let local = ctx.store.local_environment()?.id;
    let ours: Vec<_> = live
        .into_iter()
        .filter(|s| s.environment_id == local)
        .filter(|s| s.rex_session_id.as_deref() == Some(rex.env().session.as_str()) && s.rex_block_id.is_some())
        .collect();
    if ours.is_empty() {
        return Ok(ended);
    }
    // Every block Rex has, placed or detached: an agent's session pane is
    // detached (minimized) and still alive.
    let listed = rex.api_call("session.list_blocks", serde_json::json!({}))?;
    let blocks: std::collections::HashSet<String> = listed
        .get("blocks")
        .and_then(|b| b.as_array())
        .into_iter()
        .flatten()
        .filter_map(|b| b.get("block_id").and_then(|i| i.as_str()).map(String::from))
        .collect();
    let owner = ctx.owner()?;
    let mut ended = ended;
    for s in ours {
        if !blocks.contains(s.rex_block_id.as_deref().unwrap_or("")) {
            ctx.store.end_session(&owner, &s.id, Some("pane closed"))?;
            ended += 1;
        }
    }
    Ok(ended)
}

/// End this machine's managed sessions whose host never came up.
fn end_never_started(ctx: &Ctx) -> Result<usize> {
    let starting = ctx.store.list_sessions(SessionFilter { states: Some(vec![SessionState::Starting]), ..Default::default() })?;
    let local = ctx.store.local_environment()?.id;
    let now = chrono::Utc::now().timestamp();
    let stale: Vec<Session> = starting.into_iter().filter(|s| never_started(s, &local, now)).collect();
    if stale.is_empty() {
        return Ok(0);
    }
    let owner = ctx.owner()?;
    for s in &stale {
        ctx.store.end_session(&owner, &s.id, Some(NEVER_STARTED))?;
    }
    Ok(stale.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(state: SessionState, runtime: SessionRuntime, socket: bool, started_at: i64, environment: &str) -> Session {
        Session {
            id: "S".into(),
            thread_id: "T".into(),
            agent_pubkey: "A".into(),
            environment_id: environment.into(),
            environment_label: environment.into(),
            project_repo_key: None,
            harness: axel_store::Harness::Claude,
            runtime_mode: Default::default(),
            harness_session_id: None,
            transcript_path: None,
            transcript_offset: 0,
            resumed_from: None,
            runtime,
            socket_path: socket.then(|| "/tmp/s.sock".into()),
            rex_session_id: None,
            rex_window_id: None,
            rex_block_id: None,
            state,
            started_at,
            ended_at: None,
            ended_reason: None,
        }
    }

    #[test]
    fn only_a_local_managed_session_stuck_starting_without_a_socket_never_started() {
        let now = 10_000;
        let old = now - STARTING_SECS_MAX - 1;
        assert!(never_started(&session(SessionState::Starting, SessionRuntime::Managed, false, old, "here"), "here", now));
        assert!(!never_started(&session(SessionState::Starting, SessionRuntime::Managed, false, now - 5, "here"), "here", now), "still coming up");
        assert!(!never_started(&session(SessionState::Starting, SessionRuntime::Managed, true, old, "here"), "here", now), "its host is listening");
        assert!(!never_started(&session(SessionState::Starting, SessionRuntime::Pane, false, old, "here"), "here", now), "a pane session has no socket");
        assert!(!never_started(&session(SessionState::Starting, SessionRuntime::Managed, false, old, "mini"), "here", now), "another machine's");
        assert!(!never_started(&session(SessionState::Idle, SessionRuntime::Managed, false, old, "here"), "here", now));
    }
}
