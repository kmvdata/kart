//! kart — 基于 egui 的通用组件封装。
//!
//! 当前版本 (0.0.1) 提供:
//! - [`kdialog`] — 自绘对话框基座：可拖拽标题栏、背景固化、Esc / 遮罩关闭，
//!   以及全局提示器 [`kdialog::Notifier`]
//! - [`menu`] — VS Code 风格的自绘顶部菜单栏：菜单条、下拉面板、右侧主操作位
//!
//! 配色集中在 [`theme`]，组件不直接读 egui 的 `Visuals`。

pub mod components;
pub mod theme;

pub use components::kdialog::{self, KDialogAction, KDialogOptions, KDialogState, Notifier};
pub use components::menu::{
    self, KMenuAction, KMenuBarState, KMenuItem, KMenuNode, KMenuSpec, KQuickAction, KQuickTint,
};
