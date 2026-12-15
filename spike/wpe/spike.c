// WPE spike: WebKit renders offscreen into buffers we receive, and we feed it input.
// Measures frame import time; tests scroll, click on a link, double-click selection and
// typing into a contenteditable (including a non-ASCII character).
#include <wpe/webkit.h>
#include <wpe/wpe-platform.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static double now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1000.0 + ts.tv_nsec / 1e6;
}

// ---- Our display ----------------------------------------------------------------------

#define SPIKE_TYPE_DISPLAY (spike_display_get_type())
G_DECLARE_FINAL_TYPE(SpikeDisplay, spike_display, SPIKE, DISPLAY, WPEDisplay)
struct _SpikeDisplay { WPEDisplay parent; WPEKeymap *keymap; };

#define SPIKE_TYPE_VIEW (spike_view_get_type())
G_DECLARE_FINAL_TYPE(SpikeView, spike_view, SPIKE, VIEW, WPEView)
struct _SpikeView { WPEView parent; };

#define SPIKE_TYPE_TOPLEVEL (spike_toplevel_get_type())
G_DECLARE_FINAL_TYPE(SpikeToplevel, spike_toplevel, SPIKE, TOPLEVEL, WPEToplevel)
struct _SpikeToplevel { WPEToplevel parent; };
G_DEFINE_FINAL_TYPE(SpikeToplevel, spike_toplevel, WPE_TYPE_TOPLEVEL)
static gboolean spike_toplevel_resize(WPEToplevel *t, int w, int h) { wpe_toplevel_resized(t, w, h); return TRUE; }
static void spike_toplevel_class_init(SpikeToplevelClass *k) { WPE_TOPLEVEL_CLASS(k)->resize = spike_toplevel_resize; }
static void spike_toplevel_init(SpikeToplevel *t) {}

G_DEFINE_FINAL_TYPE(SpikeView, spike_view, WPE_TYPE_VIEW)
G_DEFINE_FINAL_TYPE(SpikeDisplay, spike_display, WPE_TYPE_DISPLAY)

static int frames = 0;
static double import_total = 0, last_frame_at = 0, last_event_at = 0;
static const char *dump_path = NULL;
static int dump_next = 0;

static gboolean spike_view_render_buffer(WPEView *view, WPEBuffer *buffer,
                                         const WPERectangle *damage, guint n_damage,
                                         GError **error) {
    double t0 = now_ms();
    GError *e = NULL;
    GBytes *pixels = wpe_buffer_import_to_pixels(buffer, &e);
    double dt = now_ms() - t0;
    frames++;
    import_total += dt;
    last_frame_at = now_ms();
    int w = wpe_buffer_get_width(buffer), h = wpe_buffer_get_height(buffer);
    const char *kind = WPE_IS_BUFFER_SHM(buffer) ? "shm" : WPE_IS_BUFFER_DMA_BUF(buffer) ? "dmabuf" : "?";
    if (last_event_at > 0) {
        printf("  frame %d: %dx%d %s import %.2f ms, %.1f ms after input, damage %u\n", frames,
               w, h, kind, dt, last_frame_at - last_event_at, n_damage);
        last_event_at = 0;
    } else {
        printf("  frame %d: %dx%d %s import %.2f ms, damage %u\n", frames, w, h, kind, dt, n_damage);
    }
    if (pixels && dump_next && dump_path) {
        gsize size;
        const guint8 *data = g_bytes_get_data(pixels, &size);
        FILE *f = fopen(dump_path, "wb");
        fprintf(f, "P6\n%d %d\n255\n", w, h);
        int stride = size / h;
        for (int y = 0; y < h; y++)
            for (int x = 0; x < w; x++) {
                const guint8 *p = data + y * stride + x * 4; // ARGB8888 little endian: B G R A
                fputc(p[2], f); fputc(p[1], f); fputc(p[0], f);
            }
        fclose(f);
        dump_next = 0;
        printf("  (saved %s)\n", dump_path);
    }
    if (e) { printf("  import error: %s\n", e->message); g_error_free(e); }

    wpe_view_buffer_rendered(view, buffer);
    wpe_view_buffer_released(view, buffer);
    return TRUE;
}

static void spike_view_class_init(SpikeViewClass *klass) {
    WPE_VIEW_CLASS(klass)->render_buffer = spike_view_render_buffer;
}
static void spike_view_init(SpikeView *v) {}

static gboolean spike_display_connect(WPEDisplay *d, GError **error) { return TRUE; }
static WPEView *spike_display_create_view(WPEDisplay *d) {
    return g_object_new(SPIKE_TYPE_VIEW, "display", d, NULL);
}
static WPEKeymap *spike_display_get_keymap(WPEDisplay *d) {
    SpikeDisplay *s = SPIKE_DISPLAY(d);
    if (!s->keymap) s->keymap = wpe_keymap_xkb_new();
    return s->keymap;
}
static WPEClipboard *clip = NULL;
static WPEClipboard *spike_display_get_clipboard(WPEDisplay *d) {
    if (!clip) clip = wpe_clipboard_new(d);
    return clip;
}
static void spike_display_class_init(SpikeDisplayClass *klass) {
    WPEDisplayClass *dc = WPE_DISPLAY_CLASS(klass);
    dc->connect = spike_display_connect;
    dc->create_view = spike_display_create_view;
    dc->get_keymap = spike_display_get_keymap;
    dc->get_clipboard = spike_display_get_clipboard;
}
static void spike_display_init(SpikeDisplay *d) {}

// ---- The test -------------------------------------------------------------------------

static GMainLoop *loop;
static WebKitWebView *web;
static WPEView *wv;
static int step = 0;
static double scale = 1.0;

static void send(WPEEvent *ev) { last_event_at = now_ms(); wpe_view_event(wv, ev); wpe_event_unref(ev); }

static void click(double x, double y, int count) {
    for (int i = 1; i <= count; i++) {
        send(wpe_event_pointer_button_new(WPE_EVENT_POINTER_DOWN, wv, WPE_INPUT_SOURCE_MOUSE, 0, 0, 1, x, y, i));
        send(wpe_event_pointer_button_new(WPE_EVENT_POINTER_UP, wv, WPE_INPUT_SOURCE_MOUSE, 0, 0, 1, x, y, 0));
    }
}

static void key(guint keyval, guint keycode, WPEModifiers mods) {
    send(wpe_event_keyboard_new(WPE_EVENT_KEYBOARD_KEY_DOWN, wv, WPE_INPUT_SOURCE_KEYBOARD, 0, mods, keycode, keyval));
    send(wpe_event_keyboard_new(WPE_EVENT_KEYBOARD_KEY_UP, wv, WPE_INPUT_SOURCE_KEYBOARD, 0, mods, keycode, keyval));
}

static void js_done(GObject *o, GAsyncResult *r, gpointer label) {
    GError *e = NULL;
    JSCValue *v = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o), r, &e);
    if (v) { char *s = jsc_value_to_string(v); printf("%s: \"%s\"\n", (char *)label, s); g_free(s); g_object_unref(v); }
    else { printf("%s: error %s\n", (char *)label, e->message); g_error_free(e); }
}
static void js(const char *code, const char *label) {
    webkit_web_view_evaluate_javascript(web, code, -1, NULL, NULL, NULL, js_done, (gpointer)label);
}

static gboolean decide(WebKitWebView *v, WebKitPolicyDecision *d, WebKitPolicyDecisionType t, gpointer u) {
    if (t == WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION) {
        WebKitNavigationAction *a = webkit_navigation_policy_decision_get_navigation_action(WEBKIT_NAVIGATION_POLICY_DECISION(d));
        const char *uri = webkit_uri_request_get_uri(webkit_navigation_action_get_request(a));
        if (webkit_navigation_action_get_navigation_type(a) == WEBKIT_NAVIGATION_TYPE_LINK_CLICKED) {
            printf("link clicked: %s\n", uri);
            webkit_policy_decision_ignore(d);
            return TRUE;
        }
    }
    return FALSE;
}

static gboolean next(gpointer u);

static void loaded(WebKitWebView *v, WebKitLoadEvent ev, gpointer u) {
    if (ev == WEBKIT_LOAD_FINISHED) {
        printf("load finished at frame %d\n", frames);
        g_timeout_add(300, next, NULL);
    }
}

static gboolean next(gpointer u) {
    step++;
    switch (step) {
    case 1:
        printf("\n-- after load: %d frames, avg import %.2f ms\n", frames, frames ? import_total / frames : 0);
        dump_next = 1;
        js("document.body.style.outline='0px solid red'", "nudge");
        return TRUE;
    case 2:
        printf("\n-- scroll x5\n");
        return TRUE;
    case 3: case 4: case 5: case 6: case 7:
        send(wpe_event_scroll_new(wv, WPE_INPUT_SOURCE_MOUSE, 0, 0, 0, -120, FALSE, FALSE, 300, 300));
        return TRUE;
    case 8:
        js("String(window.scrollY)", "scrollY");
        printf("\n-- click the link\n");
        js("window.scrollTo(0,0)", "reset");
        return TRUE;
    case 9: {
        click(60, 40, 1); // the link is at the top-left
        return TRUE;
    }
    case 10:
        printf("\n-- double-click a word\n");
        click(60, 100, 2);
        return TRUE;
    case 11:
        js("window.getSelection().toString()", "selection");
        printf("\n-- type into the editor\n");
        js("document.getElementById('ed').focus(); 'focused'", "focus");
        wpe_view_focus_in(wv);
        return TRUE;
    case 12:
        key('H', 43, WPE_MODIFIER_KEYBOARD_SHIFT); key('i', 31, 0); key(' ', 65, 0);
        key(0x00e9 /* eacute */, 0, 0); key(0x20ac /* EuroSign keysym? */, 0, 0);
        key(WPE_KEY_BackSpace, 22, 0);
        key(WPE_KEY_Return, 36, 0); key('x', 53, 0);
        return TRUE;
    case 13:
        js("document.getElementById('ed').innerText", "editor text");
        printf("\n-- select all + copy\n");
        key('a', 38, WPE_MODIFIER_KEYBOARD_CONTROL);
        key('c', 54, WPE_MODIFIER_KEYBOARD_CONTROL);
        return TRUE;
    case 14: {
        WPEClipboard *cb = wpe_display_get_clipboard(wpe_view_get_display(wv));
        if (cb) {
            char *t = wpe_clipboard_read_text(cb, "text/plain", &(gsize){0});
            printf("clipboard: \"%s\"\n", t ? t : "(none)");
            g_free(t);
        } else printf("clipboard: none from display\n");
        printf("\n-- idle frames check (none expected)\n");
        frames = 0;
        return TRUE;
    }
    case 15:
        printf("frames while idle: %d\n", frames);
        printf("\n-- scale 1.5\n");
        frames = 0; import_total = 0;
        last_event_at = now_ms();
        dump_path = "frame15.ppm"; dump_next = 1;
        js("window.scrollTo(0,0)", "top");
        wpe_toplevel_scale_changed(wpe_view_get_toplevel(wv), 1.5);
        return TRUE;
    case 16:
        printf("frames after resize: %d, avg import %.2f ms\n", frames, frames ? import_total / frames : 0);
        g_main_loop_quit(loop);
        return FALSE;
    }
    return FALSE;
}

int main(int argc, char **argv) {
    const char *html_path = argc > 1 ? argv[1] : NULL;
    dump_path = argc > 2 ? argv[2] : NULL;
    setvbuf(stdout, NULL, _IOLBF, 0);
    loop = g_main_loop_new(NULL, FALSE);

    WPEDisplay *display = g_object_new(SPIKE_TYPE_DISPLAY, NULL);
    GError *e = NULL;
    if (!wpe_display_connect(display, &e)) { printf("connect: %s\n", e->message); return 1; }

    web = g_object_new(WEBKIT_TYPE_WEB_VIEW, "display", display, NULL);
    wv = webkit_web_view_get_wpe_view(web);
    printf("view type %s\n", G_OBJECT_TYPE_NAME(wv));
    WPEToplevel *top = (WPEToplevel *)g_object_new(SPIKE_TYPE_TOPLEVEL, "display", display, "max-views", 1, NULL);
    wpe_view_set_toplevel(wv, top);
    wpe_toplevel_resized(top, 900, 1200);
    wpe_toplevel_state_changed(top, WPE_TOPLEVEL_STATE_ACTIVE);
    wpe_view_resized(wv, 900, 1200);
    wpe_view_map(wv);
    wpe_view_set_visible(wv, TRUE);
    g_signal_connect(web, "load-changed", G_CALLBACK(loaded), NULL);
    g_signal_connect(web, "decide-policy", G_CALLBACK(decide), NULL);

    char *html = NULL;
    if (html_path) g_file_get_contents(html_path, &html, NULL, NULL);
    GString *page = g_string_new(
        "<html><body style='font:16px sans-serif;margin:20px'>"
        "<a href='https://example.com/hello' style='font-size:24px'>A link here</a>"
        "<p style='margin-top:40px'>Selectable words in a paragraph</p>"
        "<div id='ed' contenteditable style='border:1px solid #999;min-height:40px'></div>");
    if (html) g_string_append(page, html);
    else for (int i = 0; i < 300; i++) g_string_append_printf(page, "<p>Line %d of a long email, with <b>bold</b> text.</p>", i);
    g_string_append(page, "</body></html>");
    webkit_web_view_load_html(web, page->str, "file:///");
    g_main_loop_run(loop);
    return 0;
}
