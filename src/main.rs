//! Velox Browser
//!
//! Sequential implementation:
//! 1. Full CEF window that loads a URL
//! 2. Multi-tab foundation
//! 3. Extension loading helpers
//! 4. Basic ad-blocking layer

mod extensions;
mod privacy;
mod tabs;

use cef::{
    args::Args, browser_host_create_browser, initialize, run_message_loop, shutdown, BrowserSettings,
    CefString, Settings, WindowInfo,
};
use extensions::ExtensionManager;
use privacy::AdBlocker;
use tabs::TabManager;

// Simple client — expand with wrap_client! for real handlers
struct SimpleClient;

// For now we rely on CEF defaults. In a full impl you would use:
// wrap_client! { struct MyClient; impl Client { ... } }

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Velox starting...");

    // Step 2: Tab manager
    let tabs = TabManager::new();
    let initial_tab = tabs.create_tab("https://example.com");
    println!("Created tab {}", initial_tab);

    // Step 3: Extension manager
    let mut extensions = ExtensionManager::new();
    // Example: extensions.load_unpacked(PathBuf::from("/path/to/ext"), "My Extension")?;
    let cef_ext_args = extensions.cef_args();
    println!("Extension args prepared: {:?}", cef_ext_args);

    // Step 4: Ad blocker
    let blocker = AdBlocker::new();
    println!(
        "Ad blocker ready (blocks example ads: {})",
        blocker.should_block("https://doubleclick.net/ad")
    );

    // --- CEF initialization (Step 1) ---
    let args = Args::new();
    let main_args = args.as_main_args();

    let ret = unsafe { cef::execute_process(Some(main_args), None, std::ptr::null_mut()) };
    if ret >= 0 {
        return Ok(());
    }

    let cache_path = std::env::temp_dir().join("velox-cache");
    std::fs::create_dir_all(&cache_path)?;

    let mut settings = Settings::default();
    settings.multi_threaded_message_loop = 1;

    if unsafe { initialize(Some(main_args), Some(&mut settings), None, std::ptr::null_mut()) } != 1 {
        return Err("CEF initialize failed".into());
    }

    println!("CEF initialized. Creating browser window...");

    let window_info = WindowInfo {
        runtime_style: cef::RuntimeStyle::ALLOY,
        ..Default::default()
    }
    .set_as_popup(Default::default(), "Velox");

    let url = CefString::from("https://example.com");
    let browser_settings = BrowserSettings::default();

    let result = browser_host_create_browser(
        Some(&window_info),
        None,
        Some(&url),
        Some(&browser_settings),
        None,
        None,
    );

    if result != 1 {
        eprintln!("Warning: browser creation returned {}", result);
    }

    println!("Browser window created. Running message loop...");
    unsafe { run_message_loop() };

    println!("Shutting down...");
    unsafe { shutdown() };

    Ok(())
}
