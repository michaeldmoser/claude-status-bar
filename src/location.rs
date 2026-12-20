use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub struct Repo {
    pub root: PathBuf,
    pub branch: Option<String>,
}

pub fn find_repo(start: &Path) -> Option<Repo> {
    let root = start.ancestors().find(|dir| dir.join(".git").exists())?;
    let git = root.join(".git");
    let git_dir = if git.is_file() {
        let pointer = fs::read_to_string(&git).ok()?;
        let target = pointer.trim().strip_prefix("gitdir:")?.trim();
        root.join(target)
    } else {
        git
    };
    let branch = fs::read_to_string(git_dir.join("HEAD")).ok().and_then(|head| parse_head(&head));
    Some(Repo { root: root.to_path_buf(), branch })
}

pub fn parse_head(contents: &str) -> Option<String> {
    let line = contents.trim();
    if let Some(reference) = line.strip_prefix("ref:") {
        let reference = reference.trim();
        return Some(reference.strip_prefix("refs/heads/").unwrap_or(reference).to_string());
    }
    (line.len() >= 7 && line.chars().all(|c| c.is_ascii_hexdigit())).then(|| line[..7].to_string())
}

pub fn describe(cwd: &Path, home: Option<&Path>, repo: Option<&Repo>) -> String {
    let in_repo = repo.and_then(|r| {
        let rel = cwd.strip_prefix(&r.root).ok()?;
        let name = r.root.file_name()?.to_string_lossy().into_owned();
        Some((r, if rel.as_os_str().is_empty() { name } else { format!("{name}/{}", rel.display()) }))
    });
    match in_repo {
        Some((r, path)) => match &r.branch {
            Some(branch) => format!("{path}  ⎇ {branch}"),
            None => path,
        },
        None => match home.and_then(|h| cwd.strip_prefix(h).ok()) {
            Some(rel) if rel.as_os_str().is_empty() => "~".to_string(),
            Some(rel) => format!("~/{}", rel.display()),
            None => cwd.display().to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(root: &str, branch: Option<&str>) -> Repo {
        Repo { root: PathBuf::from(root), branch: branch.map(str::to_string) }
    }

    #[test]
    fn parses_branch_ref() {
        assert_eq!(parse_head("ref: refs/heads/feature/x\n"), Some("feature/x".into()));
    }

    #[test]
    fn parses_detached_head_as_short_sha() {
        assert_eq!(parse_head("3711ad9c0ffee1234567890abcdef12345678901\n"), Some("3711ad9".into()));
    }

    #[test]
    fn rejects_garbage_head() {
        assert_eq!(parse_head("nonsense"), None);
    }

    #[test]
    fn repo_root_shows_name_and_branch() {
        let r = repo("/home/m/src/site", Some("main"));
        assert_eq!(describe(Path::new("/home/m/src/site"), None, Some(&r)), "site  ⎇ main");
    }

    #[test]
    fn subdirectory_is_repo_relative() {
        let r = repo("/home/m/src/site", Some("main"));
        assert_eq!(describe(Path::new("/home/m/src/site/src/lib"), None, Some(&r)), "site/src/lib  ⎇ main");
    }

    #[test]
    fn outside_repo_uses_tilde() {
        let home = Path::new("/home/m");
        assert_eq!(describe(Path::new("/home/m/notes"), Some(home), None), "~/notes");
        assert_eq!(describe(Path::new("/home/m"), Some(home), None), "~");
        assert_eq!(describe(Path::new("/etc"), Some(home), None), "/etc");
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("csb-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_repo_from_nested_directory() {
        let root = scratch("plain");
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        let nested = root.join("a/b");
        fs::create_dir_all(&nested).unwrap();
        assert_eq!(find_repo(&nested), Some(Repo { root: root.clone(), branch: Some("main".into()) }));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn follows_worktree_gitdir_pointer() {
        let base = scratch("worktree");
        let admin = base.join("admin");
        fs::create_dir_all(&admin).unwrap();
        fs::write(admin.join("HEAD"), "ref: refs/heads/wt-branch\n").unwrap();
        let tree = base.join("tree");
        fs::create_dir_all(&tree).unwrap();
        fs::write(tree.join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();
        assert_eq!(find_repo(&tree).and_then(|r| r.branch), Some("wt-branch".into()));
        fs::remove_dir_all(base).unwrap();
    }
}
