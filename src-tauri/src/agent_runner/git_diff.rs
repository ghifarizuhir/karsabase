use super::process_guard::configure_command_no_window;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GitChangedFile {
    pub status: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoGitStatus {
    pub is_git_repo: bool,
    pub branch: Option<String>,
    pub changed_files: Vec<GitChangedFile>,
    pub diff_stat: String,
}

impl RepoGitStatus {
    pub fn not_a_repo() -> Self {
        Self {
            is_git_repo: false,
            branch: None,
            changed_files: Vec::new(),
            diff_stat: String::new(),
        }
    }
}

pub fn parse_porcelain_status(raw: &str) -> Vec<GitChangedFile> {
    let mut files = Vec::new();
    for line in raw.lines() {
        if line.len() < 4 {
            continue;
        }
        let code = line[..2].trim();
        let path = line[3..].trim();
        if !path.is_empty() {
            files.push(GitChangedFile {
                status: if code.is_empty() {
                    "M".to_string()
                } else {
                    code.to_string()
                },
                path: path.to_string(),
            });
        }
    }
    files
}

fn run_git(repo_root: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    configure_command_no_window(&mut cmd);
    cmd.current_dir(repo_root)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn get_repo_git_status(repo_root: &Path) -> RepoGitStatus {
    if !repo_root.is_dir() {
        return RepoGitStatus::not_a_repo();
    }
    let Some(branch_out) = run_git(repo_root, &["rev-parse", "--abbrev-ref", "HEAD"]) else {
        return RepoGitStatus::not_a_repo();
    };
    let branch = {
        let trimmed = branch_out.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    };
    let porcelain = run_git(repo_root, &["status", "--porcelain"]).unwrap_or_default();
    let changed_files = parse_porcelain_status(&porcelain);
    let diff_stat = run_git(repo_root, &["diff", "--stat"])
        .unwrap_or_default()
        .trim()
        .to_string();

    RepoGitStatus {
        is_git_repo: true,
        branch,
        changed_files,
        diff_stat,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn parses_git_porcelain_lines() {
        let raw = " M src/App.svelte\n?? src/new.ts\nD  old.txt\n";
        let files = parse_porcelain_status(raw);
        assert_eq!(files.len(), 3);
        assert_eq!(
            files[0],
            GitChangedFile {
                status: "M".to_string(),
                path: "src/App.svelte".to_string()
            }
        );
        assert_eq!(files[1].status, "??");
        assert_eq!(files[2].status, "D");
    }

    #[test]
    fn returns_not_a_repo_for_plain_temp_dir() {
        let dir = std::env::temp_dir().join(format!("karsabase_nongit_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let status = get_repo_git_status(&dir);
        assert!(!status.is_git_repo);
        assert!(status.changed_files.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
