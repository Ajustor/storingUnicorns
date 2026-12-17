//! SQL editor: a multiline `TextEdit` with syntax highlighting and an
//! autocompletion popup. Each console has its own editor id, so cursors and
//! selections are kept per console.

pub mod completion;

use std::sync::Arc;

use egui::text::{CCursor, CCursorRange, LayoutJob, LayoutSection};
use egui::{FontId, Galley, TextFormat};

use crate::engine::sql::lexer::tokenize_spans;

use super::theme::kind_color;
use completion::{Completion, CompletionSource, Scope};

/// Byte offset of the `chars`-th character (end of text when past it).
pub fn char_to_byte(s: &str, chars: usize) -> usize {
    s.char_indices()
        .nth(chars)
        .map(|(b, _)| b)
        .unwrap_or(s.len())
}

/// Number of characters before byte offset `byte` (clamped to the text).
pub fn byte_to_char(s: &str, byte: usize) -> usize {
    let mut byte = byte.min(s.len());
    while !s.is_char_boundary(byte) {
        byte -= 1;
    }
    s[..byte].chars().count()
}

/// Above this size the text is laid out plain: highlighting a huge script
/// costs more than it helps.
pub const HIGHLIGHT_MAX_BYTES: usize = 200 * 1024;

/// Coloured layout of `text`, one section per run of same-coloured SQL
/// tokens (plain text above [`HIGHLIGHT_MAX_BYTES`]).
pub fn highlight_job(text: &str, known_columns: &[String], dark: bool, size: f32) -> LayoutJob {
    let font = FontId::monospace(size);
    let plain = |font: FontId| {
        LayoutJob::single_section(
            text.to_string(),
            TextFormat {
                font_id: font,
                ..Default::default()
            },
        )
    };
    if text.len() > HIGHLIGHT_MAX_BYTES {
        return plain(font);
    }
    let mut job = LayoutJob {
        text: text.to_string(),
        ..Default::default()
    };
    let mut covered = 0;
    for (kind, range) in tokenize_spans(text, known_columns) {
        // The tokenizer must never drop text; fall back to plain text if it does.
        if range.start != covered {
            return plain(font);
        }
        covered = range.end;
        let color = kind_color(kind, dark);
        match job.sections.last_mut() {
            Some(last) if last.format.color == color => last.byte_range.end = range.end.into(),
            _ => job.sections.push(LayoutSection::new(
                range.start.into()..range.end.into(),
                TextFormat {
                    font_id: font.clone(),
                    color,
                    ..Default::default()
                },
            )),
        }
    }
    if covered != text.len() {
        return plain(font);
    }
    job
}

/// The last galley of a highlighted text field, reused while its inputs
/// (text, columns, theme, font size, wrap width, font atlas) are unchanged:
/// a focused `TextEdit` repaints for every cursor blink and mouse move.
#[derive(Clone, Default)]
pub struct HighlightCache {
    /// Hash of the inputs, the font atlas' size and the scale included: the
    /// atlas is rebuilt (and the glyphs move) when it fills up or the scale
    /// changes.
    key: u64,
    galley: Option<Arc<Galley>>,
}

impl HighlightCache {
    /// Highlighted galley of `text` for a layouter.
    pub fn layout(
        &mut self,
        ui: &egui::Ui,
        text: &str,
        known_columns: &[String],
        wrap_width: f32,
    ) -> Arc<Galley> {
        let dark = ui.visuals().dark_mode;
        let size = egui::TextStyle::Monospace.resolve(ui.style()).size;
        let atlas = ui.ctx().fonts(|f| f.font_image_resolution());
        let key = egui::util::hash((
            text,
            known_columns,
            dark,
            size.to_bits(),
            wrap_width.to_bits(),
            atlas,
            ui.ctx().pixels_per_point().to_bits(),
        ));
        if let Some(galley) = &self.galley {
            if self.key == key {
                return galley.clone();
            }
        }
        let mut job = highlight_job(text, known_columns, dark, size);
        job.wrap.max_width = wrap_width;
        let galley = ui.ctx().fonts_mut(|f| f.layout_job(job));
        *self = Self {
            key,
            galley: Some(galley.clone()),
        };
        galley
    }
}

/// Move the cursor of editor `id` to `byte` in `text`.
pub fn set_cursor(ctx: &egui::Context, id: egui::Id, text: &str, byte: usize) {
    let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    let c = CCursor::new(byte_to_char(text, byte));
    state.cursor.set_char_range(Some(CCursorRange::one(c)));
    state.store(ctx, id);
}

/// Cursor and non-empty selection (byte offsets, sorted) of editor `id`, as
/// stored by its last frame (kept while the editor is unfocused).
pub fn cursor_and_selection(
    ctx: &egui::Context,
    id: egui::Id,
    text: &str,
) -> Option<(usize, Option<(usize, usize)>)> {
    let range = egui::TextEdit::load_state(ctx, id)?.cursor.char_range()?;
    let cursor = char_to_byte(text, range.primary.index.0);
    let (a, b) = (range.primary.index.0, range.secondary.index.0);
    let selection = (a != b).then(|| (char_to_byte(text, a.min(b)), char_to_byte(text, a.max(b))));
    Some((cursor, selection))
}

/// What the editor needs from its console.
pub struct EditorContext<'a> {
    /// Columns of the console's last results (highlighting and completion).
    pub known_columns: &'a [String],
    /// Tables and columns of the console's connection.
    pub source: &'a dyn CompletionSource,
    /// A MongoDB / Redis console: completed by the engine's NoSQL
    /// completion instead of the SQL one.
    pub nosql: Option<completion::NoSqlScope<'a>>,
}

pub struct EditorOutput {
    /// Byte offset of the cursor.
    pub cursor: usize,
    /// Selected byte range, when not empty.
    pub selection: Option<(usize, usize)>,
    /// The text was changed this frame (typing or completion).
    pub changed: bool,
}

/// The empty editor's hint, by engine (`None`: SQL).
pub fn hint_text(db: Option<&crate::engine::models::DatabaseType>) -> &'static str {
    use crate::engine::models::DatabaseType;
    match db {
        Some(DatabaseType::MongoDB) => "db.collection.find({})",
        Some(DatabaseType::Redis) => "GET clé",
        _ => "SELECT * FROM …",
    }
}

/// Page Up / Page Down move the cursor by the visible height (egui's
/// `TextEdit` ignores them); with Shift they extend the selection.
fn page_keys(ui: &egui::Ui, output: &egui::text_edit::TextEditOutput, id: egui::Id) {
    use egui::{Key, Modifiers};
    if !output.response.has_focus() {
        return;
    }
    // Shift first: a key without modifiers also matches with Shift held.
    let pressed = ui.input_mut(|i| {
        [
            (Key::PageUp, true, false),
            (Key::PageUp, false, false),
            (Key::PageDown, true, true),
            (Key::PageDown, false, true),
        ]
        .into_iter()
        .find(|&(k, shift, _)| {
            let m = if shift {
                Modifiers::SHIFT
            } else {
                Modifiers::NONE
            };
            i.consume_key(m, k)
        })
    });
    let Some((_, shift, down)) = pressed else {
        return;
    };
    let galley = &output.galley;
    let mut state = output.state.clone();
    let Some(range) = state.cursor.range(galley) else {
        return;
    };
    let row_height = galley
        .rows
        .first()
        .map_or(16.0, |r| r.rect().height())
        .max(1.0);
    let rows = ((ui.clip_rect().height() / row_height) as usize)
        .saturating_sub(1)
        .max(1);
    let mut cursor = range.primary;
    let mut h_pos = None;
    for _ in 0..rows {
        (cursor, h_pos) = if down {
            galley.cursor_down_one_row(&cursor, h_pos)
        } else {
            galley.cursor_up_one_row(&cursor, h_pos)
        };
    }
    let secondary = if shift { range.secondary } else { cursor };
    state.cursor.set_char_range(Some(CCursorRange {
        primary: cursor,
        secondary,
        h_pos,
    }));
    state.store(ui.ctx(), id);
    let rect = galley
        .pos_from_cursor(cursor)
        .translate(output.galley_pos.to_vec2())
        .expand(row_height);
    ui.scroll_to_rect(rect, None);
    ui.ctx().request_repaint();
}

/// Draw the editor filling `min_height` (more when the text is longer).
pub fn show(
    ui: &mut egui::Ui,
    text: &mut String,
    id: egui::Id,
    min_height: f32,
    completion: &mut Completion,
    cx: EditorContext,
) -> EditorOutput {
    let columns = cx.known_columns;
    let cache_id = id.with("highlight");
    let mut cache: HighlightCache = ui.data(|d| d.get_temp(cache_id)).unwrap_or_default();
    let mut layouter = |ui: &egui::Ui,
                        text: &dyn egui::TextBuffer,
                        wrap_width: f32|
     -> Arc<Galley> { cache.layout(ui, text.as_str(), columns, wrap_width) };
    let len = text.len();
    // Navigation keys go to the popup while it is open.
    let triggered = completion.intercept_keys(ui, text, id);
    let output = egui::TextEdit::multiline(text)
        .id(id)
        .code_editor()
        .desired_width(f32::INFINITY)
        .min_size(egui::vec2(0.0, min_height))
        .hint_text(hint_text(cx.nosql.as_ref().map(|n| n.db)))
        .layouter(&mut layouter)
        .show(ui);
    ui.data_mut(|d| d.insert_temp(cache_id, cache));
    page_keys(ui, &output, id);
    let changed = output.response.changed();
    let scope = match cx.nosql {
        Some(n) => Scope::NoSql(n),
        None => Scope::Script {
            fallback_columns: cx.known_columns,
        },
    };
    completion.after_edit(ui, &output, text, id, cx.source, scope, triggered);

    let (cursor, selection) =
        cursor_and_selection(ui.ctx(), id, text).unwrap_or((text.len(), None));
    EditorOutput {
        cursor,
        selection,
        changed: changed || text.len() != len,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::ui_test::TestRun as _;

    #[test]
    fn char_to_byte_offsets() {
        let s = "é;SELECT";
        assert_eq!(char_to_byte(s, 0), 0);
        assert_eq!(char_to_byte(s, 1), 2);
        assert_eq!(char_to_byte(s, 99), s.len());
        assert_eq!(byte_to_char(s, 2), 1);
        assert_eq!(byte_to_char(s, 1), 0, "inside a character");
        assert_eq!(byte_to_char(s, 99), 8);
    }

    #[test]
    fn highlight_job_covers_whole_text() {
        let text = "SELECT a FROM t -- c\nWHERE x = 'y'";
        let job = highlight_job(text, &[], true, 13.0);
        assert_eq!(job.text, text);
        assert!(job.sections.len() > 5);
        let mut end = 0;
        for s in &job.sections {
            assert_eq!(s.byte_range.start.0, end);
            end = s.byte_range.end.0;
        }
        assert_eq!(end, text.len());
    }

    #[test]
    fn highlight_job_merges_same_colour_runs() {
        // Identifiers and whitespace share a colour: one section.
        let job = highlight_job("a b c", &[], true, 13.0);
        assert_eq!(job.sections.len(), 1);
    }

    /// Page Down moves the cursor about one viewport down; Shift+Page Up
    /// then selects back up from there.
    #[test]
    fn page_keys_move_and_select() {
        use crate::gui::ui_test::{key, Driver};
        use egui::{Event, Key, Modifiers};
        let mut text: String = (0..200)
            .map(|i| {
                format!(
                    "SELECT {i};
"
                )
            })
            .collect();
        let id = egui::Id::unique("editor");
        let mut completion = Completion::default();
        let mut d = Driver::new();
        let mut frame = |d: &mut Driver, events: Vec<Event>| {
            d.central(events, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        show(
                            ui,
                            &mut text,
                            id,
                            300.0,
                            &mut completion,
                            EditorContext {
                                known_columns: &[],
                                source: &completion::NoSource,
                                nosql: None,
                            },
                        )
                    })
                    .inner
            })
        };
        frame(&mut d, vec![]);
        d.ctx.memory_mut(|m| m.request_focus(id));
        frame(&mut d, vec![]);
        set_cursor(&d.ctx, id, "", 0);
        let line = |byte: usize| {
            byte / "SELECT 100;
"
            .len()
        };
        let out = frame(&mut d, vec![key(Key::PageDown)]);
        let down = out.cursor;
        assert!(
            (5..100).contains(&line(down)),
            "cursor on line {}",
            line(down)
        );
        assert_eq!(out.selection, None);
        let shift_up = Event::Key {
            key: Key::PageUp,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::SHIFT,
        };
        let out = frame(&mut d, vec![shift_up]);
        assert_eq!(out.cursor, 0);
        assert_eq!(out.selection, Some((0, down)));
    }

    #[test]
    fn huge_text_is_not_highlighted() {
        let text = "SELECT 1;\n".repeat(HIGHLIGHT_MAX_BYTES / 10 + 1);
        let job = highlight_job(&text, &[], true, 13.0);
        assert_eq!(job.sections.len(), 1);
        assert_eq!(job.text.len(), text.len());
    }

    #[test]
    fn highlight_cache_reuses_the_galley_until_an_input_changes() {
        let ctx = egui::Context::default();
        let mut cache = HighlightCache::default();
        let mut galleys = Vec::new();
        for (text, cols) in [
            ("SELECT a", &[][..]),
            ("SELECT a", &[][..]),
            ("SELECT b", &[][..]),
        ]
        .into_iter()
        .chain([("SELECT b", &["b".to_string()][..])])
        {
            let _ = ctx.run_test(egui::RawInput::default(), |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        galleys.push(cache.layout(ui, text, cols, 100.0));
                    });
                });
            });
        }
        assert!(Arc::ptr_eq(&galleys[0], &galleys[1]), "same inputs");
        assert!(!Arc::ptr_eq(&galleys[1], &galleys[2]), "text changed");
        assert!(!Arc::ptr_eq(&galleys[2], &galleys[3]), "columns changed");
    }
    /// ~`bytes` of realistic SQL (several statements per line kind).
    fn big_script(bytes: usize) -> String {
        let chunk =
            "SELECT u.id, u.name, COUNT(*) AS n FROM users u JOIN orders o ON o.user_id = u.id
                     WHERE u.created_at > '2024-01-01' AND o.total >= 12.5 -- recent
                     GROUP BY u.id, u.name /* grouped */ ORDER BY n DESC;
";
        chunk.repeat(bytes / chunk.len() + 1)
    }

    /// `cargo test --release -- --ignored bench --nocapture`
    #[test]
    #[ignore]
    fn bench_highlight_job_190kb() {
        let text = big_script(190 * 1024);
        let cols = vec!["id".to_string(), "name".to_string(), "total".to_string()];
        let _ = highlight_job(&text, &cols, true, 13.0);
        let n = 5;
        let t = std::time::Instant::now();
        for _ in 0..n {
            std::hint::black_box(highlight_job(&text, &cols, true, 13.0));
        }
        eprintln!(
            "highlight_job 190 KB: {:.2} ms",
            t.elapsed().as_secs_f64() * 1000.0 / n as f64
        );
    }

    /// Frame time of a focused editor holding a 1 MB script (no edit, so a
    /// cache can be hit), layout + tessellation.
    #[test]
    #[ignore]
    fn bench_editor_frame() {
        for size in [190 * 1024, 1 << 20] {
            bench_editor_frame_of(big_script(size));
        }
    }

    fn bench_editor_frame_of(mut text: String) {
        let ctx = egui::Context::default();
        let cols = vec!["id".to_string(), "name".to_string()];
        let mut completion = Completion::default();
        let id = egui::Id::unique("bench_editor");
        let mut frame = || {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1200.0, 800.0),
                )),
                ..Default::default()
            };
            let out = ctx.run_test(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            show(
                                ui,
                                &mut text,
                                id,
                                400.0,
                                &mut completion,
                                EditorContext {
                                    known_columns: &cols,
                                    source: &completion::NoSource,
                                    nosql: None,
                                },
                            )
                        });
                    });
                });
            });
            std::hint::black_box(ctx.tessellate(out.shapes, out.pixels_per_point));
        };
        frame();
        ctx.memory_mut(|m| m.request_focus(id));
        frame();
        let n = 10;
        let t = std::time::Instant::now();
        for _ in 0..n {
            frame();
        }
        eprintln!(
            "editor frame, {} KB script: {:.2} ms",
            text.len() / 1024,
            t.elapsed().as_secs_f64() * 1000.0 / n as f64
        );
    }
}
