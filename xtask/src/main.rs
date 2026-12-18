//! Usage (from the repo root):
//!   cargo x pack [-l] [-w] [-m] [--x86_64] [--arm64] [-a] [-n]
//!                [--features <list>] [--include <file or folder>]...
//!   cargo x pack --target <triple>... [--features <list>] [--include <path>]...
//! With no platform flags or --target it builds for this machine only.
use anyhow::{Context, Result, ensure};
use clap::{Args, Parser, ValueEnum};
use serde_json::Value;
use std::{
    env,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use zip::{ZipWriter, write::SimpleFileOptions};

const PACKAGE: &str = "beatcraft-editor";
const PACKAGE_DIR: &str = "beatcraft_editor";

#[derive(Clone, PartialEq)]
struct Target {
    triple: String,
    /// "windows", "linux", "macos", or "other"
    os: &'static str,
    arch: String,
}

impl Target {
    /// Works out the os and arch from the triple, so any triple is accepted.
    fn from_triple(triple: &str) -> Self {
        let os = if triple.contains("windows") {
            "windows"
        } else if triple.contains("apple") {
            "macos"
        } else if triple.contains("linux") {
            "linux"
        } else {
            "other"
        };
        Target {
            triple: triple.to_string(),
            os,
            arch: triple.split('-').next().unwrap_or_default().to_string(),
        }
    }
}

// What -a / -l / -w / -m select from.
const KNOWN: [&str; 5] = [
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
];

fn known_targets() -> Vec<Target> {
    KNOWN.into_iter().map(Target::from_triple).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Feature {
    Mapper,
    MeshEditor,
}

impl Feature {
    fn name(self) -> &'static str {
        match self {
            Feature::Mapper => "mapper",
            Feature::MeshEditor => "mesh-editor",
        }
    }
}

/// Which platforms to build for.
#[derive(Args)]
struct Platforms {
    /// Current platform only (the default)
    #[arg(short, long)]
    native: bool,
    /// All five targets
    #[arg(short, long)]
    all: bool,
    /// Linux
    #[arg(short, long)]
    linux: bool,
    /// Windows
    #[arg(short, long, visible_alias = "win")]
    windows: bool,
    /// macOS
    #[arg(short, long, visible_alias = "mac")]
    macos: bool,
    /// Limit Linux/macOS to x86_64
    #[arg(long, visible_aliases = ["x64", "x86"])]
    x86_64: bool,
    /// Limit Linux/macOS to ARM64
    #[arg(long, visible_aliases = ["aarch", "arm"])]
    arm64: bool,
}

impl Platforms {
    fn selected(&self) -> Vec<Target> {
        let arch_given = self.x86_64 || self.arm64;
        let os_given = self.linux || self.windows || self.macos;
        // An arch flag on its own means "that arch, on Linux and macOS".
        let arch_only = arch_given && !os_given && !self.all && !self.native;
        let default_native = !arch_given && !os_given && !self.all;

        known_targets()
            .into_iter()
            .filter(|t| {
                let is_host = t.os == env::consts::OS && t.arch == env::consts::ARCH;
                if is_host && (self.native || default_native) {
                    return true;
                }
                let os_wanted = self.all
                    || match t.os {
                    "linux" => self.linux || arch_only,
                    "macos" => self.macos || arch_only,
                    _ => self.windows,
                };
                let arch_wanted = t.os == "windows"
                    || !arch_given
                    || (t.arch == "x86_64" && self.x86_64)
                    || (t.arch == "aarch64" && self.arm64);
                os_wanted && arch_wanted
            })
            .collect()
    }
}

#[derive(Parser)]
#[command(bin_name = "cargo x")]
enum Cli {
    /// Build and package the editor for a release
    Pack {
        #[command(flatten)]
        platforms: Platforms,
        /// Build for exactly this target triple (repeatable), instead of
        /// choosing platforms with the flags above
        #[arg(
            long,
            value_name = "TRIPLE",
            conflicts_with_all = ["native", "all", "linux", "windows", "macos", "x86_64", "arm64"]
        )]
        target: Vec<String>,
        /// Extra file or folder to put in the archive (repeatable).
        /// A folder is copied recursively, under its own name.
        #[arg(long = "include", value_name = "PATH")]
        extras: Vec<PathBuf>,
        /// Build with only these features [default: all]
        #[arg(long, value_enum, value_delimiter = ',')]
        features: Vec<Feature>,
    },
}

fn main() -> Result<()> {
    let Cli::Pack { platforms, target, extras, mut features } = Cli::parse();
    features.sort();
    features.dedup();
    // Asking for every feature is the same build as the default
    if features.len() == Feature::value_variants().len() {
        features.clear();
    }
    let feature_names: Vec<_> = features.iter().map(|f| f.name()).collect();

    let targets = if target.is_empty() {
        platforms.selected()
    } else {
        target.iter().map(|t| Target::from_triple(t)).collect()
    };
    ensure!(
        !targets.is_empty(),
        "no supported target matches those options on this machine"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("no repo root")?;

    let mut failed = Vec::new();
    for t in targets {
        if let Err(e) = pack(root, &t, &feature_names, &extras) {
            eprintln!("{}: {e:#}", t.triple);
            failed.push(t.triple);
        }
    }
    ensure!(failed.is_empty(), "failed targets: {}", failed.join(", "));
    Ok(())
}

fn pack(root: &Path, t: &Target, feature_names: &[&str], extras: &[PathBuf]) -> Result<()> {
    println!("==> {}", t.triple);
    run(Command::new("rustup").args(["target", "add", &t.triple]))?;

    let build_dir = root.join("target/xtask-build");
    let host = env::consts::OS;
    let native = t.os == host && t.arch == env::consts::ARCH;
    let mut build = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    if native || (t.os == host && host != "linux") {
        build.arg("build");
    } else if t.os == "windows" {
        ensure_tool("xwin")?;
        build.args(["xwin", "build"]);
    } else {
        ensure_tool("zigbuild")?; // also needs Zig itself installed
        build.arg("zigbuild");
    }
    build
        .args(["--release", "--target", &t.triple])
        .arg("--manifest-path")
        .arg(root.join(PACKAGE_DIR).join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&build_dir);
    if !feature_names.is_empty() {
        // Both features are on by default, so --features alone couldn't remove one
        build.args(["--no-default-features", "--features", &feature_names.join(",")]);
    }
    // Binary names can differ from the package name, so have Cargo report what it
    // built. Diagnostics still print as usual on stderr.
    let output = build
        .arg("--message-format=json-render-diagnostics")
        .stderr(Stdio::inherit())
        .output()?;
    ensure!(output.status.success(), "build failed: {}", output.status);
    let binaries: Vec<PathBuf> = String::from_utf8(output.stdout)?
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        // Only binaries have an "executable" path; libraries and build scripts don't
        .filter_map(|msg| msg["executable"].as_str().map(PathBuf::from))
        .collect();
    ensure!(!binaries.is_empty(), "{PACKAGE} produced no binary");

    let dist = root.join("target/dist");
    // Label partial builds so they don't overwrite the full one
    let mut name = format!("{PACKAGE}-{}", t.triple);
    for feature in feature_names {
        name = format!("{name}-{feature}");
    }
    let stage = dist.join(&name);
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    fs::create_dir_all(&stage)?;
    let mut exe_names = Vec::new();
    for binary in &binaries {
        let exe = binary.file_name().context("bad binary path")?;
        fs::copy(binary, stage.join(exe))
            .with_context(|| format!("copying {}", binary.display()))?;
        exe_names.push(exe.to_string_lossy().into_owned());
    }
    for extra in extras {
        // canonicalize so `--include .` or `--include ../notices/` still has a name
        let extra = fs::canonicalize(extra)
            .with_context(|| format!("--include {}", extra.display()))?;
        copy_into(&extra, &stage)
            .with_context(|| format!("copying {}", extra.display()))?;
    }
    if t.os == "macos" {
        if host == "macos" {
            for exe in &exe_names {
                bundle_openal_macos(&stage, &stage.join(exe))?;
            }
        } else {
            eprintln!("note: OpenAL isn't bundled for macOS builds made on {host} (needs otool)");
        }
    }

    let archive = dist.join(format!("{name}.zip"));
    zip_dir(&stage, &archive, &name, &exe_names)?;
    println!("created {}", archive.display());
    Ok(())
}

/// Copies a file to `dest_dir/<file name>`, or a folder (recursively)
/// to `dest_dir/<folder name>`.
fn copy_into(src: &Path, dest_dir: &Path) -> Result<()> {
    let name = src.file_name().context("--include needs a file or folder path")?;
    let dest = dest_dir.join(name);
    if src.is_dir() {
        copy_tree(src, &dest)
    } else {
        fs::copy(src, &dest)?;
        Ok(())
    }
}

fn copy_tree(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let to = dst.join(entry.file_name());
        if path.is_dir() {
            copy_tree(&path, &to)?;
        } else {
            fs::copy(&path, &to)?;
        }
    }
    Ok(())
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

// Everything goes under a `<root>/` folder so unzipping doesn't scatter files
// into the user's current directory.
fn zip_dir(dir: &Path, archive: &Path, root: &str, exe_names: &[String]) -> Result<()> {
    let mut zip = ZipWriter::new(File::create(archive)?);
    let mut files = Vec::new();
    collect_files(dir, &mut files)?;
    files.sort(); // same archive layout every time
    for path in files {
        // zip entries always use forward slashes, even when built on Windows
        let rel = path
            .strip_prefix(dir)?
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        // Without the executable bit, macOS and Linux users can't launch it.
        // Only the binaries at the top level get it, not same-named files in folders.
        let mode = if exe_names.contains(&rel) { 0o755 } else { 0o644 };
        let options = SimpleFileOptions::default().unix_permissions(mode);
        zip.start_file(format!("{root}/{rel}"), options)?;
        io::copy(&mut File::open(&path)?, &mut zip)?;
    }
    zip.finish()?;
    Ok(())
}

// The binary records the absolute Homebrew path of OpenAL, so it would fail to
// launch for anyone without that install. Ship the dylib and point at our copy.
fn bundle_openal_macos(stage: &Path, exe: &Path) -> Result<()> {
    // otool -L lists the dylib paths the binary will load
    let out = Command::new("otool").arg("-L").arg(exe).output()?;
    let text = String::from_utf8(out.stdout)?;
    let Some(old) = text
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .find(|p| p.contains("libopenal") && p.starts_with('/'))
    else {
        // No absolute path means there is no local install to depend on
        return Ok(());
    };
    let file = Path::new(old).file_name().context("bad dylib path")?;
    fs::copy(old, stage.join(file))?;
    // install_name_tool rewrites that recorded path. @executable_path keeps it
    // valid wherever the user unzips the folder.
    run(Command::new("install_name_tool")
        .args(["-change", old, &format!("@executable_path/{}", file.to_string_lossy())])
        .arg(exe))?;
    // The edit above invalidates the code signature, and Apple Silicon refuses to
    // run unsigned code. Ad-hoc (`-`) needs no certificate, but won't satisfy
    // Gatekeeper.
    run(Command::new("codesign").args(["--force", "--sign", "-"]).arg(exe))
}

fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd.status().with_context(|| format!("could not start {cmd:?}"))?;
    ensure!(status.success(), "{cmd:?} failed with {status}");
    Ok(())
}

/// Installs a cargo subcommand if it isn't there yet.
fn ensure_tool(subcommand: &str) -> Result<()> {
    let name = format!("cargo-{subcommand}");
    let list = Command::new("cargo").args(["install", "--list"]).output()?;
    let installed = String::from_utf8_lossy(&list.stdout)
        .lines()
        .any(|line| line.starts_with(&format!("{name} ")));
    if !installed {
        run(Command::new("cargo").args(["install", "--locked", &name]))?;
    }
    Ok(())
}