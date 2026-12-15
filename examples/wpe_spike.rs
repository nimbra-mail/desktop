//! WPE spike: an email rendered by WPE WebKit offscreen and drawn by GPUI as part of its own
//! frame, with GPUI's mouse and keyboard fed back in. Not part of the app.
//!
//! cargo run --features wpe-spike --example wpe_spike [page.html]

use std::cell::Cell;
use std::ffi::{CString, c_char, c_int, c_uint, c_void};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use futures::StreamExt as _;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{
    App, Bounds, Context, CursorStyle, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, Render, RenderImage, ScrollDelta, ScrollEvent, Styled as _, Window, WindowOptions,
    canvas, div, img, prelude::*, px, rgb, size,
};

// ---- The C glue (spike/wpe/glue.c) ------------------------------------------------------

type FrameCb = extern "C" fn(*mut c_void, *const u8, c_int, c_int, c_int);
type EventCb = extern "C" fn(*mut c_void, c_int, *const c_char);

unsafe extern "C" {
    fn spike_new(
        w: c_int,
        h: c_int,
        scale: f64,
        frame: FrameCb,
        event: EventCb,
        ctx: *mut c_void,
    ) -> *mut c_void;
    fn spike_load_html(s: *mut c_void, html: *const c_char);
    fn spike_resize(s: *mut c_void, w: c_int, h: c_int);
    fn spike_scale(s: *mut c_void, scale: f64);
    fn spike_pointer(
        s: *mut c_void,
        kind: c_int,
        x: f64,
        y: f64,
        button: c_uint,
        count: c_uint,
        mods: c_uint,
    );
    fn spike_scroll(s: *mut c_void, dx: f64, dy: f64, precise: c_int, x: f64, y: f64, mods: c_uint);
    fn spike_key(s: *mut c_void, down: c_int, keycode: c_uint, keyval: c_uint, mods: c_uint);
    fn spike_focus(s: *mut c_void, focus_in: c_int);
    fn spike_unicode_to_keyval(c: u32) -> c_uint;
    fn spike_set_clipboard(s: *mut c_void, text: *const c_char);
    fn spike_menu_activate(s: *mut c_void, index: c_int);
    fn g_main_loop_new(ctx: *mut c_void, running: c_int) -> *mut c_void;
    fn g_main_loop_run(l: *mut c_void);
    fn g_main_context_invoke(
        ctx: *mut c_void,
        f: extern "C" fn(*mut c_void) -> c_int,
        data: *mut c_void,
    );
}

/// What the GLib thread sends to GPUI.
enum Out {
    Frame {
        bgra: Vec<u8>,
        width: u32,
        height: u32,
        at: Instant,
    },
    Link(String),
    Cursor(String),
    /// Copied in the page: for the system's clipboard.
    Copied(String),
    /// The page's right-click menu: where (view points), and its items (`None` a line).
    Menu(gpui::Point<Pixels>, Vec<Option<(bool, String)>>),
}

/// What GPUI asks of the view, run on the GLib thread.
type Command = Box<dyn FnOnce(*mut c_void) + Send>;

struct Ctx {
    out: UnboundedSender<Out>,
}

extern "C" fn on_frame(ctx: *mut c_void, data: *const u8, w: c_int, h: c_int, stride: c_int) {
    let ctx = unsafe { &*(ctx as *const Ctx) };
    let (w, h, stride) = (w as usize, h as usize, stride as usize);
    let src = unsafe { std::slice::from_raw_parts(data, stride * h) };
    let mut bgra = Vec::with_capacity(w * h * 4);
    for row in src.chunks_exact(stride) {
        bgra.extend_from_slice(&row[..w * 4]);
    }
    let _ = ctx.out.unbounded_send(Out::Frame {
        bgra,
        width: w as u32,
        height: h as u32,
        at: Instant::now(),
    });
}

extern "C" fn on_event(ctx: *mut c_void, kind: c_int, text: *const c_char) {
    let ctx = unsafe { &*(ctx as *const Ctx) };
    let text = unsafe { std::ffi::CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned();
    let _ = ctx.out.unbounded_send(match kind {
        1 => Out::Link(text),
        3 => Out::Copied(text),
        4 => {
            let mut lines = text.split('\n');
            let (x, y) = lines
                .next()
                .unwrap_or("0,0")
                .split_once(',')
                .unwrap_or(("0", "0"));
            let items = lines
                .map(|l| {
                    (l != "-").then(|| {
                        let (on, title) = l.split_once('|').unwrap_or(("0", l));
                        // GTK-style mnemonics ("_Copy") read as plain titles.
                        (on == "1", title.replace('_', ""))
                    })
                })
                .collect();
            Out::Menu(
                gpui::point(px(x.parse().unwrap_or(0.)), px(y.parse().unwrap_or(0.))),
                items,
            )
        }
        _ => Out::Cursor(text),
    });
}

struct ViewPtr(*mut c_void);
unsafe impl Send for ViewPtr {}

/// Starts the GLib thread with one view; commands sent run there, on the view.
fn start(
    width: i32,
    height: i32,
    scale: f64,
    html: String,
    out: UnboundedSender<Out>,
) -> std::sync::mpsc::Sender<Command> {
    let (tx, rx) = std::sync::mpsc::channel::<Command>();
    std::thread::spawn(move || unsafe {
        let ctx = Box::into_raw(Box::new(Ctx { out })) as *mut c_void;
        let view = spike_new(width, height, scale, on_frame, on_event, ctx);
        let html = CString::new(html).unwrap();
        spike_load_html(view, html.as_ptr());
        // Commands are drained from an idle source polling the channel.
        struct Poll {
            rx: std::sync::mpsc::Receiver<Command>,
            view: ViewPtr,
        }
        extern "C" fn poll(data: *mut c_void) -> c_int {
            let p = unsafe { &*(data as *const Poll) };
            while let Ok(cmd) = p.rx.try_recv() {
                cmd(p.view.0);
            }
            1 // keep it
        }
        unsafe extern "C" {
            fn g_timeout_add(
                ms: c_uint,
                f: extern "C" fn(*mut c_void) -> c_int,
                data: *mut c_void,
            ) -> c_uint;
        }
        let p = Box::into_raw(Box::new(Poll {
            rx,
            view: ViewPtr(view),
        })) as *mut c_void;
        g_timeout_add(2, poll, p);
        let _ = g_main_context_invoke;
        g_main_loop_run(g_main_loop_new(std::ptr::null_mut(), 0));
    });
    tx
}

// ---- The GPUI side ----------------------------------------------------------------------

const HEADER: f32 = 48.;

struct Spike {
    focus: FocusHandle,
    send: std::sync::mpsc::Sender<Command>,
    image: Option<Arc<RenderImage>>,
    old: Vec<Arc<RenderImage>>,
    /// Size (points) and scale the view was last given.
    given: (i32, i32, f32),
    origin: Rc<Cell<gpui::Point<Pixels>>>,
    cursor: CursorStyle,
    status: String,
    frames: u32,
    last_latency: f32,
    /// The right-click menu shown, until an item is chosen or it is closed.
    menu: Option<Menu>,
}

/// Where a right-click menu is, and its items (`None` for a separator).
type Menu = (gpui::Point<Pixels>, Vec<Option<(bool, String)>>);

fn mods(m: &Modifiers, button: Option<MouseButton>) -> u32 {
    let mut v = 0;
    if m.control {
        v |= 1
    }
    if m.shift {
        v |= 2
    }
    if m.alt {
        v |= 4
    }
    if m.platform {
        v |= 8
    }
    match button {
        Some(MouseButton::Left) => v |= 1 << 8,
        Some(MouseButton::Middle) => v |= 1 << 9,
        Some(MouseButton::Right) => v |= 1 << 10,
        _ => {}
    }
    v
}

fn button(b: MouseButton) -> u32 {
    match b {
        MouseButton::Left => 1,
        MouseButton::Middle => 2,
        MouseButton::Right => 3,
        _ => 1,
    }
}

fn keyval(k: &gpui::Keystroke) -> u32 {
    let named = match k.key.as_str() {
        "backspace" => 0xff08,
        "tab" => 0xff09,
        "enter" => 0xff0d,
        "escape" => 0xff1b,
        "delete" => 0xffff,
        "home" => 0xff50,
        "left" => 0xff51,
        "up" => 0xff52,
        "right" => 0xff53,
        "down" => 0xff54,
        "pageup" => 0xff55,
        "pagedown" => 0xff56,
        "end" => 0xff57,
        "insert" => 0xff63,
        "space" => 0x20,
        _ => 0,
    };
    if named != 0 {
        return named;
    }
    let text = if k.modifiers.control || k.modifiers.platform {
        Some(k.key.as_str())
    } else {
        k.key_char.as_deref().or(Some(k.key.as_str()))
    };
    let mut chars = text.unwrap_or("").chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => unsafe { spike_unicode_to_keyval(c as u32) },
        _ => 0,
    }
}

impl Spike {
    fn run(&self, f: impl FnOnce(*mut c_void) + Send + 'static) {
        let _ = self.send.send(Box::new(f));
    }
    /// The system's text, in WebKit's clipboard before a paste reaches it.
    fn seed_clipboard(&self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
            let text = CString::new(text.replace('\0', "")).unwrap();
            self.run(move |v| unsafe { spike_set_clipboard(v, text.as_ptr()) });
        }
    }

    fn close_menu(&mut self, chosen: Option<usize>, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            let i = chosen.map_or(-1, |i| i as c_int);
            self.run(move |v| unsafe { spike_menu_activate(v, i) });
            cx.notify();
        }
    }

    fn local(&self, p: gpui::Point<Pixels>) -> (f64, f64) {
        let o = self.origin.get();
        (f32::from(p.x - o.x) as f64, f32::from(p.y - o.y) as f64)
    }
}

impl Render for Spike {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for old in self.old.drain(..) {
            let _ = window.drop_image(old);
        }
        // The view follows the window's size and scale.
        let vp = window.viewport_size();
        let (w, h) = (
            f32::from(vp.width) as i32,
            (f32::from(vp.height) - HEADER) as i32,
        );
        let scale = window.scale_factor();
        if (w, h) != (self.given.0, self.given.1) {
            self.given.0 = w;
            self.given.1 = h;
            self.run(move |v| unsafe { spike_resize(v, w, h) });
        }
        if scale != self.given.2 {
            self.given.2 = scale;
            self.run(move |v| unsafe { spike_scale(v, scale as f64) });
        }
        let origin = self.origin.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x1e1e22))
            .children(self.menu.clone().map(|(at, items)| {
                let at = self.origin.get() + at;
                gpui::deferred(
                    gpui::anchored().position(at).snap_to_window().child(
                        div()
                            .id("menu")
                            // Its clicks are its own, not the email's under it too.
                            .occlude()
                            .min_w(px(200.))
                            .py(px(5.))
                            .rounded(px(9.))
                            .bg(rgb(0x2b2b33))
                            .border_1()
                            .border_color(rgb(0x3d3d47))
                            .shadow_lg()
                            .text_color(rgb(0xeeeeee))
                            .on_mouse_down_out(
                                cx.listener(|this, _, _, cx| this.close_menu(None, cx)),
                            )
                            .children(items.into_iter().enumerate().map(|(i, item)| {
                                match item {
                                    None => div()
                                        .my(px(4.))
                                        .h(px(1.))
                                        .bg(rgb(0x3d3d47))
                                        .into_any_element(),
                                    Some((on, title)) => div()
                                        .id(i)
                                        .mx(px(5.))
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded(px(5.))
                                        .when(!on, |d| d.text_color(rgb(0x777780)))
                                        .when(on, |d| {
                                            d.hover(|d| d.bg(rgb(0x5b5bd6))).on_click(cx.listener(
                                                move |this, _, _, cx| this.close_menu(Some(i), cx),
                                            ))
                                        })
                                        .child(title)
                                        .into_any_element(),
                                }
                            })),
                    ),
                )
            }))
            .child(
                div()
                    .h(px(HEADER))
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .text_color(rgb(0xe6e6e6))
                    .child(format!(
                        "WPE in GPUI · scale {scale} · {} frames · last input→frame {:.0} ms · {}",
                        self.frames, self.last_latency, self.status
                    )),
            )
            .child(
                div()
                    .id("email")
                    .relative()
                    .flex_1()
                    .overflow_hidden()
                    .bg(gpui::white())
                    .cursor(self.cursor)
                    .track_focus(&self.focus)
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, e: &MouseDownEvent, window, cx| {
                            window.focus(&this.focus, cx);
                            this.close_menu(None, cx);
                            // The menu's Paste reads WebKit's clipboard: the system's text, first.
                            this.seed_clipboard(cx);
                            let (x, y) = this.local(e.position);
                            let m = mods(&e.modifiers, None);
                            this.run(move |v| unsafe {
                                spike_focus(v, 1);
                                spike_pointer(v, 0, x, y, 3, 1, m)
                            });
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Right,
                        cx.listener(|this, e: &MouseUpEvent, _, _| {
                            let (x, y) = this.local(e.position);
                            let m = mods(&e.modifiers, None);
                            this.run(move |v| unsafe { spike_pointer(v, 1, x, y, 3, 0, m) });
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, e: &MouseDownEvent, window, cx| {
                            window.focus(&this.focus, cx);
                            this.close_menu(None, cx);
                            let (x, y) = this.local(e.position);
                            let (b, c, m) = (
                                button(e.button),
                                e.click_count as u32,
                                mods(&e.modifiers, None),
                            );
                            this.run(move |v| unsafe {
                                spike_focus(v, 1);
                                spike_pointer(v, 0, x, y, b, c, m)
                            });
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, e: &MouseUpEvent, _, _| {
                            let (x, y) = this.local(e.position);
                            let (b, m) = (button(e.button), mods(&e.modifiers, None));
                            this.run(move |v| unsafe { spike_pointer(v, 1, x, y, b, 0, m) });
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, _| {
                        let (x, y) = this.local(e.position);
                        let m = mods(&e.modifiers, e.pressed_button);
                        this.run(move |v| unsafe { spike_pointer(v, 2, x, y, 0, 0, m) });
                    }))
                    .on_scroll(cx.listener(|this, e: &ScrollEvent, _, _| {
                        let (x, y) = this.local(e.position);
                        let m = mods(&e.modifiers, None);
                        let (dx, dy, precise) = match e.delta {
                            ScrollDelta::Pixels(p) => {
                                (f32::from(p.x) as f64, f32::from(p.y) as f64, 1)
                            }
                            ScrollDelta::Lines(l) => (l.x as f64, l.y as f64, 0),
                        };
                        this.run(move |v| unsafe { spike_scroll(v, dx, dy, precise, x, y, m) });
                    }))
                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                        let k = &e.keystroke;
                        if this.menu.is_some() && k.key == "escape" {
                            this.close_menu(None, cx);
                            return;
                        }
                        let paste = (k.modifiers.control && k.key == "v")
                            || (k.modifiers.shift && k.key == "insert");
                        if paste {
                            this.seed_clipboard(cx);
                        }
                        let (kv, m) = (keyval(&e.keystroke), mods(&e.keystroke.modifiers, None));
                        if kv != 0 {
                            this.run(move |v| unsafe { spike_key(v, 1, 0, kv, m) });
                        }
                    }))
                    .on_key_up(cx.listener(|this, e: &KeyUpEvent, _, _| {
                        let (kv, m) = (keyval(&e.keystroke), mods(&e.keystroke.modifiers, None));
                        if kv != 0 {
                            this.run(move |v| unsafe { spike_key(v, 0, 0, kv, m) });
                        }
                    }))
                    .child(
                        canvas(
                            move |bounds: Bounds<Pixels>, _, _| origin.set(bounds.origin),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .children(self.image.clone().map(|image| {
                        let s = image.size(0);
                        img(image)
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(s.width.0 as f32 / scale))
                            .h(px(s.height.0 as f32 / scale))
                    }))
                    // Drawn by GPUI over the email, in the same frame: what holes and notches
                    // did for the native views.
                    .child(
                        div()
                            .absolute()
                            .right(px(24.))
                            .bottom(px(24.))
                            .w(px(260.))
                            .h(px(90.))
                            .rounded(px(14.))
                            .bg(rgb(0x2b2b33))
                            .shadow_lg()
                            .text_color(rgb(0xffffff))
                            .p(px(14.))
                            .child("A GPUI panel over the email"),
                    ),
            )
    }
}

fn page() -> String {
    if let Some(path) = std::env::args().nth(1) {
        return std::fs::read_to_string(path).expect("page");
    }
    let mut p = String::from(
        "<html><head><meta charset='utf-8'></head><body style='font:16px sans-serif;margin:24px;color:#222'>\
         <h1 style='font-weight:600'>Weekly newsletter</h1>\
         <p><a href='https://example.com/read'>Read it on the web</a> · <a href='https://example.com/unsub'>Unsubscribe</a></p>\
         <p>Try selecting this text, double-clicking a word, or typing in the box below.</p>\
         <div contenteditable style='border:1px solid #bbb;border-radius:8px;padding:10px;min-height:60px'>Type here: </div>",
    );
    for i in 0..200 {
        p.push_str(&format!(
            "<table style='width:100%;margin:12px 0;border-collapse:collapse'><tr>\
             <td style='width:72px'><div style='width:64px;height:64px;border-radius:12px;background:hsl({}, 70%, 60%)'></div></td>\
             <td><b>Story {i}</b><br>A paragraph of text in an email laid out with a table, as newsletters do. \
             <a href='https://example.com/story/{i}'>Continue reading</a></td></tr></table>",
            (i * 37) % 360
        ));
    }
    p.push_str("</body></html>");
    p
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let window = cx
            .open_window_sync(
                WindowOptions {
                    window_bounds: Some(gpui::WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(900.), px(1000.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                |window, cx| {
                    let (out, mut frames) = unbounded();
                    let vp = window.viewport_size();
                    let (w, h) = (
                        f32::from(vp.width) as i32,
                        (f32::from(vp.height) - HEADER) as i32,
                    );
                    let scale = window.scale_factor();
                    let send = start(w, h, scale as f64, page(), out);
                    let view = cx.new(|cx| Spike {
                        focus: cx.focus_handle(),
                        send,
                        image: None,
                        old: Vec::new(),
                        given: (w, h, scale),
                        origin: Rc::default(),
                        cursor: CursorStyle::Arrow,
                        status: String::new(),
                        frames: 0,
                        last_latency: 0.,
                        menu: None,
                    });
                    let weak = view.downgrade();
                    window
                        .spawn(cx, async move |cx| {
                            while let Some(first) = frames.next().await {
                                // Only the newest frame of a burst is drawn.
                                let mut batch = vec![first];
                                while let Ok(Some(more)) = frames.try_recv().map(Some) {
                                    batch.push(more);
                                }
                                let ok = weak.update(cx, |this, cx| {
                                    for out in batch {
                                        match out {
                                            Out::Frame {
                                                bgra,
                                                width,
                                                height,
                                                at,
                                            } => {
                                                let buf =
                                                    image::RgbaImage::from_raw(width, height, bgra)
                                                        .unwrap();
                                                if let Some(old) = this.image.replace(Arc::new(
                                                    RenderImage::new([image::Frame::new(buf)]),
                                                )) {
                                                    this.old.push(old);
                                                }
                                                this.frames += 1;
                                                this.last_latency =
                                                    at.elapsed().as_secs_f32() * 1000.;
                                            }
                                            Out::Link(url) => {
                                                this.status = format!("clicked {url}")
                                            }
                                            Out::Menu(at, items) => this.menu = Some((at, items)),
                                            Out::Copied(text) => {
                                                this.status = format!(
                                                    "copied {} characters",
                                                    text.chars().count()
                                                );
                                                cx.write_to_clipboard(
                                                    gpui::ClipboardItem::new_string(text),
                                                );
                                            }
                                            Out::Cursor(c) => {
                                                this.cursor = match c.as_str() {
                                                    "pointer" => CursorStyle::PointingHand,
                                                    "text" => CursorStyle::IBeam,
                                                    _ => CursorStyle::Arrow,
                                                }
                                            }
                                        }
                                    }
                                    cx.notify();
                                });
                                if ok.is_err() {
                                    break;
                                }
                            }
                        })
                        .detach();
                    view
                },
            )
            .unwrap();
        window
            .update(cx, |_, window, _| window.activate_window())
            .ok();
        cx.activate(true);
    });
}
