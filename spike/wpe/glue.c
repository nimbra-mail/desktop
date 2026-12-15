// WPE glue for the GPUI spike: a WebKit view rendering offscreen into SHM buffers, handed
// to Rust through a callback, with input fed in. Everything runs on the GLib thread.
#include <wpe/webkit.h>
#include <wpe/wpe-platform.h>
#include <string.h>
#include <stdio.h>

typedef void (*spike_frame_cb)(void *ctx, const guint8 *data, int width, int height, int stride);
typedef void (*spike_event_cb)(void *ctx, int kind, const char *text);

#define SPIKE_TYPE_DISPLAY (spike_display_get_type())
G_DECLARE_FINAL_TYPE(SpikeDisplay, spike_display, SPIKE, DISPLAY, WPEDisplay)
struct _SpikeDisplay { WPEDisplay parent; WPEKeymap *keymap; WPEClipboard *clipboard; };
G_DEFINE_FINAL_TYPE(SpikeDisplay, spike_display, WPE_TYPE_DISPLAY)

#define SPIKE_TYPE_TOPLEVEL (spike_toplevel_get_type())
G_DECLARE_FINAL_TYPE(SpikeToplevel, spike_toplevel, SPIKE, TOPLEVEL, WPEToplevel)
struct _SpikeToplevel { WPEToplevel parent; };
G_DEFINE_FINAL_TYPE(SpikeToplevel, spike_toplevel, WPE_TYPE_TOPLEVEL)

#define SPIKE_TYPE_VIEW (spike_view_get_type())
G_DECLARE_FINAL_TYPE(SpikeView, spike_view, SPIKE, VIEW, WPEView)
struct _SpikeView { WPEView parent; spike_frame_cb frame; void *ctx; };
G_DEFINE_FINAL_TYPE(SpikeView, spike_view, WPE_TYPE_VIEW)

// The clipboard: what WebKit copies goes to the app (event 3), and the app sets the
// system's text before a paste reaches WebKit (`spike_set_clipboard`).
#define SPIKE_TYPE_CLIPBOARD (spike_clipboard_get_type())
G_DECLARE_FINAL_TYPE(SpikeClipboard, spike_clipboard, SPIKE, CLIPBOARD, WPEClipboard)
struct _SpikeClipboard { WPEClipboard parent; spike_event_cb event; void *ctx; gboolean setting; };
G_DEFINE_FINAL_TYPE(SpikeClipboard, spike_clipboard, WPE_TYPE_CLIPBOARD)

static void clipboard_changed(WPEClipboard *c, GPtrArray *formats, gboolean is_local, WPEClipboardContent *content) {
    WPE_CLIPBOARD_CLASS(spike_clipboard_parent_class)->changed(c, formats, is_local, content);
    SpikeClipboard *self = SPIKE_CLIPBOARD(c);
    if (self->setting || !is_local || !content || !self->event) return;
    const char *text = wpe_clipboard_content_get_text(content);
    if (text) self->event(self->ctx, 3, text);
}
static GBytes *clipboard_read(WPEClipboard *c, const char *format) {
    GBytes *b = WPE_CLIPBOARD_CLASS(spike_clipboard_parent_class)->read(c, format);
    if (g_getenv("SPIKE_DEBUG")) fprintf(stderr, "clipboard read %s -> %s\n", format, b ? "bytes" : "null");
    return b;
}
static void spike_clipboard_class_init(SpikeClipboardClass *k) {
    WPE_CLIPBOARD_CLASS(k)->changed = clipboard_changed;
    WPE_CLIPBOARD_CLASS(k)->read = clipboard_read;
}
static void spike_clipboard_init(SpikeClipboard *c) {}

static gboolean view_render_buffer(WPEView *view, WPEBuffer *buffer, const WPERectangle *damage,
                                   guint n_damage, GError **error) {
    SpikeView *self = SPIKE_VIEW(view);
    GBytes *pixels = wpe_buffer_import_to_pixels(buffer, NULL); // transfer none
    if (pixels && self->frame) {
        gsize size;
        const guint8 *data = g_bytes_get_data(pixels, &size);
        int h = wpe_buffer_get_height(buffer);
        self->frame(self->ctx, data, wpe_buffer_get_width(buffer), h, h ? (int)(size / h) : 0);
    }
    wpe_view_buffer_rendered(view, buffer);
    wpe_view_buffer_released(view, buffer);
    return TRUE;
}
static void spike_view_class_init(SpikeViewClass *k) { WPE_VIEW_CLASS(k)->render_buffer = view_render_buffer; }
static void spike_view_init(SpikeView *v) {}

static gboolean toplevel_resize(WPEToplevel *t, int w, int h) { wpe_toplevel_resized(t, w, h); return TRUE; }
static void spike_toplevel_class_init(SpikeToplevelClass *k) { WPE_TOPLEVEL_CLASS(k)->resize = toplevel_resize; }
static void spike_toplevel_init(SpikeToplevel *t) {}

static gboolean display_connect(WPEDisplay *d, GError **e) { return TRUE; }
static WPEView *display_create_view(WPEDisplay *d) { return g_object_new(SPIKE_TYPE_VIEW, "display", d, NULL); }
static WPEKeymap *display_get_keymap(WPEDisplay *d) {
    SpikeDisplay *s = SPIKE_DISPLAY(d);
    if (!s->keymap) s->keymap = wpe_keymap_xkb_new();
    return s->keymap;
}
static WPEClipboard *display_get_clipboard(WPEDisplay *d) {
    SpikeDisplay *s = SPIKE_DISPLAY(d);
    if (!s->clipboard) s->clipboard = g_object_new(SPIKE_TYPE_CLIPBOARD, "display", d, NULL);
    return s->clipboard;
}
static void spike_display_class_init(SpikeDisplayClass *k) {
    WPEDisplayClass *dc = WPE_DISPLAY_CLASS(k);
    dc->connect = display_connect;
    dc->create_view = display_create_view;
    dc->get_keymap = display_get_keymap;
    dc->get_clipboard = display_get_clipboard;
}
static void spike_display_init(SpikeDisplay *d) {}

typedef struct {
    WebKitWebView *web;
    WPEView *view;
    WPEToplevel *top;
    spike_event_cb event;
    void *ctx;
} Spike;

static gboolean decide(WebKitWebView *v, WebKitPolicyDecision *d, WebKitPolicyDecisionType t, gpointer u) {
    Spike *s = u;
    if (t != WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION) return FALSE;
    WebKitNavigationAction *a = webkit_navigation_policy_decision_get_navigation_action(WEBKIT_NAVIGATION_POLICY_DECISION(d));
    if (webkit_navigation_action_get_navigation_type(a) == WEBKIT_NAVIGATION_TYPE_LINK_CLICKED) {
        s->event(s->ctx, 1, webkit_uri_request_get_uri(webkit_navigation_action_get_request(a)));
        webkit_policy_decision_ignore(d);
        return TRUE;
    }
    return FALSE;
}

// The page's right-click menu: its items go to the app (event 4), which draws the menu and
// activates the chosen one (`spike_menu_activate`).
// The menu's items, kept: WebKit empties the menu once the signal has returned.
static GPtrArray *pending_items = NULL;

static gboolean context_menu(WebKitWebView *v, WebKitContextMenu *menu, WebKitHitTestResult *hit, gpointer u) {
    Spike *s = u;
    if (pending_items) g_ptr_array_unref(pending_items);
    pending_items = g_ptr_array_new_with_free_func(g_object_unref);
    int x = 0, y = 0;
    webkit_context_menu_get_position(menu, &x, &y);
    GString *out = g_string_new(NULL);
    g_string_append_printf(out, "%d,%d", x, y);
    for (GList *l = webkit_context_menu_get_items(menu); l; l = l->next) {
        WebKitContextMenuItem *item = l->data;
        g_ptr_array_add(pending_items, g_object_ref(item));
        if (webkit_context_menu_item_is_separator(item)) {
            g_string_append(out, "\n-");
            continue;
        }
        GAction *action = webkit_context_menu_item_get_gaction(item);
        gboolean enabled = action && g_action_get_enabled(action);
        const char *title = webkit_context_menu_item_get_title(item);
        g_string_append_printf(out, "\n%d|%s", enabled && !webkit_context_menu_item_get_submenu(item), title ? title : "");
    }
    s->event(s->ctx, 4, out->str);
    g_string_free(out, TRUE);
    return TRUE;
}

void spike_menu_activate(void *p, int index) {
    if (!pending_items) return;
    if (index >= 0 && (guint)index < pending_items->len) {
        WebKitContextMenuItem *item = g_ptr_array_index(pending_items, index);
        GAction *action = webkit_context_menu_item_get_gaction(item);
        if (action) g_action_activate(action, webkit_context_menu_item_get_gaction_target(item));
    }
    g_clear_pointer(&pending_items, g_ptr_array_unref);
}

static void mouse_target(WebKitWebView *v, WebKitHitTestResult *hit, guint mods, gpointer u) {
    Spike *s = u;
    s->event(s->ctx, 2, webkit_hit_test_result_context_is_link(hit) ? "pointer"
                        : webkit_hit_test_result_context_is_editable(hit) || !webkit_hit_test_result_context_is_image(hit) ? "text" : "default");
}

void *spike_new(int width, int height, double scale, spike_frame_cb frame, spike_event_cb event, void *ctx) {
    static WPEDisplay *display = NULL;
    if (!display) {
        display = g_object_new(SPIKE_TYPE_DISPLAY, NULL);
        wpe_display_connect(display, NULL);
    }
    Spike *s = g_new0(Spike, 1);
    s->event = event;
    s->ctx = ctx;
    s->web = g_object_new(WEBKIT_TYPE_WEB_VIEW, "display", display, NULL);
    s->view = webkit_web_view_get_wpe_view(s->web);
    SPIKE_VIEW(s->view)->frame = frame;
    SPIKE_VIEW(s->view)->ctx = ctx;
    s->top = g_object_new(SPIKE_TYPE_TOPLEVEL, "display", display, "max-views", 1, NULL);
    wpe_view_set_toplevel(s->view, s->top);
    wpe_toplevel_scale_changed(s->top, scale);
    wpe_toplevel_resized(s->top, width, height);
    wpe_toplevel_state_changed(s->top, WPE_TOPLEVEL_STATE_ACTIVE);
    wpe_view_resized(s->view, width, height);
    wpe_view_map(s->view);
    wpe_view_set_visible(s->view, TRUE);
    SpikeClipboard *clip = SPIKE_CLIPBOARD(wpe_display_get_clipboard(display));
    clip->event = event;
    clip->ctx = ctx;
    g_signal_connect(s->web, "decide-policy", G_CALLBACK(decide), s);
    g_signal_connect(s->web, "context-menu", G_CALLBACK(context_menu), s);
    g_signal_connect(s->web, "mouse-target-changed", G_CALLBACK(mouse_target), s);
    return s;
}

void spike_load_html(void *p, const char *html) { webkit_web_view_load_html(((Spike *)p)->web, html, "file:///"); }

void spike_resize(void *p, int w, int h) {
    Spike *s = p;
    wpe_toplevel_resized(s->top, w, h);
    wpe_view_resized(s->view, w, h);
}

void spike_scale(void *p, double scale) { wpe_toplevel_scale_changed(((Spike *)p)->top, scale); }

static void send(Spike *s, WPEEvent *e) { wpe_view_event(s->view, e); wpe_event_unref(e); }

// kind: 0 down, 1 up, 2 move
void spike_pointer(void *p, int kind, double x, double y, guint button, guint count, guint mods) {
    Spike *s = p;
    if (kind == 2)
        send(s, wpe_event_pointer_move_new(WPE_EVENT_POINTER_MOVE, s->view, WPE_INPUT_SOURCE_MOUSE, 0, mods, x, y, 0, 0));
    else
        send(s, wpe_event_pointer_button_new(kind == 0 ? WPE_EVENT_POINTER_DOWN : WPE_EVENT_POINTER_UP, s->view,
                                             WPE_INPUT_SOURCE_MOUSE, 0, mods, button, x, y, kind == 0 ? count : 0));
}

void spike_scroll(void *p, double dx, double dy, gboolean precise, double x, double y, guint mods) {
    Spike *s = p;
    send(s, wpe_event_scroll_new(s->view, WPE_INPUT_SOURCE_MOUSE, 0, mods, dx, dy, precise, FALSE, x, y));
}

void spike_key(void *p, gboolean down, guint keycode, guint keyval, guint mods) {
    Spike *s = p;
    send(s, wpe_event_keyboard_new(down ? WPE_EVENT_KEYBOARD_KEY_DOWN : WPE_EVENT_KEYBOARD_KEY_UP, s->view,
                                   WPE_INPUT_SOURCE_KEYBOARD, 0, mods, keycode, keyval));
}

void spike_focus(void *p, gboolean in) {
    Spike *s = p;
    if (in) wpe_view_focus_in(s->view); else wpe_view_focus_out(s->view);
}

void spike_set_clipboard(void *p, const char *text) {
    Spike *s = p;
    SpikeClipboard *clip = SPIKE_CLIPBOARD(wpe_display_get_clipboard(wpe_view_get_display(s->view)));
    WPEClipboardContent *content = wpe_clipboard_content_new();
    wpe_clipboard_content_set_text(content, text);
    clip->setting = TRUE;
    wpe_clipboard_set_content(WPE_CLIPBOARD(clip), content);
    clip->setting = FALSE;
    wpe_clipboard_content_unref(content);
}

guint spike_unicode_to_keyval(guint32 c) { return wpe_unicode_to_keyval(c); }
