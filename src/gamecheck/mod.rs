pub mod classifier;
pub mod output;
pub mod policy;
pub mod process;
pub mod session;

use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::error::Result;
use crate::gamecheck::classifier::classify_output;
use crate::gamecheck::output::capture_output;
use crate::gamecheck::policy::{CheckAction, DecisionPolicy};
use crate::gamecheck::process::{spawn_game, terminate, GameLaunch};
use crate::gamecheck::session::{CheckSession, CheckStatus, SessionStore};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameCheckOptions {
    pub game_id: String,
    pub launch: GameLaunch,
    pub sessions_dir: PathBuf,
}

pub fn run(options: GameCheckOptions) -> Result<()> {
    let store = SessionStore::new(options.sessions_dir);
    let mut child = match spawn_game(&options.launch) {
        Ok(child) => child,
        Err(error) => {
            let mut session = CheckSession::new(options.game_id.clone(), None);
            session.fail(error.to_string());
            let _ = store.save(&session);
            return Err(error);
        }
    };
    let mut session = CheckSession::new(options.game_id.clone(), Some(child.id()));
    session.status = CheckStatus::Running;
    store.save(&session)?;
    let (sender, receiver) = mpsc::channel();
    capture_output(&mut child, sender);
    let mut policy = DecisionPolicy::default();
    let mut stop_requested = false;
    loop {
        while let Ok(event) = receiver.try_recv() {
            if let Some(classification) = classify_output(&event.line) {
                let action = policy.decide(classification.severity);
                session.register(classification.severity, classification.message, action);
                if action != CheckAction::Continue && !stop_requested {
                    store.save(&session)?;
                    terminate(&mut child, action == CheckAction::StopImmediately)?;
                    stop_requested = true;
                } else {
                    store.save(&session)?;
                }
            }
        }
        if let Some(status) = child.try_wait()? {
            if !status.success() && session.severity.is_none() {
                session.severity = Some(crate::domain::Severity::Moderate);
                session.message = format!("Game exited with {status}");
            }
            session.finish(Some(status.to_string()));
            store.save(&session)?;
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}
