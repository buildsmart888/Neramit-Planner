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
