#![cfg(unix)]

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
};

const C_CONTRACT_SOURCE: &str = r#"
#include <stddef.h>
#include <stdint.h>

#include "moonterm.h"

_Static_assert(MOONTERM_FFI_OK == 0, "status enum starts at OK");
_Static_assert(MOONTERM_FFI_PANICKED == 8, "panic status is stable");
_Static_assert(MOONTERM_FFI_INVALID_ARGUMENT == 9, "invalid argument status is stable");
_Static_assert(MOONTERM_FFI_CLIPBOARD_LOCATION_CLIPBOARD == 1, "clipboard location is stable");
_Static_assert(MOONTERM_FFI_CLIPBOARD_LOCATION_PRIMARY == 2, "primary location is stable");
_Static_assert(MOONTERM_FFI_CLIPBOARD_RESULT_SUCCESS == 0, "clipboard success is stable");
_Static_assert(MOONTERM_FFI_CLIPBOARD_RESULT_IO_ERROR == 5, "clipboard I/O error is stable");
_Static_assert(sizeof(MoonTermFfiCell) == 20, "cell ABI size is stable");
_Static_assert(sizeof(MoonTermFfiPromptMark) == 8, "prompt mark ABI size is stable");
_Static_assert(sizeof(MoonTermFfiGlyphPoint) == 8, "glyph point ABI size is stable");
_Static_assert(sizeof(MoonTermFfiGlyphRect) == 24, "glyph rect ABI size is stable");
_Static_assert(sizeof(MoonTermFfiGlyphStroke) == 60, "glyph stroke ABI size is stable");
_Static_assert(offsetof(MoonTermFfiCell, italic) > offsetof(MoonTermFfiCell, line_wrapped), "text attributes use trailing cell padding");
_Static_assert(offsetof(MoonTermFfiFrame, cells_ptr) < offsetof(MoonTermFfiFrame, cursor), "frame cell storage precedes cursor");
_Static_assert(offsetof(MoonTermFfiFrameUpdate, damage_kind) < offsetof(MoonTermFfiFrameUpdate, spans_ptr), "frame update damage metadata precedes spans");
_Static_assert(offsetof(MoonTermFfiEventBatch, has_more) > offsetof(MoonTermFfiEventBatch, events_capacity), "event batch has_more follows vector storage");
_Static_assert(offsetof(MoonTermFfiClipboardReadRequest, name) > offsetof(MoonTermFfiClipboardReadRequest, mime_types_len), "clipboard read name follows MIME types");
_Static_assert(offsetof(MoonTermFfiClipboardWriteRequest, name) > offsetof(MoonTermFfiClipboardWriteRequest, contents_len), "clipboard write name follows contents");

static void read_clipboard(
    MoonTermFfiUserData user_data,
    const MoonTermFfiClipboardReadRequest *request,
    MoonTermFfiUserData reply_user_data,
    MoonTermFfiClipboardReadReplyCallback reply_callback) {
  (void)user_data;
  (void)request;
  MoonTermFfiClipboardReadResponse response = {0};
  response.status = MOONTERM_FFI_CLIPBOARD_RESULT_UNSUPPORTED;
  reply_callback(reply_user_data, &response);
}

static MoonTermFfiClipboardWriteResponse write_clipboard(
    MoonTermFfiUserData user_data,
    const MoonTermFfiClipboardWriteRequest *request) {
  (void)user_data;
  (void)request;
  MoonTermFfiClipboardWriteResponse response = {0};
  response.status = MOONTERM_FFI_CLIPBOARD_RESULT_UNSUPPORTED;
  return response;
}

static void protocol_reply(
    MoonTermFfiUserData user_data,
    MoonTermFfiByteSlice reply) {
  (void)user_data;
  (void)reply;
}

void moonterm_header_contract(void) {
  MoonTermFfiSize size = moonterm_size_default();
  MoonTermFfiTerminal *terminal = 0;
  MoonTermFfiFrame frame = {0};
  MoonTermFfiGlyphMetrics glyph_metrics = {size.cell_width, size.cell_height, 14.0f};
  MoonTermFfiGlyphRenderPlan glyph_plan = {0};
  MoonTermFfiKittyGraphicsBatch graphics = {0};
  uint64_t graphics_revision = 0;
  bool clipboard_enabled = false;
  bool paste_event_sent = false;
  MoonTermFfiEventBatch events = {0};
  const uint8_t bytes[] = {'o', 'k'};
  MoonTermFfiByteSlice formats[] = {{bytes, sizeof(bytes)}};

  MoonTermFfiStatus status = moonterm_display_terminal_new(size, &terminal);
  (void)status;
  (void)moonterm_terminal_feed_output(terminal, bytes, sizeof(bytes));
  (void)moonterm_terminal_snapshot(terminal, &frame);
  (void)moonterm_cells_build_glyph_render_plan(
      frame.cells_ptr,
      frame.cells_len,
      frame.cols,
      frame.rows,
      0,
      0,
      glyph_metrics,
      &glyph_plan);
  (void)moonterm_glyph_render_plan_free(&glyph_plan);
  (void)moonterm_terminal_kitty_graphics_revision(terminal, &graphics_revision);
  (void)moonterm_terminal_kitty_graphics_placements(terminal, &graphics);
  (void)moonterm_kitty_graphics_batch_free(&graphics);
  (void)moonterm_terminal_kitty_graphics_placements_rgba(terminal, 0, 0, &graphics);
  (void)moonterm_kitty_graphics_batch_free(&graphics);
  (void)moonterm_terminal_drain_events_with_clipboard(
      terminal, 0, read_clipboard, write_clipboard, protocol_reply, &events);
  (void)moonterm_event_batch_free(&events);
  (void)moonterm_terminal_kitty_clipboard_paste_events_enabled(
      terminal, &clipboard_enabled);
  (void)moonterm_terminal_send_kitty_clipboard_paste_event(
      terminal,
      MOONTERM_FFI_CLIPBOARD_LOCATION_CLIPBOARD,
      formats,
      1,
      &paste_event_sent);
  int32_t first_line = 0;
  int32_t last_line = 0;
  bool marks_supported = false;
  MoonTermFfiPromptMarkBatch marks = {0};
  MoonTermFfiBytes line_text = moonterm_null_buffer();
  (void)moonterm_terminal_line_bounds(terminal, &first_line, &last_line);
  (void)moonterm_terminal_prompt_marks(
      terminal, first_line, last_line, &marks_supported, &marks);
  if (marks.marks_len != 0 &&
      (marks.marks_ptr[0].kinds & MOONTERM_PROMPT_MARK_PROMPT) != 0) {
    (void)moonterm_terminal_line_range_text(
        terminal, marks.marks_ptr[0].line, last_line, &line_text);
  }
  (void)moonterm_prompt_mark_batch_free(&marks);
  (void)moonterm_buffer_free(line_text);
  (void)moonterm_frame_free(&frame);
  (void)moonterm_terminal_free(terminal);
}
"#;

fn compiler_exists(compiler: &str) -> bool {
    Command::new(compiler)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn c_compiler() -> Option<String> {
    std::env::var("CC")
        .ok()
        .filter(|compiler| compiler_exists(compiler))
        .or_else(|| {
            ["cc", "clang", "gcc"]
                .into_iter()
                .find(|compiler| compiler_exists(compiler))
                .map(str::to_string)
        })
}

#[test]
fn c_header_compiles_minimal_display_terminal_contract() {
    let compiler = c_compiler().expect("expected CC, cc, clang, or gcc to compile moonterm.h");
    let temp = tempfile::tempdir().expect("tempdir");
    let source_path = temp.path().join("moonterm_header_contract.c");
    let object_path = temp.path().join("moonterm_header_contract.o");
    fs::write(&source_path, C_CONTRACT_SOURCE).expect("write C contract source");

    let header_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let output = Command::new(&compiler)
        .arg("-std=c11")
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Werror")
        .arg("-I")
        .arg(&header_dir)
        .arg("-c")
        .arg(&source_path)
        .arg("-o")
        .arg(&object_path)
        .output()
        .unwrap_or_else(|error| panic!("failed to run C compiler {compiler}: {error}"));

    assert!(
        output.status.success(),
        "failed to compile C contract against moonterm.h with {compiler}\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
