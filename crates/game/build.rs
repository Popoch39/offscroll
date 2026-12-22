//! Names this build after the code that decides a match, so two players only meet when theirs is the same.

use std::path::{Path, PathBuf};
use std::{fs, io};

/// Crates whose code changes the result of a tick, or how machines talk about it.
const DECISIVE: [&str; 5] = ["sim", "content", "rig", "draw", "net"];

fn main() -> io::Result<()> {
    let mut files = Vec::new();
    for name in DECISIVE {
        let folder = Path::new("..").join(name).join("src");
        println!("cargo::rerun-if-changed={}", folder.display());
        collect(&folder, &mut files)?;
    }
    // The order of a folder's entries differs between machines.
    files.sort();
    // FNV-1a. A git revision would miss local changes, and there may be no git at all.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for file in files {
        // Git may check text out with other line endings on another system.
        for byte in fs::read(file)?.into_iter().filter(|b| *b != b'\r') {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    println!("cargo::rustc-env=BUILD_ID={}-{hash:016x}", env!("CARGO_PKG_VERSION"));
    Ok(())
}

fn collect(folder: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    Ok(())
}
