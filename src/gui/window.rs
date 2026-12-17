//! The window of the Unicorns apps (`unicorns-ui`): no system frame on
//! Windows and Linux, the gradient title bar drawing the window's buttons
//! (macOS keeps its own, over the bar), the edges resizing it by hand.

use egui::{Frame, Panel, RichText, TextureHandle};
use unicorns_ui::{Palette, TitleBar, WindowLabels};

/// Height of the title bar, in points.
pub const TITLE_BAR_HEIGHT: f32 = 36.0;

const ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

/// The window's buttons' tooltips.
const LABELS: WindowLabels = WindowLabels {
    close: "Fermer",
    maximize: "Agrandir",
    restore: "Restaurer",
    minimize: "Réduire",
};

/// `viewport` without the system's frame: the title bar is drawn by the
/// app (macOS keeps its buttons, the content under its transparent bar).
pub fn frameless(viewport: egui::ViewportBuilder) -> egui::ViewportBuilder {
    if cfg!(target_os = "macos") {
        viewport
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
    } else {
        viewport.with_decorations(false)
    }
}

/// The app's icon as a texture, for the title bar.
pub fn icon_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let icon = eframe::icon_data::from_png_bytes(ICON_PNG)
        .inspect_err(|e| tracing::warn!("title bar icon: {e}"))
        .ok()?;
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [icon.width as usize, icon.height as usize],
        &icon.rgba,
    );
    Some(ctx.load_texture("app icon", image, egui::TextureOptions::LINEAR))
}

/// The title bar across the window's top: the icon, the app's name, the
/// window's buttons; its empty space moves the window.
pub fn title_bar(ui: &mut egui::Ui, icon: Option<&TextureHandle>) {
    let palette = Palette::of(ui);
    Panel::top("title_bar")
        .exact_size(TITLE_BAR_HEIGHT)
        .frame(Frame::NONE)
        .show_separator_line(false)
        .resizable(false)
        .show(ui, |ui| {
            TitleBar::new(&palette)
                .icon(icon)
                .height(TITLE_BAR_HEIGHT)
                .labels(LABELS)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("storingUnicorns")
                            .strong()
                            .color(palette.chrome_text),
                    );
                });
        });
}
