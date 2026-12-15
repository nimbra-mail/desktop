//! Embeds the translations (`locales/<id>/**/*.ftl`, read by `src/i18n.rs`), and on
//! Windows gives nimbra.exe its icon and version details (what Explorer, the taskbar and
//! Settings > Apps show).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    embed_locales();
    wpe_spike();
    println!("cargo:rerun-if-changed=assets/windows/nimbra.ico");
    // Building for Windows on Windows only: the resource compiler is the Windows SDK's. A
    // check from a Mac (`cargo xwin clippy`) needs no icon.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || !cfg!(windows) {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/windows/nimbra.ico")
        .set("ProductName", "Nimbra")
        .set("FileDescription", "Nimbra")
        .set("InternalName", "nimbra")
        .set("OriginalFilename", "nimbra.exe");
    if let Err(error) = resource.compile() {
        // A build without the SDK's tools still makes a working exe, with the default icon.
        println!("cargo:warning=no icon in nimbra.exe: {error}");
    }
}

/// Writes `OUT_DIR/locales.rs`: `sources(id)`, each of a locale's files by its name under
/// the locale's folder ("settings", "platform/macos") with its text, built in.
fn embed_locales() {
    // Read when the script runs, not built into it: worktrees sharing a target folder
    // share this script's binary, and each must embed its own locales.
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("cargo's CARGO_MANIFEST_DIR");
    let root = Path::new(&manifest).join("locales");
    println!("cargo:rerun-if-changed=locales");
    let mut locales: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("the locales folder")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    locales.sort();
    let mut arms = String::new();
    for locale in locales {
        let id = locale
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a locale id");
        let mut files = Vec::new();
        ftl_files(&locale, &mut files);
        files.sort();
        let mut rows = String::new();
        for file in files {
            println!("cargo:rerun-if-changed={}", file.display());
            let name = file
                .strip_prefix(&locale)
                .expect("under its locale")
                .with_extension("")
                .to_string_lossy()
                .replace('\\', "/");
            writeln!(
                rows,
                "        ({name:?}, include_str!({:?})),",
                file.display().to_string()
            )
            .unwrap();
        }
        writeln!(arms, "    {id:?} => &[\n{rows}    ],").unwrap();
    }
    let source = format!(
        "/// A locale's files, by name, with their text.\npub(crate) fn sources(id: &str) -> &'static [(&'static str, &'static str)] {{\n    match id {{\n{arms}    _ => &[],\n    }}\n}}\n"
    );
    let out = Path::new(&std::env::var("OUT_DIR").expect("cargo's OUT_DIR")).join("locales.rs");
    std::fs::write(out, source).expect("locales.rs written");
}

/// Every `.ftl` file under `dir`, in its subfolders too.
fn ftl_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a locale folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            ftl_files(&path, found);
        } else if path.extension().is_some_and(|kind| kind == "ftl") {
            found.push(path);
        }
    }
}

/// The WPE spike's C glue (`examples/wpe_spike.rs`), only with NIMBRA_WPE_SPIKE set.
fn wpe_spike() {
    println!("cargo:rerun-if-env-changed=NIMBRA_WPE_SPIKE");
    println!("cargo:rerun-if-changed=spike/wpe/glue.c");
    if std::env::var_os("NIMBRA_WPE_SPIKE").is_none() {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let pkg = |flag: &str| {
        let o = std::process::Command::new("pkg-config")
            .args([flag, "wpe-webkit-2.0", "wpe-platform-2.0"])
            .output()
            .unwrap();
        String::from_utf8(o.stdout).unwrap()
    };
    let cflags = pkg("--cflags");
    let obj = out.join("glue.o");
    let ok = std::process::Command::new("cc")
        .args(["-c", "-O2", "-fPIC", "spike/wpe/glue.c", "-o"])
        .arg(&obj)
        .args(cflags.split_whitespace())
        .status()
        .unwrap();
    assert!(ok.success());
    let lib = out.join("libwpespike.a");
    let _ = std::fs::remove_file(&lib);
    assert!(std::process::Command::new("ar").arg("rcs").arg(&lib).arg(&obj).status().unwrap().success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=wpespike");
    for flag in pkg("--libs").split_whitespace() {
        if let Some(l) = flag.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={l}");
        }
    }
}
