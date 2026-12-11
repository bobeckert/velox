//! Extension management (Step 3 foundation)
//!
//! CEF supports Chrome extensions via command-line flags and RequestContext.
//! This module tracks loaded extensions and provides helpers to enable them.

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Extension {
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub enabled: bool,
}

pub struct ExtensionManager {
    extensions: Vec<Extension>,
}

impl ExtensionManager {
    pub fn new() -> Self {
        Self {
            extensions: Vec::new(),
        }
    }

    /// Register an unpacked extension directory.
    /// In a full implementation this would also call into CEF's
    /// extension loading APIs or pass --load-extension=... at startup.
    pub fn load_unpacked(&mut self, path: PathBuf, name: &str) -> Result<String, String> {
        if !path.exists() {
            return Err("Extension path does not exist".into());
        }
        let id = format!("ext-{}", self.extensions.len() + 1);
        self.extensions.push(Extension {
            id: id.clone(),
            path,
            name: name.to_string(),
            enabled: true,
        });
        Ok(id)
    }

    pub fn list(&self) -> &[Extension] {
        &self.extensions
    }

    /// Command-line arguments that should be passed to CEF to enable extensions.
    pub fn cef_args(&self) -> Vec<String> {
        let mut args = vec!["--enable-extensions".to_string()];
        for ext in &self.extensions {
            if ext.enabled {
                args.push(format!("--load-extension={}", ext.path.display()));
            }
        }
        args
    }
}
