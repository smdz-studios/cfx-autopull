use crate::{config::Config, git, rcon};
use std::{collections::{HashSet, HashMap}, path::Path};

#[derive(Clone, Copy)]
pub enum Mode { Sync, SyncOne(usize) }

#[derive(Clone, Debug)]
pub struct Report {
    pub state: &'static str,
    pub commit: String,
    pub subject: String,
    pub checked: String,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Statistics {
    pub synchronized: u64,
    pub updated: u64,
    pub deployed: u64,
    pub errors: u64,
}

impl Statistics {
    pub fn merge(&mut self, other: Self) {
        self.synchronized = self.synchronized.saturating_add(other.synchronized);
        self.updated = self.updated.saturating_add(other.updated);
        self.deployed = self.deployed.saturating_add(other.deployed);
        self.errors = self.errors.saturating_add(other.errors);
    }
}

pub fn run(config: Config, password: String, mode: Mode, cached: &HashMap<String, Report>, mut emit: impl FnMut(String), mut report: impl FnMut(String, Report)) -> Statistics {
    let mut stats = Statistics::default();
    if !config.repositories.iter().enumerate().any(|(i, repo)| match mode { Mode::Sync => repo.enabled, Mode::SyncOne(wanted) => i == wanted }) { return stats; }
    let exe = match git::executable() {
        Ok(exe) => exe,
        Err(e) => { emit(format!("[ERROR] {e}")); stats.errors += 1; return stats; }
    };
    let mut visited = HashSet::new();
    for (index, repo) in config.repositories.iter().enumerate() {
        let selected = match mode { Mode::Sync => repo.enabled, Mode::SyncOne(wanted) => index == wanted };
        if !selected { continue; }
        let prior = cached.get(&repo.path);
        report(repo.path.clone(), Report { state: "Check activity", commit: prior.map(|r| r.commit.clone()).unwrap_or_default(), subject: prior.map(|r| r.subject.clone()).unwrap_or_default(), checked: chrono::Local::now().format("%H:%M:%S").to_string() });
        if repo.path.trim().is_empty() {
            stats.errors += 1;
            emit("[WARN] Repository directory not configured; skipped".into());
            continue;
        }
        let root = match Path::new(&repo.path).canonicalize() {
            Ok(root) => root,
            Err(_) => {
                stats.errors += 1;
                emit(format!("[WARN] {}: repository directory not found", repo.path));
                continue;
            }
        };
        if !visited.insert(root.clone()) {
            emit(format!("[WARN] {}: duplicate repository; skipped", repo.path));
            continue;
        }
        if repo.deploy {
            if !rcon::valid_resource(&repo.resource) {
                stats.errors += 1;
                emit("[ERROR] Invalid resource name; skipped".into());
                continue;
            }
            if let Err(e) = rcon::validate(&config.endpoint, &password) {
                stats.errors += 1;
                emit(format!("[ERROR] {}: {e}; skipped before Git update", repo.resource));
                continue;
            }
            if !Path::new(&repo.path).join("fxmanifest.lua").is_file() && !Path::new(&repo.path).join("__resource.lua").is_file() {
                stats.errors += 1;
                emit(format!("[ERROR] {}: no resource manifest found; skipped", repo.resource));
                continue;
            }
        }
        let name = if repo.resource.is_empty() { &repo.path } else { &repo.resource };
        let result = git::sync_with_head(&exe, &root, &repo.branch);
        let state = match &result {
            Ok((git::SyncResult::UpToDate, _)) => "Up to date",
            Ok((git::SyncResult::SameTree | git::SyncResult::Updated, _)) => "Updated",
            Err(_) => "Check activity",
        };
        let (commit, subject) = match &result {
            Ok((_, head)) => {
                if let Some(old) = prior.filter(|old| !old.commit.is_empty() && head.starts_with(&old.commit)) {
                    (old.commit.clone(), old.subject.clone())
                } else { git::inspect_commit(&exe, &root).unwrap_or_default() }
            }
            Err(_) => prior.map(|old| (old.commit.clone(), old.subject.clone())).unwrap_or_default(),
        };
        report(repo.path.clone(), Report { state, commit, subject, checked: chrono::Local::now().format("%H:%M:%S").to_string() });
        if result.is_ok() { stats.synchronized += 1; }
        match result {
            Ok((git::SyncResult::UpToDate, _)) => emit(format!("[GIT] {name}: up to date")),
            Ok((git::SyncResult::SameTree, _)) => emit(format!("[GIT] {name}: updated history; no file changes")),
            Ok((git::SyncResult::Updated, _)) => {
                stats.updated += 1;
                emit(format!("[GIT] {name}: fast-forward completed"));
                if repo.deploy {
                    if !root.join("fxmanifest.lua").is_file() && !root.join("__resource.lua").is_file() {
                        stats.errors += 1;
                        emit(format!("[WARN] {name}: resource manifest removed by update; deployment skipped"));
                        continue;
                    }
                    match rcon::deploy(&config.endpoint, &password, &repo.resource) {
                        Ok(()) => { stats.deployed += 1; emit(format!("[RCON] {name}: refresh/ensure replies received; verify server state")); },
                        Err(e) => { stats.errors += 1; emit(format!("[ERROR] {name}: Git updated, RCON unconfirmed: {e}. Inspect the server before restarting the resource manually.")); },
                    }
                }
            }
            Err(e) => { stats.errors += 1; emit(format!("[WARN] {name}: {e}")); },
        }
    }
    stats
}

#[cfg(test)]
mod stats_tests {
    use super::*;
    #[test]
    fn statistics_accumulate_without_overflow() {
        let mut stats = Statistics { synchronized: 3, updated: 1, deployed: 1, errors: 0 };
        stats.merge(Statistics { synchronized: 2, updated: 1, deployed: 0, errors: 1 });
        assert_eq!(stats, Statistics { synchronized: 5, updated: 2, deployed: 1, errors: 1 });
        stats.merge(Statistics { synchronized: u64::MAX, ..Statistics::default() });
        assert_eq!(stats.synchronized, u64::MAX);
    }
    #[test]
    fn empty_selection_does_not_count_a_sync() {
        assert_eq!(run(Config::default(), String::new(), Mode::Sync, &HashMap::new(), |_| {}, |_, _| {}), Statistics::default());
    }
}
