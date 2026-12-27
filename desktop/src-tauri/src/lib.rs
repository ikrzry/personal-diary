// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[derive(serde::Deserialize, serde::Serialize)]
struct DiaryEntry {
    date: String,
    body: String,
}

fn diary_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|error| error.to_string())
}

fn entry_url(date: &str) -> Result<reqwest::Url, String> {
    let mut url = reqwest::Url::parse("http://127.0.0.1:8090/api/entries")
        .map_err(|error| error.to_string())?;
    url.path_segments_mut()
        .map_err(|_| "无法构造日记接口地址".to_string())?
        .push(date);
    Ok(url)
}

#[tauri::command]
async fn load_entry(date: String) -> Result<Option<DiaryEntry>, String> {
    let response = diary_client()?
        .get(entry_url(&date)?)
        .send()
        .await
        .map_err(|error| error.to_string())?;

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }

    response
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json::<DiaryEntry>()
        .await
        .map(Some)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn save_entry(date: String, body: String) -> Result<(), String> {
    diary_client()?
        .put(entry_url(&date)?)
        .json(&serde_json::json!({ "body": body }))
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, load_entry, save_entry])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
