use crate::{config::Config, git, rcon};
use std::{collections::HashSet, path::Path, sync::mpsc::Sender};

#[derive(Clone, Copy)]
pub enum Mode { Sync, Restart(usize) }

pub enum Event {
    Message(String),
    Done,
}

fn emit(tx: &Sender<Event>, message: String) {
    let _ = tx.send(Event::Message(message));
}

pub fn run(config: Config, password: String, mode: Mode, tx: &Sender<Event>) {
    match mode {
        Mode::Restart(index) => {
            if let Some(repo) = config.repositories.get(index) {
                let result = rcon::deploy(&config.endpoint, &password, &repo.resource);
                emit(tx, match result {
                    Ok(()) => format!("[RCON] {}: replies received; inspect server for resource state", repo.resource),
                    Err(e) => format!("[ERROR] {}: {e}", repo.resource),
                });
            }
        }
        Mode::Sync => {
            let exe = match git::executable() {
                Ok(exe) => exe,
                Err(e) => { emit(tx, format!("[ERROR] {e}")); return; }
            };
            let mut visited = HashSet::new();
            for repo in config.repositories.iter().filter(|r| r.enabled) {
                if repo.path.trim().is_empty() {
                    emit(tx, "[WARN] Repository directory not configured; skipped".into());
                    continue;
                }
                let root = match Path::new(&repo.path).canonicalize() {
                    Ok(root) => root,
                    Err(_) => {
                        emit(tx, format!("[WARN] {}: repository directory not found", repo.path));
                        continue;
                    }
                };
                if !visited.insert(root.clone()) {
                    emit(tx, format!("[WARN] {}: duplicate repository; skipped", repo.path));
                    continue;
                }
                if repo.deploy {
                    if !rcon::valid_resource(&repo.resource) {
                        emit(tx, "[ERROR] Invalid resource name; skipped".into());
                        continue;
                    }
                    if let Err(e) = rcon::validate(&config.endpoint, &password) {
                        emit(tx, format!("[ERROR] {}: {e}; skipped before Git update", repo.resource));
                        continue;
                    }
                    if !Path::new(&repo.path).join("fxmanifest.lua").is_file() && !Path::new(&repo.path).join("__resource.lua").is_file() {
                        emit(tx, format!("[ERROR] {}: no resource manifest found; skipped", repo.resource));
                        continue;
                    }
                }
                let name = if repo.resource.is_empty() { &repo.path } else { &repo.resource };
                match git::sync(&exe, &root, &repo.branch) {
                    Ok(false) => emit(tx, format!("[GIT] {name}: up to date")),
                    Ok(true) => {
                        emit(tx, format!("[GIT] {name}: fast-forward completed"));
                        if repo.deploy {
                            if !root.join("fxmanifest.lua").is_file() && !root.join("__resource.lua").is_file() {
                                emit(tx, format!("[WARN] {name}: resource manifest removed by update; deployment skipped"));
                                continue;
                            }
                            match rcon::deploy(&config.endpoint, &password, &repo.resource) {
                                Ok(()) => emit(tx, format!("[RCON] {name}: refresh/ensure replies received; verify server state")),
                                Err(e) => emit(tx, format!("[ERROR] {name}: Git updated, RCON unconfirmed: {e}. Use Deploy only to retry manually.")),
                            }
                        }
                    }
                    Err(e) => emit(tx, format!("[WARN] {name}: {e}")),
                }
            }
        }
    }
}
