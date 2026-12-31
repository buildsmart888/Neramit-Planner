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

