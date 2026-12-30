//! Release guard for v0.7.2 (eeb86ae); in Tequila the two source digests are
//! Tequila's own (its translator carries its rules), pinned at the v0.7.3 sync. Run after building larp with the release DXC.
//! Set VODKA_SHADER_REPLACE_DIR to check a staged package instead of the build tree.
//! Before building, use `-- --skip shipped_replacements` to check just the source invariants.
//! A new executable still changes the manifest identity. These checks guard the
//! formats and key inputs, not actual driver acceptance or a warm launch.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

include!("../src/retired_shaders.rs");

const SHADER: &str = include_str!("../src/shader_cache.rs");
const MANIFEST: &str = include_str!("../src/pipeline/manifest.rs");
const BLOBS: &str = include_str!("../src/pipeline/blobs.rs");
const CREATED: &str = include_str!("../src/pipeline/created.rs");
const SAMPLERS: &str = include_str!("../src/pipeline/samplers.rs");
const MAKE: &str = include_str!("../src/pipeline/make.rs");
const HOST: &str = include_str!("../src/pipeline/host.rs");

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
}

#[test]
fn disk_formats() {
    for (source, declaration) in [
        (SHADER, r#"const MAGIC: &[u8; 4] = b"VSH5";"#),
        (SHADER, "CacheKey::for_version(id, 2, &input)"),
        (
            MANIFEST,
            r#"const FILE_PREFIX: &str = "warm-manifest-v2-";"#,
        ),
        (MANIFEST, r#"const MAGIC: &[u8; 8] = b"VICMAN02";"#),
        (MANIFEST, r#"const VERSION: &[u8] = b"warm-manifest-v2";"#),
        (MANIFEST, "const IDENTITY: usize = 32;"),
        (MANIFEST, "const HEADER: usize = MAGIC.len() + IDENTITY;"),
        (MANIFEST, "const RECORD: usize = 32;"),
        (BLOBS, r#"const TAG: &[u8; 8] = b"VICBLOB1";"#),
        (BLOBS, "const HEADER: usize = 8 + 8 + 16;"),
        (CREATED, r#"const TAG: &[u8; 8] = b"VICPSOS1";"#),
        (CREATED, r#"const SHADERS_TAG: &[u8; 8] = b"VICPSHD1";"#),
        (
            CREATED,
            r#"const STAGES: [&str; 8] = ["vertex", "pixel", "domain", "hull", "geometry", "compute", "amplification", "mesh"];"#,
        ),
        (SAMPLERS, "const GENERATION: u32 = 1;"),
        (
            HOST,
            "Version: windows::Win32::Graphics::Direct3D12::D3D_ROOT_SIGNATURE_VERSION_1_1,",
        ),
    ] {
        assert!(
            source.lines().any(|line| line.trim() == declaration),
            "changed v0.7.2 declaration: {declaration}"
        );
    }
    let key = larp_pipeline::CacheKey::for_version("shader.dxil", 2, b"v072");
    assert_eq!(
        key.to_hex(),
        "0c0ea0fe3bb6cd93cb1ae92edfbc83b044a9e31106b0912894c3b327ae465a83"
    );
}

// Conservative source snapshots. Normalize checkout line endings and frame
// inputs separately so moving bytes from one input to the next is visible.
fn pin(label: &str, inputs: impl IntoIterator<Item = impl AsRef<str>>, expected: &str) {
    let mut hash = blake3::Hasher::new();
    for input in inputs {
        let text = input.as_ref().replace("\r\n", "\n");
        hash.update(&(text.len() as u64).to_le_bytes());
        hash.update(text.as_bytes());
    }
    let actual = hash.finalize().to_hex();
    assert_eq!(actual.as_str(), expected, "{label} changed since v0.7.2");
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            paths.extend(files(&entry.path()));
        } else {
            paths.push(entry.path());
        }
    }
    paths.sort();
    paths
}

#[test]
fn translation_inputs() {
    // build() hashes both the translator and shader_cache.rs itself.
    pin(
        "translator",
        larp_shader::sources().iter().copied().chain([SHADER]),
        // Re-pinned after the Tequila v0.8.2 port and adding rr_raw.rs to translator sources.
        "151303d6bed5d56355a51fd4d6d72b9219e8022109a41df2a58209712ad77a8a",
    );
    // Per-program rules are deliberately excluded from sources().
    let src = repo().join("crates/larp-shader/src/emit");
    let rules = files(&src.join("by_hash"))
        .into_iter()
        .filter(|path| {
            path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("reflection_tests.rs")
                && !path.ends_with("sun_tile_tests.rs")
        })
        .chain([src.join("sites/table.rs")])
        .map(|path| fs::read_to_string(path).unwrap());
    pin(
        "per-program rules",
        rules,
        // Re-pinned for the Tequila by-hash rule set.
        "b84e7212a429e1507aba2d63b98ba860cd3afdf5f7cc726253123bec9d81a3e9",
    );
}

// The private key builders have no single version number. Limit the snapshots
// to the relevant sections so e.g. changing the worker queue stays possible.
fn section<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let from = source
        .find(start)
        .unwrap_or_else(|| panic!("missing {start}"));
    source[from..]
        .split_once(end)
        .unwrap_or_else(|| panic!("missing {end} after {start}"))
        .0
        .trim_end_matches('\r')
}

#[test]
fn pipeline_keys() {
    pin(
        "warm identity",
        [
            section(MANIFEST, "impl Parts {", "fn exe_hash()"),
            section(
                include_str!("../src/shader_replace.rs"),
                "pub(crate) fn identity()",
                "fn folder()",
            ),
        ],
        // Re-pinned after the Tequila manifest and shader_replace identity update.
        "ecd1af975bcde23557734a6569aeda5ad2eda3ecc17a3e60c6cf3a1f5339f256",
    );
    pin(
        "pipeline keys",
        [
            section(MAKE, "pub(crate) fn key_of", "\n}"),
            section(MAKE, "fn quad_key(", "\n}"),
            section(BLOBS, "pub(crate) fn name(", "\n}"),
            section(BLOBS, "fn path_of(", "\n}"),
            section(CREATED, "const FILE:", "const STAGES:").trim(),
            section(HOST, "pub(crate) fn describe(", "#[cfg(test)]"),
        ],
        // Re-pinned after the Tequila pipeline key builders update.
        "5d577c9ed006fe067322379e174017fe33feb6b7106f94a7490edb7e6819f82c",
    );
    // Stage selection, shared SRVs and descriptor flags affect the serialized
    // root even before the first root parameter is pushed. Start at fn build(
    // because HostPipeline::new intentionally routes only the two NVIDIA
    // sun-tile compute shaders to lean=true without altering fn build or any
    // other pipeline's root signature or blob key.
    pin(
        "root signature and blob inputs",
        [
            section(HOST, "const RECTANGLES:", "pub(crate) struct Stage"),
            section(HOST, "pub(crate) fn table_srv_range_flags(", "\n}"),
            section(HOST, "fn build(", "let make = |desc:"),
            section(HOST, "fn code_bytes", "\n#[cfg(test)]"),
        ],
        // Re-pinned after the Tequila root signature inputs update.
        "d34b5b22fc83de1f4eac43a9a932bcd0972a9580b708f04e22999d2b3065a463",
    );
    // Include the conversion both to and from sampler words, as well as
    // the ordered table and the places appended to the serialized root.
    pin(
        "static sampler encoding",
        [section(SAMPLERS, "type Words =", "\n#[cfg(test)]")],
        // Re-pinned after the Tequila sampler encoding update.
        "d019c26bdb03f05383adbf1c819ca7b991fb3911ad7e418189c0a1d299f21a4e",
    );
    // Identical keys still miss if the host bucket or payload format moves.
    pin(
        "pipeline blob directory and payload",
        [
            section(
                BLOBS,
                "pub fn use_pipeline_cache(",
                "pub(crate) fn save_created(",
            ),
            section(BLOBS, "const TAG:", "fn hex_pair("),
        ],
        // Re-pinned after the Tequila pipeline blob directory update.
        "35fa0a4f8f793c58d5404e48d1cec54b3cdeed59a0ce1bb8dba89d3bf31108aa",
    );
}

#[test]
fn replacement_inputs() {
    // A stale build tree must not hide a source edit, addition or removal.
    let dir = repo().join("shaders/replace");
    let sources = files(&dir)
        .into_iter()
        .filter(|path| path.extension().is_some_and(|e| e != "md"))
        .flat_map(|path| {
            [
                path.strip_prefix(&dir)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .replace('\\', "/"),
                fs::read_to_string(path).unwrap(),
            ]
        });
    let build = include_str!("../../../apps/larp/build.rs");
    pin(
        "replacement sources and compiler options",
        sources.chain([
            section(build, "const STAGES:", "fn modified(").to_owned(),
            section(build, "fn compile(", "fn stage_replacements(").to_owned(),
            section(build, "fn replacements()", "compile_pending(jobs,").to_owned(),
        ]),
        // Re-pinned for the Tequila replacement sources and build.rs options.
        "bef322a3b21dbecd9e4f41259288d5c218f3f7d420f7743b27565789ac9cf871",
    );
}

// larp-gpu has no SHA-256 dependency. Use one batch of the platform's
// checksum tool, with file names passed as data, never as shell code.
fn sha256(dir: &Path, names: &[String]) -> Vec<String> {
    #[cfg(windows)]
    let output = Command::new("powershell.exe")
        .current_dir(dir)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r#"$ErrorActionPreference = 'Stop'
            foreach ($name in $env:VODKA_HASH_FILES.Split('|')) {
                (Get-FileHash -LiteralPath $name -Algorithm SHA256).Hash.ToLowerInvariant()
            }"#,
        ])
        .env("VODKA_HASH_FILES", names.join("|"))
        .output()
        .unwrap();
    #[cfg(not(windows))]
    let output = Command::new("sha256sum")
        .current_dir(dir)
        .arg("--")
        .args(names)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let hashes: Vec<_> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| line.split_whitespace().next().unwrap().to_owned())
        .collect();
    assert_eq!(hashes.len(), names.len());
    hashes
}

#[test]
fn shipped_replacements() {
    // Inventory and integrity guard for the current Tequila replacement pack:
    // - exact expected set from non-retired sources in shaders/replace (no unexpected or missing file);
    // - every compiled .dxil is a non-empty DXBC shader container;
    // - every copied sidecar is byte-identical to its shaders/replace source file.
    let source_root = repo().join("shaders/replace");
    let dir = repo().join("target/shader-replace");
    assert!(dir.is_dir(), "missing {}: build larp first", dir.display());

    let mut expected: BTreeMap<String, Option<PathBuf>> = BTreeMap::new();
    for entry in fs::read_dir(&source_root).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let Some((stem, ext)) = name.rsplit_once('.') else { continue };
        if RETIRED.contains(&stem) {
            continue;
        }
        if ext == "hlsl" {
            expected.insert(format!("{stem}.dxil"), None);
        } else if matches!(ext.to_ascii_lowercase().as_str(), "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs") {
            expected.insert(name, Some(path.clone()));
        }
    }
    assert!(!expected.is_empty(), "no replacement sources found in {}", source_root.display());
    if source_root.join("raw").is_dir() {
        for entry in fs::read_dir(source_root.join("raw")).unwrap() {
            let path = entry.unwrap().path();
            if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("hlsl") {
                continue;
            }
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            let (stem, _) = name.rsplit_once('.').unwrap();
            if RETIRED.contains(&stem) {
                continue;
            }
            expected.insert(format!("raw/{stem}.dxil"), None);
        }
    }
    if source_root.join("191ecaed66eea3b1.compute.hlsl").is_file() {
        expected.insert("nvidia-od/191ecaed66eea3b1.compute.dxil".to_owned(), None);
    }

    let mut names = Vec::new();
    for path in files(&dir) {
        let name = path
            .strip_prefix(&dir)
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/");
        if name.ends_with(".sha256") || name.ends_with(".txt") || name.ends_with(".json") {
            continue;
        }
        let base = name.rsplit('/').next().unwrap_or(&name);
        let Some((stem, ext)) = base.rsplit_once('.') else {
            continue;
        };
        if !matches!(
            ext.to_ascii_lowercase().as_str(),
            "dxil" | "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs"
        ) {
            continue;
        }
        // Retired shaders built by apps/larp are excluded from this inventory check.
        let bare_stem = base.rsplit_once('.').map(|(s, _)| s).unwrap_or(stem);
        let hex_part = bare_stem.split('.').next().unwrap_or(bare_stem);
        if RETIRED.contains(&hex_part) || RETIRED.contains(&stem) {
            continue;
        }
        assert!(expected.contains_key(name.as_str()), "unexpected replacement: {name}");
        names.push(name);
    }
    names.sort();
    assert_eq!(names.len(), expected.len(), "replacement file count mismatch");
    for (name, source_sidecar) in &expected {
        assert!(names.binary_search(name).is_ok(), "missing replacement: {name}");
        let bytes = fs::read(dir.join(name)).unwrap();
        if name.ends_with(".dxil") {
            assert!(bytes.len() > 64 && bytes.starts_with(b"DXBC"), "invalid or empty DXIL container: {name}");
        } else if let Some(src) = source_sidecar {
            assert_eq!(bytes, fs::read(src).unwrap(), "sidecar differs from source: {name}");
        }
    }
}

