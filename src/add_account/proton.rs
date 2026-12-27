//! Proton Mail, through Proton Mail Bridge: Proton has no IMAP or SMTP of its own to sign
//! in to, as its mail is encrypted on the user's devices. Bridge, Proton's app for paid
//! plans, runs on this computer, decrypts there, and serves IMAP and SMTP to it alone with
//! a password it makes. The engine knows Bridge once connected (its folders and labels).

use crate::servers::{Security, Server, Servers};

/// The provider's name, on its card and as its form's title.
pub(super) const NAME: &str = "Proton Mail";

/// Proton's page to download Bridge.
pub(super) const BRIDGE: &str = "https://proton.me/mail/bridge";

/// Proton's help on Bridge, for the form's Help.
pub(super) const HELP: &str = "https://proton.me/support/bridge";

/// Proton's purple, for its logo.
pub(super) fn purple() -> gpui::Hsla {
    gpui::rgb(0x6D4AFF).into()
}

/// Whether an address is on one of Proton's own domains. One on the user's own domain can
/// be Proton's too: the card is the way in for it.
pub(super) fn is_address(email: &str) -> bool {
    email.trim().rsplit_once('@').is_some_and(|(_, domain)| {
        ["proton.me", "protonmail.com", "protonmail.ch", "pm.me"]
            .iter()
            .any(|ours| domain.eq_ignore_ascii_case(ours))
    })
}

/// Bridge's servers with the ports it uses unless they are taken, and the certificates the
/// user trusted for them (incoming, outgoing).
pub(super) fn servers(email: &str, certificates: &(Option<String>, Option<String>)) -> Servers {
    let server = |port, certificate: &Option<String>| {
        let server = Server::new("127.0.0.1", port, Security::StartTls);
        match certificate {
            Some(fingerprint) => server.trusting(fingerprint),
            None => server,
        }
    };
    Servers {
        username: email.trim().to_string(),
        imap: server(1143, &certificates.0),
        smtp: server(1025, &certificates.1),
    }
}

/// Whether both servers are on this computer, as Bridge is.
pub(super) fn on_this_computer(servers: &Servers) -> bool {
    [&servers.imap, &servers.smtp]
        .iter()
        .all(|server| crate::tls::is_local(&server.host))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protons_own_domains_are_known() {
        for email in [
            "ana@proton.me",
            "Ana@ProtonMail.com ",
            "a@protonmail.ch",
            "a@pm.me",
        ] {
            assert!(is_address(email), "{email}");
        }
        for email in [
            "ana@example.com",
            "proton.me",
            "ana@notproton.me",
            "a@proton.me.example",
        ] {
            assert!(!is_address(email), "{email}");
        }
    }

    #[test]
    fn bridge_is_reached_on_this_computer_only_and_securely() {
        let servers = servers(" ana@proton.me", &(Some("ab".into()), None));
        assert_eq!(servers.username, "ana@proton.me");
        assert!(on_this_computer(&servers));
        for (server, port) in [(&servers.imap, 1143), (&servers.smtp, 1025)] {
            assert_eq!((server.port, server.security), (port, Security::StartTls));
        }
        assert_eq!(servers.imap.certificate.as_deref(), Some("ab"));
        assert_eq!(servers.smtp.certificate, None);
        assert!(servers.check().is_ok());
    }
}
