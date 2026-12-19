// src/utils/libary.rs
//! libary 动态库调用封装：workspace_lib / ostfil / material_lib / sysinfo。
//!
//! 插件不直接链接 SQLite，也不直接写数据库；所有数据访问都经由 `./libary`
//! 下已安装的系统库 FFI 完成（与其它 chat_plugins 插件的边界保持一致）。

use libloading::Library;
use serde_json::Value;
use std::collections::HashMap;
use std::ffi::{c_char, c_int, CStr, CString};
use std::sync::{Arc, Mutex, OnceLock};

/// 与 chatllm 插件回调一致的输出缓冲区（1 MiB）。
const OUT_BUF_SIZE: usize = 1024 * 1024;

type FfiFn = unsafe extern "C" fn(*const c_char, *mut c_char) -> c_int;

static LIBS: OnceLock<Mutex<HashMap<String, Option<Arc<Library>>>>> = OnceLock::new();

fn candidates(name: &str) -> Vec<String> {
    #[cfg(windows)]
    let ext = "dll";
    #[cfg(target_os = "linux")]
    let ext = "so";
    #[cfg(target_os = "macos")]
    let ext = "dylib";
    vec![
        format!("./libary/{name}.{ext}"),
        format!("./libary/lib{name}.{ext}"),
    ]
}

fn library(name: &str) -> Option<Arc<Library>> {
    let cache = LIBS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = cache.lock().ok()?;
    if let Some(existing) = guard.get(name) {
        return existing.clone();
    }

    let mut loaded: Option<Arc<Library>> = None;
    for path in candidates(name) {
        if !std::path::Path::new(&path).exists() {
            continue;
        }
        // SAFETY: 只加载本系统 libary 目录下已安装的受信任动态库。
        if let Ok(lib) = unsafe { Library::new(&path) } {
            loaded = Some(Arc::new(lib));
            break;
        }
    }
    guard.insert(name.to_string(), loaded.clone());
    loaded
}

/// 调用系统库 FFI 并取出响应 `data`。
///
/// 成功码同时接受 `0`（chat 插件约定）与 `200`（libary 约定）。
pub fn call(name: &str, symbol: &str, body: Value) -> Result<Value, String> {
    let lib = library(name).ok_or_else(|| format!("{name} 不可用"))?;
    let func: libloading::Symbol<'_, FfiFn> = unsafe {
        lib.get(symbol.as_bytes())
            .map_err(|e| format!("dlsym {symbol} 失败: {e}"))?
    };
    let request = CString::new(body.to_string()).map_err(|_| format!("{name} 请求 JSON 含 \\0"))?;
    let mut out = vec![0u8; OUT_BUF_SIZE];
    let ret = unsafe { func(request.as_ptr(), out.as_mut_ptr() as *mut c_char) };
    let text = unsafe { CStr::from_ptr(out.as_ptr() as *const c_char) }
        .to_str()
        .map_err(|e| format!("{name} 响应非 UTF-8: {e}"))?;
    if text.is_empty() {
        return Err(format!("{name} 返回空 (ret={ret})"));
    }
    let value: Value =
        serde_json::from_str(text).map_err(|e| format!("{name} 响应解析失败: {e}"))?;
    let code = value.get("code").and_then(Value::as_i64).unwrap_or(-1);
    if code != 200 && code != 0 {
        let msg = value
            .get("msg")
            .and_then(Value::as_str)
            .unwrap_or("unknown libary error");
        return Err(msg.to_string());
    }
    Ok(value.get("data").cloned().unwrap_or(Value::Null))
}

/// 运行目录（`E:\` 之类的 dytes 运行根）：取自 sysinfo `post_cur_dir`。
pub fn cur_dir() -> Option<String> {
    let data = call("sysinfo", "post_cur_dir", serde_json::json!({})).ok()?;
    data.get("path")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(str::to_string)
}
