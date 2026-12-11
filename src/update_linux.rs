//! Updates on Linux. The .deb adds Nimbra's signed APT repository (nimbra.me/apt), and the
//! .rpm its DNF repository (nimbra.me/rpm), so the system installs new versions; Nimbra only
//! asks it to. The check reads the same feed as the
//! Mac's for the newest version, and when there is one the window offers it. Asked to,
//! PackageKit (what GNOME Software and KDE Discover use) refreshes the package lists and
//! installs that version from the repository, only if its signature is trusted; the desktop
//! asks for the administrator's password itself. The new Nimbra is then in /usr/bin, and a
//! restart opens it. A version Software Updater installed meanwhile is offered the same way.
//!
//! Only the .deb's and the .rpm's Nimbra update (`bundle`): the tarball, Arch's package
//! (pacman updates it) and other builds are left to their own way.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, anyhow, bail};
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::OwnedObjectPath;

use super::{Progress, Reporter, Stage, newer, report};

/// Where the .deb and the .rpm install Nimbra.
const INSTALLED: &str = "/usr/bin/nimbra";

/// PackageKit's names, flags and codes (pk-enum.h).
const PACKAGEKIT: &str = "org.freedesktop.PackageKit";
const TRANSACTION: &str = "org.freedesktop.PackageKit.Transaction";
/// PK_FILTER_ENUM_NONE, as a bitfield.
const FILTER_NONE: u64 = 1 << 1;
/// PK_TRANSACTION_FLAG_ENUM_ONLY_TRUSTED, as a bitfield: only signed packages.
const ONLY_TRUSTED: u64 = 1 << 1;
/// PK_EXIT_ENUM_SUCCESS.
const EXIT_SUCCESS: u32 = 1;

/// The installed Nimbra this process runs from: the .deb's or the .rpm's only.
pub fn bundle() -> Option<PathBuf> {
    let exe = running_from(&std::env::current_exe().ok()?);
    let exe = exe.canonicalize().ok()?;
    (exe == std::path::Path::new(INSTALLED) && installed_version().is_some()).then_some(exe)
}

/// The file this process was started from. Once an update has replaced it, Linux names the
/// old one "/usr/bin/nimbra (deleted)": it is still the installed Nimbra.
fn running_from(exe: &std::path::Path) -> PathBuf {
    let text = exe.to_string_lossy();
    PathBuf::from(text.strip_suffix(" (deleted)").unwrap_or(&text))
}

/// The version the system has installed, when it is newer than this one: installed by
/// Nimbra's update or by Software Updater, it opens with a restart.
pub fn staged() -> Option<String> {
    bundle()?;
    let version = installed_version()?;
    newer(&version, env!("CARGO_PKG_VERSION")).then_some(version)
}

/// The installed package's version, from dpkg, or from rpm where there is no dpkg (Fedora,
/// openSUSE). The .rpm's version is the release's alone (its release number is apart), as
/// PackageKit names it.
fn installed_version() -> Option<String> {
    query(
        "dpkg-query",
        &["--show", "--showformat=${Version}", "nimbra"],
    )
    .or_else(|| query("rpm", &["--query", "--queryformat=%{VERSION}", "nimbra"]))
}

/// What `program` prints, trimmed, when it succeeds and prints something.
fn query(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (output.status.success() && !version.is_empty()).then_some(version)
}

/// Once this process has quit, opens the installed Nimbra again if `relaunch`. The system
/// has already put it in place.
pub fn install_on_quit(relaunch: bool) {
    if !relaunch || staged().is_none() {
        return;
    }
    // The path goes in as an argument, never into the script's text.
    let script = r#"
pid="$1"; app="$2"
while kill -0 "$pid" 2>/dev/null; do sleep 0.2; done
exec "$app"
"#;
    let _ = Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("nimbra-update")
        .arg(std::process::id().to_string())
        .arg(INSTALLED)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Installs `version` from Nimbra's package source through PackageKit, saying how far it
/// has got in `reporter`. Blocking: run off the main thread. The desktop asks for the
/// password; refused, it is an error.
pub fn install(version: &str, reporter: &Reporter) -> Result<()> {
    let result = install_reporting(version, reporter);
    report(reporter, None);
    result
}

fn install_reporting(version: &str, reporter: &Reporter) -> Result<()> {
    if bundle().is_none() {
        bail!("{}", t!("system-update-error-not-deb"));
    }
    let progress = |done: u32| {
        report(
            reporter,
            Some(Progress {
                version: version.to_string(),
                stage: Stage::Downloading {
                    done: u64::from(done.min(100)),
                    total: Some(100),
                },
            }),
        )
    };
    progress(0);
    let bus = Connection::system().with_context(|| t!("system-update-error-reaching-system"))?;
    // The package lists, so the new version is known.
    run(&bus, "RefreshCache", &(false,), |_, _| {}, |_| {})?;
    // The update for Nimbra: the version asked for, from the package source.
    let mut found = None;
    run(
        &bus,
        "GetUpdates",
        &(FILTER_NONE,),
        |_, id| {
            if update_matches(id, version) {
                found = Some(id.to_string());
            }
        },
        |_| {},
    )?;
    let Some(id) = found else {
        bail!(
            "{}",
            t!("system-update-error-not-in-source", version = version)
        );
    };
    run(
        &bus,
        "UpdatePackages",
        &(ONLY_TRUSTED, vec![id]),
        |_, _| {},
        progress,
    )?;
    if installed_version().as_deref() != Some(version) {
        bail!(
            "{}",
            t!("system-update-error-not-installed", version = version)
        );
    }
    report(
        reporter,
        Some(Progress {
            version: version.to_string(),
            stage: Stage::Verifying,
        }),
    );
    Ok(())
}

/// Whether a PackageKit package id ("name;version;arch;data") is Nimbra at `version`. An
/// .rpm's id carries its release number too ("0.1.28-1").
fn update_matches(id: &str, version: &str) -> bool {
    let mut parts = id.split(';');
    parts.next() == Some("nimbra")
        && parts.next().is_some_and(|v| {
            v == version
                || v.strip_prefix(version)
                    .and_then(|rest| rest.strip_prefix('-'))
                    .is_some_and(|release| !release.is_empty())
        })
}

/// Runs one PackageKit transaction to its end: `method` with `body`, each package it names
/// to `package` (its info and id), and its percentage to `percent`. Allowed to ask for the
/// password, which the desktop shows.
fn run<B>(
    bus: &Connection,
    method: &str,
    body: &B,
    mut package: impl FnMut(u32, &str),
    percent: impl Fn(u32),
) -> Result<()>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let packagekit = Proxy::new(bus, PACKAGEKIT, "/org/freedesktop/PackageKit", PACKAGEKIT)
        .with_context(|| t!("system-update-error-reaching-packagekit"))?;
    let path: OwnedObjectPath = packagekit.call("CreateTransaction", &()).map_err(|error| {
        anyhow!(
            "{}",
            t!(
                "system-update-error-no-packagekit",
                error = error.to_string()
            )
        )
    })?;
    let transaction = Proxy::new(bus, PACKAGEKIT, path.into_inner(), TRANSACTION)
        .with_context(|| t!("system-update-error-reaching-packagekit"))?;
    let mut hints = vec!["interactive=true".to_string()];
    if let Ok(locale) = std::env::var("LANG") {
        hints.push(format!("locale={locale}"));
    }
    transaction
        .call::<_, _, ()>("SetHints", &(hints,))
        .with_context(|| t!("system-update-error-asking-packagekit"))?;
    // Listened to before the call, so no signal is missed.
    let signals = transaction
        .receive_all_signals()
        .with_context(|| t!("system-update-error-listening-packagekit"))?;
    transaction
        .call::<_, _, ()>(method, body)
        .with_context(|| t!("system-update-error-asking-packagekit-to", method = method))?;
    let mut error: Option<String> = None;
    for message in signals {
        let header = message.header();
        let Some(member) = header.member() else {
            continue;
        };
        match member.as_str() {
            "Package" => {
                if let Ok((info, id, _)) = message.body().deserialize::<(u32, String, String)>() {
                    package(info, &id);
                }
            }
            "ItemProgress" => {
                if let Ok((_, _, done)) = message.body().deserialize::<(String, u32, u32)>()
                    && done <= 100
                {
                    percent(done);
                }
            }
            "ErrorCode" => {
                if let Ok((_, details)) = message.body().deserialize::<(u32, String)>() {
                    error = Some(details);
                }
            }
            "Finished" => {
                let (exit, _) = message
                    .body()
                    .deserialize::<(u32, u32)>()
                    .with_context(|| t!("system-update-error-reading-packagekit"))?;
                if exit == EXIT_SUCCESS {
                    return Ok(());
                }
                return Err(anyhow!(error.unwrap_or_else(|| {
                    t!("system-update-error-unfinished").to_string()
                })));
            }
            "Destroy" => break,
            _ => {}
        }
    }
    Err(anyhow!(error.unwrap_or_else(|| {
        t!("system-update-error-packagekit-stopped").to_string()
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replaced_binary_is_still_the_installed_one() {
        let path = |p: &str| running_from(std::path::Path::new(p));
        assert_eq!(
            path("/usr/bin/nimbra (deleted)"),
            PathBuf::from("/usr/bin/nimbra")
        );
        assert_eq!(path("/usr/bin/nimbra"), PathBuf::from("/usr/bin/nimbra"));
    }

    #[test]
    fn only_nimbra_at_that_version_is_the_update() {
        assert!(update_matches(
            "nimbra;0.1.28;arm64;nimbra.me_apt",
            "0.1.28"
        ));
        assert!(update_matches("nimbra;0.1.28;amd64;", "0.1.28"));
        assert!(!update_matches("nimbra;0.1.27;arm64;", "0.1.28"));
        assert!(!update_matches("nimbra-tools;0.1.28;arm64;", "0.1.28"));
        assert!(!update_matches("other;nimbra;0.1.28", "0.1.28"));
    }

    #[test]
    fn an_rpm_update_names_its_release_too() {
        assert!(update_matches("nimbra;0.1.28-1;x86_64;nimbra", "0.1.28"));
        assert!(!update_matches("nimbra;0.1.28-;x86_64;nimbra", "0.1.28"));
        assert!(!update_matches("nimbra;0.1.2-1;x86_64;nimbra", "0.1.28"));
        assert!(!update_matches("nimbra;0.1.281-1;x86_64;nimbra", "0.1.28"));
    }
}
