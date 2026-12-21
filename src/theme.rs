//! 组件使用的配色常量。
//!
//! `dialog` / `menu` 是自绘组件（手写 `painter`），不读 egui 的 `Visuals`，
//! 因此配色集中在这里，以便调用方统一换肤。
//!
//! 默认值是深色系。若想换一套配色，直接改这里的常量或用
//! [`crate::theme::if_dark`] 之类的方式自行替换（当前为编译期常量）。

use egui::Color32;

/// 面板 / 对话框内容区背景。
pub const PANEL_BG: Color32 = Color32::from_rgb(34, 37, 43);
/// 卡片 / 普通按钮背景。
pub const CARD_BG: Color32 = Color32::from_rgb(45, 49, 57);
/// 卡片 / 按钮悬停背景。
pub const CARD_BG_HOVER: Color32 = Color32::from_rgb(58, 63, 73);

/// 菜单条背景。
pub const MENU_BG: Color32 = Color32::from_rgb(27, 30, 36);
/// 下拉面板背景。
pub const MENU_POPUP_BG: Color32 = Color32::from_rgb(40, 44, 51);
/// 下拉面板描边。
pub const MENU_POPUP_STROKE: Color32 = Color32::from_rgb(62, 68, 80);
/// 菜单文字。
pub const MENU_TEXT: Color32 = Color32::from_rgb(228, 231, 236);
/// 菜单条目悬停底色。
pub const MENU_ITEM_HOVER: Color32 = Color32::from_rgb(52, 57, 66);
/// 菜单条目展开 / 选中底色。
pub const MENU_ITEM_ACTIVE: Color32 = Color32::from_rgb(60, 66, 77);

/// 次要文字（禁用、提示）。
pub const TEXT_DIM: Color32 = Color32::from_rgb(140, 147, 160);
/// 强调色。
pub const ACCENT: Color32 = Color32::from_rgb(88, 140, 255);
/// 强调色（暗）。
pub const ACCENT_DIM: Color32 = Color32::from_rgb(62, 100, 190);
/// 错误 / 危险色。
pub const ERROR: Color32 = Color32::from_rgb(232, 92, 92);
/// 成功 / 提示色。
pub const SUCCESS: Color32 = Color32::from_rgb(118, 198, 138);

/// 菜单条高度。
pub const MENU_BAR_HEIGHT: f32 = 38.0;
/// 菜单行（标题 / 条目）高度。
pub const MENU_ROW_HEIGHT: f32 = 30.0;
/// 菜单字号。
pub const MENU_FONT_SIZE: f32 = 13.5;
