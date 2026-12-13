//! The server's end of the helper's connection on each system, and who is on the other end:
//! whether it is this user's (and on a Mac, a program signed by Nimbra's team), and which
//! app started the helper, to name it when asking the user.
//!
//! Naming the app is best effort: any program the user runs can start the helper, so the
//! name only tells well-behaved assistants apart. What the user allows each account to do,
//! and confirming each send in Nimbra, is what keeps mail safe.

/// One accepted connection.
pub struct Connection {
    pub stream: Stream,
    /// The process is this user's (and on a Mac, signed as Nimbra's helper).
    pub trusted: bool,
    /// The app that started the helper ("Claude", "Cursor", "claude"…).
    pub client: String,
}

/// When the app that started the helper can't be told.
const UNKNOWN: &str = "An assistant";

#[cfg(unix)]
pub use unix::*;

#[cfg(unix)]
mod unix {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};

    use anyhow::Context;
    use tokio::net::{UnixListener, UnixStream};

    use super::Connection;
    use crate::mcp::place;

    pub type Stream = UnixStream;

    pub struct Listener {
        listener: UnixListener,
        path: std::path::PathBuf,
    }

    impl Listener {
        /// Listens at `place::socket()`, in a folder only this user can open, as a socket
        /// only they can use. One left by an app that ended is replaced; one another Nimbra
        /// still answers on is not.
        pub fn bind() -> anyhow::Result<Listener> {
            let path = place::socket().context("no folder for the assistants' socket")?;
            if path.as_os_str().len() > place::MOST_PATH {
                anyhow::bail!(
                    "the assistants' socket path is too long: {}",
                    path.display()
                );
            }
            let folder = path.parent().context("no folder")?;
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(folder)?;
            // SAFETY: getuid has no preconditions and cannot fail.
            let uid = unsafe { libc::getuid() };
            if std::fs::metadata(folder)?.uid() != uid {
                anyhow::bail!(
                    "the assistants' folder isn't this user's: {}",
                    folder.display()
                );
            }
            if std::os::unix::net::UnixStream::connect(&path).is_ok() {
                anyhow::bail!("another Nimbra is already listening for assistants");
            }
            let _ = std::fs::remove_file(&path);
            // Made with no access for others, before anyone can connect.
            // SAFETY: umask only changes this process's mask; restored right after.
            let before = unsafe { libc::umask(0o177) };
            let bound = UnixListener::bind(&path);
            unsafe { libc::umask(before) };
            let listener = bound?;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
            Ok(Listener { listener, path })
        }

        pub async fn accept(&self) -> std::io::Result<Connection> {
            let (stream, _) = self.listener.accept().await?;
            let credentials = stream.peer_cred()?;
            // SAFETY: as above.
            let same_user = credentials.uid() == unsafe { libc::getuid() };
            let pid = credentials.pid().filter(|pid| *pid > 0);
            let trusted = same_user && pid.is_some_and(super::signed_as_helper);
            let client = pid
                .and_then(super::starter)
                .unwrap_or_else(|| super::UNKNOWN.into());
            Ok(Connection {
                stream,
                trusted,
                client,
            })
        }

        pub fn close(self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Whether the process is Nimbra's helper, as its code signature says (Nimbra's team and
/// the helper's identifier). A build that isn't signed (development) trusts any process of
/// the user's, as Linux does.
#[cfg(target_os = "macos")]
fn signed_as_helper(_pid: i32) -> bool {
    // TODO(mcp): check the peer's code signature by its audit token (SecCodeCopyGuestWithAttributes
    // with kSecGuestAttributeAudit, requirement: anchor apple generic and certificate
    // leaf[subject.OU] = Nimbra's team and identifier "com.riangle.nimbra.mcp"), once the
    // helper is signed by the bundling scripts.
    true
}

/// Linux has no code signatures to check: the socket's folder and mode keep it to the user.
#[cfg(target_os = "linux")]
fn signed_as_helper(_pid: i32) -> bool {
    true
}

/// The app that started process `pid` (the helper): its parent, named by the app it is in
/// when it is one (Claude Desktop's helper process is inside Claude.app), else by its
/// program's name (a command-line assistant: "claude", "codex").
#[cfg(target_os = "macos")]
fn starter(pid: i32) -> Option<String> {
    let parent = parent_of(pid)?;
    let path = path_of(parent)?;
    Some(app_name(&path))
}

#[cfg(target_os = "macos")]
fn parent_of(pid: i32) -> Option<i32> {
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: the buffer is a proc_bsdinfo of the size given.
    let read = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            (&mut info as *mut libc::proc_bsdinfo).cast(),
            size,
        )
    };
    (read == size && info.pbi_ppid > 1).then_some(info.pbi_ppid as i32)
}

#[cfg(target_os = "macos")]
fn path_of(pid: i32) -> Option<String> {
    let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the buffer is as long as said.
    let len = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    if len <= 0 {
        return None;
    }
    buffer.truncate(len as usize);
    String::from_utf8(buffer).ok()
}

/// The outermost app a program is inside ("/Applications/Claude.app/Contents/Frameworks/
/// Claude Helper.app/…" is "Claude"), or the program's own name. A program named by its
/// version (".local/share/claude/versions/2.1.300") is named by the folder it is kept in.
fn app_name(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if let Some(app) = parts.iter().find_map(|part| part.strip_suffix(".app")) {
        return app.to_string();
    }
    parts
        .iter()
        .rev()
        .find(|part| {
            !part.starts_with(|c: char| c.is_ascii_digit())
                && **part != "versions"
                && **part != "bin"
        })
        .map(|name| name.to_string())
        .unwrap_or_else(|| UNKNOWN.into())
}

#[cfg(target_os = "linux")]
fn starter(pid: i32) -> Option<String> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The name is in parentheses and may hold spaces: the fields after it are plain.
    let after = &stat[stat.rfind(')')? + 1..];
    let parent: i32 = after.split_whitespace().nth(1)?.parse().ok()?;
    if parent <= 1 {
        return None;
    }
    let exe = std::fs::read_link(format!("/proc/{parent}/exe")).ok();
    let name = exe
        .as_ref()
        .and_then(|exe| exe.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .or_else(|| {
            std::fs::read_to_string(format!("/proc/{parent}/comm"))
                .ok()
                .map(|comm| comm.trim().to_string())
        })?;
    Some(name)
}

#[cfg(windows)]
pub use windows_pipe::*;

#[cfg(windows)]
mod windows_pipe {
    use anyhow::Context;
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
    use tokio::sync::Mutex;

    use super::Connection;
    use crate::mcp::place;

    pub type Stream = NamedPipeServer;

    /// A named pipe takes one client per instance: the next instance is made as each is
    /// taken.
    pub struct Listener {
        name: String,
        next: Mutex<Option<NamedPipeServer>>,
    }

    impl Listener {
        pub fn bind() -> anyhow::Result<Listener> {
            let name = place::socket()
                .context("no name for the assistants' pipe")?
                .to_string_lossy()
                .into_owned();
            // The first instance, so another program can't have made the pipe first; and
            // only this computer's clients.
            let first = ServerOptions::new()
                .first_pipe_instance(true)
                .reject_remote_clients(true)
                .create(&name)
                .context("another Nimbra is already listening for assistants")?;
            Ok(Listener {
                name,
                next: Mutex::new(Some(first)),
            })
        }

        pub async fn accept(&self) -> std::io::Result<Connection> {
            let mut next = self.next.lock().await;
            let server = match next.take() {
                Some(server) => server,
                None => ServerOptions::new()
                    .reject_remote_clients(true)
                    .create(&self.name)?,
            };
            server.connect().await?;
            *next = Some(
                ServerOptions::new()
                    .reject_remote_clients(true)
                    .create(&self.name)?,
            );
            let client = client_name(&server).unwrap_or_else(|| super::UNKNOWN.into());
            Ok(Connection {
                stream: server,
                // TODO(mcp): limit the pipe to this user's SID (a DACL) and check the
                // client's token; until then, Windows only lets this session's programs in.
                trusted: true,
                client,
            })
        }

        pub fn close(self) {}
    }

    /// The program that started the helper on the other end.
    fn client_name(_server: &NamedPipeServer) -> Option<String> {
        // TODO(mcp): GetNamedPipeClientProcessId, its parent, QueryFullProcessImageNameW.
        None
    }
}

#[cfg(test)]
mod tests {
    use super::app_name;

    #[test]
    fn an_app_is_named_by_its_outermost_bundle() {
        assert_eq!(
            app_name(
                "/Applications/Claude.app/Contents/Frameworks/Claude Helper.app/Contents/MacOS/Claude Helper"
            ),
            "Claude"
        );
        assert_eq!(app_name("/Users/me/.local/bin/claude"), "claude");
        assert_eq!(
            app_name("/Users/me/.local/share/claude/versions/2.1.300"),
            "claude"
        );
        assert_eq!(app_name(""), "An assistant");
    }
}
