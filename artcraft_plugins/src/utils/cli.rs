// src/utils/cli.rs
//! 设计软件 CLI 可执行文件解析与调用。

use std::path::PathBuf;
use std::process::Command;

use crate::utils::software::Software;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// 输出截断上限（字符数）。
pub const MAX_OUTPUT_CHARS: usize = 6000;

fn candidates(software: &Software) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let key = software.key;
    // 1) 显式环境变量：ARTCRAFT_CLI_DIR 或 <KEY>_CLI
    if let Ok(dir) = std::env::var("ARTCRAFT_CLI_DIR") {
        let dir = dir.trim();
        if !dir.is_empty() {
            paths.push(PathBuf::from(dir).join(software.cli));
        }
    }
    let upper = key.to_uppercase();
    if let Ok(path) = std::env::var(format!("{upper}_CLI")) {
        let path = path.trim();
        if !path.is_empty() {
            paths.push(PathBuf::from(path));
        }
    }
    // 2) 当前目录：./apps/<key>/<cli>、./designsoft/<key>/target/release/<cli>
    if let Ok(cwd) = std::env::current_dir() {
        paths.push(cwd.join("apps").join(key).join(software.cli));
        paths.push(
            cwd.join("designsoft")
                .join(key)
                .join("target")
                .join("release")
                .join(software.cli),
        );
    }
    // 3) 仓库源码目录（本地构建的 CLI）
    paths.push(
        PathBuf::from("D:/codes/github/dytescn/designsoft")
            .join(key)
            .join("target")
            .join("release")
            .join(software.cli),
    );
    paths
}

/// 找到指定软件对应的 CLI 可执行文件。
pub fn locate(software: &Software) -> Option<PathBuf> {
    candidates(software).into_iter().find(|path| path.is_file())
}

/// 运行 CLI 并返回 stdout / stderr 合并文本；失败时返回错误说明。
pub fn run(software: &Software, args: &[&str]) -> Result<String, String> {
    let exe = locate(software)
        .ok_or_else(|| format!("未找到 {} 命令行工具：{}", software.display, software.cli))?;
    let mut command = Command::new(&exe);
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command
        .output()
        .map_err(|error| format!("运行 {} 失败：{error}", exe.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let text = if stdout.trim().is_empty() {
        stderr.trim().to_string()
    } else if stderr.trim().is_empty() {
        stdout.trim().to_string()
    } else {
        format!("{}\n{}", stdout.trim(), stderr.trim())
    };
    Ok(text)
}

/// 截断过长输出，避免超出 64 KiB 响应缓冲。
pub fn clip(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (index, ch) in text.chars().enumerate() {
        if index >= max_chars {
            out.push_str("\n…（输出过长，已截断）");
            break;
        }
        out.push(ch);
    }
    out
}
