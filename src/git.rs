use std::{io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}, process::{Command, Stdio}, thread, time::{Duration, Instant}};

pub fn executable() -> Result<PathBuf, String> {
    if let Some(paths) = std::env::var_os("PATH") {
        let name = if cfg!(windows) { "git.exe" } else { "git" };
        for directory in std::env::split_paths(&paths).filter(|p| p.is_absolute()) {
            let candidate = directory.join(name);
            if candidate.is_file() {
                if let Ok(path) = candidate.canonicalize() { return Ok(path); }
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let desktop = PathBuf::from(local).join("GitHubDesktop");
        let mut candidates: Vec<_> = std::fs::read_dir(desktop).into_iter().flatten().flatten()
            .map(|entry| entry.path().join("resources/app/git/cmd/git.exe"))
            .filter(|path| path.is_file()).collect();
        candidates.sort();
        if let Some(path) = candidates.pop() { return Ok(path); }
    }
    Err("Git not found. Install Git or GitHub Desktop.".into())
}

fn command(exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never")
        .env("GIT_HTTP_LOW_SPEED_LIMIT", "1024").env("GIT_HTTP_LOW_SPEED_TIME", "30");
    cmd
}

fn run(exe: &Path, path: &Path, args: &[&str]) -> Result<String, String> {
    let mut output = tempfile::tempfile().map_err(|_| "Could not create Git output buffer")?;
    let stdout = output.try_clone().map_err(|_| "Could not open Git output buffer")?;
    let mut child = command(exe).current_dir(path).args(args).stdin(Stdio::null())
        .stdout(Stdio::from(stdout)).stderr(Stdio::null())
        .spawn().map_err(|_| format!("Could not execute Git {}", args[0]))?;
    let deadline = Instant::now() + Duration::from_secs(90);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(75)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Git {} timed out; inspect the repository before retrying", args[0]));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Could not wait for Git {}", args[0]));
            }
        }
    };
    if !status.success() {
        return Err(format!("Git {} failed ({}). Check the repository and authentication in GitHub Desktop.", args[0], status));
    }
    output.seek(SeekFrom::Start(0)).map_err(|_| "Could not read Git output")?;
    let mut bytes = Vec::new();
    output.take(1_048_577).read_to_end(&mut bytes).map_err(|_| "Could not read Git output")?;
    if bytes.len() > 1_048_576 { return Err("Git output exceeded the safety limit".into()); }
    Ok(String::from_utf8_lossy(&bytes).trim().to_owned())
}

pub fn inspect(exe: &Path, path: &Path) -> Result<(String, String, String), String> {
    let branch = run(exe, path, &["branch", "--show-current"])?;
    let (hash, subject) = inspect_commit(exe, path)?;
    Ok((branch, hash, subject))
}

pub fn inspect_commit(exe: &Path, path: &Path) -> Result<(String, String), String> {
    let commit = run(exe, path, &["log", "-1", "--format=%h%n%s"])?;
    let (hash, subject) = commit.split_once('\n').unwrap_or((&commit, ""));
    Ok((hash.to_owned(), subject.chars().take(180).collect()))
}

pub fn valid_branch(value: &str) -> bool {
    !value.is_empty() && !value.starts_with('-') && !value.starts_with('/')
        && !value.contains("..") && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
}

#[derive(Debug, PartialEq, Eq)]
pub enum SyncResult { UpToDate, SameTree, Updated }

#[cfg(test)]
fn sync(exe: &Path, path: &Path, branch: &str) -> Result<SyncResult, String> {
    sync_with_head(exe, path, branch).map(|(result, _)| result)
}

pub fn sync_with_head(exe: &Path, path: &Path, branch: &str) -> Result<(SyncResult, String), String> {
    if !valid_branch(branch) { return Err("Invalid branch name".into()); }
    if path.as_os_str().is_empty() { return Err("Repository directory not configured".into()); }
    let canonical = path.canonicalize().map_err(|_| "Repository directory not found")?;
    let root = run(exe, &canonical, &["rev-parse", "--show-toplevel"])?;
    if Path::new(&root).canonicalize().map_err(|_| "Invalid Git root")? != canonical {
        return Err("Select the root directory of the Git repository".into());
    }
    let current = run(exe, &canonical, &["branch", "--show-current"])?;
    if current != branch { return Err(format!("Expected branch {branch}; currently {current}")); }
    if !run(exe, &canonical, &["status", "--porcelain", "--untracked-files=normal"])?.is_empty() {
        return Err("Local changes detected; skipped".into());
    }
    let before = run(exe, &canonical, &["rev-parse", "HEAD"])?;
    let remote_ref = format!("refs/heads/{branch}");
    run(exe, &canonical, &["fetch", "--no-tags", "origin", &remote_ref])?;
    let remote = run(exe, &canonical, &["rev-parse", "FETCH_HEAD"])?;
    if before == remote { return Ok((SyncResult::UpToDate, before)); }
    if run(exe, &canonical, &["branch", "--show-current"])? != branch
        || run(exe, &canonical, &["rev-parse", "HEAD"])? != before
        || !run(exe, &canonical, &["status", "--porcelain", "--untracked-files=normal"])?.is_empty() {
        return Err("Repository changed during fetch; skipped".into());
    }
    let before_tree = run(exe, &canonical, &["rev-parse", "HEAD^{tree}"])?;
    run(exe, &canonical, &["merge", "--ff-only", &remote])?;
    let after = run(exe, &canonical, &["rev-parse", "HEAD"])?;
    if after != remote { return Err("Local branch is ahead of origin; no deployment performed".into()); }
    let after_tree = run(exe, &canonical, &["rev-parse", "HEAD^{tree}"])?;
    Ok((if before_tree == after_tree { SyncResult::SameTree } else { SyncResult::Updated }, after))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_repository_fast_forward_and_dirty_guard() {
        let exe = executable().expect("Git is required for integration tests");
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let target = temp.path().join("target");
        std::fs::create_dir(&source).unwrap();
        run(&exe, &source, &["init", "-b", "main"]).unwrap();
        run(&exe, &source, &["config", "user.name", "Integration Test"]).unwrap();
        run(&exe, &source, &["config", "user.email", "test@example.invalid"]).unwrap();
        run(&exe, &source, &["config", "commit.gpgsign", "false"]).unwrap();
        std::fs::write(source.join("resource.lua"), "first").unwrap();
        run(&exe, &source, &["add", "resource.lua"]).unwrap();
        run(&exe, &source, &["commit", "-m", "initial"]).unwrap();
        run(&exe, temp.path(), &["clone", source.to_str().unwrap(), target.to_str().unwrap()]).unwrap();
        assert_eq!(sync(&exe, &target, "main").unwrap(), SyncResult::UpToDate);
        std::fs::write(source.join("resource.lua"), "second").unwrap();
        run(&exe, &source, &["commit", "-am", "update"]).unwrap();
        assert_eq!(sync(&exe, &target, "main").unwrap(), SyncResult::Updated);
        assert_eq!(std::fs::read_to_string(target.join("resource.lua")).unwrap(), "second");
        run(&exe, &source, &["commit", "--allow-empty", "-m", "metadata only"]).unwrap();
        assert_eq!(sync(&exe, &target, "main").unwrap(), SyncResult::SameTree);
        assert_eq!(sync(&exe, &target, "main").unwrap(), SyncResult::UpToDate);
        std::fs::write(target.join("resource.lua"), "local edit").unwrap();
        assert!(sync(&exe, &target, "main").unwrap_err().contains("Local changes"));
        assert_eq!(std::fs::read_to_string(target.join("resource.lua")).unwrap(), "local edit");
    }

    #[test]
    fn rejects_invalid_branches() {
        for name in ["", "-bad", "../main", "main;cmd", "a b"] { assert!(!valid_branch(name)); }
        assert!(valid_branch("feature/my-branch"));
    }
}
