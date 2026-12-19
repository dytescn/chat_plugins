// src/utils/material.rs
//! 将设计文件中的图片提取为素材并导入素材库。
//!
//! 流程：读取 ostfil 归档原件（pptx / zip 容器）→ 遍历 `ppt/media/*` 图片 →
//! 写入临时文件 → ostfil `post_storage` 归档 → 封面复制到 `web/assets` →
//! material_lib `post_file_create` + `post_version_create`。

use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::utils::files;
use crate::utils::libary;

/// 可作为素材的图片扩展名（emf/wmf 等 office 矢量格式跳过）。
const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "webp"];
/// 一次最多导入的图片数量，避免超长响应和长时间阻塞。
const MAX_IMAGES: usize = 120;
/// 单张图片大小上限（字节）。
const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;

/// 是否为「将文件中的图片，作为素材，放到素材库中」类意图。
pub fn is_material_intent(input: &str) -> bool {
    let text = input.trim();
    if text.is_empty() {
        return false;
    }
    let has_material = text.contains("素材");
    let has_image = text.contains("图片") || text.contains("图像") || text.contains("图");
    let has_action = [
        "放到", "放进", "放入", "导入", "加入", "入库", "作为", "提取", "存到",
    ]
    .iter()
    .any(|keyword| text.contains(keyword));
    has_material && has_image && has_action
}

fn temp_root(fuid: &str) -> PathBuf {
    std::env::temp_dir()
        .join("project_plugins")
        .join("images")
        .join(fuid)
}

fn original_path(run_dir: &Path, fuid: &str) -> PathBuf {
    run_dir.join("storage").join(fuid).join("original")
}

fn file_ext(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn is_media_entry(name: &str) -> bool {
    name.starts_with("ppt/media/") || name.starts_with("media/")
}

/// 从 zip 容器中读取可导入素材的图片条目：`(entry_name, bytes)`。
fn read_image_entries(
    path: &Path,
    max_images: usize,
) -> Result<(Vec<(String, Vec<u8>)>, usize), String> {
    let file = fs::File::open(path).map_err(|e| format!("打开文件失败：{e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("不是可读取的 zip 容器：{e}"))?;
    let mut images = Vec::new();
    let mut skipped = 0usize;

    for index in 0..archive.len() {
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        if !is_media_entry(&name) {
            continue;
        }
        let ext = file_ext(&name);
        if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
            skipped += 1;
            continue;
        }
        if entry.size() > MAX_IMAGE_BYTES {
            skipped += 1;
            continue;
        }
        if images.len() >= max_images {
            skipped += 1;
            continue;
        }
        let mut bytes = Vec::new();
        if entry.read_to_end(&mut bytes).is_err() {
            skipped += 1;
            continue;
        }
        images.push((name, bytes));
    }
    Ok((images, skipped))
}

/// 读取当前设计文件的图片并导入素材库，返回给用户的结果文本。
///
/// `limit` 为可选的最大导入数量（默认 `MAX_IMAGES`），供调试 / 测试限制批量。
pub fn import_file_images(file: &Value, limit: Option<usize>) -> String {
    let max_images = limit.unwrap_or(MAX_IMAGES).min(MAX_IMAGES).max(1);
    let name = files::file_name(file).to_string();
    let fuid = files::file_fuid(file).to_string();
    if fuid.is_empty() {
        return format!("设计文件「{name}」未归档（缺少 fuid），无法读取文件内容。");
    }

    let run_dir = libary::cur_dir()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let original = original_path(&run_dir, &fuid);
    if !original.is_file() {
        // 让 ostfil 从 original.z 恢复原件（best-effort）。
        let _ = libary::call("ostfil", "post_get_fil", json!({ "uuid": fuid }));
    }
    if !original.is_file() {
        return format!("设计文件「{name}」的归档原件不存在（fuid：{fuid}）。");
    }

    let (images, skipped) = match read_image_entries(&original, max_images) {
        Ok(value) => value,
        Err(error) => {
            return format!(
                "设计文件「{name}」不是 pptx / zip 容器，暂不支持提取其中的图片：{error}"
            )
        }
    };
    if images.is_empty() {
        return format!(
            "设计文件「{name}」中没有找到可导入素材的图片（跳过 {skipped} 个不支持的条目）。"
        );
    }

    let temp_dir = temp_root(&fuid);
    let _ = fs::create_dir_all(&temp_dir);
    let assets_dir = run_dir.join("web").join("assets");
    let _ = fs::create_dir_all(&assets_dir);

    let stem = Path::new(&name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("素材")
        .to_string();

    let mut imported: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let soft_ver = match file_version(file) {
        Some(version) => version,
        None => String::new(),
    };

    for (entry_name, bytes) in &images {
        let image_stem = Path::new(entry_name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("image");
        let ext = file_ext(entry_name);
        let temp_path = temp_dir.join(format!("{image_stem}.{ext}"));
        if let Err(error) = fs::write(&temp_path, bytes) {
            errors.push(format!("{entry_name}: 写临时文件失败：{error}"));
            continue;
        }

        let stored = match libary::call(
            "ostfil",
            "post_storage",
            json!({ "file_path": temp_path.to_string_lossy() }),
        ) {
            Ok(data) => data,
            Err(error) => {
                errors.push(format!("{entry_name}: ostfil 归档失败：{error}"));
                let _ = fs::remove_file(&temp_path);
                continue;
            }
        };
        let storage_uuid = stored
            .get("uuid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if storage_uuid.is_empty() {
            errors.push(format!("{entry_name}: ostfil 未返回 uuid"));
            let _ = fs::remove_file(&temp_path);
            continue;
        }

        let cover_name = format!("{storage_uuid}.{ext}");
        let cover_url = format!("/assets/{cover_name}");
        let _ = fs::copy(&temp_path, assets_dir.join(&cover_name));
        let _ = fs::remove_file(&temp_path);

        let material_name: String = format!("{stem}_{image_stem}").chars().take(60).collect();
        let description = format!("来自设计文件《{name}》的图片 {entry_name}");
        if let Err(error) = libary::call(
            "material_lib",
            "post_file_create",
            json!({
                "name": material_name,
                "description": description,
                "cover": cover_url,
            }),
        ) {
            errors.push(format!("{entry_name}: 素材入库失败：{error}"));
            continue;
        }
        let _ = libary::call(
            "material_lib",
            "post_version_create",
            json!({
                "name": material_name,
                "cover": cover_url,
                "fuid": storage_uuid,
                "logs": format!("来自设计文件《{name}》的图片 {entry_name}"),
                "soft_ver": soft_ver,
            }),
        );
        imported.push(material_name);
    }

    let _ = fs::remove_dir_all(&temp_dir);

    let mut lines = vec![format!(
        "已从设计文件「{name}」提取图片到素材库：共 {} 张（跳过 {skipped} 张），成功 {} 张",
        images.len() + skipped,
        imported.len()
    )];
    if !imported.is_empty() {
        let preview: Vec<&str> = imported.iter().take(8).map(String::as_str).collect();
        lines.push(format!("- 素材示例：{}", preview.join("、")));
        if imported.len() > preview.len() {
            lines.push(format!(
                "- 其余 {} 个素材已入库",
                imported.len() - preview.len()
            ));
        }
    }
    if !errors.is_empty() {
        let preview: Vec<&str> = errors.iter().take(3).map(String::as_str).collect();
        lines.push(format!("- 部分失败：{}", preview.join("；")));
    }
    lines.join("\n")
}

fn file_version(file: &Value) -> Option<String> {
    let version = files::file_version(file);
    if version == "暂无版本" {
        None
    } else {
        Some(version.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_intent_matches_image_request() {
        assert!(is_material_intent(
            "将文件中的图片，作为素材，放到素材库中。"
        ));
        assert!(is_material_intent("把图片导入素材库"));
        assert!(!is_material_intent("开始编辑 a.pptx 文件了。"));
        assert!(!is_material_intent("只是当前打开的这个文件。"));
        assert!(!is_material_intent("你好"));
    }

    #[test]
    fn media_entries_only_accept_images() {
        assert!(is_media_entry("ppt/media/image1.png"));
        assert!(is_media_entry("media/abc.png"));
        assert!(!is_media_entry("ppt/slides/slide1.xml"));
        assert_eq!(file_ext("ppt/media/image1.PNG"), "png");
    }
}
