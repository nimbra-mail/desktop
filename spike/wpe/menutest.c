#include <wpe/webkit.h>
#include <stdio.h>
void *spike_new(int, int, double, void *, void *, void *);
void spike_load_html(void *, const char *);
void spike_pointer(void *, int, double, double, guint, guint, guint);
void spike_focus(void *, gboolean);
void spike_set_clipboard(void *, const char *);
void spike_menu_activate(void *, int);
void spike_key(void *, gboolean, guint, guint, guint);
static void *S; static int step;
static void frame(void *c, const guint8 *d, int w, int h, int s) {}
static void event(void *c, int kind, const char *t) { if (kind == 4 || kind == 3) printf("event %d: %s\n", kind, t); }
static WebKitWebView *web_of(void *s) { return *(WebKitWebView **)s; }
static void js_done(GObject *o, GAsyncResult *r, gpointer u) {
  JSCValue *v = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o), r, NULL);
  if (v) { char *t = jsc_value_to_string(v); printf("editor: \"%s\"\n", t); }
}
static gboolean next(gpointer u) {
  switch (++step) {
  case 1: spike_focus(S, 1); spike_pointer(S, 0, 50, 30, 1, 1, 0); spike_pointer(S, 1, 50, 30, 1, 0, 0); return TRUE;
  case 2: spike_set_clipboard(S, "FROM SYSTEM"); spike_pointer(S, 0, 50, 30, 3, 1, 0); spike_pointer(S, 1, 50, 30, 3, 0, 0); return TRUE;
  case 3: { int i = atoi(g_getenv("IDX") ?: "-1"); printf("activate %d\n", i); if (i == -3) { spike_menu_activate(S, -1); webkit_web_view_execute_editing_command(web_of(S), "Paste"); } else if (i == -4) { spike_menu_activate(S, -1); webkit_web_view_execute_editing_command(web_of(S), "SelectAll"); } else if (i == -2) { spike_menu_activate(S, -1); spike_key(S, 1, 0, 0x76, 1); spike_key(S, 0, 0, 0x76, 1); } else spike_menu_activate(S, i); return TRUE; }
  case 4: webkit_web_view_evaluate_javascript(web_of(S), "document.getElementById('ed').innerText", -1, NULL, NULL, NULL, js_done, NULL); return TRUE;
  default: exit(0);
  }
}
int main() {
  setvbuf(stdout, NULL, _IOLBF, 0);
  S = spike_new(600, 400, 1, frame, event, NULL);
  if (g_getenv("CLIP")) webkit_settings_set_javascript_can_access_clipboard(webkit_web_view_get_settings(web_of(S)), TRUE);
  spike_load_html(S, "<body style='margin:0'><div id=ed contenteditable style='height:100px'>x</div></body>");
  g_timeout_add(700, next, NULL);
  g_main_loop_run(g_main_loop_new(NULL, 0));
}
