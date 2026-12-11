//! Browser tab management (Step 2 foundation)
//!
//! Simple in-memory tab list. Will be wired to multiple CEF browsers
//! and a native UI later.

use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct Tab {
    pub id: u32,
    pub title: String,
    pub url: String,
    pub loading: bool,
}

pub struct TabManager {
    tabs: Arc<Mutex<Vec<Tab>>>,
    next_id: Arc<Mutex<u32>>,
    active: Arc<Mutex<Option<u32>>>,
}

impl TabManager {
    pub fn new() -> Self {
        Self {
            tabs: Arc::new(Mutex::new(Vec::new())),
            next_id: Arc::new(Mutex::new(1)),
            active: Arc::new(Mutex::new(None)),
        }
    }

    pub fn create_tab(&self, url: &str) -> u32 {
        let mut id = self.next_id.lock().unwrap();
        let tab_id = *id;
        *id += 1;

        let tab = Tab {
            id: tab_id,
            title: "New Tab".to_string(),
            url: url.to_string(),
            loading: true,
        };

        self.tabs.lock().unwrap().push(tab);
        *self.active.lock().unwrap() = Some(tab_id);
        tab_id
    }

    pub fn set_url(&self, id: u32, url: &str) {
        if let Some(tab) = self.tabs.lock().unwrap().iter_mut().find(|t| t.id == id) {
            tab.url = url.to_string();
            tab.loading = true;
        }
    }

    pub fn set_title(&self, id: u32, title: &str) {
        if let Some(tab) = self.tabs.lock().unwrap().iter_mut().find(|t| t.id == id) {
            tab.title = title.to_string();
        }
    }

    pub fn close_tab(&self, id: u32) {
        self.tabs.lock().unwrap().retain(|t| t.id != id);
        if *self.active.lock().unwrap() == Some(id) {
            *self.active.lock().unwrap() = self.tabs.lock().unwrap().last().map(|t| t.id);
        }
    }

    pub fn list(&self) -> Vec<Tab> {
        self.tabs.lock().unwrap().clone()
    }

    pub fn active_id(&self) -> Option<u32> {
        *self.active.lock().unwrap()
    }
}
