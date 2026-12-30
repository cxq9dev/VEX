use crate::config::{Config, GAME_EXE, Paths};
use std::{
    env,
    path::{Path, PathBuf},
};
/// Use the Windows display language, which may differ from the regional format.
pub fn system_language() -> Option<String> {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
        let mut name = [0u16; 85];
        // SAFETY: the default sort ID is zero. The binding supplies the buffer length.
        let n =
            unsafe { LCIDToLocaleName(u32::from(GetUserDefaultUILanguage()), Some(&mut name), 0) };
        if n > 1 {
            return String::from_utf16(&name[..n as usize - 1]).ok();
        }
    }
    None
}

pub fn initial(base: &Path) -> Config {
    let from_env = |key| {
        env::var_os(key)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let cwd = env::current_dir().ok();
    let launcher = env::current_exe().ok();
    let beside = launcher.as_deref().and_then(Path::parent);
    let game_dir = from_env("LARP_GAME_DIR")
        .or_else(|| {
            [cwd.as_deref(), beside, beside.and_then(Path::parent)]
                .into_iter()
                .flatten()
                .find(|dir| dir.join(GAME_EXE).is_file())
                .map(Path::to_owned)
        })
        .unwrap_or_default();
    let larp_exe = [beside, cwd.as_deref(), Some(game_dir.as_path())]
        .into_iter()
        .flatten()
        .filter(|dir| !dir.as_os_str().is_empty())
        .flat_map(engine_candidates)
        .filter(|file| !is_launcher_itself(file, launcher.as_deref()))
        .find(|file| file.is_file())
        .unwrap_or_default();
    let bindings = from_env("LARP_MNK_BINDINGS").unwrap_or_else(|| {
        let file = game_dir.join("bindings.ini");
        if file.is_absolute() && file.is_file() {
            file
        } else {
            PathBuf::new()
        }
    });
    let data_dir = from_env("LARP_DATA_DIR")
        .or_else(|| existing_subdir(&game_dir, "data"))
        .or_else(|| beside.and_then(|dir| existing_subdir(dir, "data")))
        .unwrap_or_else(|| base.join("data"));
    // A portable install keeps its cache beside the launcher (#709).
    let cache_dir = from_env("LARP_CACHE_DIR")
        .or_else(|| beside.and_then(|dir| existing_subdir(dir, "cache")))
        .unwrap_or_else(|| base.join("cache"));
    Config {
        paths: Paths {
            game_dir,
            larp_exe,
            data_dir,
            bindings,
            cache_dir,
            shader_replace: from_env("LARP_SHADER_REPLACE").unwrap_or_default(),
            mods_dir: PathBuf::new(),
        },
        ..Config::default()
    }
}
/// Engine search order for one install directory. `bin\vex.exe` comes first:
/// the packaged launcher is `VEX.exe` at the install root and NTFS is
/// case-insensitive, so a root-level `vex.exe` candidate would resolve to the
/// launcher itself. Legacy `tequila.exe`/`larp.exe` names stay as fallbacks.
pub(crate) fn engine_candidates(dir: &Path) -> [PathBuf; 7] {
    [
        dir.join("bin").join("vex.exe"),
        dir.join("engine").join("vex.exe"),
        dir.join("vex.exe"),
        dir.join("bin").join("tequila.exe"),
        dir.join("tequila.exe"),
        dir.join("bin").join("larp.exe"),
        dir.join("larp.exe"),
    ]
}

/// True when `candidate` is the launcher's own file. On Windows NTFS
/// `VEX.exe` and `vex.exe` in the same folder are the same file, so the
/// engine search must never return the launcher as the engine.
fn is_launcher_itself(candidate: &Path, launcher: Option<&Path>) -> bool {
    let Some(launcher) = launcher else {
        return false;
    };
    let same_dir = candidate.parent() == launcher.parent();
    let same_name = candidate
        .file_name()
        .zip(launcher.file_name())
        .is_some_and(|(a, b)| a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()));
    if same_dir && same_name {
        return true;
    }
    // Canonical comparison catches renames/hardlinks; fall back to the raw
    // paths when canonicalization fails (the file may not exist yet).
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    canon(candidate)
        .to_string_lossy()
        .eq_ignore_ascii_case(&canon(launcher).to_string_lossy())
}

/// `<dir>/<name>` when `dir` is absolute and already holds that folder:
/// the `data` and `cache` folders of a packaged or portable install.
pub(crate) fn existing_subdir(dir: &Path, name: &str) -> Option<PathBuf> {
    let sub = dir.join(name);
    (sub.is_absolute() && sub.is_dir()).then_some(sub)
}

/// On a drive letter that is neither a network share nor a removable drive.
pub(crate) fn fixed_drive(path: &Path) -> bool {
    use std::path::{Component, Prefix};
    use windows::{Win32::Storage::FileSystem::GetDriveTypeW, core::HSTRING};
    const DRIVE_FIXED: u32 = 3;
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter)) = prefix.kind() else {
        return false;
    };
    let root = HSTRING::from(format!("{}:\\", char::from(letter)));
    // SAFETY: a terminated root path.
    unsafe { GetDriveTypeW(&root) == DRIVE_FIXED }
}

pub(crate) fn save_candidates() -> Vec<(PathBuf, String)> {
    use std::fs;
    let mut candidates: Vec<(PathBuf, String)> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        candidates.push((local.join("larp").join("data"), "other build (AppData)".into()));
        for entry in fs::read_dir(&local).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if !(name.contains("larp") || name.contains("americas") || name.contains("other")) {
                continue;
            }
            for sub in fs::read_dir(entry.path()).into_iter().flatten().flatten() {
                candidates.push((
                    sub.path().join("data"),
                    entry.file_name().to_string_lossy().into_owned(),
                ));
                for deeper in fs::read_dir(sub.path()).into_iter().flatten().flatten() {
                    candidates.push((
                        deeper.path().join("data"),
                        entry.file_name().to_string_lossy().into_owned(),
                    ));
                }
            }
        }
    }
    candidates
}

pub(crate) fn base_dir(
    launcher: &Path,
    fallback: impl FnOnce() -> anyhow::Result<PathBuf>,
) -> anyhow::Result<PathBuf> {
    use crate::{portable_directory, use_legacy_directory};
    let legacy = Path::new("F:/UserData/larp-launcher");
    let portable = launcher.parent().map(Path::to_owned)
        .filter(|dir| portable_directory(dir));
    let base = if let Some(dir) = portable {
        dir
    } else if use_legacy_directory(legacy, cfg!(debug_assertions)) {
        legacy.to_owned()
    } else {
        fallback()?
    };
    Ok(base)
}

pub(crate) fn shader_dir(root: &Path) -> Option<PathBuf> {
    let source_shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/replace");
    [root.join("shader-replace"), source_shaders]
        .into_iter()
        .find(|p| p.is_dir())
}

pub(crate) use crate::config::validate_path as check_path;

pub(crate) use crate::config::migrate_core_exe as migrate_core;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_candidates_put_bin_vex_exe_first() {
        let dir = Path::new(r"C:\install");
        let candidates = engine_candidates(dir);
        assert_eq!(candidates[0], dir.join("bin").join("vex.exe"));
        assert_eq!(candidates[1], dir.join("engine").join("vex.exe"));
        assert_eq!(candidates[2], dir.join("vex.exe"));
    }

    #[test]
    fn launcher_itself_is_never_chosen_as_engine() {
        // NTFS is case-insensitive: the root `VEX.exe` launcher and a
        // `vex.exe` candidate in the same folder are the same file.
        let launcher = Path::new(r"C:\Users\dev\Desktop\VEX\VEX.exe");
        let root_candidate = Path::new(r"C:\Users\dev\Desktop\VEX\vex.exe");
        assert!(is_launcher_itself(root_candidate, Some(launcher)));
        // The engine in `bin\` is a different file and stays eligible.
        let bin_candidate = Path::new(r"C:\Users\dev\Desktop\VEX\bin\vex.exe");
        assert!(!is_launcher_itself(bin_candidate, Some(launcher)));
        // Without a launcher path nothing is excluded.
        assert!(!is_launcher_itself(root_candidate, None));
    }

    #[test]
    fn search_skips_launcher_and_prefers_bin_engine() {
        // Mirrors `initial()`: candidates are filtered before `is_file()`.
        let launcher = Some(Path::new(r"C:\install\VEX.exe"));
        let eligible: Vec<PathBuf> = engine_candidates(Path::new(r"C:\install"))
            .into_iter()
            .filter(|file| !is_launcher_itself(file, launcher))
            .collect();
        assert_eq!(eligible[0], Path::new(r"C:\install\bin\vex.exe").to_path_buf());
        assert!(!eligible.iter().any(|p| p == Path::new(r"C:\install\vex.exe")));
        assert!(eligible.iter().any(|p| p == Path::new(r"C:\install\bin\vex.exe")));
    }
}
