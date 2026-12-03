//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::ui::patterns::form_dialogs::{AboutInfo, AboutTab, HostedAbout};

use crate::PdfCraftApp;

fn info() -> AboutInfo {
    AboutInfo::new(
        "PdfCraft",
        tl!("Based on PdfCraft by the ArtCraft team. For support and updates, contact the FM Financial IT help desk."),
        pdfcraft_engine::build_info::version(),
    )
    .built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)")
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(), crate::credits_data::credits()).tab(tab));
    }
}
