//! Managed builds leave update deployment to IT, including after loading older preferences.
use pdfcraft_ui_egui::settings::import_json;

#[test]
fn legacy_settings_cannot_enable_upstream_updates() {
    let mut app = crate::control::new_app();
    app.apply_settings(&import_json(r#"{"update_check_at_start":true}"#).0);
    let ctx = egui::Context::default();
    assert!(!app.execute(&ctx, "help.check_updates"));
    assert!(app.set_option(&ctx, "update_check_at_start", "true").is_err());
}
