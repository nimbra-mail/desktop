//! Blitz on Linux: emails laid out and painted in Rust (Stylo, Taffy, Parley, vello_cpu),
//! on a thread of the app's own, and drawn by the app in its own frame as WPE's are
//! (`super::wpe`). The other engine emails can be shown with, as the user picks
//! (`super::linux::engine`).
//!
//! - The emails' documents live only on Blitz's threads ("nimbra-blitz", `doc.rs`), each on
//!   one of them from when it is made (`Lane`), so that one being loaded, ahead or after it
//!   was left, holds up none opened meanwhile. The app hands them work with `run_on`, and
//!   what they say comes back to the main thread as `Event`s, handled by the task `install`
//!   starts.
//! - Its frames are WPE's: tiles of `tiles::TILE` device pixels, BGRA, posted to
//!   `tiles::PENDING` and painted by `tiles::Frame`. Only the tiles near what shows are
//!   painted.
//! - No script of the email's or Nimbra's runs: Blitz has none. What a page asks for goes
//!   through `net.rs`.
//! - An email's styles and text are worked out on several threads at once (`join_pool`),
//!   everything else of it on its own.
//! - A panic in Blitz is the email's, not the app's: the email shows in Nimbra's own reader
//!   instead (`Event::Ended`, as a web view that went away), as does one too big to lay out.

mod copy;
mod dark;
mod doc;
mod find;
mod gifs;
mod net;
mod quirks;
mod start;
mod view;

use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Weak;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::AppContext as _;

use crate::webview::tiles::PENDING;
use blitz_html::HtmlDocument;
use doc::EmailDoc;
pub use view::BlitzView;

/// The first id of Blitz's views: apart from WPE's (from 1) and its editors' (from 2^62),
/// as their frames share `tiles::PENDING`.
const FIRST_ID: u64 = 1 << 61;

/// What Blitz's threads are handed.
enum Job {
    /// Readies the thread for the first email (`warm`).
    Warm,
    Make(u64),
    Hover(u64, doc::PointerAt),
    Run(u64, Box<dyn FnOnce(&mut EmailDoc) + Send>),
    Forget(u64),
}

thread_local! {
    /// On Blitz's threads, the documents let go of and not freed yet: freeing a large one
    /// takes as long as a good part of loading the next, which would wait for it.
    static LEFT: RefCell<Option<Vec<HtmlDocument>>> = const { RefCell::new(None) };
}

/// How long the emails loaded ahead wait for a loaded one to be drawn (`MailViews::sync`). One
/// out of sight, further down its conversation, never is.
pub(crate) const UNDRAWN: Duration = Duration::from_millis(250);

/// The most documents that wait to be freed on a thread: past them, one is freed at once.
const MOST_LEFT: usize = 3;

/// How long no job has come before documents are freed: the app lets go of the emails it
/// leaves just before it hands over the one it opens, which would wait for that.
const QUIET: Duration = Duration::from_millis(250);

/// How long the rest of a large email waits for jobs that keep coming (the pointer's moves).
const PUT_OFF: Duration = Duration::from_millis(30);

/// Lets go of a document: on Blitz's thread it is freed when it is quiet (`QUIET`).
fn let_go(doc: Option<HtmlDocument>) {
    let Some(doc) = doc else {
        return;
    };
    LEFT.with_borrow_mut(|left| match left {
        Some(left) => left.push(doc),
        None => drop(doc),
    });
}

/// How many documents wait to be freed.
fn left() -> usize {
    LEFT.with_borrow(|left| left.as_ref().map_or(0, Vec::len))
}

/// Frees the document that has waited longest.
fn free_one() {
    let doc = LEFT.with_borrow_mut(|left| {
        left.as_mut()
            .filter(|left| !left.is_empty())
            .map(|left| left.remove(0))
    });
    // One whose email made Blitz panic may do it again.
    let _ = catch_unwind(AssertUnwindSafe(move || drop(doc)));
}

/// One of Blitz's threads, as the app sees it.
struct Lane {
    jobs: mpsc::Sender<Job>,
    /// How much it has to do: the jobs it was handed and has not done, and one more while it
    /// has work of its own left.
    load: Arc<AtomicUsize>,
}

/// How many of Blitz's threads there are: for the email open, and those before and after it.
const LANES: usize = 3;

/// How many threads each but the first works out text on (`join_pool`).
const HELPERS: usize = 4;

/// Blitz's threads, started the first time.
fn lanes() -> &'static [Lane] {
    static WORK: OnceLock<Vec<Lane>> = OnceLock::new();
    WORK.get_or_init(|| {
        // Closed once the first has started Stylo's threads (`join_pool`).
        let (started, pool) = mpsc::channel::<()>();
        let (mut started, pool) = (Some(started), Arc::new(std::sync::Mutex::new(pool)));
        (0..LANES)
            .map(|lane| {
                let (send, receive) = mpsc::channel();
                let load = Arc::<AtomicUsize>::default();
                let (own, started, pool) = (load.clone(), started.take(), pool.clone());
                let thread = std::thread::Builder::new()
                    .name("nimbra-blitz".into())
                    .spawn(move || {
                        if started.is_none() {
                            let _ = pool.lock().map(|pool| pool.recv());
                        }
                        join_pool(lane);
                        drop(started);
                        work(receive, &own)
                    });
                if let Err(error) = thread {
                    eprintln!("nimbra: Blitz's thread did not start: {error}");
                }
                Lane { jobs: send, load }
            })
            .collect()
    })
}

/// Makes the calling thread, the `lane`th of Blitz's, one of a pool, on which Blitz works out
/// an email's text when it is asked to from it. The first is one of Stylo's own, which does
/// the styles of every email, and has to be before any other asks for styles: a pool takes in
/// only the thread that starts it. Each other has a few threads of its own.
fn join_pool(lane: usize) {
    if lane == 0 {
        std::sync::LazyLock::force(&style::global_style_data::STYLE_THREAD_POOL);
        return;
    }
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let pool = rayon::ThreadPoolBuilder::new()
        .use_current_thread()
        .num_threads(HELPERS.min(cores * 3 / 4).max(1))
        .thread_name(|_| "nimbra-blitz-text".into())
        .build();
    match pool {
        // It lasts as long as the thread, which is as long as the app.
        Ok(pool) => std::mem::forget(pool),
        Err(error) => eprintln!("nimbra: Blitz's threads did not start: {error}"),
    }
}

/// Which of Blitz's threads view `id` is on.
fn lane_of(id: u64) -> usize {
    (id % LANES as u64) as usize
}

/// An id for a new view, on the thread that has the least to do.
fn new_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(FIRST_ID / LANES as u64 + 1);
    static LAST: AtomicUsize = AtomicUsize::new(LANES - 1);
    let loads = std::array::from_fn(|lane| lanes()[lane].load.load(Ordering::Relaxed));
    let lane = freest(loads, LAST.load(Ordering::Relaxed));
    LAST.store(lane, Ordering::Relaxed);
    NEXT.fetch_add(1, Ordering::Relaxed) * LANES as u64 + lane as u64
}

/// The thread with the smallest load; of those, the first after `last`.
fn freest(loads: [usize; LANES], last: usize) -> usize {
    (1..=LANES)
        .map(|n| (last + n) % LANES)
        .min_by_key(|&lane| loads[lane])
        .unwrap_or(0)
}

/// Hands one of Blitz's threads a job; false when it could not start.
fn send(lane: usize, job: Job) -> bool {
    let lane = &lanes()[lane];
    lane.load.fetch_add(1, Ordering::Relaxed);
    lane.jobs.send(job).is_ok()
}

/// Readies Blitz's threads for the first email, in the background: its fonts found and its
/// engine started, which the first email would otherwise wait for. Once; at launch when
/// Blitz is the engine, or when it is chosen.
pub fn warm() {
    static WARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !WARMED.swap(true, Ordering::Relaxed) {
        (0..LANES).for_each(|lane| {
            send(lane, Job::Warm);
        });
    }
}

/// Runs `work` on view `id`'s document on its thread, if it is still there.
fn run_on(id: u64, work: impl FnOnce(&mut EmailDoc) + Send + 'static) {
    send(lane_of(id), Job::Run(id, Box::new(work)));
}

/// One of Blitz's threads: does the jobs it is handed, a burst at a time, then lays out and
/// paints what shows of what the burst changed, once. When no job waits, the rest of a large
/// email follows its start, and the tiles ahead are painted, one email at a time: around what
/// shows first, then the first screen of the emails loaded ahead, hidden, in the order they
/// came. Once it is quiet, the documents let go of are freed.
fn work(jobs: mpsc::Receiver<Job>, load: &AtomicUsize) {
    LEFT.set(Some(Vec::new()));
    let mut docs: HashMap<u64, EmailDoc> = HashMap::new();
    let mut touched: Vec<u64> = Vec::new();
    let mut behind: Vec<u64> = Vec::new();
    // Stop taking jobs periodically so a continuous pointer stream cannot starve paint.
    let mut batch = Vec::with_capacity(64);
    let mut last_job = Instant::now();
    // Counted in `load`: the jobs of the last round, and work of its own.
    let (mut taken, mut busy) = (0, false);
    loop {
        // Emails that show and move by themselves are drawn again when their next frame is
        // due; the tiles ahead are not held up by them.
        let due = docs.values_mut().filter_map(EmailDoc::due).min();
        let unfinished = docs.values().any(|doc| doc.unfinished().is_some());
        let wait = if !behind.is_empty()
            || !touched.is_empty()
            || unfinished
                && docs
                    .values()
                    .any(|doc| !doc.was_left() && doc.unfinished().is_some())
        {
            Some(Duration::ZERO)
        } else {
            let now = Instant::now();
            let free = (left() > 0 || unfinished).then_some(last_job + QUIET);
            due.into_iter()
                .chain(free)
                .min()
                .map(|next| next.saturating_duration_since(now))
        };
        let more = wait == Some(Duration::ZERO);
        if more != std::mem::replace(&mut busy, more) {
            if more {
                load.fetch_add(1, Ordering::Relaxed);
            } else {
                load.fetch_sub(1, Ordering::Relaxed);
            }
        }
        load.fetch_sub(std::mem::take(&mut taken), Ordering::Relaxed);
        let first = match wait {
            Some(wait) => match jobs.recv_timeout(wait) {
                Ok(job) => Some(job),
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
                Err(mpsc::RecvTimeoutError::Timeout) => None,
            },
            None => match jobs.recv() {
                Ok(job) => Some(job),
                Err(_) => return,
            },
        };
        let idle = first.is_none();
        if !idle {
            last_job = Instant::now();
        }
        if due.is_some_and(|due| due <= Instant::now()) {
            for (id, doc) in &mut docs {
                if doc.due().is_some_and(|due| due <= Instant::now())
                    && doc.tick()
                    && !touched.contains(id)
                {
                    touched.push(*id);
                }
            }
        }
        for job in first.into_iter().chain(jobs.try_iter()).take(64) {
            taken += 1;
            if let Job::Hover(id, at) = &job
                && let Some(Job::Hover(previous, last)) = batch.last_mut()
                && id == previous
            {
                *last = *at;
            } else {
                batch.push(job);
            }
        }
        for job in batch.drain(..) {
            match job {
                Job::Hover(id, at) => {
                    let Some(doc) = docs.get_mut(&id) else {
                        continue;
                    };
                    if catch_unwind(AssertUnwindSafe(|| doc.pointer(at))).is_err() {
                        failed(&mut docs, id);
                    } else if !touched.contains(&id) {
                        touched.push(id);
                    }
                }
                Job::Warm => {
                    // A panic here is no email's: the first one just takes longer.
                    let _ = catch_unwind(doc::warm);
                }
                Job::Make(id) => {
                    docs.insert(id, EmailDoc::new(id));
                }
                Job::Forget(id) => {
                    docs.remove(&id);
                    touched.retain(|&other| other != id);
                    behind.retain(|&other| other != id);
                }
                Job::Run(id, work) => {
                    let Some(doc) = docs.get_mut(&id) else {
                        continue;
                    };
                    if catch_unwind(AssertUnwindSafe(|| work(doc))).is_err() {
                        failed(&mut docs, id);
                    } else if !touched.contains(&id) {
                        touched.push(id);
                    }
                }
            }
        }
        for id in std::mem::take(&mut touched) {
            let Some(doc) = docs.get_mut(&id) else {
                continue;
            };
            match catch_unwind(AssertUnwindSafe(|| {
                doc.settle();
                doc.paint(false)
            })) {
                Err(_) => failed(&mut docs, id),
                Ok(true) if !behind.contains(&id) => behind.push(id),
                Ok(_) => {}
            }
        }
        // Then the rest of a large email whose start shows: before all that is done ahead, and
        // not put off for long by what moves over it. Of one loaded ahead, once its start is
        // painted; of one left since, once it is quiet.
        let quiet = idle && last_job.elapsed() >= QUIET;
        let rest = docs
            .iter()
            .filter(|(_, doc)| {
                doc.unfinished().is_some_and(|since| {
                    quiet
                        || doc.open_now() && (idle || since.elapsed() >= PUT_OFF)
                        || !doc.was_left() && idle && behind.is_empty()
                })
            })
            .max_by_key(|(_, doc)| doc.open_now())
            .map(|(&id, _)| id);
        // One email, then the jobs again: one that came meanwhile goes first.
        if let Some(id) = rest {
            if let Some(doc) = docs.get_mut(&id) {
                match catch_unwind(AssertUnwindSafe(|| doc.finish())) {
                    Err(_) => failed(&mut docs, id),
                    Ok(()) => touched.push(id),
                }
            }
        } else if idle && !behind.is_empty() {
            let at = behind
                .iter()
                .position(|id| docs.get(id).is_some_and(EmailDoc::shows))
                .unwrap_or(0);
            let id = behind.remove(at);
            if let Some(doc) = docs.get_mut(&id)
                && catch_unwind(AssertUnwindSafe(|| doc.paint(true))).is_err()
            {
                failed(&mut docs, id);
            }
        } else if quiet || left() > MOST_LEFT {
            free_one();
        }
    }
}

/// Blitz panicked on view `id`'s email: it is let go of, and the app told.
fn failed(docs: &mut HashMap<u64, EmailDoc>, id: u64) {
    eprintln!("nimbra: Blitz could not show an email: it shows in Nimbra's own reader");
    if let Some(doc) = docs.remove(&id) {
        // Its drop may be what panics again.
        let _ = catch_unwind(AssertUnwindSafe(move || drop(doc)));
    }
    tell(Event::Failed(id));
}

/// The fonts emails ask for most that Linux has under other names: made to take up the same
/// room, and what a browser shows in their place (fontconfig's). Without them an email that
/// asks for Arial and nothing else was shown in the serif font.
const STAND_INS: [(&str, &[&str]); 6] = [
    ("Arial", &["Liberation Sans", "Arimo"]),
    ("Helvetica", &["Liberation Sans", "Arimo"]),
    ("Times New Roman", &["Liberation Serif", "Tinos"]),
    ("Times", &["Liberation Serif", "Tinos"]),
    ("Courier New", &["Liberation Mono", "Cousine"]),
    ("Courier", &["Liberation Mono", "Cousine"]),
];

/// Adds those of `STAND_INS` the system lacks.
fn stand_ins(fonts: &mut blitz_dom::FontContext) {
    use parley::fontique::FontInfoOverride;
    for (name, others) in STAND_INS {
        if fonts.collection.family_id(name).is_some() {
            continue;
        }
        let Some(other) = others
            .iter()
            .find_map(|other| fonts.collection.family_by_name(other))
        else {
            continue;
        };
        for font in other.fonts() {
            if let Some(data) = font.load(Some(&mut fonts.source_cache)) {
                let named = FontInfoOverride {
                    family_name: Some(name),
                    ..Default::default()
                };
                fonts.collection.register_fonts(data, Some(named));
            }
        }
    }
}

/// The fonts every email starts from: the system's, found once (a scan takes a while), and
/// Geist, which the web views are given in every page (`webview::geist`), registered once
/// with the weights those pages give it.
fn fonts() -> blitz_dom::FontContext {
    static FONTS: OnceLock<blitz_dom::FontContext> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            use parley::fontique::{
                Blob, Collection, CollectionOptions, FontInfoOverride, FontWeight, SourceCache,
            };
            let mut fonts = blitz_dom::FontContext {
                source_cache: SourceCache::new_shared(),
                collection: Collection::new(CollectionOptions {
                    shared: false,
                    system_fonts: true,
                }),
            };
            for (bytes, weight) in super::GEIST.into_iter().zip([400., 600.]) {
                fonts.collection.register_fonts(
                    Blob::new(std::sync::Arc::new(bytes)),
                    Some(FontInfoOverride {
                        family_name: Some("Geist"),
                        weight: Some(FontWeight::new(weight)),
                        ..Default::default()
                    }),
                );
            }
            stand_ins(&mut fonts);
            fonts
        })
        .clone()
}

/// What Blitz's thread tells the main thread.
enum Event {
    /// A view has a frame waiting (`tiles::PENDING`).
    Frame(u64),
    /// Laid out, or laid out again at another height: the app measures it. And whether that is
    /// the whole email, or its start.
    Loaded(u64, bool),
    /// Blitz could not show it (a panic, or too big): the app shows its own reader.
    Failed(u64),
    Hovered(u64, Option<String>),
    Cursor(u64, cursor_icon::CursorIcon),
    /// A clicked link to open (already checked: `leaves_app`).
    Open(u64, String),
    /// A right-click: the link and the picture under it (their addresses), and whether
    /// something is selected.
    Menu(u64, Option<String>, Option<String>, bool),
    /// Text to copy, and the same as HTML.
    Copied(String, String),
    /// The text selected as the main button was let go (`crate::primary`).
    Selected(String),
    /// A sideways scroll none of the email's own boxes took (points): the whole email's.
    Sideways(u64, f32),
}

static EVENTS: OnceLock<UnboundedSender<Event>> = OnceLock::new();

fn tell(event: Event) {
    if let Some(events) = EVENTS.get() {
        let _ = events.unbounded_send(event);
    }
}

thread_local! {
    /// The views on the main thread, by id, for their events.
    static VIEWS: RefCell<HashMap<u64, Weak<view::Shared>>> = RefCell::default();
}

/// Starts handling what Blitz says, on the main thread. Once, at launch; without it no
/// Blitz view is made (tests).
pub fn install(cx: &mut gpui::App) {
    if EVENTS.get().is_some() {
        return;
    }
    let (events, mut received) = unbounded::<Event>();
    if EVENTS.set(events).is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        while let Some(first) = received.next().await {
            // A burst at once: only one redraw for it.
            let mut batch = vec![first];
            while let Ok(more) = received.try_recv() {
                batch.push(more);
            }
            cx.update(|cx| handle(batch, cx));
        }
    })
    .detach();
}

fn installed() -> bool {
    EVENTS.get().is_some()
}

fn handle(batch: Vec<Event>, cx: &mut gpui::App) {
    let mut redraws: Vec<(gpui::AnyWindowHandle, Option<gpui::EntityId>)> = Vec::new();
    let shared = |id: u64| VIEWS.with(|views| views.borrow().get(&id).and_then(Weak::upgrade));
    for event in batch {
        match event {
            Event::Frame(id) => {
                if let Some(view) = shared(id)
                    && let Some(drawn) = PENDING.take(id)
                {
                    let first = !view.frame.borrow().drawn();
                    view.frame.borrow_mut().take(drawn);
                    // What waited for it to show goes on (`UNDRAWN`).
                    if first && view.shows() {
                        (view.loaded)();
                    }
                    let redraw = (view.window, view.drawn_in.get());
                    if !redraws.contains(&redraw) {
                        redraws.push(redraw);
                    }
                }
            }
            Event::Loaded(id, whole) => {
                if let Some(view) = shared(id) {
                    view.whole.set(whole);
                    (view.loaded)();
                    if view.shows() && !view.frame.borrow().drawn() {
                        let timer = cx.background_executor().timer(UNDRAWN);
                        let view = std::rc::Rc::downgrade(&view);
                        cx.spawn(async move |_| {
                            timer.await;
                            if let Some(view) = view.upgrade()
                                && !view.frame.borrow().drawn()
                            {
                                (view.loaded)();
                            }
                        })
                        .detach();
                    }
                }
            }
            Event::Failed(id) => {
                if let Some(view) = shared(id) {
                    view.failed.set(true);
                    (view.ended)();
                }
            }
            Event::Hovered(id, link) => {
                if let Some(view) = shared(id) {
                    (view.hovered)(super::peeked(link.as_deref()));
                }
            }
            Event::Cursor(id, icon) => {
                if let Some(view) = shared(id)
                    && view.set_cursor(icon)
                {
                    let redraw = (view.window, view.drawn_in.get());
                    if !redraws.contains(&redraw) {
                        redraws.push(redraw);
                    }
                }
            }
            Event::Open(id, link) => {
                if let Some(view) = shared(id) {
                    let account = view.account.borrow().clone();
                    super::follow_link(&link, account, view.window);
                }
            }
            Event::Menu(id, link, image, selected) => {
                if let Some(view) = shared(id) {
                    super::menu::open_menu(view.menu(link, image, selected), cx);
                }
            }
            Event::Copied(text, html) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_html(text, html))
            }
            Event::Selected(text) => crate::primary::offer(text, cx),
            Event::Sideways(id, dx) => {
                if let Some(view) = shared(id)
                    && view.scroll_sideways(dx)
                {
                    let redraw = (view.window, view.drawn_in.get());
                    if !redraws.contains(&redraw) {
                        redraws.push(redraw);
                    }
                }
            }
        }
    }
    for (window, view) in redraws {
        redraw(window, view, cx);
    }
}

/// Draws an email again after a change that is its alone (a tile, the pointer's shape, a
/// sideways scroll): the view it was drawn in (a reading pane, a composer's quote), not the
/// whole window, which would draw the sidebar and the list again too (cached views skip
/// that otherwise). Before its first frame, the window.
pub(super) fn redraw(
    window: gpui::AnyWindowHandle,
    drawn_in: Option<gpui::EntityId>,
    cx: &mut gpui::App,
) {
    match drawn_in {
        Some(view) => cx.notify(view),
        None => {
            let _ = cx.update_window(window, |_, window, _| window.refresh());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails_get_the_fonts_they_ask_for_under_the_systems_names() {
        let mut fonts = fonts();
        for (name, others) in STAND_INS {
            let mut there = |name| fonts.collection.family_by_name(name);
            let Some(other) = others.iter().find_map(|other| there(other)) else {
                continue;
            };
            let named = there(name).expect(name);
            assert!(named.fonts().len() >= other.fonts().len(), "{name}");
        }
    }

    #[test]
    fn views_go_to_the_thread_with_the_least_to_do() {
        assert_eq!(freest([0, 0, 0], 2), 0);
        assert_eq!(freest([0, 0, 0], 0), 1);
        assert_eq!(freest([4, 1, 1], 2), 1);
        assert_eq!(freest([4, 1, 1], 1), 2);
        assert_eq!(freest([1, 2, 3], 0), 0);
        let id = new_id();
        assert!(id > FIRST_ID && lane_of(id) < LANES);
    }

    #[test]
    fn emails_are_laid_out_on_every_thread_at_once() {
        let (tell, told) = mpsc::channel();
        let words = "<div style=\"height:20px\"><b>Words</b> and more</div>".repeat(500);
        for lane in 0..LANES {
            // Apart from those `new_id` gives, and the other tests'.
            let id = (1 << 40) * LANES as u64 + lane as u64;
            send(lane, Job::Make(id));
            for turn in 0..4 {
                let (words, tell) = (words.repeat(turn + 1), tell.clone());
                run_on(id, move |doc| {
                    doc.place(400., None);
                    doc.show(&words, false);
                    doc.measure(Box::new(move |height, _| {
                        let _ = tell.send((turn, height));
                    }));
                });
                std::thread::sleep(Duration::from_millis(2));
            }
            run_on(id, |doc| doc.place(300., None));
        }
        drop(tell);
        let heights: Vec<_> = (0..LANES)
            .filter_map(|_| told.recv_timeout(Duration::from_secs(60)).ok())
            .collect();
        assert_eq!(heights.len(), LANES);
        for (turn, height) in heights {
            assert!(height >= 10_000. * (turn + 1) as f32, "{turn}: {height}");
        }
    }
}
