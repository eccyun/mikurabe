use std::process::Command;

#[derive(Debug)]
pub enum GitError {
    NotARepository,
    NoBaseBranch,
    NoDiff,
    CommandFailed(String),
}

impl std::fmt::Display for GitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GitError::NotARepository => write!(f, "Not a git repository"),
            GitError::NoBaseBranch => write!(f, "Neither 'master' nor 'main' branch found"),
            GitError::NoDiff => write!(f, "No changes between branches"),
            GitError::CommandFailed(msg) => write!(f, "Git command failed: {msg}"),
        }
    }
}

/// Detect whether the repo uses "master" or "main" as the base branch.
pub fn detect_base_branch() -> Result<String, GitError> {
    let status = Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .map_err(|e| GitError::CommandFailed(e.to_string()))?;

    if !status.status.success() {
        return Err(GitError::NotARepository);
    }

    for branch in ["master", "main"] {
        let result = Command::new("git")
            .args(["rev-parse", "--verify", branch])
            .output()
            .map_err(|e| GitError::CommandFailed(e.to_string()))?;

        if result.status.success() {
            return Ok(branch.to_string());
        }
    }

    Err(GitError::NoBaseBranch)
}

/// Get the current branch name.
pub fn current_branch() -> Result<String, GitError> {
    let output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .map_err(|e| GitError::CommandFailed(e.to_string()))?;

    if !output.status.success() {
        return Err(GitError::NotARepository);
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Run `git diff base...HEAD` and return the raw diff output.
pub fn get_diff(base_branch: &str) -> Result<String, GitError> {
    let output = Command::new("git")
        .args(["diff", &format!("{base_branch}...HEAD")])
        .output()
        .map_err(|e| GitError::CommandFailed(e.to_string()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(GitError::CommandFailed(stderr.to_string()));
    }

    let diff = String::from_utf8_lossy(&output.stdout).to_string();

    if diff.trim().is_empty() {
        return Err(GitError::NoDiff);
    }

    Ok(diff)
}
