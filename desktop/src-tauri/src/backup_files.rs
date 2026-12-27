use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::{api_request, Backend};

async fn choose_file(app: AppHandle, save: bool) -> Result<Option<PathBuf>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = app.dialog().file().add_filter("日记备份 JSON", &["json"]);
        let selected = if save {
            dialog.set_file_name("diary-backup.json").blocking_save_file()
        } else {
            dialog.blocking_pick_file()
        };

        selected
            .map(|path| path.into_path().map_err(|error| error.to_string()))
            .transpose()
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn export_backup(app: AppHandle, backend: tauri::State<'_, Backend>) -> Result<bool, String> {
    let Some(path) = choose_file(app, true).await? else {
        return Ok(false);
    };

    let response = api_request(backend.inner(), reqwest::Method::GET, "/api/backup", None, None)?
        .timeout(Duration::from_secs(120))
        .send().await
        .map_err(|error| format!("无法连接日记后端：{error}"))?
        .error_for_status()
        .map_err(|error| format!("无法导出备份：{error}"))?;
    let bytes = response.bytes().await.map_err(|error| error.to_string())?;

    tauri::async_runtime::spawn_blocking(move || {
        let parent = path.parent().ok_or_else(|| "无法定位备份文件的目录".to_string())?;
        let mut temp = tempfile::NamedTempFile::new_in(parent)
            .map_err(|error| format!("无法创建备份临时文件：{error}"))?;
        temp.write_all(&bytes)
            .map_err(|error| format!("无法写入备份：{error}"))?;
        temp.as_file().sync_all()
            .map_err(|error| format!("无法完成备份写入：{error}"))?;
        temp.persist_noclobber(&path).map_err(|error| {
            if error.error.kind() == std::io::ErrorKind::AlreadyExists {
                "同名备份已存在，请换一个文件名".to_string()
            } else {
                format!("无法保存备份：{error}")
            }
        })?;
        Ok::<_, String>(())
    })
    .await
    .map_err(|error| error.to_string())??;

    Ok(true)
}

#[derive(serde::Deserialize)]
struct RestoreResult {
    imported: usize,
}

#[tauri::command]
pub async fn restore_backup(app: AppHandle, backend: tauri::State<'_, Backend>) -> Result<Option<usize>, String> {
    let Some(path) = choose_file(app, false).await? else {
        return Ok(None);
    };
    let bytes = tauri::async_runtime::spawn_blocking(move || fs::read(path))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| format!("无法读取备份文件：{error}"))?;

    serde_json::from_slice::<serde::de::IgnoredAny>(&bytes)
        .map_err(|_| "备份文件不是完整有效的 JSON".to_string())?;

    let response = api_request(
        backend.inner(), reqwest::Method::POST, "/api/backup/restore", None, None,
    )?
        .timeout(Duration::from_secs(120))
    .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(bytes)
        .send().await
        .map_err(|error| format!("未收到恢复确认。请重新打开窗口核对日记列表：{error}"))?;

    match response.status() {
        reqwest::StatusCode::BAD_REQUEST => {
            return Err("备份格式无效、版本不支持或含重复日期。".to_string());
        }
        reqwest::StatusCode::CONFLICT => {
            return Err("当前日记库已有记录。恢复只接受空库。".to_string());
        }
        _ => {}
    }

    let result = response.error_for_status()
        .map_err(|error| format!("恢复失败：{error}"))?
        .json::<RestoreResult>().await
        .map_err(|error| format!("无法读取恢复结果。请重新打开窗口核对日记列表：{error}"))?;

    Ok(Some(result.imported))
}
