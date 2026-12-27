//! A made-up mailbox behind the real tools, to try the assistants' views in an assistant
//! without touching anyone's mail: `scripts/assistant-demo.sh`. Two accounts in memory:
//! nothing leaves this computer. The first lets the assistant ask to send, with a plain
//! dialog in place of Nimbra's (`answer_sends`); the second stops at drafts. A test, as the server in memory and the accounts
//! and levels set by hand exist only there.

use std::collections::HashMap;
use std::sync::Arc;

use nimbra_core::mail::{self, View};
use nimbra_core::testing::Fake;
use rmcp::ServiceExt;

use super::TEST_ACCOUNTS;
use super::access::{self, Access, Level};
use super::tools::Tools;

/// `Fake`, with messages that say something.
struct Told {
    inner: Arc<Fake>,
    bodies: HashMap<String, String>,
}

/// Passes each of these calls on to the server in memory.
macro_rules! pass_on {
    ($(fn $name:ident($($arg:ident: $of:ty),*) $(-> $out:ty)?;)*) => {
        $(fn $name(&self, $($arg: $of),*) $(-> $out)? { self.inner.$name($($arg),*) })*
    };
}

type Rows = (Vec<mail::Summary>, Option<String>);

impl mail::Provider for Told {
    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        let mut messages = self.inner.thread(id)?;
        if let (Some(first), Some(body)) = (messages.first_mut(), self.bodies.get(id)) {
            first.blocks = nimbra_core::rich::from_text(
                body.split("\n\n").map(str::to_string).collect::<Vec<_>>(),
            );
        }
        Ok(messages)
    }
    /// With what it quotes on its own, as a real server's drafts come.
    fn draft(&self, id: &str) -> anyhow::Result<mail::Draft> {
        let mut draft = self.inner.draft(id)?;
        if let Some(at) = draft.body.find("\n\nOn ") {
            draft.quoted = Some(draft.body.split_off(at).trim_start().to_string());
        }
        Ok(draft)
    }
    fn count_clock(&self) -> Option<&nimbra_core::listing::CountClock> {
        self.inner.count_clock()
    }
    pass_on! {
        fn profile() -> anyhow::Result<(String, String)>;
        fn writes() -> u64;
        fn forget_rows();
        fn keep_rows_in(store: &Arc<nimbra_core::store::Store>);
        fn history(start: &str) -> anyhow::Result<mail::Changes>;
        fn threads_page(view: View, label_id: Option<&str>, limit: usize, page: Option<&str>) -> anyhow::Result<Rows>;
        fn page_after(view: View, label_id: Option<&str>, count: usize) -> anyhow::Result<Option<String>>;
        fn summary(id: &str, recipient: bool) -> anyhow::Result<mail::Summary>;
        fn download(message_id: &str, attachment_id: &str) -> anyhow::Result<Vec<u8>>;
        fn change(id: &str, change: mail::Change) -> anyhow::Result<()>;
        fn draft_for_thread(thread_id: &str) -> anyhow::Result<mail::Draft>;
        fn save_draft(id: Option<&str>, outgoing: &mail::Outgoing) -> anyhow::Result<mail::SavedDraft>;
        fn send_draft(id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()>;
        fn keep_as_draft(id: Option<&str>, outgoing: &mail::Outgoing) -> anyhow::Result<mail::SavedDraft>;
        fn send_saved_draft(id: &str) -> anyhow::Result<()>;
        fn delete_draft(id: &str) -> anyhow::Result<()>;
        fn send_message(outgoing: &mail::Outgoing) -> anyhow::Result<()>;
        fn delete_thread(id: &str) -> anyhow::Result<()>;
        fn labels() -> anyhow::Result<Vec<mail::Label>>;
        fn create_label(name: &str) -> anyhow::Result<mail::Label>;
        fn rename_label(id: &str, name: &str) -> anyhow::Result<()>;
        fn delete_label(id: &str) -> anyhow::Result<()>;
        fn add_label(id: &str, label_id: &str) -> anyhow::Result<()>;
        fn remove_label(id: &str, label_id: &str) -> anyhow::Result<()>;
        fn relabel(id: &str, add: &[&str], remove: &[&str]) -> anyhow::Result<()>;
        fn counts(label_ids: &[String]) -> HashMap<String, (u32, u32)>;
        fn unread_elsewhere() -> anyhow::Result<u32>;
    }
}

/// (id, sender, address, subject, hours ago, text).
type Letter = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    &'static str,
);

const HOME: &[Letter] = &[
    (
        "lea",
        "Léa Marchand",
        "lea@atelier-marchand.example",
        "Devis cuisine, version 2",
        1,
        "Bonjour,\n\nVoici le devis corrigé : j’ai retiré la crédence et gardé le plan de travail en chêne. On arrive à 6 480 €, pose comprise.\n\nJe peux réserver l’équipe pour le 2 février, mais il me faut ton accord avant jeudi.\n\nBonne journée,\n\nLéa",
    ),
    (
        "aubert",
        "Claire Aubert",
        "c.aubert@ecole-tilleuls.example",
        "Sortie du 22 janvier",
        20,
        "Bonjour,\n\nLa classe va au musée le vendredi 22 janvier, de 9 h à 12 h. Il nous manque un parent pour accompagner le groupe.\n\nSeriez-vous disponible ?\n\nClaire Aubert",
    ),
    (
        "train",
        "Lignes du Vercors",
        "info@lignes-vercors.example",
        "Votre train de vendredi change d’horaire",
        3,
        "Bonjour,\n\nEn raison de travaux, votre train du vendredi 15 janvier partira à 17 h 12 au lieu de 17 h 32. Votre place ne change pas : voiture 4, place 26.\n\nLignes du Vercors",
    ),
    (
        "mutuelle",
        "Mutuelle Orée",
        "remboursements@oree.example",
        "Un remboursement vous a été versé",
        26,
        "Bonjour,\n\nNous avons versé 48,20 € sur votre compte pour votre consultation.\n\nMutuelle Orée",
    ),
    (
        "jardin",
        "La Gazette du jardin",
        "lettre@gazette-jardin.example",
        "Que semer en janvier ?",
        5,
        "Nos conseils du mois : fèves, laitues d’hiver et beaucoup de patience.",
    ),
    (
        "librairie",
        "Librairie des Halles",
        "bonjour@librairie-halles.example",
        "Nos dix romans de l’hiver",
        8,
        "Dix romans choisis par nos libraires, à lire au chaud.",
    ),
    (
        "velo",
        "Vélo Partagé",
        "news@velo-partage.example",
        "Votre mois à vélo",
        30,
        "Vous avez parcouru 42 km en décembre. Bravo !",
    ),
];

const WORK: &[Letter] = &[
    (
        "karim",
        "Karim Benali",
        "karim@studio-solene.example",
        "Contrat Solène, article 4",
        18,
        "Salut,\n\nLe client a relu le contrat. Tout lui va, sauf l’article 4 : il voudrait payer à 45 jours au lieu de 30.\n\nÇa te convient, ou je tiens sur 30 ?\n\nKarim",
    ),
    (
        "outil",
        "Planche",
        "notifications@planche.example",
        "3 nouvelles tâches terminées",
        4,
        "Trois tâches ont été terminées dans le projet Solène.",
    ),
    (
        "salon",
        "Salon du Design",
        "contact@salon-design.example",
        "Les inscriptions sont ouvertes",
        28,
        "Le salon ouvre ses portes en mars. Inscrivez-vous dès maintenant.",
    ),
];

fn mailbox(email: &str, letters: &[Letter]) -> Arc<mail::Client> {
    let inner = Fake::new(email);
    let now = access::now_ms();
    for (id, sender, address, subject, hours, body) in letters {
        let mut row = Fake::thread(id, &["INBOX", "UNREAD"], now - hours * 3_600_000);
        row.sender = sender.to_string();
        row.sender_address = address.to_string();
        row.senders = vec![address.to_string()];
        row.subject = subject.to_string();
        row.snippet = body.replace("\n\n", " ");
        inner.add(row);
    }
    let bodies = letters
        .iter()
        .map(|l| (l.0.to_string(), l.5.to_string()))
        .collect();
    Arc::new(Told { inner, bodies })
}

/// Asks what Nimbra's own window would, in a plain dialog (on a Mac), or answers what
/// `NIMBRA_ASSISTANT_DEMO_ANSWER` says ("yes", or anything else for no). A yes only takes
/// the draft away.
#[cfg(unix)]
async fn answer_sends() {
    const DIALOG: &str = "on run argv
        display dialog (item 1 of argv) with title \"Nimbra (demo, nothing is sent)\" \
            buttons {\"Don't send\", \"Send\"} default button \"Send\" cancel button \"Don't send\"
    end run";
    let mut events = crate::integration::take_events().expect("the events");
    while let Some(event) = events.next().await {
        let asked = match event {
            crate::integration::Event::McpSend(asked) => asked,
            // There is no composer here.
            crate::integration::Event::McpOpenDraft(asked) => {
                let _ = asked.answer.send(Ok(()));
                continue;
            }
            _ => continue,
        };
        tokio::spawn(async move {
            let yes = match std::env::var("NIMBRA_ASSISTANT_DEMO_ANSWER") {
                Ok(answer) => {
                    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                    answer == "yes"
                }
                Err(_) => {
                    let text = format!(
                        "{}\n{}\n\n{}",
                        asked.draft.to, asked.draft.subject, asked.draft.body
                    );
                    let dialog = move || {
                        std::process::Command::new("osascript")
                            .args(["-e", DIALOG, &text])
                            .output()
                            .is_ok_and(|out| out.status.success())
                    };
                    tokio::task::spawn_blocking(dialog).await.unwrap_or(false)
                }
            };
            if !yes {
                return; // The answer dropped: the user said no.
            }
            let client = TEST_ACCOUNTS
                .lock()
                .unwrap()
                .iter()
                .find(|(id, _, _)| *id == asked.account)
                .map(|(_, _, client)| client.clone());
            if let Some(client) = client {
                let _ = client.delete_draft(&asked.draft.id);
            }
            let _ = asked
                .answer
                .send(Ok("Sent: the user said yes in Nimbra.".into()));
        });
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a server to try by hand: scripts/assistant-demo.sh"]
async fn assistant_demo() {
    let _serial = super::tests_serial().await;
    let path = std::env::var_os("NIMBRA_ASSISTANT_DEMO").expect("where to listen");
    let _ = std::fs::remove_file(&path);
    *TEST_ACCOUNTS.lock().unwrap() = vec![
        (
            "home".into(),
            "camille@example.com".into(),
            mailbox("camille@example.com", HOME),
        ),
        (
            "work".into(),
            "camille@studio.example".into(),
            mailbox("camille@studio.example", WORK),
        ),
    ];
    let mut levels = Access::default();
    levels.levels.insert("home".into(), Level::Send);
    levels.levels.insert("work".into(), Level::Drafts);
    levels.clients.push(access::Client {
        name: "Demo".into(),
        allowed: true,
        answered_ms: 1,
        seen_ms: 0,
    });
    access::set_loaded(levels);
    let listener = tokio::net::UnixListener::bind(&path).expect("listen");
    tokio::spawn(answer_sends());
    let busy = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    // Gone a while after the last assistant hung up.
    let idle = std::time::Duration::from_secs(600);
    loop {
        match tokio::time::timeout(idle, listener.accept()).await {
            Ok(Ok((stream, _))) => {
                let busy = busy.clone();
                busy.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                tokio::spawn(async move {
                    if let Ok(server) = Tools::new("Demo").serve(stream).await {
                        let _ = server.waiting().await;
                    }
                    busy.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                });
            }
            Ok(Err(error)) => panic!("{error}"),
            Err(_) if busy.load(std::sync::atomic::Ordering::SeqCst) == 0 => break,
            Err(_) => {}
        }
    }
    let _ = std::fs::remove_file(&path);
}
