// src/chat/ffi.rs
// artcraft_plugins 对话入口：协议适配（解析请求 / 调用 utils::chat / 写回响应）。
use serde::Deserialize;
use serde_json::json;
use std::os::raw::{c_char, c_int};

use crate::utils::chat;
use crate::utils::cjson::{parse_json, write_error_json, write_success_json};
use crate::utils::errcode::{self, ERR_CHAT_PROMPT_REQUIRED};

#[derive(Debug, Deserialize, Default)]
struct Message {
    #[serde(default)]
    role: String,
    #[serde(default)]
    content: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ChatReq {
    prompt: Option<String>,
    input: Option<String>,
    keyword: Option<String>,
    messages: Option<Vec<Message>>,
}

pub fn pick_input(req: &ChatReq) -> Option<String> {
    if let Some(prompt) = req.prompt.as_ref().filter(|s| !s.trim().is_empty()) {
        return Some(prompt.clone());
    }
    if let Some(input) = req.input.as_ref().filter(|s| !s.trim().is_empty()) {
        return Some(input.clone());
    }
    if let Some(messages) = req.messages.as_ref().filter(|items| !items.is_empty()) {
        if let Some(message) = messages
            .iter()
            .rev()
            .find(|m| m.role.trim().eq_ignore_ascii_case("user") && !m.content.trim().is_empty())
            .or_else(|| messages.iter().rev().find(|m| !m.content.trim().is_empty()))
        {
            return Some(message.content.clone());
        }
    }
    req.keyword
        .as_ref()
        .filter(|s| !s.trim().is_empty())
        .cloned()
}

fn respond(json_out: *mut c_char, input: &str) -> c_int {
    // 无法识别的输入返回成功 + 空 content，让 chatllm 视为本插件跳过（回落云模型）。
    let content = chat::build_content(input).unwrap_or_default();
    write_success_json(
        json_out,
        "success",
        json!({
            "content": content,
            "input": input
        }),
    )
}

#[no_mangle]
pub extern "C" fn post_chat(json_in: *const c_char, json_out: *mut c_char) -> c_int {
    let req: ChatReq = match parse_json(json_in) {
        Ok(req) => req,
        Err(code) => return write_error_json(json_out, code, errcode::default_message(code)),
    };
    let input = match pick_input(&req) {
        Some(input) => input,
        None => {
            return write_error_json(
                json_out,
                ERR_CHAT_PROMPT_REQUIRED,
                "prompt 或 input 至少提供一个有效内容",
            )
        }
    };
    respond(json_out, &input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_input_prefers_prompt_then_input_then_messages() {
        let req = ChatReq {
            prompt: Some("p".into()),
            input: Some("i".into()),
            ..Default::default()
        };
        assert_eq!(pick_input(&req).as_deref(), Some("p"));

        let req = ChatReq {
            input: Some("i".into()),
            ..Default::default()
        };
        assert_eq!(pick_input(&req).as_deref(), Some("i"));

        let req = ChatReq {
            messages: Some(vec![Message {
                role: "user".into(),
                content: "m".into(),
            }]),
            ..Default::default()
        };
        assert_eq!(pick_input(&req).as_deref(), Some("m"));
    }
}
