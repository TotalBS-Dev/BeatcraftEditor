//! Usage (from the repo root):
//!   cargo x pack [--target <triple>] [--include <file>]...
use clap::{Parser, ValueEnum};
use serde_json::Value;
use std::{env, error::Error, fs::{self, File}, io, path::{Path, PathBuf}, process::{Command, Stdio}};
use zip::{ZipWriter, write::SimpleFileOptions};

const PACKAGE: &str = "beatcraft-editor";
// The folder uses an underscore, unlike the package name
const PACKAGE_DIR: &str = "beatcraft_editor";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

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

#[derive(Parser)]
#[command(bin_name = "cargo x")]
enum Cli {
    /// Build and package the editor for a release
    Pack {
        /// Target triple [default: this machine]
        #[arg(long)]
        target: Option<String>,
        /// Extra file to put in the archive (repeatable)
        #[arg(long = "include", value_name = "FILE")]
        extras: Vec<PathBuf>,
        /// Build with only these features [default: all]
        #[arg(long, value_enum, value_delimiter = ',')]
        features: Vec<Feature>,
    },
}

fn main() -> Result<()> {
    let Cli::Pack { target, extras, mut features } = Cli::parse();
    features.sort();
    features.dedup();
    // Asking for every feature is the same build as the default
    if features.len() == Feature::value_variants().len() {
        features.clear();
    }
    let feature_names: Vec<_> = features.iter().map(|f| f.name()).collect();
    let target = match target {
        Some(t) => t,
        None => host_triple()?,
    };

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("no repo root")?;
    let build_dir = root.join("target/xtask-build");
    let mut build = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    build
        .args(["build", "--release", "--target", &target])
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
    if !output.status.success() {
        return Err(format!("build failed: {}", output.status).into());
    }
    let binaries: Vec<PathBuf> = String::from_utf8(output.stdout)?
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        // Only binaries have an "executable" path; libraries and build scripts don't
        .filter_map(|msg| msg["executable"].as_str().map(PathBuf::from))
        .collect();
    if binaries.is_empty() {
        return Err(format!("{PACKAGE} produced no binary").into());
    }

    let windows = target.contains("windows");
    let dist = root.join("target/dist");
    // Label partial builds so they don't overwrite the full one
    let mut name = format!("{PACKAGE}-{target}");
    for feature in &feature_names {
        name = format!("{name}-{feature}");
    }
    let stage = dist.join(&name);
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    fs::create_dir_all(&stage)?;
    let mut exe_names = Vec::new();
    for binary in &binaries {
        let exe = binary.file_name().ok_or("bad binary path")?;
        fs::copy(binary, stage.join(exe))
            .map_err(|e| format!("copying {}: {e}", binary.display()))?;
        exe_names.push(exe.to_string_lossy().into_owned());
    }
    for file in &extras {
        let file_name = file.file_name().ok_or("--include needs a file path")?;
        fs::copy(file, stage.join(file_name))
            .map_err(|e| format!("copying {}: {e}", file.display()))?;
    }
    if target.contains("apple") {
        for exe in &exe_names {
            bundle_openal_macos(&stage, &stage.join(exe))?;
        }
    }

    let archive = dist.join(format!("{name}.zip"));
    zip_dir(&stage, &archive, &name, &exe_names)?;
    println!("created {}", archive.display());
    Ok(())
}

// Everything goes under a `<root>/` folder so unzipping doesn't scatter files
// into the user's current directory.
fn zip_dir(dir: &Path, archive: &Path, root: &str, exe_names: &[String]) -> Result<()> {
    let mut zip = ZipWriter::new(File::create(archive)?);
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let file_name = entry.file_name().to_string_lossy().into_owned();
        // Without the executable bit, macOS and Linux users can't launch it
        let mode = if exe_names.contains(&file_name) { 0o755 } else { 0o644 };
        let options = SimpleFileOptions::default().unix_permissions(mode);
        zip.start_file(format!("{root}/{file_name}"), options)?;
        io::copy(&mut File::open(entry.path())?, &mut zip)?;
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
    let file = Path::new(old).file_name().ok_or("bad dylib path")?;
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

fn host_triple() -> Result<String> {
    let out = Command::new("rustc").arg("-vV").output()?;
    String::from_utf8(out.stdout)?
        .lines()
        .find_map(|l| l.strip_prefix("host: ").map(String::from))
        .ok_or_else(|| "could not detect host triple".into())
}

fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd.status().map_err(|e| format!("{cmd:?}: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{cmd:?} failed: {status}").into()) }
}