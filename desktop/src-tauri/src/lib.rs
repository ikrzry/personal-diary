mod backend_process;
mod backup_files;

use backend_process::BackendProcess;
use tauri::path::BaseDirectory;
use tauri::Manager;

type Backend = Result<BackendProcess, String>;

#[derive(serde::Deserialize, serde::Serialize)]
struct DiaryEntry {
    date: String,
    body: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct DiarySummary {
    date: String,
    preview: String,
}

fn api_request(
    backend: &Backend,
    method: reqwest::Method,
    path: &str,
    date: Option<&str>,
    query: Option<&str>,
) -> Result<reqwest::RequestBuilder, String> {
    let process = backend.as_ref().map_err(|error| error.clone())?;
    let mut url = reqwest::Url::parse(&format!("http://127.0.0.1:{}{}", process.port, path))
        .map_err(|error| error.to_string())?;

    if let Some(date) = date {
        url.path_segments_mut()
            .map_err(|_| "无法构造日记接口地址".to_string())?
            .push(date);
    }
    if let Some(query) = query {
        url.query_pairs_mut().append_pair("q", query);
    }

    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|error| error.to_string())?;

    Ok(client.request(method, url).bearer_auth(&process.token))
}

#[tauri::command]
async fn load_entry(
    date: String,
    backend: tauri::State<'_, Backend>,
) -> Result<Option<DiaryEntry>, String> {
    let response = api_request(
        backend.inner(), reqwest::Method::GET, "/api/entries", Some(&date), None,
    )?
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .map_err(|error| error.to_string())?;

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }

    response.error_for_status()
        .map_err(|error| error.to_string())?
        .json::<DiaryEntry>().await
        .map(Some)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn save_entry(date: String, body: String, backend: tauri::State<'_, Backend>) -> Result<(), String> {
    api_request(
        backend.inner(), reqwest::Method::PUT, "/api/entries", Some(&date), None,
    )?
        .timeout(std::time::Duration::from_secs(5))
        .json(&serde_json::json!({ "body": body }))
        .send().await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[tauri::command]
async fn list_entries(query: String, backend: tauri::State<'_, Backend>) -> Result<Vec<DiarySummary>, String> {
    api_request(
        backend.inner(), reqwest::Method::GET, "/api/entries", None, Some(&query),
    )?
        .timeout(std::time::Duration::from_secs(5))
        .send().await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json::<Vec<DiarySummary>>().await
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn delete_entry(date: String, backend: tauri::State<'_, Backend>) -> Result<(), String> {
    api_request(
        backend.inner(), reqwest::Method::DELETE, "/api/entries", Some(&date), None,
    )?
        .timeout(std::time::Duration::from_secs(5))
        .send().await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let backend = app.path()
                .resolve("backend/DiaryBackend.exe", BaseDirectory::Resource)
                .map_err(|error| format!("无法定位日记后端：{error}"))
                .and_then(|path| BackendProcess::start(&path));
            app.manage(backend);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_entry, save_entry, list_entries, delete_entry,
            backup_files::export_backup, backup_files::restore_backup
        ])
        .build(tauri::generate_context!())
        .expect("无法构建日记桌面应用");

    app.run(|handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            let backend = handle.state::<Backend>();
            if let Ok(process) = backend.inner() {
                process.stop();
            }
        }
    });
}
