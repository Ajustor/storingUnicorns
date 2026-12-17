//! « Mise à jour »: the whole update flow in one window, opened from the
//! version in the status bar (or the banner of an update found at
//! startup): check, release notes, install, restart. It follows the
//! `Updater`'s state live; closing it never stops a download. It has the
//! look of browsingUnicorns' update window (`unicorns-ui`'s `Dialog` with
//! a banner).

use egui::text::LayoutJob;
use egui::{Align, Button, FontSelection, RichText};
use egui_phosphor::regular as icon;
use unicorns_ui::dialog::{self, Dialog};
use unicorns_ui::kit;
use unicorns_ui::Palette;

use super::Dialog as AppDialog;
use crate::gui::app::App;
use crate::gui::modal::{ButtonKind, ModalButton};
use crate::updater::UpdateState;

/// Buttons of the window (closing it — Plus tard, Fermer, Continuer en
/// arrière-plan, Escape, a click beside it — is the cancel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateAction {
    Install,
    Skip,
    Restart,
    Retry,
}

/// What the window shows for one state of the updater.
#[derive(Debug, PartialEq)]
pub struct View {
    /// The banner: its icon, title and subtitle (the versions).
    pub icon: &'static str,
    pub title: &'static str,
    pub subtitle: String,
    /// A spinner before `text` (checking, downloading).
    pub busy: bool,
    pub text: String,
    /// A weak line under `text`.
    pub hint: Option<&'static str>,
    /// Release notes (Markdown) and download page of an available update.
    pub notes: Option<String>,
    pub page_url: Option<String>,
    /// Error line under `text`.
    pub error: Option<String>,
    /// Label of the closing button.
    pub cancel: &'static str,
    /// The main buttons (rightmost), then the faded ones after the cancel.
    pub buttons: Vec<ModalButton<UpdateAction>>,
}

impl View {
    fn new(
        (icon, title): (&'static str, &'static str),
        subtitle: String,
        text: String,
        cancel: &'static str,
    ) -> Self {
        Self {
            icon,
            title,
            subtitle,
            busy: false,
            text,
            hint: None,
            notes: None,
            page_url: None,
            error: None,
            cancel,
            buttons: vec![],
        }
    }
}

/// « 0.24.0 → 0.25.0 ».
fn versions(current: &str, new: &impl std::fmt::Display) -> String {
    format!("{current}  {}  {new}", icon::ARROW_RIGHT)
}

/// The window's content for `state`, `current` being the running version.
pub fn view(state: &UpdateState, current: &str) -> View {
    let running = format!("Version actuelle : {current}");
    match state {
        UpdateState::Idle | UpdateState::Checking => View {
            busy: true,
            ..View::new(
                (icon::MAGNIFYING_GLASS, "Mise à jour"),
                running,
                "Recherche d'une mise à jour…".into(),
                "Fermer",
            )
        },
        UpdateState::UpToDate => View::new(
            (icon::CHECK_CIRCLE, "Vous êtes à jour"),
            running,
            format!("Vous utilisez la dernière version ({current})."),
            "Fermer",
        ),
        UpdateState::Available(info) => View {
            notes: Some(info.notes.clone()),
            page_url: Some(info.page_url.clone()),
            buttons: vec![
                ModalButton::primary(
                    format!("{} Mettre à jour", icon::ARROW_CIRCLE_UP),
                    UpdateAction::Install,
                ),
                ModalButton::secondary("Ignorer cette version", UpdateAction::Skip)
                    .hint("Ne plus proposer cette version au démarrage"),
            ],
            ..View::new(
                (icon::GIFT, "Une nouvelle version est là"),
                versions(current, &info.version),
                format!("Nouveau dans la {}", info.version),
                "Plus tard",
            )
        },
        UpdateState::Downloading(info) => View {
            busy: true,
            hint: Some("Vous pouvez fermer cette fenêtre : le téléchargement continue."),
            ..View::new(
                (icon::DOWNLOAD_SIMPLE, "Mise à jour en cours…"),
                versions(current, &info.version),
                format!("Téléchargement de la version {}…", info.version),
                "Continuer en arrière-plan",
            )
        },
        UpdateState::Ready(info) => View {
            hint: Some("« Plus tard » : la mise à jour s'appliquera à la fermeture."),
            buttons: vec![ModalButton::primary(
                format!("{} Redémarrer maintenant", icon::ARROW_CLOCKWISE),
                UpdateAction::Restart,
            )],
            ..View::new(
                (icon::ROCKET_LAUNCH, "Prête à redémarrer"),
                versions(current, &info.version),
                format!(
                    "La version {} est installée. Redémarrez pour l'utiliser.",
                    info.version
                ),
                "Plus tard",
            )
        },
        UpdateState::Failed(e) => View {
            error: Some(e.clone()),
            buttons: vec![ModalButton::primary(
                format!("{} Réessayer", icon::ARROW_CLOCKWISE),
                UpdateAction::Retry,
            )],
            ..View::new(
                (icon::WARNING_CIRCLE, "La mise à jour a échoué"),
                running,
                "La mise à jour n'a pas pu se faire.".into(),
                "Fermer",
            )
        },
    }
}

/// Whether opening the window on `state` starts a check: nothing found
/// (yet) or the last check / download failed. A found, downloading or
/// ready update is shown as it is.
pub fn needs_check(state: &UpdateState) -> bool {
    matches!(
        state,
        UpdateState::Idle | UpdateState::UpToDate | UpdateState::Failed(_)
    )
}

/// Open the window (checking first when [`needs_check`]).
pub fn open(app: &mut App) {
    if needs_check(&app.updater.state) {
        app.updater.check(true, None);
    }
    app.dialog = Some(AppDialog::Update);
}

/// The window's width, its banner's (points).
const WINDOW_WIDTH: f32 = 460.0;
/// Highest the release notes grow before they scroll.
const NOTES_HEIGHT: f32 = 260.0;

/// Draw the window for `state`: `None` while it stays open, `Some(None)`
/// once closed (its closing button, Escape, a click beside it), and
/// `Some(Some(action))` for its other buttons.
pub fn window(
    ctx: &egui::Context,
    state: &UpdateState,
    current: &str,
) -> Option<Option<UpdateAction>> {
    let v = view(state, current);
    let response = Dialog::new("update window", v.title)
        .icon(v.icon)
        .subtitle(&v.subtitle)
        .width(WINDOW_WIDTH - 2.0 * f32::from(dialog::MARGIN))
        .banner()
        .show(ctx, |ui| body(ui, &v));
    match response.inner {
        None if response.dismissed => Some(None),
        answer => answer,
    }
}

/// What the window says and its buttons, on the right: the main one
/// rightmost, then the closing one, then the faded ones.
fn body(ui: &mut egui::Ui, v: &View) -> Option<Option<UpdateAction>> {
    let p = Palette::of(ui);
    ui.horizontal(|ui| {
        if v.busy {
            ui.spinner();
        }
        let text = RichText::new(&v.text);
        ui.label(if v.notes.is_some() {
            text.strong()
        } else {
            text
        });
    });
    if let Some(hint) = v.hint {
        ui.label(RichText::new(hint).weak());
    }
    if let Some(error) = &v.error {
        ui.add(egui::Label::new(RichText::new(error).color(p.error)).wrap());
    }
    if let Some(notes) = &v.notes {
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .max_height(NOTES_HEIGHT)
            .auto_shrink([false, true])
            .show(ui, |ui| notes_ui(ui, notes));
    }
    if let Some(url) = &v.page_url {
        ui.add_space(4.0);
        ui.hyperlink_to(format!("{} Voir sur la page", icon::ARROW_SQUARE_OUT), url);
    }
    // The version chip or the banner's button that opened the window keeps
    // the focus behind it: taken away, so that Enter reaches the window.
    crate::gui::modal::release_focus_behind(ui);
    dialog::buttons(ui, |ui| {
        let mut answer = None;
        let (main, faded): (Vec<_>, Vec<_>) = v
            .buttons
            .iter()
            .partition(|b| b.kind == ButtonKind::Primary);
        for b in main {
            let r = kit::primary_button(ui, b.label.as_str(), b.enabled);
            // Enter installs (restarts, retries) unless Tab moved on.
            if ui.memory(|m| m.focused().is_none()) {
                r.request_focus();
            }
            if r.clicked() {
                answer = Some(Some(b.action));
            }
        }
        if ui.button(v.cancel).clicked() {
            answer = Some(None);
        }
        for b in faded {
            let mut r = ui.add_enabled(
                b.enabled,
                Button::new(RichText::new(&b.label).weak()).frame(false),
            );
            if let Some(hint) = &b.hint {
                r = r.on_hover_text(hint);
            }
            if r.clicked() {
                answer = Some(Some(b.action));
            }
        }
        answer
    })
}

/// Do `action` (`None`: the modal was closed); whether the modal stays
/// open.
pub fn act(app: &mut App, ctx: &egui::Context, action: Option<UpdateAction>) -> bool {
    match action {
        Some(UpdateAction::Install) => {
            app.updater.install();
            true
        }
        Some(UpdateAction::Retry) => {
            app.updater.check(true, None);
            true
        }
        Some(UpdateAction::Skip) => {
            if let Some(version) = app.updater.skip() {
                app.info(format!("La version {version} ne sera plus proposée"));
                app.config.skipped_version = Some(version);
                app.save_config();
            }
            false
        }
        // Goes through the normal close: cancelling its confirmation drops
        // the relaunch (`cancel_restart`).
        Some(UpdateAction::Restart) => {
            app.updater.schedule_restart();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            false
        }
        // Plus tard / Fermer / Continuer en arrière-plan: an available or
        // ready update keeps its status-bar button, not its banner.
        None => {
            app.updater.later();
            false
        }
    }
}

/// Look of a piece of release-notes text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanStyle {
    Plain,
    Bold,
    Code,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: SpanStyle,
}

/// A block of release notes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading(Vec<Span>),
    /// A bullet, `depth` 0 for the outermost list.
    Item {
        depth: usize,
        spans: Vec<Span>,
    },
    Paragraph(Vec<Span>),
}

/// The inline Markdown of the notes: `**bold**`, `` `code` `` and
/// `[text](url)` (shown as its text; the page has the links).
pub fn spans(text: &str) -> Vec<Span> {
    let mut out: Vec<Span> = vec![];
    let mut push = |text: &str, style| {
        if text.is_empty() {
            return;
        }
        match out.last_mut() {
            Some(last) if last.style == style => last.text.push_str(text),
            _ => out.push(Span {
                text: text.into(),
                style,
            }),
        }
    };
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(inner) = rest.strip_prefix("**") {
            if let Some(end) = inner.find("**") {
                push(&inner[..end].replace('`', ""), SpanStyle::Bold);
                rest = &inner[end + 2..];
                continue;
            }
        }
        if let Some(inner) = rest.strip_prefix('`') {
            if let Some(end) = inner.find('`') {
                push(&inner[..end], SpanStyle::Code);
                rest = &inner[end + 1..];
                continue;
            }
        }
        if let Some(inner) = rest.strip_prefix('[') {
            if let Some(close) = inner.find("](") {
                if let Some(end) = inner[close + 2..].find(')') {
                    for s in spans(&inner[..close]) {
                        push(&s.text, s.style);
                    }
                    rest = &inner[close + 2 + end + 1..];
                    continue;
                }
            }
        }
        push(&rest[..c.len_utf8()], SpanStyle::Plain);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// The release notes (a CHANGELOG section) as blocks: `#` headings,
/// (nested) `-` / `*` bullets whose indented lines continue them, and
/// paragraphs.
pub fn blocks(md: &str) -> Vec<Block> {
    enum Kind {
        Heading,
        Item { indent: usize, depth: usize },
        Paragraph,
    }
    let mut raw: Vec<(Kind, String)> = vec![];
    // Indentation of each open list level.
    let mut levels: Vec<usize> = vec![];
    // The last block can be continued by the next line.
    let mut open = false;
    for line in md.lines() {
        let text = line.trim();
        let indent = line.len() - line.trim_start().len();
        if text.is_empty() {
            open = false;
            continue;
        }
        let bullet = text.strip_prefix("- ").or_else(|| text.strip_prefix("* "));
        if let Some(item) = bullet {
            while levels.last().is_some_and(|&l| l > indent) {
                levels.pop();
            }
            if levels.last() != Some(&indent) {
                levels.push(indent);
            }
            let depth = levels.len() - 1;
            raw.push((Kind::Item { indent, depth }, item.trim().into()));
            open = true;
            continue;
        }
        let hashes = text.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) && text[hashes..].starts_with(' ') {
            levels.clear();
            raw.push((Kind::Heading, text[hashes..].trim().into()));
            open = false;
            continue;
        }
        let continues = match raw.last() {
            Some((Kind::Item { indent: i, .. }, _)) => open && indent > *i,
            Some((Kind::Paragraph, _)) => open,
            _ => false,
        };
        if continues {
            let last = &mut raw.last_mut().expect("continued").1;
            last.push(' ');
            last.push_str(text);
        } else {
            levels.clear();
            raw.push((Kind::Paragraph, text.into()));
            open = true;
        }
    }
    raw.into_iter()
        .map(|(kind, text)| match kind {
            Kind::Heading => Block::Heading(spans(&text)),
            Kind::Item { depth, .. } => Block::Item {
                depth,
                spans: spans(&text),
            },
            Kind::Paragraph => Block::Paragraph(spans(&text)),
        })
        .collect()
}

/// `spans` laid out as one wrapping text.
fn job(ui: &egui::Ui, spans: &[Span], strong: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    for s in spans {
        let text = RichText::new(&s.text);
        let text = match s.style {
            SpanStyle::Plain if !strong => text,
            SpanStyle::Plain | SpanStyle::Bold => text.strong(),
            SpanStyle::Code => text.code(),
        };
        text.append_to(&mut job, ui.style(), FontSelection::Default, Align::Center);
    }
    job
}

/// The colour of a notes section's chip, by its title: green for what was
/// added, amber for fixes, red for removals, cyan for the rest (as
/// browsingUnicorns).
pub fn section_color(p: &Palette, title: &str) -> egui::Color32 {
    let title = title.to_lowercase();
    if ["ajout", "nouveau", "add"]
        .iter()
        .any(|w| title.starts_with(w))
    {
        p.success
    } else if ["correct", "corrig", "fix"]
        .iter()
        .any(|w| title.starts_with(w))
    {
        p.warning
    } else if ["retir", "supprim", "remov"]
        .iter()
        .any(|w| title.starts_with(w))
    {
        p.error
    } else {
        p.cyan
    }
}

/// The release notes, as browsingUnicorns': each section's chip, then its
/// bullets in the accent.
fn notes_ui(ui: &mut egui::Ui, md: &str) {
    let blocks = blocks(md);
    if blocks.is_empty() {
        ui.label(RichText::new("Pas de notes pour cette version.").weak());
        return;
    }
    for (i, block) in blocks.iter().enumerate() {
        match block {
            Block::Heading(spans) => {
                if i > 0 {
                    ui.add_space(6.0);
                }
                let title: String = spans.iter().map(|s| s.text.as_str()).collect();
                let color = section_color(&Palette::of(ui), &title);
                kit::chip(ui, &title, color);
            }
            Block::Item { depth, spans } => {
                ui.horizontal_top(|ui| {
                    ui.add_space(4.0 + 14.0 * *depth as f32);
                    let dot = if *depth == 0 { "•" } else { "◦" };
                    ui.label(RichText::new(dot).color(kit::accent_text(ui)));
                    ui.add(egui::Label::new(job(ui, spans, false)).wrap());
                });
            }
            Block::Paragraph(spans) => {
                ui.add(egui::Label::new(job(ui, spans, false)).wrap());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::updater::ReleaseInfo;

    fn info(notes: &str) -> ReleaseInfo {
        let json = serde_json::json!({
            "version": "99.0.2",
            "notes": notes,
            "page_url": "https://p/",
            "assets": [{"name": "storingUnicorns-setup.msi", "url": "u", "sha256": "00"}],
        })
        .to_string();
        crate::updater::release_from_manifest_for_tests(&json)
            .unwrap()
            .unwrap()
    }

    /// The buttons' labels, without their icon.
    fn labels(v: &View) -> Vec<&str> {
        v.buttons
            .iter()
            .map(|b| {
                b.label
                    .split_once(' ')
                    .filter(|(glyph, _)| !glyph.is_ascii())
                    .map_or(b.label.as_str(), |(_, label)| label)
            })
            .collect()
    }

    #[test]
    fn checking_and_up_to_date() {
        for state in [UpdateState::Idle, UpdateState::Checking] {
            let v = view(&state, "99.0.1");
            assert!(v.busy);
            assert_eq!(v.text, "Recherche d'une mise à jour…");
            assert_eq!(v.cancel, "Fermer");
            assert!(v.buttons.is_empty());
            assert_eq!(v.subtitle, "Version actuelle : 99.0.1");
        }
        let v = view(&UpdateState::UpToDate, "99.0.1");
        assert!(!v.busy);
        assert_eq!(v.title, "Vous êtes à jour");
        assert_eq!(v.text, "Vous utilisez la dernière version (99.0.1).");
        assert_eq!(v.cancel, "Fermer");
        assert!(v.buttons.is_empty());
    }

    #[test]
    fn available_shows_notes_page_and_choices() {
        let v = view(&UpdateState::Available(info("### Corrections")), "99.0.1");
        assert_eq!(v.title, "Une nouvelle version est là");
        assert_eq!(v.icon, icon::GIFT);
        assert_eq!(v.subtitle, format!("99.0.1  {}  99.0.2", icon::ARROW_RIGHT));
        assert_eq!(v.text, "Nouveau dans la 99.0.2");
        assert_eq!(v.notes.as_deref(), Some("### Corrections"));
        assert_eq!(v.page_url.as_deref(), Some("https://p/"));
        assert_eq!(labels(&v), ["Mettre à jour", "Ignorer cette version"]);
        assert_eq!(v.buttons[0].kind, ButtonKind::Primary);
        assert_eq!(v.buttons[1].kind, ButtonKind::Secondary);
        assert_eq!(v.buttons[0].action, UpdateAction::Install);
        assert_eq!(v.buttons[1].action, UpdateAction::Skip);
        assert_eq!(v.cancel, "Plus tard");
    }

    #[test]
    fn downloading_ready_and_failed() {
        let v = view(&UpdateState::Downloading(info("")), "99.0.1");
        assert!(v.busy);
        assert_eq!(v.text, "Téléchargement de la version 99.0.2…");
        assert_eq!(v.cancel, "Continuer en arrière-plan");
        assert!(v.buttons.is_empty());
        assert!(v.notes.is_none());

        let v = view(&UpdateState::Ready(info("")), "99.0.1");
        assert_eq!(
            v.text,
            "La version 99.0.2 est installée. Redémarrez pour l'utiliser."
        );
        assert_eq!(labels(&v), ["Redémarrer maintenant"]);
        assert_eq!(v.buttons[0].kind, ButtonKind::Primary);
        assert_eq!(v.buttons[0].action, UpdateAction::Restart);
        assert_eq!(v.cancel, "Plus tard");

        let v = view(&UpdateState::Failed("réseau".into()), "99.0.1");
        assert_eq!(v.error.as_deref(), Some("réseau"));
        assert_eq!(labels(&v), ["Réessayer"]);
        assert_eq!(v.buttons[0].action, UpdateAction::Retry);
        assert_eq!(v.cancel, "Fermer");
    }

    #[test]
    fn opening_checks_unless_an_update_is_under_way() {
        assert!(needs_check(&UpdateState::Idle));
        assert!(needs_check(&UpdateState::UpToDate));
        assert!(needs_check(&UpdateState::Failed("x".into())));
        assert!(!needs_check(&UpdateState::Checking));
        assert!(!needs_check(&UpdateState::Available(info(""))));
        assert!(!needs_check(&UpdateState::Downloading(info(""))));
        assert!(!needs_check(&UpdateState::Ready(info(""))));
    }

    fn plain(text: &str) -> Span {
        Span {
            text: text.into(),
            style: SpanStyle::Plain,
        }
    }

    #[test]
    fn inline_markdown_becomes_styled_spans() {
        assert_eq!(
            spans("**Scripts** : `F5` ou [la page](https://p/)."),
            vec![
                Span {
                    text: "Scripts".into(),
                    style: SpanStyle::Bold
                },
                plain(" : "),
                Span {
                    text: "F5".into(),
                    style: SpanStyle::Code
                },
                plain(" ou la page."),
            ]
        );
        // Code inside bold is just bold; unmatched markers stay as they are.
        assert_eq!(
            spans("**`GO`** a ** b ` c"),
            vec![
                Span {
                    text: "GO".into(),
                    style: SpanStyle::Bold
                },
                plain(" a ** b ` c"),
            ]
        );
        assert_eq!(spans(""), vec![]);
    }

    #[test]
    fn notes_become_headings_bullets_and_paragraphs() {
        let md = "### Corrections\n\
                  \n\
                  - **Scripts** : un script\n  \
                    s'exécute en lots.\n\
                  - Liste :\n  \
                    - imbriquée\n\
                  - fin\n\
                  \n\
                  Un paragraphe\n\
                  sur deux lignes.\n\
                  ## [0.1.0]";
        let b = blocks(md);
        assert_eq!(b.len(), 7, "{b:?}");
        assert_eq!(b[0], Block::Heading(vec![plain("Corrections")]));
        assert_eq!(
            b[1],
            Block::Item {
                depth: 0,
                spans: vec![
                    Span {
                        text: "Scripts".into(),
                        style: SpanStyle::Bold
                    },
                    plain(" : un script s'exécute en lots."),
                ]
            }
        );
        assert_eq!(
            b[3],
            Block::Item {
                depth: 1,
                spans: vec![plain("imbriquée")]
            }
        );
        assert_eq!(
            b[4],
            Block::Item {
                depth: 0,
                spans: vec![plain("fin")]
            }
        );
        assert_eq!(
            b[5],
            Block::Paragraph(vec![plain("Un paragraphe sur deux lignes.")])
        );
        assert_eq!(b[6], Block::Heading(vec![plain("[0.1.0]")]));
        assert!(blocks("  \n").is_empty());
    }

    #[test]
    fn the_window_answers_with_its_buttons() {
        use crate::gui::ui_test::{click, key, Driver};
        let state = UpdateState::Available(info("### Ajouts\n\n- un\n- deux"));
        let mut d = Driver::new();
        // The first frame only sizes the window.
        for _ in 0..2 {
            d.window(vec![], |ctx| window_for(ctx, &state));
        }
        let install = d.button("Mettre à jour").expect("Mettre à jour");
        let r = d.window(click(install.center), |ctx| window_for(ctx, &state));
        assert_eq!(r, Some(Some(UpdateAction::Install)));
        let skip = d.button("Ignorer cette version").expect("Ignorer");
        let r = d.window(click(skip.center), |ctx| window_for(ctx, &state));
        assert_eq!(r, Some(Some(UpdateAction::Skip)));
        let later = d.button("Plus tard").expect("Plus tard");
        let r = d.window(click(later.center), |ctx| window_for(ctx, &state));
        assert_eq!(r, Some(None));
        let r = d.window(vec![key(egui::Key::Escape)], |ctx| window_for(ctx, &state));
        assert_eq!(r, Some(None), "Escape closes it");

        let state = UpdateState::Downloading(info(""));
        for _ in 0..2 {
            assert_eq!(d.window(vec![], |ctx| window_for(ctx, &state)), None);
        }
        assert!(d.button("Continuer en arrière-plan").is_some());
        assert!(d.button("Mettre à jour").is_none());
    }

    /// Opened from the status bar, whose button keeps the focus: Enter
    /// still installs.
    #[test]
    fn enter_installs_even_with_a_widget_focused_behind() {
        use crate::gui::ui_test::{key, Driver};
        let state = UpdateState::Available(info(""));
        let mut d = Driver::new();
        let behind = egui::Id::unique("version chip");
        d.ctx.memory_mut(|m| m.request_focus(behind));
        let mut answers = vec![];
        for events in [vec![], vec![], vec![key(egui::Key::Enter)]] {
            answers.push(d.window(events, |ctx| {
                egui::Area::new(behind).show(ctx, |ui| {
                    let r = ui.add(egui::Button::new("v99.0.1"));
                    if ctx.memory(|m| m.focused().is_none()) && answers_is_first(ctx) {
                        r.request_focus();
                    }
                });
                window_for(ctx, &state)
            }));
        }
        assert_eq!(answers[2], Some(Some(UpdateAction::Install)));
    }

    /// Only the first frame focuses the widget behind (as a click would).
    fn answers_is_first(ctx: &egui::Context) -> bool {
        ctx.cumulative_pass_nr() == 0
    }

    #[test]
    fn sections_are_coloured_by_their_title() {
        let p = Palette::family(egui::Theme::Dark);
        assert_eq!(section_color(&p, "Ajouts"), p.success);
        assert_eq!(section_color(&p, "Nouveautés"), p.success);
        assert_eq!(section_color(&p, "Corrections"), p.warning);
        assert_eq!(section_color(&p, "Retiré"), p.error);
        assert_eq!(section_color(&p, "Interne"), p.cyan);
    }

    fn window_for(ctx: &egui::Context, state: &UpdateState) -> Option<Option<UpdateAction>> {
        super::window(ctx, state, "99.0.1")
    }
}
