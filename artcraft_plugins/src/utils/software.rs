// src/utils/software.rs
//! ArtCraft 系设计软件目录：CLI 可执行文件、别名、扩展名与常用子命令。

/// 一个设计软件的 CLI 描述。
pub struct Software {
    /// 软件键名（小写，对应 `<key>-cli.exe` 与 design_types.type_name）。
    pub key: &'static str,
    /// 展示名。
    pub display: &'static str,
    /// 命令行可执行文件名。
    pub cli: &'static str,
    /// 关键字别名（小写）。
    pub aliases: &'static [&'static str],
    /// 关联文件扩展名（小写）。
    pub extensions: &'static [&'static str],
    /// 列出命令的子命令（如 `commands` / `tools`）。
    pub list_args: &'static [&'static str],
    /// 文件信息子命令（没有时 None）。
    pub info_args: &'static [&'static str],
}

pub const SOFTWARES: &[Software] = &[
    Software {
        key: "deckcraft",
        display: "DeckCraft",
        cli: "deckcraft-cli.exe",
        aliases: &["deckcraft", "deck craft", "演示文稿", "幻灯片", "ppt"],
        extensions: &["deckcraft", "pptx", "ppt"],
        list_args: &["commands"],
        info_args: &["info"],
    },
    Software {
        key: "cadcraft",
        display: "CADCraft",
        cli: "cadcraft-cli.exe",
        aliases: &["cadcraft", "cad craft", "cad 绘图", "图纸", "cad"],
        extensions: &["dxf", "dwg", "dwt", "svg"],
        list_args: &["commands"],
        info_args: &["info"],
    },
    Software {
        key: "designcraft",
        display: "DesignCraft",
        cli: "designcraft-cli.exe",
        aliases: &["designcraft", "design craft", "排版", "画册"],
        extensions: &["designcraft", "idml"],
        list_args: &["commands"],
        info_args: &[],
    },
    Software {
        key: "effectcraft",
        display: "EffectCraft",
        cli: "effectcraft-cli.exe",
        aliases: &["effectcraft", "effect craft", "特效", "合成"],
        extensions: &["ecproj"],
        list_args: &["commands"],
        info_args: &["info"],
    },
    Software {
        key: "filmcraft",
        display: "FilmCraft",
        cli: "filmcraft-cli.exe",
        aliases: &["filmcraft", "film craft", "剪辑", "视频编辑"],
        extensions: &["fcproj", "fcmod"],
        list_args: &["commands"],
        info_args: &["inspect"],
    },
    Software {
        key: "pdfcraft",
        display: "PDFCraft",
        cli: "pdfcraft-cli.exe",
        aliases: &["pdfcraft", "pdf craft", "pdf 工具"],
        extensions: &["pdf"],
        list_args: &["tools"],
        info_args: &["info"],
    },
    Software {
        key: "photocraft",
        display: "PhotoCraft",
        cli: "photocraft-cli.exe",
        aliases: &["photocraft", "photo craft", "修图", "图片编辑"],
        extensions: &["pcraft", "psd"],
        list_args: &["commands"],
        info_args: &["info"],
    },
    Software {
        key: "vectorcraft",
        display: "VectorCraft",
        cli: "vectorcraft-cli.exe",
        aliases: &["vectorcraft", "vector craft", "矢量图", "矢量"],
        extensions: &["svg", "svgz", "vectorcraft"],
        list_args: &["commands"],
        info_args: &["info"],
    },
];

/// 按输入文本（小写）里的别名 / 扩展名识别软件。
pub fn detect(text: &str) -> Option<&'static Software> {
    let lower = text.to_lowercase();
    for software in SOFTWARES {
        if software.aliases.iter().any(|alias| lower.contains(alias)) {
            return Some(software);
        }
    }
    for software in SOFTWARES {
        if software
            .extensions
            .iter()
            .any(|ext| lower.contains(&format!(".{ext}")))
        {
            return Some(software);
        }
    }
    None
}

/// 按软件键名 / 展示名找软件。
pub fn by_key(key: &str) -> Option<&'static Software> {
    let lower = key.trim().to_lowercase();
    SOFTWARES
        .iter()
        .find(|sw| sw.key == lower || sw.display.to_lowercase() == lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_by_keyword_and_extension() {
        assert_eq!(detect("用 deckcraft 看一下").unwrap().key, "deckcraft");
        assert_eq!(detect("查看报告.pdf").unwrap().key, "pdfcraft");
        assert_eq!(detect("photocraft 修图").unwrap().key, "photocraft");
        assert!(detect("你好").is_none());
    }

    #[test]
    fn lookup_by_key() {
        assert_eq!(by_key("DeckCraft").unwrap().key, "deckcraft");
        assert!(by_key("unknown").is_none());
    }
}
