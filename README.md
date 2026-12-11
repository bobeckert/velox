# Velox

**Fast, open-source cross-platform browser in Rust.**

Think Brave, but with a pure-Rust shell for lower overhead, full Chrome extension support, and a focus on speed and simplicity. Open source (MIT/Apache-2.0).

## Goals

- **Engine**: Chromium via [CEF](https://bitbucket.org/chromiumembedded/cef) (using the excellent [`cef` crate](https://crates.io/crates/cef) from tauri-apps). Full WebExtensions / Chrome plugin compatibility.
- **Shell**: Pure Rust UI and browser chrome (tabs, address bar, menus, settings). Minimal overhead compared to Electron or heavily modified Chromium forks.
- **Speed**: Rust performance + efficient resource management. Optional high-performance adblocker written in Rust.
- **Platforms**:
  - Desktop: Windows, macOS, Linux (full features)
  - Android & iOS: Planned (hybrid engines where required by platform policies)
- **Privacy**: Brave-inspired defaults (block trackers/ads, HTTPS upgrades) without the bloat.
- **Open source**: Fully open, contributions welcome.

## Architecture

```
┌────────────────────────────────────┐
│           Velox Shell (Rust)        │
│  Tabs • Address Bar • Menus • UI    │
│  Extension manager • Privacy layer  │
└────────────────┬───────────────────┘
                  │ CEF / Chromium
┌────────────────▼───────────────────┐
│         Chromium Engine             │
│  Rendering • JS (V8) • Extensions   │
│  Networking • Media • Web Platform  │
└──────────────────────────────────────┘
```

- **Desktop**: Full CEF embedding. Custom native UI via off-screen rendering (OSR) + Rust toolkit (future: GPUI, egui, or iced).
- **Mobile**:
  - Android: Chromium embed or system WebView (extensions limited).
  - iOS: WKWebView (Apple requires WebKit; limited extension support).
- **Extensions**: Native support through Chromium. Load from Chrome Web Store compatible packages.
- **Performance**: No Electron JS runtime for the shell. Selective process model. Efficient caching and resource limits.

## Current Status (Sequential Build)

### ✅ Step 1 — Full CEF window that loads a URL
`src/main.rs` initializes CEF, creates a native Alloy-style popup window, and loads `https://example.com`.  
Close the window to exit. Requires CEF binaries (see setup below).

### ✅ Step 2 — Multi-tab foundation
`src/tabs.rs` — `TabManager` tracks tabs (id, title, url, loading state).  
Create, update, and close tabs in memory. Ready to be wired to multiple CEF browser instances and a native UI.

### ✅ Step 3 — Extension loading and management
`src/extensions.rs` — `ExtensionManager` tracks unpacked extensions and generates the CEF command-line args (`--enable-extensions`, `--load-extension=...`).  
Drop an unpacked extension folder and call `load_unpacked`.

### ✅ Step 4 — Basic privacy layer (Rust adblocker)
`src/privacy.rs` — `AdBlocker` with a starter domain blocklist (doubleclick, googlesyndication, etc.).  
`should_block(url)` returns true for known ad/tracker domains. Hook this into a CEF `RequestHandler` to actually block requests.

## Next Steps

- Wire `TabManager` to real CEF browsers (one browser per tab or shared).
- Implement a real `Client` + `RequestHandler` so the adblocker can intercept and cancel requests.
- Add a native address bar + tab strip (winit + egui, GPUI, or iced + off-screen rendering).
- Load EasyList / EasyPrivacy into the adblocker.
- Full extension UI (enable/disable, permissions).

## Getting Started

### Prerequisites

- Rust 1.80+ (`rustup`)
- CEF binary distribution (large, ~300–500 MB)

### Setup CEF

1. Install the helper (once):
   ```bash
   cargo install cef
   ```

2. Export / download CEF binaries (example for Linux/macOS):
   ```bash
   # Adjust path as needed
   cargo run -p export-cef-dir -- --force $HOME/.local/share/cef
   # or use the download tools from cef-rs
   ```

3. Set environment variables (add to your shell profile):

   **Linux**:
   ```bash
   export CEF_PATH="$HOME/.local/share/cef"
   export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:$CEF_PATH"
   ```

   **macOS**:
   ```bash
   export CEF_PATH="$HOME/.local/share/cef"
   export DYLD_FALLBACK_LIBRARY_PATH="$DYLD_FALLBACK_LIBRARY_PATH:$CEF_PATH:$CEF_PATH/Chromium Embedded Framework.framework/Libraries"
   ```

   **Windows** (PowerShell):
   ```powershell
   $env:CEF_PATH="$env:USERPROFILE\.local\share\cef"
   $env:PATH="$env:PATH;$env:CEF_PATH"
   ```

### Build & Run

```bash
# Development
cargo build
cargo run

# Or use the bundler for a self-contained app (recommended)
cargo run --bin bundle-cef-app -- velox -o target/bundle
```

On first run with CEF properly set, it will launch a Chromium-based window.

### Next Development Steps

1. Implement proper `App` and `Client` traits for lifecycle, navigation, and events.
2. Add multi-tab support and address bar.
3. Enable and manage extensions (`--enable-extensions`, request context).
4. Build custom native chrome (tabs, toolbar) using OSR + Rust UI.
5. Add privacy features (Rust adblocker).
6. Cross-compile and test on Windows/macOS/Linux.
7. Prototype mobile backends.

## Roadmap

- [ ] Single-window browser with navigation
- [ ] Tabs + address bar
- [ ] Chrome extension loading & management
- [ ] Custom UI chrome (native Rust)
- [ ] Ad/tracker blocking
- [ ] Bookmarks, history, settings
- [ ] Android support
- [ ] iOS support (WebKit)
- [ ] Performance benchmarks vs Brave/Chrome

## Contributing

This is an early-stage open-source project. Issues, PRs, and ideas are welcome.

See the [cef-rs documentation](https://github.com/tauri-apps/cef-rs) for low-level embedding details.

## License

MIT OR Apache-2.0

---

**Velox** — Speed without compromise. Open source. Chrome extensions. Cross-platform. Built in Rust.
