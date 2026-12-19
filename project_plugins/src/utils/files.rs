// src/utils/files.rs
//! workspace 设计文件查询与对话反馈文本。
//!
//! 通过 workspace_lib 的 `post_design_file_list` / `post_design_type_list`
//! 读取 `design_files` / `design_types`，不直接访问数据库。

use serde_json::{json, Value};

use crate::utils::libary;

/// 从「开始编辑 <文件> 文件了。」中提取文件名。
pub fn extract_edit_name(input: &str) -> Option<String> {
    let text = input.trim();
    let rest = text.strip_prefix("开始编辑")?.trim();
    if rest.is_empty() {
        return None;
    }
    for suffix in ["文件了。", "文件了", "文件。", "文件"] {
        if let Some(name) = rest.strip_suffix(suffix) {
            let name = name.trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    Some(rest.to_string())
}

/// 是否为「查看设计文件列表」类明确意图。
pub fn is_list_intent(input: &str) -> bool {
    let text = input.trim();
    [
        "设计文件列表",
        "项目设计文件",
        "项目文件",
        "查看设计文件",
        "有哪些设计文件",
    ]
    .iter()
    .any(|keyword| text.contains(keyword))
}

/// 是否为「当前打开的这个文件 / 这个文件」类上下文指代。
pub fn is_current_file_intent(input: &str) -> bool {
    let text = input.trim();
    [
        "当前打开的这个文件",
        "当前打开的文件",
        "当前打开这个文件",
        "当前的这个文件",
        "当前文件",
        "这个文件",
        "该文件",
        "这个设计文件",
        "当前设计文件",
    ]
    .iter()
    .any(|keyword| text.contains(keyword))
}

pub fn fetch_design_files() -> Vec<Value> {
    match libary::call(
        "workspace_lib",
        "post_design_file_list",
        json!({ "limit": 500 }),
    ) {
        Ok(data) => data
            .get("list")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

pub fn type_name_map() -> Vec<(String, String)> {
    let mut map = Vec::new();
    if let Ok(data) = libary::call(
        "workspace_lib",
        "post_design_type_list",
        json!({ "limit": 200 }),
    ) {
        if let Some(list) = data.get("list").and_then(Value::as_array) {
            for item in list {
                let uuid = item
                    .get("uuid")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let name = item
                    .get("type_name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if !uuid.is_empty() {
                    map.push((uuid, name));
                }
            }
        }
    }
    map
}

/// 按对话 uuid（= 设计文件 fuid）找当前对话关联的设计文件。
pub fn find_current_file<'a>(files: &'a [Value], dialogue_uuid: Option<&str>) -> Option<&'a Value> {
    let uuid = dialogue_uuid.map(str::trim).filter(|s| !s.is_empty())?;
    files.iter().find(|file| {
        let fuid = file
            .get("fuid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let file_uuid = file
            .get("uuid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        fuid.eq_ignore_ascii_case(uuid) || file_uuid.eq_ignore_ascii_case(uuid)
    })
}

pub fn find_design_file<'a>(
    files: &'a [Value],
    input: &str,
    edit_name: Option<&str>,
) -> Option<&'a Value> {
    // 1) 输入文本中包含完整文件名（最长匹配优先）
    let mut best: Option<(&Value, usize)> = None;
    for file in files {
        let name = file.get("name").and_then(Value::as_str).unwrap_or("");
        if name.is_empty() {
            continue;
        }
        if input.contains(name) && best.map(|(_, len)| name.len() > len).unwrap_or(true) {
            best = Some((file, name.len()));
        }
    }
    if let Some((file, _)) = best {
        return Some(file);
    }
    // 2) 按「开始编辑 <name> 文件了。」提取的名字精确/模糊匹配
    let name = edit_name?;
    let lower = name.to_ascii_lowercase();
    files
        .iter()
        .find(|file| {
            file.get("name")
                .and_then(Value::as_str)
                .map(|value| value.eq_ignore_ascii_case(&name))
                .unwrap_or(false)
        })
        .or_else(|| {
            files.iter().find(|file| {
                file.get("name")
                    .and_then(Value::as_str)
                    .map(|value| value.to_ascii_lowercase().contains(&lower))
                    .unwrap_or(false)
            })
        })
}

pub fn file_name(file: &Value) -> &str {
    file.get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .unwrap_or("未命名文件")
}

pub fn file_fuid(file: &Value) -> &str {
    file.get("fuid")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .unwrap_or("")
}

pub fn file_version(file: &Value) -> &str {
    file.get("latest_version_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .unwrap_or("暂无版本")
}

pub fn file_type_name(file: &Value, types: &[(String, String)]) -> String {
    let type_uid = file
        .get("type_uid")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if type_uid.is_empty() {
        return String::new();
    }
    types
        .iter()
        .find(|(uuid, _)| uuid.eq_ignore_ascii_case(type_uid))
        .map(|(_, name)| name.clone())
        .unwrap_or_default()
}

/// 生成设计文件详情反馈（「开始编辑」类消息）。
pub fn edit_file_feedback(file: &Value, types: &[(String, String)]) -> String {
    let name = file_name(file);
    let type_name = file_type_name(file, types);
    let version = file_version(file);
    let fuid = file_fuid(file);
    let fuid = if fuid.is_empty() { "未归档" } else { fuid };
    let description = file
        .get("description")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty());

    let mut lines = vec![
        format!("已定位 workspace 设计文件：{name}"),
        format!(
            "- 类型：{}",
            if type_name.is_empty() {
                "未知"
            } else {
                type_name.as_str()
            }
        ),
        format!("- 最新版本：{version}"),
        format!("- 文件存储编号（fuid）：{fuid}"),
    ];
    if let Some(desc) = description {
        lines.push(format!("- 说明：{desc}"));
    }
    lines.push(String::new());
    lines.push(
        "对应设计软件已打开，当前对话已与该文件一对一关联。请告诉我要对该文件做什么（例如：修改文字/版式、替换图片、调整颜色、导出预览等）。"
            .to_string(),
    );
    lines.join("\n")
}

/// 当前对话关联文件的上下文反馈（「只是当前打开的这个文件」类消息）。
pub fn current_file_feedback(file: &Value, types: &[(String, String)]) -> String {
    let name = file_name(file);
    let type_name = file_type_name(file, types);
    let version = file_version(file);
    let fuid = file_fuid(file);
    let fuid = if fuid.is_empty() { "未归档" } else { fuid };

    let lines = vec![
        format!("当前对话关联的就是这个设计文件：{name}"),
        format!(
            "- 类型：{}",
            if type_name.is_empty() {
                "未知"
            } else {
                type_name.as_str()
            }
        ),
        format!("- 最新版本：{version}"),
        format!("- 文件存储编号（fuid）：{fuid}"),
        String::new(),
        "后续指令默认只针对这个文件（例如：将文件中的图片，作为素材，放到素材库中）。".to_string(),
    ];
    lines.join("\n")
}

pub fn list_design_files_feedback(files: &[Value], types: &[(String, String)]) -> String {
    if files.is_empty() {
        return "当前 workspace 中还没有设计文件。可以在项目中通过「添加文件」导入设计文件。"
            .to_string();
    }
    let total = files.len().min(30);
    let mut lines = vec![format!("当前 workspace 共有 {} 个设计文件：", files.len())];
    for file in files.iter().take(total) {
        let name = file_name(file);
        let type_name = file_type_name(file, types);
        let version = file_version(file);
        let version = if version == "暂无版本" {
            "-"
        } else {
            version
        };
        if type_name.is_empty() {
            lines.push(format!("- {name}（版本：{version}）"));
        } else {
            lines.push(format!("- {name}（{type_name}，版本：{version}）"));
        }
    }
    if files.len() > total {
        lines.push(format!("……还有 {} 个文件未列出。", files.len() - total));
    }
    lines.push(String::new());
    lines.push("在 workspace 中点击文件卡片即可打开对应软件并进入一对一对话。".to_string());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_edit_name_from_standard_prompt() {
        assert_eq!(
            extract_edit_name("开始编辑 技术卡片20261120_中石油风格美化版.pptx 文件了。")
                .as_deref(),
            Some("技术卡片20261120_中石油风格美化版.pptx")
        );
        assert_eq!(
            extract_edit_name("开始编辑 deckcraft_test.deckcraft 文件了。").as_deref(),
            Some("deckcraft_test.deckcraft")
        );
        assert_eq!(extract_edit_name("你好"), None);
    }

    #[test]
    fn find_design_file_matches_name() {
        let files = vec![
            json!({"name": "a.pptx", "type_uid": "t1"}),
            json!({"name": "deckcraft_test.deckcraft", "type_uid": "t2"}),
        ];
        let found = find_design_file(&files, "开始编辑 a.pptx 文件了。", Some("a.pptx")).unwrap();
        assert_eq!(found["name"], "a.pptx");
        let found = find_design_file(
            &files,
            "开始编辑 deckcraft_test 文件了。",
            Some("deckcraft_test"),
        )
        .unwrap();
        assert_eq!(found["name"], "deckcraft_test.deckcraft");
        assert!(find_design_file(&files, "开始编辑 missing 文件了。", Some("missing")).is_none());
    }

    #[test]
    fn find_current_file_matches_fuid() {
        let files = vec![
            json!({"name": "a.pptx", "fuid": "f-1"}),
            json!({"name": "b.pptx", "fuid": "f-2"}),
        ];
        assert_eq!(
            find_current_file(&files, Some("f-2")).map(|f| f["name"].clone()),
            Some(json!("b.pptx"))
        );
        assert!(find_current_file(&files, Some("missing")).is_none());
        assert!(find_current_file(&files, None).is_none());
    }

    #[test]
    fn edit_feedback_contains_details() {
        let types = vec![("t1".to_string(), "deckcraft".to_string())];
        let file =
            json!({"name": "a.pptx", "type_uid": "t1", "latest_version_name": "v1", "fuid": "f1"});
        let text = edit_file_feedback(&file, &types);
        assert!(text.contains("a.pptx"));
        assert!(text.contains("deckcraft"));
        assert!(text.contains("v1"));
        assert!(text.contains("f1"));
    }

    #[test]
    fn current_file_intent_detects_context_reference() {
        assert!(is_current_file_intent("只是当前打开的这个文件。"));
        assert!(is_current_file_intent("这个文件"));
        assert!(!is_current_file_intent("开始编辑 a.pptx 文件了。"));
    }
}
