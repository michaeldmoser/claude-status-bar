use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use claude_status_bar::input::Input;
use claude_status_bar::location::find_repo;
use claude_status_bar::render::render;

fn main() {
    let mut raw = String::new();
    if std::io::stdin().read_to_string(&mut raw).is_err() {
        return;
    }
    let input: Input = serde_json::from_str(&raw).unwrap_or_default();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let repo = input.current_dir().and_then(|cwd| find_repo(Path::new(cwd)));
    print!("{}", render(&input, now, home.as_deref(), repo.as_ref()));
}
