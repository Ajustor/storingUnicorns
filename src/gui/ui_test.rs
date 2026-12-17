//! Tests through egui: frames of input events, buttons found (and
//! clicked) by their label through the AccessKit tree.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, OutputCommand, Pos2, RawInput, Rect};

/// One egui context driven frame by frame, in a 1280 × 800 window.
pub struct Driver {
    pub ctx: egui::Context,
    out: Option<egui::FullOutput>,
}

/// A button drawn by the last frame.
#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub center: Pos2,
    pub enabled: bool,
}

impl Driver {
    pub fn new() -> Self {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        Self { ctx, out: None }
    }

    /// Run one frame with `events`, `f` drawing inside a modal like
    /// `dialogs::show` does; what `f` returned.
    pub fn modal<R>(&mut self, events: Vec<Event>, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            events,
            focused: true,
            ..Default::default()
        };
        let mut f = Some(f);
        let mut result = None;
        let out = self.ctx.run_test(input, |ctx| {
            if let Some(f) = f.take() {
                let modal = crate::gui::modal::modal(ctx, egui::Id::unique("dialog")).show(ctx, f);
                result = Some(modal.inner);
            }
        });
        self.out = Some(out);
        result.expect("one pass")
    }

    /// Run one frame with `events`, `f` drawing with the context (a window
    /// that is its own modal, as `update::window`); what `f` returned.
    pub fn window<R>(&mut self, events: Vec<Event>, f: impl FnOnce(&egui::Context) -> R) -> R {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            events,
            focused: true,
            ..Default::default()
        };
        let mut f = Some(f);
        let mut result = None;
        let out = self.ctx.run_test(input, |ctx| {
            if let Some(f) = f.take() {
                result = Some(f(ctx));
            }
        });
        self.out = Some(out);
        result.expect("one pass")
    }

    /// Run one frame with `events`, `f` drawing in a bottom panel like the
    /// status bar; what `f` returned.
    pub fn panel<R>(&mut self, events: Vec<Event>, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            events,
            focused: true,
            ..Default::default()
        };
        let mut f = Some(f);
        let mut result = None;
        let out = self.ctx.run_test_ui(input, |root| {
            if let Some(f) = f.take() {
                egui::Panel::bottom("panel").show(root, |ui| {
                    result = Some(ui.horizontal(f).inner);
                });
            }
        });
        self.out = Some(out);
        result.expect("one pass")
    }

    /// Run one frame with `events`, `f` drawing in the central panel like
    /// a tab; what `f` returned.
    pub fn central<R>(&mut self, events: Vec<Event>, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            events,
            focused: true,
            ..Default::default()
        };
        let mut f = Some(f);
        let mut result = None;
        let out = self.ctx.run_test_ui(input, |root| {
            if let Some(f) = f.take() {
                egui::CentralPanel::default().show(root, |ui| result = Some(f(ui)));
            }
        });
        self.out = Some(out);
        result.expect("one pass")
    }

    /// Centre of the widget (of any role: link, label…) of the last frame
    /// whose label contains `label`.
    pub fn widget(&self, label: &str) -> Option<Pos2> {
        let update = self
            .out
            .as_ref()?
            .platform_output
            .accesskit_update
            .as_ref()?;
        update.nodes.iter().find_map(|(_, node)| {
            let found = node.label()?.contains(label);
            let b = node.bounds()?;
            found.then(|| Pos2::new(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32))
        })
    }

    /// The button of the last frame whose label contains `label`.
    pub fn button(&self, label: &str) -> Option<Button> {
        let update = self
            .out
            .as_ref()?
            .platform_output
            .accesskit_update
            .as_ref()?;
        update.nodes.iter().find_map(|(_, node)| {
            let found = node.role() == Role::Button && node.label()?.contains(label);
            let b = node.bounds()?;
            found.then(|| Button {
                center: Pos2::new(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32),
                enabled: !node.is_disabled(),
            })
        })
    }

    /// Centre of the label of the last frame showing exactly `text`
    /// (AccessKit puts a label's text in its value).
    pub fn text(&self, text: &str) -> Option<Pos2> {
        let update = self
            .out
            .as_ref()?
            .platform_output
            .accesskit_update
            .as_ref()?;
        update.nodes.iter().find_map(|(_, node)| {
            let found = node.role() == Role::Label && node.value()? == text;
            let b = node.bounds()?;
            found.then(|| Pos2::new(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32))
        })
    }

    /// Texts the last frame copied to the clipboard.
    pub fn copied(&self) -> Vec<String> {
        self.out
            .iter()
            .flat_map(|o| &o.platform_output.commands)
            .filter_map(|c| match c {
                OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            })
            .collect()
    }
}

/// A key press without modifiers.
pub fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

/// A click (press and release) at `pos`.
pub fn click(pos: Pos2) -> Vec<Event> {
    let button = |pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    vec![Event::PointerMoved(pos), button(true), button(false)]
}

/// egui frames run by tests: no renderer takes their textures, which egui
/// 0.38 panics over when dropped, so they are dropped here.
pub trait TestRun {
    fn run_test(&self, input: RawInput, f: impl FnMut(&egui::Context)) -> egui::FullOutput;
    fn run_test_ui(&self, input: RawInput, f: impl FnMut(&mut egui::Ui)) -> egui::FullOutput;
}

impl TestRun for egui::Context {
    fn run_test(&self, input: RawInput, f: impl FnMut(&egui::Context)) -> egui::FullOutput {
        let mut out = self.run_pass(input, f);
        out.textures_delta.clear();
        out
    }

    fn run_test_ui(&self, input: RawInput, f: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
        let mut out = self.run_ui(input, f);
        out.textures_delta.clear();
        out
    }
}
