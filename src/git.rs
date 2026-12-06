use std::{path::{Path, PathBuf}, process::{Command, Stdio}};

pub fn executable() -> Result<PathBuf, String> {
    if command(Path::new("git")).arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success()) {
        return Ok(PathBuf::from("git"));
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
    cmd.env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never");
    cmd
}

fn run(exe: &Path, path: &Path, args: &[&str]) -> Result<String, String> {
    let output = command(exe).current_dir(path).args(args).stdin(Stdio::null())
        .output().map_err(|_| format!("Could not execute Git {}", args[0]))?;
    if !output.status.success() {
        return Err(format!("Git {} failed ({}). Check the repository and authentication in GitHub Desktop.", args[0], output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub fn valid_branch(value: &str) -> bool {
    !value.is_empty() && !value.starts_with('-') && !value.starts_with('/')
        && !value.contains("..") && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
}

pub fn sync(exe: &Path, path: &Path, branch: &str) -> Result<bool, String> {
    if !valid_branch(branch) { return Err("Invalid branch name".into()); }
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
    if before == remote { return Ok(false); }
    if run(exe, &canonical, &["branch", "--show-current"])? != branch
        || run(exe, &canonical, &["rev-parse", "HEAD"])? != before
        || !run(exe, &canonical, &["status", "--porcelain", "--untracked-files=normal"])?.is_empty() {
        return Err("Repository changed during fetch; skipped".into());
    }
    run(exe, &canonical, &["merge", "--ff-only", &remote])?;
    let after = run(exe, &canonical, &["rev-parse", "HEAD"])?;
    if after != remote { return Err("Local branch is ahead of origin; no deployment performed".into()); }
    Ok(before != after)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_branches() {
        for name in ["", "-bad", "../main", "main;cmd", "a b"] { assert!(!valid_branch(name)); }
        assert!(valid_branch("feature/my-branch"));
    }
}
