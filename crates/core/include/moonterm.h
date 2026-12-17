#ifndef MOONTERM_H
#define MOONTERM_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum {
  MOONTERM_FFI_OK = 0,
  MOONTERM_FFI_NULL = 1,
  MOONTERM_FFI_INVALID_UTF8 = 2,
  MOONTERM_FFI_SPAWN_FAILED = 3,
  MOONTERM_FFI_CONFIG_LOAD_FAILED = 4,
  MOONTERM_FFI_UNKNOWN_KEY = 5,
  MOONTERM_FFI_WRITE_FAILED = 6,
  MOONTERM_FFI_SERIALIZE_FAILED = 7,
  /* A Rust panic was caught before it could unwind across the C ABI. */
  MOONTERM_FFI_PANICKED = 8,
  MOONTERM_FFI_INVALID_ARGUMENT = 9,
  /* The snapshot was written by an incompatible format version. */
  MOONTERM_FFI_UNSUPPORTED_SNAPSHOT_VERSION = 10,
  /* The bytes are not a snapshot, or it is truncated or corrupt. */
  MOONTERM_FFI_INVALID_SNAPSHOT = 11,
  /* No session host runs there, or it cannot be reached or started. */
  MOONTERM_FFI_HOST_UNAVAILABLE = 12,
  /* A session host of another MoonTerm version runs there. */
  MOONTERM_FFI_VERSION_MISMATCH = 13,
  /* The multiplexer pane is gone or its program exited. */
  MOONTERM_FFI_NOT_FOUND = 14,
} MoonTermFfiStatus;

typedef enum {
  MOONTERM_FFI_EVENT_WAKEUP = 1,
  MOONTERM_FFI_EVENT_TITLE = 2,
  MOONTERM_FFI_EVENT_RESET_TITLE = 3,
  MOONTERM_FFI_EVENT_BELL = 4,
  MOONTERM_FFI_EVENT_EXIT = 5,
  MOONTERM_FFI_EVENT_CLIPBOARD_STORE = 6,
  MOONTERM_FFI_EVENT_SHELL_PROMPT_START = 7,
  MOONTERM_FFI_EVENT_SHELL_COMMAND_START = 8,
  MOONTERM_FFI_EVENT_SHELL_COMMAND_EXECUTING = 9,
  MOONTERM_FFI_EVENT_SHELL_COMMAND_FINISHED = 10,
  MOONTERM_FFI_EVENT_PROGRESS = 11,
  MOONTERM_FFI_EVENT_WORKING_DIRECTORY = 12,
  /* UTF-8 JSON array of OSC 7501 records in payload; replaces the prior snapshot. */
  MOONTERM_FFI_EVENT_PROGRAM_STATUS = 13,
  /* Keys or a paste were dropped because the program's input backlog is full. */
  MOONTERM_FFI_EVENT_INPUT_DROPPED = 14,
} MoonTermFfiEventKind;

typedef enum {
  MOONTERM_FFI_PROGRESS_CLEAR = 0,
  MOONTERM_FFI_PROGRESS_IN_PROGRESS = 1,
  MOONTERM_FFI_PROGRESS_ERROR = 2,
  MOONTERM_FFI_PROGRESS_INDETERMINATE = 3,
  MOONTERM_FFI_PROGRESS_WARNING = 4,
} MoonTermFfiProgressState;

typedef enum {
  MOONTERM_FFI_CLIPBOARD_LOCATION_CLIPBOARD = 1,
  MOONTERM_FFI_CLIPBOARD_LOCATION_PRIMARY = 2,
} MoonTermFfiClipboardLocation;

typedef enum {
  MOONTERM_FFI_CLIPBOARD_RESULT_SUCCESS = 0,
  MOONTERM_FFI_CLIPBOARD_RESULT_DENIED = 1,
  MOONTERM_FFI_CLIPBOARD_RESULT_UNSUPPORTED = 2,
  MOONTERM_FFI_CLIPBOARD_RESULT_BUSY = 3,
  MOONTERM_FFI_CLIPBOARD_RESULT_INVALID_DATA = 4,
  MOONTERM_FFI_CLIPBOARD_RESULT_IO_ERROR = 5,
} MoonTermFfiClipboardResultStatus;

typedef enum {
  MOONTERM_FFI_GLYPH_RENDER_BLOCK_ELEMENT = 1,
  MOONTERM_FFI_GLYPH_RENDER_BOX_DRAWING = 2,
  MOONTERM_FFI_GLYPH_RENDER_SEXTANT = 3,
  MOONTERM_FFI_GLYPH_RENDER_BRAILLE = 4,
  MOONTERM_FFI_GLYPH_RENDER_ROUNDED_CORNER = 5,
  MOONTERM_FFI_GLYPH_RENDER_DIAGONAL = 6,
} MoonTermFfiGlyphRenderKind;

typedef enum {
  MOONTERM_FFI_GLYPH_RECT_SNAP_NEAREST = 1,
  MOONTERM_FFI_GLYPH_RECT_SNAP_OUTWARD = 2,
} MoonTermFfiGlyphRectSnapKind;

typedef enum {
  MOONTERM_FFI_GLYPH_STROKE_LINE = 1,
  MOONTERM_FFI_GLYPH_STROKE_ROUNDED_CORNER = 2,
} MoonTermFfiGlyphStrokeKind;

/*
 * Opaque terminal handle. Created by one of the *_new constructors below and
 * destroyed with the free function. Not copyable: free each handle exactly once
 * and never use it afterward.
 *
 * THREAD SAFETY. A handle is not internally synchronized. With one exception,
 * no two functions taking the same handle may run concurrently — the caller
 * must serialize all access to a given handle (confine it to one thread, or
 * hold an external lock). Distinct handles are independent and may be used from
 * different threads simultaneously.
 *
 * The exception is the wake channel: wait_for_wakeup and notify_wakeup touch
 * only an internal wake channel, never the terminal state, and are the only
 * functions safe to call concurrently with the serialized calls above. The
 * intended pattern is a single dedicated thread blocked in wait_for_wakeup
 * while another thread drives the terminal; notify_wakeup may be called from
 * any thread to wake that waiter.
 *
 * LIFETIME. The free function invalidates the handle and releases everything it
 * owns, including the wake channel. The caller MUST guarantee that no other
 * function — including a thread blocked in wait_for_wakeup — is executing on
 * the handle when it is freed, and that none is called afterward. To tear down
 * a handle that has a wakeup thread: stop issuing terminal calls, call
 * notify_wakeup to release the blocked wait, JOIN that thread, then free.
 * Freeing while a thread is inside wait_for_wakeup is a use-after-free.
 */
typedef struct MoonTermFfiTerminal MoonTermFfiTerminal;
typedef struct MoonTermFfiConfig MoonTermFfiConfig;
typedef struct MoonTermFfiMultiplexer MoonTermFfiMultiplexer;
typedef struct MoonTermFfiSearcher MoonTermFfiSearcher;

typedef struct {
  uint16_t cols;
  uint16_t rows;
  float cell_width;
  float cell_height;
} MoonTermFfiSize;

typedef struct {
  uint8_t r;
  uint8_t g;
  uint8_t b;
  uint8_t a;
} MoonTermFfiColor;

/* One viewport cell. Carries no position: full frames are row-major
 * (index = row * cols + col) and frame-update cells follow the dirty spans
 * in order, so the host derives position from context. */
typedef struct {
  uint32_t codepoint;
  MoonTermFfiColor fg;
  MoonTermFfiColor bg;
  bool uses_terminal_default_bg;
  bool bold;
  bool render_text;
  bool wide_character_spacer;
  bool line_wrapped;
  bool italic;
  bool underline;
  bool strikethrough;
} MoonTermFfiCell;

typedef struct {
  bool visible;
  size_t col;
  size_t row;
  uint32_t style;
} MoonTermFfiCursor;

typedef struct {
  uint16_t cols;
  uint16_t rows;
  MoonTermFfiCell *cells_ptr;
  size_t cells_len;
  size_t cells_capacity;
  MoonTermFfiCursor cursor;
  size_t display_offset;
  size_t history_size;
} MoonTermFfiFrame;

typedef struct {
  uint8_t *ptr;
  size_t len;
  size_t capacity;
} MoonTermFfiBytes;

/* Non-owning bytes. The owner and lifetime depend on the containing call or
 * callback and are documented with that API. */
typedef struct {
  const uint8_t *ptr;
  size_t len;
} MoonTermFfiByteSlice;

typedef struct {
  MoonTermFfiByteSlice mime_type;
  MoonTermFfiByteSlice data;
} MoonTermFfiClipboardContent;

typedef struct {
  uint32_t location;
  const MoonTermFfiByteSlice *mime_types_ptr;
  size_t mime_types_len;
  bool list_available;
  MoonTermFfiByteSlice name;
  bool has_name;
  bool permission_granted;
  bool can_remember_permission;
} MoonTermFfiClipboardReadRequest;

typedef struct {
  uint32_t status;
  const MoonTermFfiByteSlice *available_formats_ptr;
  size_t available_formats_len;
  const MoonTermFfiClipboardContent *contents_ptr;
  size_t contents_len;
  bool remember_permission;
} MoonTermFfiClipboardReadResponse;

typedef struct {
  uint32_t location;
  const MoonTermFfiClipboardContent *contents_ptr;
  size_t contents_len;
  MoonTermFfiByteSlice name;
  bool has_name;
  bool permission_granted;
  bool can_remember_permission;
} MoonTermFfiClipboardWriteRequest;

typedef struct {
  uint32_t status;
  bool remember_permission;
} MoonTermFfiClipboardWriteResponse;

typedef void *MoonTermFfiUserData;
typedef void (*MoonTermFfiClipboardReadReplyCallback)(
    MoonTermFfiUserData user_data,
    const MoonTermFfiClipboardReadResponse *response);
typedef void (*MoonTermFfiClipboardReadCallback)(
    MoonTermFfiUserData user_data,
    const MoonTermFfiClipboardReadRequest *request,
    MoonTermFfiUserData reply_user_data,
    MoonTermFfiClipboardReadReplyCallback reply_callback);
typedef MoonTermFfiClipboardWriteResponse (*MoonTermFfiClipboardWriteCallback)(
    MoonTermFfiUserData user_data,
    const MoonTermFfiClipboardWriteRequest *request);
typedef void (*MoonTermFfiProtocolReplyCallback)(
    MoonTermFfiUserData user_data,
    MoonTermFfiByteSlice reply);

/* Placements of the same image in one batch share a single `png` (or `rgba`)
 * buffer (same pointer). Never free it directly:
 * moonterm_kitty_graphics_batch_free releases each buffer once.
 *
 * `rgba` is set only by moonterm_terminal_kitty_graphics_placements_rgba: the
 * image as image_width * image_height RGBA8 pixels with straight alpha. */
typedef struct {
  uint64_t placement_serial;
  uint32_t image_id;
  uint32_t placement_id;
  MoonTermFfiBytes png;
  uint32_t image_width;
  uint32_t image_height;
  uint64_t image_generation;
  int32_t viewport_row;
  size_t col;
  uint32_t source_x;
  uint32_t source_y;
  uint32_t source_width;
  uint32_t source_height;
  bool has_display_cols;
  uint32_t display_cols;
  bool has_display_rows;
  uint32_t display_rows;
  uint32_t occupied_cols;
  uint32_t occupied_rows;
  uint32_t x_offset;
  uint32_t y_offset;
  int32_t z_index;
  int32_t col_offset;
  bool is_virtual_cell;
  uint32_t virtual_cell_col;
  uint32_t virtual_cell_row;
  uint32_t clip_top_rows;
  uint32_t clip_bottom_rows;
  uint64_t next_frame_delay_ms;
  MoonTermFfiBytes rgba;
} MoonTermFfiKittyGraphicsPlacement;

/* An image whose pixels the host already holds. */
typedef struct {
  uint32_t image_id;
  uint64_t image_generation;
} MoonTermFfiKittyImageKey;

/* `cell_width` and `cell_height` are the terminal's cell size, in the pixels
 * that image sizes and pixel offsets are measured in. Scale by your cell size
 * over this one. */
typedef struct {
  uint64_t revision;
  MoonTermFfiKittyGraphicsPlacement *placements_ptr;
  size_t placements_len;
  size_t placements_capacity;
  float cell_width;
  float cell_height;
} MoonTermFfiKittyGraphicsBatch;

typedef struct {
  uint32_t kind;
  int32_t exit_code;
  uint8_t progress_state;
  uint8_t progress_value;
  MoonTermFfiBytes payload;
} MoonTermFfiEvent;

typedef struct {
  MoonTermFfiEvent *events_ptr;
  size_t events_len;
  size_t events_capacity;
  bool has_more;
} MoonTermFfiEventBatch;

typedef struct {
  size_t row;
  size_t left_col;
  size_t right_col;
} MoonTermFfiDirtySpan;

typedef struct {
  float cell_width;
  float cell_height;
  float font_size;
} MoonTermFfiGlyphMetrics;

typedef struct {
  float left;
  float top;
  float right;
  float bottom;
  float alpha;
  uint32_t snap_kind;
} MoonTermFfiGlyphRect;

typedef struct {
  float x;
  float y;
} MoonTermFfiGlyphPoint;

/* Stroke width is a fraction of the cell width. Lines use point_0..point_1;
 * rounded corners use point_0..point_5. */
typedef struct {
  uint32_t kind;
  uint32_t point_count;
  float width;
  MoonTermFfiGlyphPoint point_0;
  MoonTermFfiGlyphPoint point_1;
  MoonTermFfiGlyphPoint point_2;
  MoonTermFfiGlyphPoint point_3;
  MoonTermFfiGlyphPoint point_4;
  MoonTermFfiGlyphPoint point_5;
} MoonTermFfiGlyphStroke;

typedef struct {
  size_t cell_index;
  uint32_t render_kind;
  size_t rect_start;
  size_t rect_len;
  size_t stroke_start;
  size_t stroke_len;
} MoonTermFfiGlyphPlanEntry;

typedef struct {
  MoonTermFfiGlyphPlanEntry *entries_ptr;
  size_t entries_len;
  size_t entries_capacity;
  MoonTermFfiGlyphRect *rects_ptr;
  size_t rects_len;
  size_t rects_capacity;
  MoonTermFfiGlyphStroke *strokes_ptr;
  size_t strokes_len;
  size_t strokes_capacity;
} MoonTermFfiGlyphRenderPlan;

typedef struct {
  uint32_t kind;
  MoonTermFfiDirtySpan *spans_ptr;
  size_t spans_len;
  size_t spans_capacity;
} MoonTermFfiDamage;

typedef struct {
  uint16_t cols;
  uint16_t rows;
  MoonTermFfiCell *cells_ptr;
  size_t cells_len;
  size_t cells_capacity;
  MoonTermFfiCursor cursor;
  size_t display_offset;
  size_t history_size;
  uint32_t damage_kind;
  MoonTermFfiDirtySpan *spans_ptr;
  size_t spans_len;
  size_t spans_capacity;
} MoonTermFfiFrameUpdate;

/* One scroll of viewport rows top..=bottom (inclusive) by count rows:
 * direction 1 moves content toward row 0, 2 away from it. Rows a scroll
 * exposes are in the update's damage. */
typedef struct {
  size_t top;
  size_t bottom;
  size_t count;
  uint32_t direction;
} MoonTermFfiViewportScroll;

typedef struct {
  MoonTermFfiViewportScroll *scrolls_ptr;
  size_t scrolls_len;
  size_t scrolls_capacity;
} MoonTermFfiViewportScrollBatch;

typedef struct {
  size_t start_col;
  size_t end_col;
  MoonTermFfiBytes uri;
} MoonTermFfiHyperlink;

typedef struct {
  size_t start_row;
  size_t start_col;
  size_t end_row;
  size_t end_col;
  MoonTermFfiBytes uri;
} MoonTermFfiLink;

typedef struct {
  size_t row;
  size_t start_col;
  size_t end_col;
  MoonTermFfiBytes line;
} MoonTermFfiSearchMatch;

typedef struct {
  MoonTermFfiSearchMatch *matches_ptr;
  size_t matches_len;
  size_t matches_capacity;
} MoonTermFfiSearchBatch;

/* A buffer line OSC 133 shell integration marked, with kinds holding
 * MOONTERM_PROMPT_MARK_PROMPT (133;A, prompt start) and/or
 * MOONTERM_PROMPT_MARK_OUTPUT (133;C, command output start). */
#define MOONTERM_PROMPT_MARK_PROMPT 1u
#define MOONTERM_PROMPT_MARK_OUTPUT 2u
typedef struct {
  int32_t line;
  uint8_t kinds;
} MoonTermFfiPromptMark;

typedef struct {
  MoonTermFfiPromptMark *marks_ptr;
  size_t marks_len;
  size_t marks_capacity;
} MoonTermFfiPromptMarkBatch;

typedef struct {
  bool case_sensitive;
  bool regex;
} MoonTermFfiSearchOptions;

typedef struct {
  size_t line_number;
  uint32_t kind;
  MoonTermFfiBytes message;
} MoonTermFfiConfigDiagnostic;

typedef struct {
  MoonTermFfiConfigDiagnostic *diagnostics_ptr;
  size_t diagnostics_len;
  size_t diagnostics_capacity;
} MoonTermFfiConfigDiagnosticBatch;

typedef struct {
  MoonTermFfiBytes font_family;
  MoonTermFfiBytes active_theme;
  MoonTermFfiColor foreground;
  MoonTermFfiColor background;
  MoonTermFfiColor cursor;
  float font_size;
  float line_height;
  float padding_x;
  float padding_y;
  float background_opacity;
  bool background_opacity_cells;
  bool cursor_blink;
  uint32_t cursor_style;
  float cell_width;
  float cell_height;
  bool background_blur;
  float mouse_scroll_multiplier;
  uint32_t scrollbar_visibility;
  uint32_t scrollbar_style;
  bool copy_on_select;
  bool copy_on_select_toast;
  uint32_t pane_focus_effect;
  float pane_focus_strength;
  bool chrome_contrast;
} MoonTermFfiRenderConfig;

typedef struct {
  bool warn_on_quit;
  bool warn_on_quit_with_running_process;
} MoonTermFfiSafetyConfig;

typedef struct {
  bool auto_update;
  bool tmux_enabled;
  bool tmux_persistence;
  bool tmux_exclusive;
  bool tmux_show_active_pane_border;
  bool simple_mode;
  bool native_tab_persistence;
  bool native_layout_autosave;
  bool native_buffer_persistence;
  bool show_debug_overlay;
  bool onboarding_complete;
  uint32_t tab_close_visibility;
  uint32_t tab_width_mode;
  uint32_t tab_bar_position;
  bool tab_switch_modifier_hints;
  bool chrome_contrast;
  bool command_palette_show_keybinds;
  uint32_t app_icon;
  bool shell_integration_enabled;
  bool progress_indicator_enabled;
  bool auto_hide_tabbar;
  bool show_moonterm_in_titlebar;
  bool macos_option_as_alt;
} MoonTermFfiNativeConfig;

typedef struct {
  const uint8_t *key_ptr;
  size_t key_len;
  const uint8_t *value_ptr;
  size_t value_len;
} MoonTermFfiEnvVar;

typedef struct {
  const MoonTermFfiConfig *config;
  const uint8_t *working_directory_ptr;
  size_t working_directory_len;
  const uint8_t *startup_command_ptr;
  size_t startup_command_len;
  const MoonTermFfiEnvVar *env_vars_ptr;
  size_t env_vars_len;
} MoonTermFfiTerminalOptions;

typedef struct {
  bool control;
  bool alt;
  bool shift;
  bool platform;
  bool function;
  const uint8_t *key_ptr;
  size_t key_len;
  const uint8_t *key_char_ptr;
  size_t key_char_len;
  uint32_t event_kind;
} MoonTermFfiKeystroke;

typedef struct {
  uint32_t kind;
  uint32_t button;
  size_t col;
  size_t row;
  bool control;
  bool alt;
  bool shift;
} MoonTermFfiMouseInput;

MoonTermFfiSize moonterm_size_default(void);
MoonTermFfiStatus moonterm_terminal_new(
    MoonTermFfiSize size,
    const uint8_t *startup_command_ptr,
    size_t startup_command_len,
    MoonTermFfiTerminal **out_terminal);
MoonTermFfiStatus moonterm_terminal_new_with_config(
    MoonTermFfiSize size,
    const MoonTermFfiConfig *config,
    const uint8_t *startup_command_ptr,
    size_t startup_command_len,
    MoonTermFfiTerminal **out_terminal);
MoonTermFfiStatus moonterm_terminal_new_with_options(
    MoonTermFfiSize size,
    const MoonTermFfiTerminalOptions *options,
    MoonTermFfiTerminal **out_terminal);
/* A terminal without a PTY, fed with moonterm_terminal_feed_output. Its wake
 * channel fires when a synchronized update (?2026) times out and commits
 * without further output, so hosts should render and drain replies then. */
MoonTermFfiStatus moonterm_display_terminal_new(
    MoonTermFfiSize size,
    MoonTermFfiTerminal **out_terminal);
MoonTermFfiStatus moonterm_config_load_default(MoonTermFfiConfig **out_config);
MoonTermFfiStatus moonterm_config_load_path(
    const uint8_t *path_ptr,
    size_t path_len,
    MoonTermFfiConfig **out_config);
MoonTermFfiStatus moonterm_config_from_contents(
    const uint8_t *contents_ptr,
    size_t contents_len,
    MoonTermFfiConfig **out_config);
MoonTermFfiStatus moonterm_config_free(MoonTermFfiConfig *config);
bool moonterm_config_loaded_from_disk(const MoonTermFfiConfig *config);
size_t moonterm_config_runtime_scrollback_history(const MoonTermFfiConfig *config);
MoonTermFfiStatus moonterm_config_runtime_inactive_tab_scrollback(
    const MoonTermFfiConfig *config,
    bool *out_enabled,
    size_t *out_value);
size_t moonterm_config_diagnostic_count(const MoonTermFfiConfig *config);
MoonTermFfiStatus moonterm_config_window_size(
    const MoonTermFfiConfig *config,
    float *out_width,
    float *out_height);
MoonTermFfiStatus moonterm_config_working_directory(
    const MoonTermFfiConfig *config,
    MoonTermFfiBytes *out_working_directory);
MoonTermFfiStatus moonterm_config_safety(
    const MoonTermFfiConfig *config,
    MoonTermFfiSafetyConfig *out_safety);
MoonTermFfiStatus moonterm_config_native(
    const MoonTermFfiConfig *config,
    MoonTermFfiNativeConfig *out_native);
MoonTermFfiStatus moonterm_config_tmux_binary(
    const MoonTermFfiConfig *config,
    MoonTermFfiBytes *out_binary);
MoonTermFfiStatus moonterm_config_ui_font_family(
    const MoonTermFfiConfig *config,
    MoonTermFfiBytes *out_font_family);
MoonTermFfiStatus moonterm_config_path(
    const MoonTermFfiConfig *config,
    MoonTermFfiBytes *out_path);
MoonTermFfiStatus moonterm_config_tasks_json(
    const MoonTermFfiConfig *config,
    MoonTermFfiBytes *out_json);
MoonTermFfiStatus moonterm_config_keybinds_json(
    const MoonTermFfiConfig *config,
    MoonTermFfiBytes *out_json);
MoonTermFfiStatus moonterm_config_diagnostics(
    const MoonTermFfiConfig *config,
    MoonTermFfiConfigDiagnosticBatch *out_batch);
MoonTermFfiStatus moonterm_config_diagnostics_free(MoonTermFfiConfigDiagnosticBatch *batch);
MoonTermFfiStatus moonterm_config_render_config(
    const MoonTermFfiConfig *config,
    MoonTermFfiRenderConfig *out_render_config);
MoonTermFfiStatus moonterm_config_render_config_for_appearance(
    const MoonTermFfiConfig *config,
    uint32_t system_appearance,
    MoonTermFfiRenderConfig *out_render_config);
MoonTermFfiStatus moonterm_render_config_free(MoonTermFfiRenderConfig *render_config);
MoonTermFfiStatus moonterm_settings_schema_json(
    const MoonTermFfiConfig *config,
    MoonTermFfiBytes *out_bytes);
MoonTermFfiStatus moonterm_settings_set_root(
    const uint8_t *key_ptr,
    size_t key_len,
    const uint8_t *value_ptr,
    size_t value_len);
MoonTermFfiStatus moonterm_settings_reset_root(
    const uint8_t *key_ptr,
    size_t key_len);
/* The same edits for the config file at a given path instead of the
 * default one, so an app can keep a config of its own. */
MoonTermFfiStatus moonterm_settings_set_root_at(
    const uint8_t *path_ptr,
    size_t path_len,
    const uint8_t *key_ptr,
    size_t key_len,
    const uint8_t *value_ptr,
    size_t value_len);
MoonTermFfiStatus moonterm_settings_reset_root_at(
    const uint8_t *path_ptr,
    size_t path_len,
    const uint8_t *key_ptr,
    size_t key_len);
MoonTermFfiStatus moonterm_settings_set_color(
    const uint8_t *key_ptr,
    size_t key_len,
    const uint8_t *hex_ptr,
    size_t hex_len);
MoonTermFfiStatus moonterm_settings_set_keybinds(
    const uint8_t *text_ptr,
    size_t text_len);
MoonTermFfiStatus moonterm_cli_install(
    const uint8_t *shell_ptr,
    size_t shell_len,
    MoonTermFfiBytes *out_message);

/* tmux control mode is unix-only; libmoonterm does not export it on Windows. */
#ifndef _WIN32
typedef struct {
  uint32_t kind;
  MoonTermFfiBytes pane_id;
  MoonTermFfiBytes data;
} MoonTermFfiTmuxNotification;

typedef struct {
  MoonTermFfiTmuxNotification *notifications_ptr;
  size_t notifications_len;
  size_t notifications_capacity;
} MoonTermFfiTmuxNotificationBatch;

typedef struct MoonTermFfiTmuxControl MoonTermFfiTmuxControl;

MoonTermFfiStatus moonterm_tmux_control_open(
    const uint8_t *binary_ptr,
    size_t binary_len,
    const uint8_t *socket_ptr,
    size_t socket_len,
    const uint8_t *session_ptr,
    size_t session_len,
    MoonTermFfiTmuxControl **out_session);
MoonTermFfiStatus moonterm_tmux_control_poll(
    MoonTermFfiTmuxControl *session,
    MoonTermFfiTmuxNotificationBatch *out_batch);
MoonTermFfiStatus moonterm_tmux_control_notifications_free(
    MoonTermFfiTmuxNotificationBatch *batch);
/* Runs one tmux command. A command containing a newline, carriage return or
 * NUL returns MOONTERM_FFI_INVALID_ARGUMENT: tmux would run each line as its own
 * command. Quote untrusted arguments before splicing them in. */
MoonTermFfiStatus moonterm_tmux_control_send(
    MoonTermFfiTmuxControl *session,
    const uint8_t *command_ptr,
    size_t command_len,
    MoonTermFfiBytes *out_output);
void moonterm_tmux_control_close(MoonTermFfiTmuxControl *session);
#endif /* _WIN32 */

MoonTermFfiStatus moonterm_settings_prettify_config(void);
MoonTermFfiStatus moonterm_terminal_reload_default_config_colors(MoonTermFfiTerminal *terminal);
MoonTermFfiStatus moonterm_terminal_apply_config_colors_for_appearance(
    MoonTermFfiTerminal *terminal,
    const MoonTermFfiConfig *config,
    uint32_t system_appearance);
/* Destroy a terminal handle. See the handle contract above: any wakeup thread
 * must be woken (notify) and joined before calling this; freeing while a thread
 * is inside wait_for_wakeup is a use-after-free. Passing null is a no-op. */
MoonTermFfiStatus moonterm_terminal_free(MoonTermFfiTerminal *terminal);
MoonTermFfiStatus moonterm_terminal_write(
    MoonTermFfiTerminal *terminal,
    const uint8_t *bytes_ptr,
    size_t bytes_len);
/* The process ID of the program a terminal started in its own PTY. Writes 0
 * and returns MOONTERM_FFI_NOT_FOUND for a display terminal or a session-host
 * pane, whose program the host runs. */
MoonTermFfiStatus moonterm_terminal_child_pid(MoonTermFfiTerminal *terminal, int32_t *out_pid);
/* Writes a mouse motion or drag report from the mouse encoder.
 * Motion may fill only half of the input backlog, so a program that stops
 * reading cannot starve later keys; reports that don't fit are dropped (the
 * next carries the newer position), and a session host keeps only the newest
 * one queued. (null, 0) is a no-op. */
MoonTermFfiStatus moonterm_terminal_write_mouse_motion(
    MoonTermFfiTerminal *terminal,
    const uint8_t *bytes_ptr,
    size_t bytes_len);
MoonTermFfiStatus moonterm_terminal_feed_output(
    MoonTermFfiTerminal *terminal,
    const uint8_t *bytes_ptr,
    size_t bytes_len);
/* Display terminals: feed output and return every protocol reply queued so
 * far (DA, DSR, DECRQM, color and status reports), synchronously and in the
 * order the engine produced them, so a status report precedes a following
 * DA reply. Replies otherwise wait for the protocol_reply_callback of
 * moonterm_terminal_drain_events_with_clipboard. Free with moonterm_buffer_free;
 * an empty result has a null pointer. Terminals with a PTY send replies to
 * the child themselves and return none. */
MoonTermFfiStatus moonterm_terminal_feed_output_with_replies(
    MoonTermFfiTerminal *terminal,
    const uint8_t *bytes_ptr,
    size_t bytes_len,
    MoonTermFfiBytes *out_replies);
/* Replica mode for display terminals that mirror another terminal's output,
 * which already answered: with replies disabled, queries are parsed and
 * change no state, and every reply is dropped instead of queued. Enabled by
 * default. */
MoonTermFfiStatus moonterm_terminal_set_protocol_replies_enabled(
    MoonTermFfiTerminal *terminal,
    bool enabled);
/* Full terminal state: screens and scrollback with cells, graphemes, styles,
 * links and wrap flags; cursors, saved cursors, margins, tab stops, charsets,
 * modes, kitty keyboard stacks, palette overrides, title stack, OSC 7
 * directory and the parser's in-progress sequence. Versioned and
 * little-endian; see crates/core/src/terminal_engine/snapshot.rs. Kitty
 * graphics are included; queued events and replies are not. Decoding reads
 * the current and every older snapshot version. Release the buffer like
 * other returned bytes. Multiplexer-backed terminals return
 * MOONTERM_FFI_INVALID_ARGUMENT. */
MoonTermFfiStatus moonterm_terminal_snapshot_encode(
    MoonTermFfiTerminal *terminal,
    MoonTermFfiBytes *out_snapshot);
/* A new display terminal holding a snapshot's state. Feeding it the bytes
 * the original receives next leaves both in the same state. */
MoonTermFfiStatus moonterm_terminal_snapshot_decode(
    const uint8_t *snapshot_ptr,
    size_t snapshot_len,
    MoonTermFfiTerminal **out_terminal);
/* Replace an existing terminal's state with a snapshot. The terminal keeps
 * its configured query colors, default cursor style and cell size. */
MoonTermFfiStatus moonterm_terminal_snapshot_restore(
    MoonTermFfiTerminal *terminal,
    const uint8_t *snapshot_ptr,
    size_t snapshot_len);
MoonTermFfiStatus moonterm_terminal_encode_key(
    MoonTermFfiTerminal *terminal,
    const MoonTermFfiKeystroke *keystroke,
    MoonTermFfiBytes *out_bytes);
MoonTermFfiStatus moonterm_terminal_encode_key_with_options(
    MoonTermFfiTerminal *terminal,
    const MoonTermFfiKeystroke *keystroke,
    bool macos_option_as_alt,
    MoonTermFfiBytes *out_bytes);
MoonTermFfiStatus moonterm_terminal_encode_mouse(
    MoonTermFfiTerminal *terminal,
    const MoonTermFfiMouseInput *input,
    MoonTermFfiBytes *out_bytes);
/* Encode pasted UTF-8 text for the program: line endings become Enter,
 * control characters (C0 except tab, DEL, C1) are dropped so the paste cannot
 * run commands or end the bracket early, and the text is wrapped in
 * bracketed-paste markers when the program enabled mode 2004. */
MoonTermFfiStatus moonterm_terminal_encode_paste(
    MoonTermFfiTerminal *terminal,
    const uint8_t *text_ptr,
    size_t text_len,
    MoonTermFfiBytes *out_bytes);
MoonTermFfiStatus moonterm_terminal_resize(MoonTermFfiTerminal *terminal, MoonTermFfiSize size);
MoonTermFfiStatus moonterm_terminal_set_wakeup_enabled(
    MoonTermFfiTerminal *terminal,
    bool enabled);
/* Block up to timeout_ms (0 = poll) for a wake signal, coalescing pending
 * signals into one *out_woke. The one function meant to run on a dedicated
 * thread concurrently with serialized terminal calls; must not be running when
 * the handle is freed. */
MoonTermFfiStatus moonterm_terminal_wait_for_wakeup(
    MoonTermFfiTerminal *terminal,
    uint64_t timeout_ms,
    bool *out_woke);
MoonTermFfiStatus moonterm_terminal_notify_wakeup(MoonTermFfiTerminal *terminal);
MoonTermFfiStatus moonterm_terminal_scroll_display(
    MoonTermFfiTerminal *terminal,
    int32_t delta_lines,
    bool *out_changed);
MoonTermFfiStatus moonterm_terminal_scroll_to_bottom(
    MoonTermFfiTerminal *terminal,
    bool *out_changed);
MoonTermFfiStatus moonterm_terminal_clear_scrollback(
    MoonTermFfiTerminal *terminal,
    bool *out_changed);
MoonTermFfiStatus moonterm_terminal_set_scrollback_history(
    MoonTermFfiTerminal *terminal,
    size_t scrollback_history);
/* The modes programs turned on, as JSON: alternate_screen, bracketed_paste,
 * mouse {enabled, report_click, report_drag, report_motion, sgr_encoding,
 * utf8_encoding} and keyboard {application_keypad, disambiguate_escape_codes,
 * report_event_types, report_alternate_keys, report_all_keys_as_esc,
 * report_associated_text}. Free with the buffer free call. */
MoonTermFfiStatus moonterm_terminal_modes_json(
    MoonTermFfiTerminal *terminal,
    MoonTermFfiBytes *out_json);
/* The screen and scrollback as text, the last max_lines lines (0 for all),
 * oldest first. flags: 0 plain, 1 with SGR escapes, 2 HTML, or'd with
 * MOONTERM_TEXT_UNWRAP to join lines the terminal wrapped. Free with
 * moonterm_buffer_free. */
#define MOONTERM_TEXT_UNWRAP (1u << 8)
MoonTermFfiStatus moonterm_terminal_text(
    MoonTermFfiTerminal *terminal,
    uint32_t flags,
    uint32_t max_lines,
    MoonTermFfiBytes *out_text);
/* Buffer lines are numbered with 0 the top screen row and -1 the newest
 * history row. The first and last line of the buffer, history included. */
MoonTermFfiStatus moonterm_terminal_line_bounds(
    MoonTermFfiTerminal *terminal,
    int32_t *out_first,
    int32_t *out_last);
/* The lines of first..last (inclusive) that OSC 133;A (prompt start) or
 * 133;C (command output start) marked while the cursor was on them, oldest
 * first. Marks follow their rows into history and through reflow; snapshots
 * drop them. *out_supported is false, with no marks, when the terminal can't
 * tell: it views a pane of a session host of another build. Free the batch
 * with the prompt mark batch free call. */
MoonTermFfiStatus moonterm_terminal_prompt_marks(
    MoonTermFfiTerminal *terminal,
    int32_t first,
    int32_t last,
    bool *out_supported,
    MoonTermFfiPromptMarkBatch *out_batch);
MoonTermFfiStatus moonterm_prompt_mark_batch_free(MoonTermFfiPromptMarkBatch *batch);
/* The plain text of lines first..last (inclusive, clamped to the buffer): a
 * soft-wrapped line joins the next without a newline, every other line ends
 * with one (none after the last), and trailing blanks of each line are
 * dropped. Free the text with the buffer free call. */
MoonTermFfiStatus moonterm_terminal_line_range_text(
    MoonTermFfiTerminal *terminal,
    int32_t first,
    int32_t last,
    MoonTermFfiBytes *out_text);
MoonTermFfiStatus moonterm_terminal_bracketed_paste_mode(
    MoonTermFfiTerminal *terminal,
    bool *out_enabled);
MoonTermFfiStatus moonterm_terminal_snapshot(
    MoonTermFfiTerminal *terminal,
    MoonTermFfiFrame *out_frame);
MoonTermFfiStatus moonterm_frame_free(MoonTermFfiFrame *frame);
MoonTermFfiStatus moonterm_terminal_take_frame_update(
    MoonTermFfiTerminal *terminal,
    bool force_full,
    MoonTermFfiFrameUpdate *out_update);
MoonTermFfiStatus moonterm_frame_update_free(MoonTermFfiFrameUpdate *update);
/* Like taking a frame update, for a host that keeps the frame it shows:
 * scrolled output comes back as out_scrolls, to apply in order to that frame
 * before the update's spans patch it, instead of as damage on every row it
 * moved. Scrolls only accompany partial damage. Free them with the scrolls
 * free call. */
MoonTermFfiStatus moonterm_terminal_take_frame_update_with_scrolls(
    MoonTermFfiTerminal *terminal,
    bool force_full,
    MoonTermFfiFrameUpdate *out_update,
    MoonTermFfiViewportScrollBatch *out_scrolls);
MoonTermFfiStatus moonterm_viewport_scrolls_free(MoonTermFfiViewportScrollBatch *scrolls);
/* Build a sparse special-glyph plan from a retained full row-major frame.
 * Pass no spans to plan the full frame, or inclusive dirty spans to plan only
 * changed cells. Entry cell_index values address the full frame. Rectangle and
 * stroke coordinates are cell-relative; hosts perform final device-pixel
 * snapping. Free successful plans with the matching plan free function. */
MoonTermFfiStatus moonterm_cells_build_glyph_render_plan(
    const MoonTermFfiCell *cells_ptr,
    size_t cells_len,
    uint16_t cols,
    uint16_t rows,
    const MoonTermFfiDirtySpan *spans_ptr,
    size_t spans_len,
    MoonTermFfiGlyphMetrics metrics,
    MoonTermFfiGlyphRenderPlan *out_plan);
MoonTermFfiStatus moonterm_glyph_render_plan_free(MoonTermFfiGlyphRenderPlan *plan);
MoonTermFfiStatus moonterm_terminal_kitty_graphics_revision(
    MoonTermFfiTerminal *terminal,
    uint64_t *out_revision);
MoonTermFfiStatus moonterm_terminal_kitty_graphics_placements(
    MoonTermFfiTerminal *terminal,
    MoonTermFfiKittyGraphicsBatch *out_batch);
/* The same placements without the PNG round trip. An image's pixels arrive
 * as raw RGBA8 in `rgba` (or in `png` for the rare image stored only as a
 * PNG), and an image listed in `known` arrives with neither: keep the pixels
 * of the images you draw, keyed by id and generation, and pass those keys. */
MoonTermFfiStatus moonterm_terminal_kitty_graphics_placements_rgba(
    MoonTermFfiTerminal *terminal,
    const MoonTermFfiKittyImageKey *known_ptr,
    size_t known_len,
    MoonTermFfiKittyGraphicsBatch *out_batch);
MoonTermFfiStatus moonterm_kitty_graphics_batch_free(
    MoonTermFfiKittyGraphicsBatch *batch);
MoonTermFfiStatus moonterm_terminal_kitty_clipboard_paste_events_enabled(
    MoonTermFfiTerminal *terminal,
    bool *out_enabled);
MoonTermFfiStatus moonterm_terminal_send_kitty_clipboard_paste_event(
    MoonTermFfiTerminal *terminal,
    uint32_t location,
    const MoonTermFfiByteSlice *available_formats_ptr,
    size_t available_formats_len,
    bool *out_sent);
MoonTermFfiStatus moonterm_terminal_hyperlink_at(
    MoonTermFfiTerminal *terminal,
    size_t row,
    size_t col,
    bool *out_found,
    MoonTermFfiHyperlink *out_link);
MoonTermFfiStatus moonterm_hyperlink_free(MoonTermFfiHyperlink *link);
MoonTermFfiStatus moonterm_terminal_link_at(
    MoonTermFfiTerminal *terminal,
    size_t row,
    size_t col,
    bool *out_found,
    MoonTermFfiLink *out_link);
MoonTermFfiStatus moonterm_link_free(MoonTermFfiLink *link);
MoonTermFfiStatus moonterm_terminal_take_damage(
    MoonTermFfiTerminal *terminal,
    MoonTermFfiDamage *out_damage);
MoonTermFfiStatus moonterm_damage_free(MoonTermFfiDamage *damage);
MoonTermFfiStatus moonterm_terminal_drain_events(
    MoonTermFfiTerminal *terminal,
    MoonTermFfiEventBatch *out_batch);
/* Drain events while synchronously servicing Kitty OSC 5522 clipboard
 * requests. Request fields and their nested byte slices are borrowed only for
 * the duration of each callback. A read callback must invoke reply_callback
 * synchronously before returning and must not retain it or reply_user_data;
 * response slices are copied during that invocation. Either host callback may
 * be NULL; missing reads are denied and missing writes are unsupported. The
 * host must enforce its own clipboard permission policy using the request
 * permission fields. protocol_reply_callback receives reply bytes for
 * display-only terminals without an owned PTY; its byte slice is borrowed only
 * for that callback. A NULL protocol_reply_callback drops the queued replies
 * without changing any other state. No callback may re-enter the same
 * terminal handle. */
MoonTermFfiStatus moonterm_terminal_drain_events_with_clipboard(
    MoonTermFfiTerminal *terminal,
    MoonTermFfiUserData user_data,
    MoonTermFfiClipboardReadCallback read_callback,
    MoonTermFfiClipboardWriteCallback write_callback,
    MoonTermFfiProtocolReplyCallback protocol_reply_callback,
    MoonTermFfiEventBatch *out_batch);
MoonTermFfiStatus moonterm_event_batch_free(MoonTermFfiEventBatch *batch);
MoonTermFfiStatus moonterm_terminal_search(
    MoonTermFfiTerminal *terminal,
    const uint8_t *query_ptr,
    size_t query_len,
    MoonTermFfiSearchBatch *out_batch);
MoonTermFfiStatus moonterm_terminal_search_with_options(
    MoonTermFfiTerminal *terminal,
    const uint8_t *query_ptr,
    size_t query_len,
    MoonTermFfiSearchOptions options,
    MoonTermFfiSearchBatch *out_batch);
MoonTermFfiStatus moonterm_search_batch_free(MoonTermFfiSearchBatch *batch);
/* A search of a terminal's history and screen that may run on any thread,
 * concurrently with every call on the terminal (unlike the calls above, which
 * are serialized): it holds its own reference to the engine or, for a
 * session-host pane, its own connection, and stays valid after the terminal
 * is freed. Creating one is a serialized call on the terminal. A local
 * terminal's text is copied in chunks with the engine lock released between
 * them, so output keeps parsing. Free it with the searcher free call. */
MoonTermFfiStatus moonterm_terminal_searcher_new(
    MoonTermFfiTerminal *terminal,
    MoonTermFfiSearcher **out_searcher);
MoonTermFfiStatus moonterm_searcher_search(
    const MoonTermFfiSearcher *searcher,
    const uint8_t *query_ptr,
    size_t query_len,
    MoonTermFfiSearchOptions options,
    MoonTermFfiSearchBatch *out_batch);
MoonTermFfiStatus moonterm_searcher_free(MoonTermFfiSearcher *searcher);
MoonTermFfiStatus moonterm_buffer_free(MoonTermFfiBytes bytes);

/* Multiplexer: terminals whose programs live in a session host, so they
 * outlive the app and can be attached again after a relaunch. Calls block on
 * the host; make them off the UI thread. A created or attached terminal is an
 * ordinary MoonTermFfiTerminal: freeing it detaches, and the program keeps
 * running until the pane is closed. */

/* Connect to the host in root (empty: the directory MoonTerm and `moonterm mux`
 * share), starting host_executable (moonterm-session-host) when none runs. */
MoonTermFfiStatus moonterm_multiplexer_connect(
    const uint8_t *root_ptr,
    size_t root_len,
    const uint8_t *host_executable_ptr,
    size_t host_executable_len,
    MoonTermFfiMultiplexer **out_multiplexer);
MoonTermFfiStatus moonterm_multiplexer_free(MoonTermFfiMultiplexer *multiplexer);
/* Start a pane and attach to it. out_pane_id is an owned buffer. */
MoonTermFfiStatus moonterm_multiplexer_create_terminal(
    const MoonTermFfiMultiplexer *multiplexer,
    MoonTermFfiSize size,
    const MoonTermFfiTerminalOptions *options,
    MoonTermFfiBytes *out_pane_id,
    MoonTermFfiTerminal **out_terminal);
/* Attach to a running pane; MOONTERM_FFI_NOT_FOUND when it is gone. */
MoonTermFfiStatus moonterm_multiplexer_attach_terminal(
    const MoonTermFfiMultiplexer *multiplexer,
    const uint8_t *pane_id_ptr,
    size_t pane_id_len,
    MoonTermFfiTerminal **out_terminal);
/* The host's panes as a JSON array of objects with id, child_pid, title,
 * working_directory, exited and shell, in an owned buffer. */
MoonTermFfiStatus moonterm_multiplexer_list_json(
    const MoonTermFfiMultiplexer *multiplexer,
    MoonTermFfiBytes *out_json);
/* End a pane's program and remove the pane. */
MoonTermFfiStatus moonterm_multiplexer_close(
    const MoonTermFfiMultiplexer *multiplexer,
    const uint8_t *pane_id_ptr,
    size_t pane_id_len);
/* End every pane and stop the host. */
MoonTermFfiStatus moonterm_multiplexer_shutdown(const MoonTermFfiMultiplexer *multiplexer);

/* The shared window, workspace, tab and split layout, as a JSON tree of pane
 * IDs; see the ffi README. Writes are compare-and-set on the revision. */
typedef struct MoonTermFfiLayoutWatch MoonTermFfiLayoutWatch;
typedef void (*MoonTermFfiLayoutChangedCallback)(void *context, uint64_t revision);
MoonTermFfiStatus moonterm_multiplexer_layout_json(
    const MoonTermFfiMultiplexer *multiplexer,
    MoonTermFfiBytes *out_json);
MoonTermFfiStatus moonterm_multiplexer_set_layout_json(
    const MoonTermFfiMultiplexer *multiplexer,
    const uint8_t *json_ptr,
    size_t json_len,
    uint64_t expected_revision,
    uint64_t *out_revision,
    bool *out_updated);
MoonTermFfiStatus moonterm_multiplexer_watch_layout(
    const MoonTermFfiMultiplexer *multiplexer,
    MoonTermFfiLayoutChangedCallback callback,
    MoonTermFfiUserData context,
    MoonTermFfiLayoutWatch **out_watch);
MoonTermFfiStatus moonterm_layout_watch_free(MoonTermFfiLayoutWatch *watch);
MoonTermFfiBytes moonterm_null_buffer(void);
size_t moonterm_runtime_config_default_scrollback(void);
size_t moonterm_terminal_options_default_scrollback(void);
MoonTermFfiStatus moonterm_query_color_default_foreground(MoonTermFfiColor *out_color);

#ifdef __cplusplus
}
#endif

#endif
