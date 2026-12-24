//! Language files on disk: the shipped folder and the owner's `Languages` folders.
use crate::*;

/// The largest language file read: a full translation is a few tens of kilobytes.
const MAX_FILE_BYTES: u64 = 512 * 1024;

/// Folders language files are read from, the owner's last so they replace the shipped ones: the
/// folder that comes with the player, then Languages (any letter case) on Internal Storage and on
/// the SD card.
fn language_dirs(storage_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs = vec![];
    if let Ok(dev) = std::env::var("REBORN_LANGUAGES") {
        dirs.push(PathBuf::from(dev));
    }
    dirs.push(PathBuf::from("/usr/share/reborn/languages"));
    for root in storage_roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        dirs.extend(
            entries
                .flatten()
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .eq_ignore_ascii_case("languages")
                        && e.file_type().is_ok_and(|t| t.is_dir())
                })
                .map(|e| e.path()),
        );
    }
    dirs
}

/// The `code.tsv` files (not hidden, any letter case) directly in `dirs`, as (code, text). A later
/// folder replaces an earlier one's file of the same code.
fn read_language_files(dirs: &[PathBuf]) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = vec![];
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(code) = name
                .to_ascii_lowercase()
                .strip_suffix(".tsv")
                .map(str::to_owned)
            else {
                continue;
            };
            let small = entry
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= MAX_FILE_BYTES);
            if name.starts_with('.') || code.is_empty() || !small {
                continue;
            }
            let Ok(bytes) = fs::read(entry.path()) else {
                continue;
            };
            let text = String::from_utf8_lossy(&bytes).into_owned();
            found.retain(|(c, _)| *c != code);
            found.push((code, text));
        }
    }
    found
}

impl Runtime {
    /// The languages the Language setting can choose from: the files found on the player and on
    /// its storage. Called when a media source changes, as the SD card may carry one.
    pub(crate) fn scan_languages(&mut self) {
        let files = read_language_files(&language_dirs(&self.storage_roots()));
        reborn_ui::lang::install(&files);
        self.dirty.mark_render();
    }
}
