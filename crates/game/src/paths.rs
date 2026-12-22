//! Where the game finds its data and keeps the player's files.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FOLDER: &str = "platform-fighter";

fn home() -> Option<PathBuf> {
    env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// A folder named by an environment variable, or a default below the home directory.
fn user_dir(variable: &str, below_home: &str) -> Option<PathBuf> {
    let named = env::var_os(variable).map(PathBuf::from).filter(|p| p.is_absolute());
    named.or_else(|| home().map(|h| h.join(below_home))).map(|p| p.join(FOLDER))
}

/// Settings. `None` when the system names no home directory: the game then runs without saving.
pub fn config_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        user_dir("APPDATA", "AppData/Roaming")
    } else {
        let below_home = if cfg!(target_os = "macos") { "Library/Application Support" } else { ".config" };
        user_dir("XDG_CONFIG_HOME", below_home)
    }
}

pub fn replay_dir() -> Option<PathBuf> {
    let base = if cfg!(windows) || cfg!(target_os = "macos") {
        config_dir()
    } else {
        user_dir("XDG_DATA_HOME", ".local/share")
    };
    base.map(|p| p.join("replays"))
}

/// Where `data/` and `assets/` can be, seen from a folder above the executable: beside it or in the source tree, in a
/// Linux package (`/usr/bin` and `/usr/share`), in a macOS bundle (`Contents/MacOS` and `Contents/Resources`).
const PLACES: [&str; 3] = ["", "share/platform-fighter", "Resources"];

/// The folder holding `data/` and `assets/`: around the executable, then above the current directory.
pub fn content_root() -> Option<PathBuf> {
    // The executable may be started through a link.
    let executable = env::current_exe().ok().map(|exe| exe.canonicalize().unwrap_or(exe));
    [executable, env::current_dir().ok()].iter().flatten().find_map(|start| find_content(start))
}

fn find_content(start: &Path) -> Option<PathBuf> {
    let mut folders = start.ancestors().flat_map(|dir| PLACES.map(|place| dir.join(place)));
    folders.find(|dir| dir.join("data").is_dir() && dir.join("assets").is_dir())
}

/// Writes next to the target then renames, so a crash or a full disk never leaves half a file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_installed_game_finds_its_data() {
        let root = env::temp_dir().join(format!("platform-fighter-installed-{}", std::process::id()));
        for (executable, content) in [
            ("depot/game", "depot"),
            ("usr/bin/game", "usr/share/platform-fighter"),
            ("Ink.app/Contents/MacOS/game", "Ink.app/Contents/Resources"),
            ("source/target/release/game", "source"),
        ] {
            let content = root.join(content);
            assert_eq!(find_content(&root.join(executable)), None);
            fs::create_dir_all(content.join("data")).unwrap();
            assert_eq!(find_content(&root.join(executable)), None, "half of it is not enough");
            fs::create_dir_all(content.join("assets")).unwrap();
            assert_eq!(find_content(&root.join(executable)), Some(content));
        }
        fs::remove_dir_all(root).unwrap();
    }
}
