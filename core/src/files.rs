//! The WA install's files as the engine reads them: by path relative to the WA folder (any
//! case, either slash). The page hands them in (`add`, from the folder the user picked);
//! natively a file not handed in is read from the install on disk (env WA_ROOT, else the GOG
//! default). A file asked for and not found is remembered (`missing`), so the page can fetch it
//! and start again.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

struct Files {
    by_path: BTreeMap<String, Arc<Vec<u8>>>,
    missing: Vec<String>,
}

static FILES: Mutex<Files> = Mutex::new(Files { by_path: BTreeMap::new(), missing: Vec::new() });

/// A path as the table keys it: lower case, backslashes, no leading separator
pub fn key(path: &str) -> String {
    path.replace('/', "\\").trim_start_matches('\\').to_ascii_lowercase()
}

/// The WA folder on disk (native only)
pub fn root() -> String {
    std::env::var("WA_ROOT").unwrap_or_else(|_| r"C:\GOG Games\Worms Armageddon".to_string())
}

/// A file handed in by the page
pub fn add(path: &str, data: Vec<u8>) {
    let mut f = FILES.lock().unwrap();
    let k = key(path);
    f.missing.retain(|m| *m != k);
    f.by_path.insert(k, Arc::new(data));
}

/// A file's bytes (relative to the WA folder)
pub fn read(path: &str) -> Option<Arc<Vec<u8>>> {
    let k = key(path);
    let mut f = FILES.lock().unwrap();
    if let Some(d) = f.by_path.get(&k) {
        return Some(d.clone());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let p = std::path::Path::new(&root()).join(k.replace('\\', "/"));
        if let Ok(d) = std::fs::read(p) {
            let d = Arc::new(d);
            f.by_path.insert(k, d.clone());
            return Some(d);
        }
    }
    if !f.missing.contains(&k) {
        f.missing.push(k);
    }
    None
}

/// The files asked for and not found, in order
pub fn missing() -> Vec<String> {
    FILES.lock().unwrap().missing.clone()
}

/// Forget the misses (before a new attempt)
pub fn clear_missing() {
    FILES.lock().unwrap().missing.clear();
}
