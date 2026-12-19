// src/utils/chat.rs
//! chat_plugins 阶段意图路由：识别用户提到的设计软件，调用其 CLI 接口返回结果。
//!
//! 支持的操作：
//! - 「DeckCraft 有哪些命令 / 命令列表 / 帮助」→ `<cli> commands`（PDFCraft 为 `tools`）；
//! - 「查看 <文件> 信息 / 文件信息」→ `<cli> info <file>`（EffectCraft 等）；
//! - 其它提到某软件的消息 → 返回该软件 CLI 的能力概览（命令数量、可用子命令）。

use std::path::Path;

use crate::utils::cli;
use crate::utils::software::{self, Software};

fn is_list_intent(lower: &str) -> bool {
    [
        "哪些命令",
        "命令列表",
        "所有命令",
        "有什么命令",
        "能做什么",
        "能干什么",
        "命令",
        "commands",
        "帮助",
        "help",
        "能力",
        "支持什么",
    ]
    .iter()
    .any(|word| lower.contains(word))
}

fn is_info_intent(lower: &str) -> bool {
    ["信息", "info", "概况", "摘要", "结构", "查看"]
        .iter()
        .any(|w| lower.contains(w))
}

/// 从文本中提取一个存在的本地文件路径（支持带引号 / 空格路径）。
fn extract_path(text: &str) -> Option<String> {
    const DELIMITERS: &str = "\"'“”‘’，。；;：:（()【】[]<>";

    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for ch in text.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => current.push(ch),
            None if ch == '"' || ch == '“' || ch == '‘' || ch == '\'' => {
                quote = Some(ch);
            }
            None if ch.is_whitespace() || DELIMITERS.contains(ch) => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            None => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens.into_iter().find(|token| Path::new(token).is_file())
}

fn commands_summary(software: &Software, output: &str) -> String {
    let lines: Vec<&str> = output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let total = lines.len();
    let preview: Vec<&str> = lines.iter().take(40).copied().collect();
    let mut text = format!(
        "{} 命令列表（{} {}，共 {} 行）：\n{}",
        software.display,
        software.cli,
        software.list_args.join(" "),
        total,
        preview.join("\n")
    );
    if total > preview.len() {
        text.push_str(&format!(
            "\n……还有 {} 行未显示，可用 CLI 查看完整列表。",
            total - preview.len()
        ));
    }
    cli::clip(&text, cli::MAX_OUTPUT_CHARS)
}

fn info_summary(software: &Software, path: &str, output: &str) -> String {
    format!(
        "{} 文件信息（`{} {} {}`）：\n{}",
        software.display,
        software.cli,
        software.info_args.join(" "),
        path,
        cli::clip(output, cli::MAX_OUTPUT_CHARS)
    )
}

fn capability_text(software: &Software) -> String {
    let exe = cli::locate(software)
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| format!("未找到（{}）", software.cli));
    format!(
        "已识别为 {}（{}）。\n- CLI：{}\n- 常用子命令：{}（列出命令）、info（查看文件信息）、run（执行命令）\n- 示例：`{} 有哪些命令`、`查看 <文件> 信息`",
        software.display,
        software.key,
        exe,
        software.list_args.join(" "),
        software.cli
    )
}

/// 主逻辑：识别软件并执行对应 CLI；无法处理时返回 None（由调用方跳过）。
pub fn build_content(input: &str) -> Option<String> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    let software = software::detect(text)?;
    let lower = text.to_lowercase();

    if is_info_intent(&lower) {
        if let Some(path) = extract_path(text) {
            if software.info_args.is_empty() {
                return Some(format!(
                    "{} 暂不支持 info 子命令，可用「{} 有哪些命令」查看可用命令。",
                    software.display, software.display
                ));
            }
            let mut args: Vec<&str> = software.info_args.to_vec();
            args.push(&path);
            return Some(match cli::run(software, &args) {
                Ok(output) => info_summary(software, &path, &output),
                Err(error) => format!("调用 {} 失败：{error}", software.display),
            });
        }
    }

    if is_list_intent(&lower) {
        return Some(match cli::run(software, software.list_args) {
            Ok(output) => commands_summary(software, &output),
            Err(error) => format!("调用 {} 失败：{error}", software.display),
        });
    }

    Some(capability_text(software))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_quoted_and_plain_paths() {
        assert!(extract_path("没有路径").is_none());
        // 不存在的路径不应被识别
        assert!(extract_path("查看 Z:/definitely/missing.deckcraft 的信息").is_none());
    }

    #[test]
    fn unrelated_input_is_ignored() {
        assert!(build_content("你好").is_none());
        assert!(build_content("").is_none());
    }
}
