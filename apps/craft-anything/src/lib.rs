//! Android native entry point for the Craft Anything mobile build.
#![allow(unsafe_code)] // Required only for the platform-mandated android_main symbol.

#[cfg(target_os = "android")]
use craft_anything_ai::AiHub;
#[cfg(target_os = "android")]
use craft_anything_engine::{Engine, Session, Settings};
#[cfg(target_os = "android")]
use craft_anything_ui_egui::CraftApp;
#[cfg(target_os = "android")]
use std::sync::Arc;

/// Entry point called by Android's native activity integration.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    // Android's APK and executable locations are not writable app-data locations. Use the
    // private directory supplied by Android before loading settings or constructing KeyStore.
    let Some(app_data_dir) = app.internal_data_path() else {
        log::error!("Android did not provide an app-private data directory; refusing to use a relative configuration path.");
        return;
    };
    let config_dir = app_data_dir.join("craft-anything");
    if let Err(error) = std::fs::create_dir_all(&config_dir) {
        log::error!("Could not create the app-private configuration directory: {error}");
        return;
    }
    if craft_anything_engine::settings::set_config_dir_override(config_dir).is_err() {
        log::error!("Android configuration directory was already selected.");
        return;
    }

    let mut session = Session::new(Settings::load());
    let plugins = craft_anything_engine::plugins::install(&mut session);
    let mut layer_tools = craft_anything_ai::tools();
    layer_tools.extend(craft_anything_setup::tools::specs());
    let engine = Engine::shared_with(session, layer_tools, plugins);
    let hub = Arc::new(AiHub::new(engine.clone()));

    let options = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    let result = eframe::run_native(
        "GPT Anything",
        options,
        Box::new(move |cc| {
            let mut ui = CraftApp::new(engine, hub);
            CraftApp::setup_context(&cc.egui_ctx);
            ui.load_prefs(cc.storage);
            ui.install_menu_bar(&cc.egui_ctx);
            Ok(Box::new(ui))
        }),
    );
    if let Err(error) = result {
        log::error!("Android app stopped: {error}");
    }
}
