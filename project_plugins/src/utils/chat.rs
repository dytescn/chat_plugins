// src/utils/chat.rs
//! chat_plugins 阶段意图路由与反馈内容生成。
//!
//! 识别的意图：
//! - 「开始编辑 <文件> 文件了。」→ 设计文件详情；
//! - 「将文件中的图片，作为素材，放到素材库中。」→ 提取当前对话关联文件的图片入素材库；
//! - 「当前打开的这个文件 / 这个文件」等指代 → 按对话 uuid（= 文件 fuid）确认当前文件；
//! - 「设计文件列表 / 查看设计文件」→ workspace 设计文件概览；
//! - 其它输入返回 None（由调用方回空 content，让 chatllm 回落云模型）。

use crate::utils::{files, material};

/// 主逻辑：根据输入与对话上下文生成反馈内容；无法处理时返回 None。
pub fn build_content(
    input: &str,
    dialogue_uuid: Option<&str>,
    limit: Option<usize>,
) -> Option<String> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }

    let edit_name = files::extract_edit_name(text);
    let mentions_edit = text.contains("开始编辑");
    let list_intent = files::is_list_intent(text);
    let material_intent = material::is_material_intent(text);
    let current_intent = files::is_current_file_intent(text);

    if edit_name.is_none() && !mentions_edit && !list_intent && !material_intent && !current_intent
    {
        return None;
    }

    let design_files = files::fetch_design_files();
    let types = files::type_name_map();
    let current = files::find_current_file(&design_files, dialogue_uuid).cloned();

    // 1) 把文件中的图片作为素材放到素材库
    if material_intent {
        let target = current.clone().or_else(|| {
            files::find_design_file(&design_files, text, edit_name.as_deref()).cloned()
        });
        return Some(match target {
            Some(file) => material::import_file_images(&file, limit),
            None => {
                "没有找到当前对话关联的设计文件：请在 workspace 中点击文件卡片打开设计文件后再让我把文件中的图片放到素材库。"
                    .to_string()
            }
        });
    }

    // 2) 「开始编辑 <文件> 文件了。」
    if edit_name.is_some() || mentions_edit {
        let found =
            files::find_design_file(&design_files, text, edit_name.as_deref()).or_else(|| {
                current.as_ref().filter(|file| {
                    edit_name
                        .as_deref()
                        .map(|name| files::file_name(file).eq_ignore_ascii_case(name))
                        .unwrap_or(false)
                })
            });
        if let Some(file) = found {
            return Some(files::edit_file_feedback(file, &types));
        }
        let name = edit_name.unwrap_or_else(|| "该文件".to_string());
        return Some(format!(
            "没有在 workspace 中找到名为「{name}」的设计文件记录。\n请确认该文件已添加到当前项目（可在 workspace 中重新添加），或提供完整的文件名再试。"
        ));
    }

    // 3) 「只是当前打开的这个文件 / 这个文件」等上下文指代
    if current_intent {
        if let Some(file) = current.as_ref() {
            return Some(files::current_file_feedback(file, &types));
        }
        return Some(
            "当前对话没有关联到 workspace 设计文件：请在 workspace 中点击文件卡片打开对应设计文件后再继续。"
                .to_string(),
        );
    }

    // 4) 明确的文件列表意图
    if list_intent {
        return Some(files::list_design_files_feedback(&design_files, &types));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_unrelated_input_returns_none() {
        assert!(build_content("", None, None).is_none());
        assert!(build_content("你好", None, None).is_none());
    }
}
