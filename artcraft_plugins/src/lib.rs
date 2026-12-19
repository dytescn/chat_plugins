//! artcraft_plugins：ArtCraft 系设计软件（DeckCraft / CADCraft / DesignCraft / EffectCraft /
//! FilmCraft / PDFCraft / PhotoCraft / VectorCraft）的 CLI 调用插件。
//!
//! 在 chat_plugins 阶段识别用户提到的设计软件，调用对应 `<name>-cli.exe` 的
//! `commands` / `info` 等接口并返回结果。

pub mod chat;
pub mod utils;
