//! WebAssembly (browser) I/O helpers: File Picker, Blob Download, and LocalStorage persistence.

use std::sync::{Mutex, OnceLock};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// What an asynchronous browser file pick should do once the user selects a file.
#[derive(Clone, Debug)]
pub enum PickKind {
    OpenProject,
    ImportBoq,
    InsertProject,
    ShareResources,
    CompareProject,
    FieldImport,
    PortfolioAdd,
    CompanyLogo,
}

/// Completed file upload waiting to be consumed on the next egui frame.
pub struct PickedFile {
    pub kind: PickKind,
    pub name: String,
    pub bytes: Vec<u8>,
}

static PENDING_FILES: OnceLock<Mutex<Vec<PickedFile>>> = OnceLock::new();

fn queue() -> &'static Mutex<Vec<PickedFile>> {
    PENDING_FILES.get_or_init(|| Mutex::new(Vec::new()))
}

/// Push a completed file upload into the queue to be consumed on the next egui frame.
pub fn push_picked_file(file: PickedFile) {
    let mut guard = queue().lock().unwrap_or_else(|e| e.into_inner());
    guard.push(file);
}

/// Drain all files picked by the user since the previous frame.
pub fn take_picked_files() -> Vec<PickedFile> {
    let mut guard = queue().lock().unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *guard)
}

/// Open a hidden `<input type="file">` picker in the browser.
pub fn pick_file(accept: &str, multiple: bool, kind: PickKind) {
    let Some(window) = web_sys::window() else { return };
    let Some(document) = window.document() else { return };
    let Ok(el) = document.create_element("input") else { return };
    let Ok(input) = el.dyn_into::<web_sys::HtmlInputElement>() else { return };
    input.set_type("file");
    input.set_accept(accept);
    if multiple {
        input.set_multiple(true);
    }

    let input_clone = input.clone();
    let onchange = Closure::wrap(Box::new(move || {
        let Some(files) = input_clone.files() else { return };
        let count = files.length();
        for idx in 0..count {
            let Some(file) = files.get(idx) else { continue };
            let name = file.name();
            let kind_clone = kind.clone();
            let Ok(reader) = web_sys::FileReader::new() else { continue };
            let reader_clone = reader.clone();
            let onload = Closure::wrap(Box::new(move || {
                if let Ok(result) = reader_clone.result() {
                    let array = js_sys::Uint8Array::new(&result);
                    let bytes = array.to_vec();
                    let mut guard = queue().lock().unwrap_or_else(|e| e.into_inner());
                    guard.push(PickedFile {
                        kind: kind_clone.clone(),
                        name: name.clone(),
                        bytes,
                    });
                }
            }) as Box<dyn FnMut()>);
            reader.set_onload(Some(onload.as_ref().unchecked_ref()));
            onload.forget();
            let _ = reader.read_as_array_buffer(&file);
        }
    }) as Box<dyn FnMut()>);

    input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
    onchange.forget();
    input.click();
}

/// Trigger a browser file download for raw bytes with the given filename and MIME type.
pub fn download_bytes(filename: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
    let window = web_sys::window().ok_or("No browser window")?;
    let document = window.document().ok_or("No browser document")?;

    let u8_array = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&u8_array.buffer());

    let props = web_sys::BlobPropertyBag::new();
    props.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &props)
        .map_err(|_| "Failed to create Blob".to_string())?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Failed to create object URL".to_string())?;

    let el = document
        .create_element("a")
        .map_err(|_| "Failed to create anchor element".to_string())?;
    let anchor: web_sys::HtmlAnchorElement = el
        .dyn_into()
        .map_err(|_| "Failed to cast anchor element".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();

    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(())
}

/// Read a string value from `window.localStorage`.
pub fn storage_get(key: &str) -> Option<String> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    storage.get_item(key).ok()?
}

/// Write a string value into `window.localStorage`.
pub fn storage_set(key: &str, value: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("No browser window")?;
    let storage = window
        .local_storage()
        .map_err(|_| "localStorage unavailable")?
        .ok_or("localStorage unavailable")?;
    storage
        .set_item(key, value)
        .map_err(|_| "localStorage quota exceeded or blocked".to_string())
}

/// Remove a key from `window.localStorage`.
pub fn storage_remove(key: &str) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.remove_item(key);
        }
    }
}

// =============================================================================
// Phase 3: IndexedDB Multi-Project & Custom Template Storage (Browser DB)
// =============================================================================

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct BrowserProjectMeta {
    pub id: String,
    pub name: String,
    /// `"project"` or `"template"`
    pub kind: String,
    pub updated_at: String,
    pub tasks_count: usize,
    pub size_kb: usize,
}

#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = neramitIdbList)]
    fn js_idb_list() -> js_sys::Promise;

    #[wasm_bindgen(js_name = neramitIdbSave)]
    fn js_idb_save(id: &str, name: &str, kind: &str, tasks_count: u32, json_str: &str) -> js_sys::Promise;

    #[wasm_bindgen(js_name = neramitIdbLoad)]
    fn js_idb_load(id: &str) -> js_sys::Promise;

    #[wasm_bindgen(js_name = neramitIdbDelete)]
    fn js_idb_delete(id: &str) -> js_sys::Promise;
}

static IDB_CACHE: OnceLock<Mutex<Vec<BrowserProjectMeta>>> = OnceLock::new();
static IDB_INIT_DONE: OnceLock<Mutex<bool>> = OnceLock::new();
/// Pending loaded projects from IndexedDB: `(name, is_template, json_str)`
static IDB_LOADED: OnceLock<Mutex<Vec<(String, bool, String)>>> = OnceLock::new();

fn idb_cache() -> &'static Mutex<Vec<BrowserProjectMeta>> {
    IDB_CACHE.get_or_init(|| Mutex::new(Vec::new()))
}

fn idb_loaded_queue() -> &'static Mutex<Vec<(String, bool, String)>> {
    IDB_LOADED.get_or_init(|| Mutex::new(Vec::new()))
}

/// Ensure the initial IndexedDB project list fetch is kicked off once.
pub fn idb_ensure_loaded() {
    let flag = IDB_INIT_DONE.get_or_init(|| Mutex::new(false));
    let mut guard = flag.lock().unwrap_or_else(|e| e.into_inner());
    if !*guard {
        *guard = true;
        idb_refresh_list();
    }
}

/// Asynchronously refresh the cached list of saved browser projects & custom templates.
pub fn idb_refresh_list() {
    wasm_bindgen_futures::spawn_local(async {
        if let Ok(val) = wasm_bindgen_futures::JsFuture::from(js_idb_list()).await {
            if let Some(s) = val.as_string() {
                if let Ok(items) = serde_json::from_str::<Vec<BrowserProjectMeta>>(&s) {
                    let mut guard = idb_cache().lock().unwrap_or_else(|e| e.into_inner());
                    *guard = items;
                }
            }
        }
    });
}

/// Return the currently cached list of browser-saved projects and templates.
pub fn idb_cached_list() -> Vec<BrowserProjectMeta> {
    idb_ensure_loaded();
    idb_cache().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Save a project or custom template JSON string into IndexedDB and refresh the cached list.
pub fn idb_save(id: String, name: String, kind: &'static str, tasks_count: usize, json: String) {
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(js_idb_save(&id, &name, kind, tasks_count as u32, &json)).await;
        idb_refresh_list();
    });
}

/// Request loading a project or template from IndexedDB by its ID.
pub fn idb_request_load(id: String, name: String, is_template: bool) {
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(val) = wasm_bindgen_futures::JsFuture::from(js_idb_load(&id)).await {
            if let Some(json) = val.as_string() {
                if !json.is_empty() {
                    let mut guard = idb_loaded_queue().lock().unwrap_or_else(|e| e.into_inner());
                    guard.push((name, is_template, json));
                }
            }
        }
    });
}

/// Delete a saved project or template from IndexedDB and refresh the cached list.
pub fn idb_delete(id: String) {
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(js_idb_delete(&id)).await;
        idb_refresh_list();
    });
}

/// Drain any projects loaded asynchronously from IndexedDB since the previous frame.
pub fn take_loaded_idb_projects() -> Vec<(String, bool, String)> {
    let mut guard = idb_loaded_queue().lock().unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *guard)
}

// =============================================================================
// Phase 7: Zero-Backend Shareable URL Link (#share=<deflate+base64url>)
// =============================================================================

#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = neramitCopyShareUrl)]
    fn js_copy_share_url(payload: &str) -> String;

    #[wasm_bindgen(js_name = neramitTakeShareHash)]
    fn js_take_share_hash() -> String;
}

static SHARE_HASH_CHECKED: OnceLock<Mutex<bool>> = OnceLock::new();

fn b64url_encode(bytes: &[u8]) -> String {
    const LUT: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((bytes.len() * 4) / 3 + 4);
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | (bytes[i + 2] as u32);
        out.push(LUT[((n >> 18) & 63) as usize] as char);
        out.push(LUT[((n >> 12) & 63) as usize] as char);
        out.push(LUT[((n >> 6) & 63) as usize] as char);
        out.push(LUT[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = bytes.len() - i;
    if rem == 1 {
        let n = (bytes[i] as u32) << 16;
        out.push(LUT[((n >> 18) & 63) as usize] as char);
        out.push(LUT[((n >> 12) & 63) as usize] as char);
    } else if rem == 2 {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8);
        out.push(LUT[((n >> 18) & 63) as usize] as char);
        out.push(LUT[((n >> 12) & 63) as usize] as char);
        out.push(LUT[((n >> 6) & 63) as usize] as char);
    }
    out
}

fn b64url_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut vals = Vec::with_capacity(s.len());
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'=' | b' ' | b'\n' | b'\r' => continue,
            _ => return Err("Invalid character in share link".into()),
        };
        vals.push(v);
    }
    let mut out = Vec::with_capacity((vals.len() * 3) / 4);
    let mut i = 0;
    while i + 4 <= vals.len() {
        let n = ((vals[i] as u32) << 18) | ((vals[i + 1] as u32) << 12) | ((vals[i + 2] as u32) << 6) | (vals[i + 3] as u32);
        out.push(((n >> 16) & 0xFF) as u8);
        out.push(((n >> 8) & 0xFF) as u8);
        out.push((n & 0xFF) as u8);
        i += 4;
    }
    let rem = vals.len() - i;
    if rem == 2 {
        let n = ((vals[i] as u32) << 18) | ((vals[i + 1] as u32) << 12);
        out.push(((n >> 16) & 0xFF) as u8);
    } else if rem == 3 {
        let n = ((vals[i] as u32) << 18) | ((vals[i + 1] as u32) << 12) | ((vals[i + 2] as u32) << 6);
        out.push(((n >> 16) & 0xFF) as u8);
        out.push(((n >> 8) & 0xFF) as u8);
    }
    Ok(out)
}

/// Compress a Project into a compact URL hash payload and copy the full shareable URL to clipboard.
pub fn copy_project_share_link(doc: &crate::model::Project) -> Result<usize, String> {
    let mut slim = doc.clone();
    // Strip large embedded logo data URL if present to keep share URL compact
    if slim.company_logo_data_url.len() > 2048 {
        slim.company_logo_data_url.clear();
    }
    let json = serde_json::to_vec(&slim).map_err(|e| e.to_string())?;
    let compressed = miniz_oxide::deflate::compress_to_vec(&json, 7);
    let encoded = b64url_encode(&compressed);
    if encoded.len() > 140_000 {
        return Err("Project is too large for a URL link (>140 KB compressed). Please share as .npp or Mobile Snapshot (.html).".into());
    }
    let url = js_copy_share_url(&encoded);
    Ok(url.len())
}

/// Check once on startup whether the browser URL contains a `#share=...` project payload.
pub fn take_startup_shared_project() -> Option<Result<crate::model::Project, String>> {
    let flag = SHARE_HASH_CHECKED.get_or_init(|| Mutex::new(false));
    let mut guard = flag.lock().unwrap_or_else(|e| e.into_inner());
    if *guard {
        return None;
    }
    *guard = true;
    let payload = js_take_share_hash();
    if payload.is_empty() {
        return None;
    }
    let res = b64url_decode(&payload)
        .and_then(|comp| miniz_oxide::inflate::decompress_to_vec(&comp).map_err(|e| format!("Decompress failed: {e:?}")))
        .and_then(|raw| serde_json::from_slice::<crate::model::Project>(&raw).map_err(|e| format!("Parse shared project failed: {e}")));
    Some(res)
}

