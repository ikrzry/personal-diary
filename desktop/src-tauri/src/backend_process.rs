use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct BackendProcess {
    pub port: u16,
    pub token: String,
    child: Mutex<Child>,
}

impl BackendProcess {
    pub fn start(executable: &Path) -> Result<Self, String> {
        let directory = data_directory()?;
        fs::create_dir_all(&directory)
            .map_err(|error| format!("无法创建日记数据目录：{error}"))?;
        let token = uuid::Uuid::new_v4().to_string();

        let mut child = Command::new(executable)
            .arg("--server.port=0")
            .env("DIARY_DATA_DIR", &directory)
            .env("DIARY_SESSION_TOKEN", &token)
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| format!("无法启动日记后端 {}：{error}", executable.display()))?;

        let Some(stdout) = child.stdout.take() else {
            stop_child(&mut child);
            return Err("无法读取日记后端的启动消息".to_string());
        };

        let (ready_sender, ready_receiver) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Some(port) = line
                    .strip_prefix("DIARY_READY_PORT=")
                    .and_then(|value| value.trim().parse::<u16>().ok())
                    .filter(|port| *port != 0)
                {
                    let _ = ready_sender.send(port);
                }
            }
        });

        match ready_receiver.recv_timeout(Duration::from_secs(20)) {
            Ok(port) => Ok(Self {
                port,
                token,
                child: Mutex::new(child),
            }),
            Err(error) => {
                stop_child(&mut child);
                Err(format!("日记后端没有报告就绪：{error}"))
            }
        }
    }

    pub fn stop(&self) {
        if let Ok(mut child) = self.child.lock() {
            stop_child(&mut child);
        }
    }
}

fn data_directory() -> Result<PathBuf, String> {
    if let Some(override_dir) = env::var_os("DIARY_DATA_DIR") {
        let path = PathBuf::from(override_dir);
        if !path.is_absolute() {
            return Err("DIARY_DATA_DIR 必须是绝对路径".to_string());
        }
        return Ok(path);
    }

    let local_data = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "找不到 Windows 的 LOCALAPPDATA 目录".to_string())?;
    let diary_folder = if cfg!(debug_assertions) { "DiaryDev" } else { "Diary" };
    Ok(PathBuf::from(local_data).join("PersonalLab").join(diary_folder))
}

fn stop_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}
