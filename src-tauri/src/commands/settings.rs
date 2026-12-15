use crate::state::AppState;
use criptor::vault::ImportStrategy;
use tauri::{Emitter, State};
use tauri_plugin_dialog::DialogExt;

// ─── User Preferences ─────────────────────────────────────────────────────────

#[tauri::command]
pub async fn get_preference(
    key: String,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    state.get_preference(&key).await
}

#[tauri::command]
pub async fn set_preference(
    key: String,
    value: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.set_preference(&key, value).await
}

// ─── Background Image ─────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_background_data_url(
    filename: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    state.get_background_data_url(&filename)
}

#[tauri::command]
pub async fn read_csv_import_file(path: String) -> Result<String, String> {
    use std::io::Read;

    let file_path = std::path::Path::new(&path);
    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext != "csv" {
        return Err("Only CSV files are allowed.".to_string());
    }

    let metadata = std::fs::metadata(file_path).map_err(|e| e.to_string())?;
    if !metadata.is_file() {
        return Err("Selected path is not a file.".to_string());
    }

    const MAX_CSV_BYTES: u64 = 5 * 1024 * 1024;
    if metadata.len() > MAX_CSV_BYTES {
        return Err("CSV file is too large.".to_string());
    }

    let mut file = std::fs::File::open(file_path).map_err(|e| e.to_string())?;
    let mut content = String::new();
    file.read_to_string(&mut content).map_err(|e| e.to_string())?;
    Ok(content)
}

#[tauri::command]
pub async fn export_secure_package(
    password: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    let Some(file_path) = app
        .dialog()
        .file()
        .set_title("Export secure package")
        .set_file_name("Cript_Export.crp.pack")
        .add_filter("Cript Secure Package", &["pack", "crp.pack"])
        .blocking_save_file()
    else {
        return Err("Export cancelled.".to_string());
    };

    let dest_path = file_path
        .into_path()
        .map_err(|e| format!("Invalid destination path: {e}"))?;
    let dest = dest_path.to_string_lossy().to_string();

    state.export_secure_package(&dest, password).await
}

#[tauri::command]
pub async fn import_vault_file(
    password: String,
    strategy: ImportStrategy,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    let Some(file_path) = app
        .dialog()
        .file()
        .set_title("Import vault")
        .add_filter("Cript Vaults", &["crp", "db", "pack", "crp.pack"])
        .blocking_pick_file()
    else {
        return Err("Import cancelled.".to_string());
    };

    let src_path = file_path
        .into_path()
        .map_err(|e| format!("Invalid source path: {e}"))?;
    let ext = src_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let src = src_path.to_string_lossy().to_string();

    if ext == "pack" || src.to_lowercase().ends_with(".crp.pack") {
        let _ = app.emit(
            "cript://audit",
            serde_json::json!({
                "action": "custom",
                "category": "IPC",
                "msg": "Importing encrypted .crp.pack package..."
            }),
        );

        match state
            .import_secure_package(&src, password, strategy)
            .await
        {
            Ok(()) => {
                let _ = app.emit(
                    "cript://audit",
                    serde_json::json!({
                        "action": "custom",
                        "category": "SUCCESS",
                        "msg": "Secure package imported successfully."
                    }),
                );
                return Ok(());
            }
            Err(e) => {
                let msg = if e.contains("Incorrect password")
                    || e.contains("CryptoError")
                    || e.contains("DecodeError")
                {
                    "Import failed: invalid password or corrupted package.".to_string()
                } else if e.contains("SerializationError") || e.contains("format") {
                    "Import failed: package structure is invalid or corrupted.".to_string()
                } else {
                    "Import failed: unexpected error reading the package.".to_string()
                };
                let _ = app.emit(
                    "cript://audit",
                    serde_json::json!({
                        "action": "custom",
                        "category": "ERROR",
                        "msg": msg
                    }),
                );
                return Err(e);
            }
        }
    }

    if ext == "crp" || ext == "db" {
        let _ = app.emit(
            "cript://audit",
            serde_json::json!({
                "action": "custom",
                "category": "IPC",
                "msg": "Preparing to import .crp database..."
            }),
        );

        match state.prepare_import_db(&src).await {
            Ok(()) => {
                let _ = app.emit(
                    "cript://audit",
                    serde_json::json!({
                        "action": "custom",
                        "category": "SUCCESS",
                        "msg": "Database replaced. Restarting vault..."
                    }),
                );
                app.restart();
            }
            Err(e) => {
                let msg = if e.contains("does not exist") || e.contains("not found") {
                    "Import failed: source file not found.".to_string()
                } else if e.contains("same file") {
                    "Import rejected: cannot replace the active vault with itself.".to_string()
                } else {
                    "Import failed: could not replace the database file.".to_string()
                };
                let _ = app.emit(
                    "cript://audit",
                    serde_json::json!({
                        "action": "custom",
                        "category": "ERROR",
                        "msg": msg
                    }),
                );
                return Err(e);
            }
        }
    }

    let _ = app.emit(
        "cript://audit",
        serde_json::json!({
            "action": "custom",
            "category": "ERROR",
            "msg": "Import rejected: unsupported file type."
        }),
    );
    Err("Invalid file type. Expected a .crp.pack, .crp or .db file.".to_string())
}

#[derive(serde::Serialize)]
pub struct AppInfo {
    pub app_version: String,
    pub core_version: String,
}

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        core_version: criptor::VERSION.to_string(),
    }
}

#[tauri::command]
pub fn get_os_username() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "guest".to_string())
}
