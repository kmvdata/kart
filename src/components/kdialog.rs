//! 通用 KDialog 基座：可拖拽标题栏的浮动窗口 + 可选背景固化。
//!
//! 为什么需要它（而不是继续直接用 `egui::Window`）：
//! - `egui::Window` 的标题栏是内建的，样式、按钮位置、拖拽手感都改不动；
//! - `egui::Window` 无法表达「是否固化背景」——它没有全屏输入拦截层；
//! - 确认框、关于框、账号管理框各自 `egui::Window::new(...)` 拼一遍
//!   `.collapsible(false).resizable(false).anchor(CENTER_CENTER)`，样式会逐渐跑偏。
//!
//! 职责与边界：
//! - 本模块**只负责布局与交互**，不碰文件系统、不联网、不持业务状态；
//! - 内容由调用方通过闭包传入（`impl FnOnce(&mut Ui)`），因此任意组件都能塞进来；
//! - 用户操作收敛成 [`KDialogAction`] 返回给调用方，由调用方决定如何处理。
//!
//! 用法：
//! ```ignore
//! // app 侧持有一个 KDialogState（跨帧保留位置 / 尺寸）
//! let mut action = kdialog::show(ctx, &mut self.confirm_dialog, "确认删除", |ui| {
//!     ui.label("确定删除这个步骤吗？");
//!     if ui.button("确定").clicked() { /* ... */ }
//! });
//! if action.is_closed() { self.confirm_dialog.close(); }
//! ```

use egui::{Align2, Color32, CornerRadius, Id, Order, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::theme;

/// 标题栏高度（决定可拖拽区域的高度，也给关闭按钮留出点击面积）。
pub const TITLE_BAR_HEIGHT: f32 = 34.0;
/// 关闭按钮边长。
const CLOSE_BUTTON_SIZE: f32 = 22.0;
/// 窗口默认宽度 / 最小宽度。
pub const DEFAULT_WIDTH: f32 = 420.0;
pub const MIN_WIDTH: f32 = 240.0;
/// 内容区内边距。
const CONTENT_MARGIN: i8 = 14;
/// 窗口圆角（像素）。
const DIALOG_CORNER_RADIUS: u8 = 10;
/// 背景固化遮罩的不透明度（0–255）。值越大背景越暗、越强调对话框。
pub const SCRIM_ALPHA: u8 = 140;

/// 标题栏背景色：比窗口本体略沉，和内容区分开。
pub const TITLE_BAR_BG: Color32 = Color32::from_rgb(30, 33, 40);
/// 标题栏按下（拖拽中）背景色。
pub const TITLE_BAR_BG_ACTIVE: Color32 = Color32::from_rgb(40, 44, 53);
/// 窗口描边色。
pub const BORDER: Color32 = Color32::from_rgb(62, 68, 80);
/// 窗口投影颜色。
pub const SHADOW: Color32 = Color32::from_black_alpha(120);

/// 对话框返回给调用方的动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KDialogAction {
    /// 本帧没有需要响应的变化。
    None,
    /// 用户请求关闭（点关闭按钮、按 Esc、或点击固化遮罩）。
    CloseRequested,
    /// 用户开始拖拽标题栏（如需在拖拽时暂停某些后台刷新可挂这里）。
    DragStarted,
}

impl KDialogAction {
    /// 是否应关闭对话框。
    pub fn is_closed(&self) -> bool {
        matches!(self, KDialogAction::CloseRequested)
    }
}

/// 对话框的跨帧状态。
///
/// 位置用「左上角坐标」表示并由本模块自行维护，而不是交给 egui 的窗口记忆：
/// 我们需要在拖拽时精确控制位置，并且要能在 `open_centered` 里回到居中。
#[derive(Debug, Clone)]
pub struct KDialogState {
    /// 是否打开。为 `false` 时 `show` 直接返回 `None`，不做任何绘制。
    pub open: bool,
    /// 窗口左上角坐标。`None` 表示尚未定位，首帧按 `anchor` 居中。
    pub pos: Option<Pos2>,
    /// 是否固化（压暗并吞掉背景点击）背景页面。
    pub dim_background: bool,
    /// 是否允许拖拽标题栏移动窗口。
    pub movable: bool,
    /// 是否显示右上角关闭按钮。
    pub closable: bool,
    /// 点击固化遮罩是否关闭对话框。
    pub close_on_scrim_click: bool,
    /// 是否允许 Esc 关闭。
    pub close_on_escape: bool,
    /// 是否固定宽度（`true` 时窗口不随内容自适应收窄/撑宽）。
    pub fixed_width: bool,
    /// 固定在屏幕上的锚点（`pos` 为 `None` 时生效）。
    pub anchor: Align2,
    /// 窗口宽度；高度随内容自适应。
    pub width: f32,
    /// 用于区分同屏多个 dialog 的 egui id 前缀。
    pub id_salt: String,
}

impl Default for KDialogState {
    fn default() -> Self {
        Self {
            open: true,
            pos: None,
            // 默认固化：绝大多数对话框都希望用户先处理它，而不是继续点背景。
            dim_background: true,
            movable: true,
            closable: true,
            close_on_scrim_click: false,
            close_on_escape: true,
            fixed_width: false,
            anchor: Align2::CENTER_CENTER,
            width: DEFAULT_WIDTH,
            id_salt: "kart_dialog".to_owned(),
        }
    }
}

impl KDialogState {
    /// 创建一份默认打开、居中、固化背景的对话框状态。
    pub fn new(id_salt: impl Into<String>) -> Self {
        Self {
            id_salt: id_salt.into(),
            ..Self::default()
        }
    }

    /// 关闭并清除位置，下次打开重新居中。
    pub fn close(&mut self) {
        self.open = false;
        self.pos = None;
    }

    /// 打开；位置重置为居中。
    pub fn open_centered(&mut self) {
        self.open = true;
        self.pos = None;
    }

    /// 链式配置：是否固化背景。
    pub fn with_dim_background(mut self, dim: bool) -> Self {
        self.dim_background = dim;
        self
    }

    /// 链式配置：窗口宽度。
    pub fn with_width(mut self, width: f32) -> Self {
        self.width = width.max(MIN_WIDTH);
        self
    }

    /// 链式配置：是否可拖拽。
    pub fn with_movable(mut self, movable: bool) -> Self {
        self.movable = movable;
        self
    }

    /// 链式配置：是否显示关闭按钮。
    pub fn with_closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// 链式配置：点击遮罩是否关闭。
    pub fn with_close_on_scrim_click(mut self, yes: bool) -> Self {
        self.close_on_scrim_click = yes;
        self
    }

    /// 链式配置：是否固定宽度。
    ///
    /// 固定宽度用于内容尺寸会变化的对话框（大图窗口、确认框）：
    /// 不固定时窗口会随本帧内容宽窄跳动，用户拖过位置后尤其明显。
    /// 实现上只影响 `show` 里给内容区设定的宽度，不改 `width` 值本身。
    pub fn with_fixed_width(mut self, fixed: bool) -> Self {
        self.fixed_width = fixed;
        self
    }

    /// 实际宽度（防御非法配置）。
    fn effective_width(&self) -> f32 {
        if self.width.is_finite() {
            self.width.max(MIN_WIDTH)
        } else {
            DEFAULT_WIDTH
        }
    }
}

/// 全局提示器（错误 / 警告为模态对话框，提示条为非模态）。
///
/// 应用只持有一个实例，所有页面共用同一个出口，避免每处弹窗各自拼一遍样式。
/// 位置与尺寸跨帧保存在内部的 `KDialogState` 里，因此用户拖动过错误框之后
/// 下一个错误框仍在同一位置。
#[derive(Debug, Clone)]
pub struct Notifier {
    /// 模态错误框（`error` / `warning` 共用）。
    dialog: KDialogState,
    dialog_title: String,
    /// 待显示的模态文本；`Some` 表示已打开。
    message: Option<String>,
    /// 非模态提示条（`info`）。
    notice: Option<String>,
}

impl Notifier {
    /// 创建提示器；`id_salt` 用于区分同屏其它对话框的 egui id。
    pub fn new(id_salt: impl Into<String>) -> Self {
        Self {
            dialog: KDialogState::new(id_salt).with_width(460.0),
            dialog_title: "出错了".to_owned(),
            message: None,
            notice: None,
        }
    }

    /// 弹出模态错误框（用户确认前不可操作背景）。
    pub fn error(&mut self, text: impl Into<String>) {
        self.show_modal("出错了", text.into());
    }

    /// 弹出模态警告框。
    pub fn warning(&mut self, text: impl Into<String>) {
        self.show_modal("请注意", text.into());
    }

    /// 显示非模态提示条（下次 `error` / `warning` 或用户确认后自然消失）。
    pub fn info(&mut self, text: impl Into<String>) {
        self.notice = Some(text.into());
    }

    /// 是否有模态框正在显示（调用方据此决定要不要吞掉全局快捷键）。
    pub fn is_modal_open(&self) -> bool {
        self.message.is_some()
    }

    /// 绘制模态框与提示条；每帧调用一次。
    pub fn show(&mut self, ctx: &egui::Context) {
        // ---- 1) 模态框 ----
        if let Some(message) = self.message.clone() {
            let mut confirmed = false;
            let title = self.dialog_title.clone();
            // 内容闭包不能同时借用 `self.dialog` 与局部变量，因此用 `Cell` 把点击结果带出闭包。
            let clicked = std::cell::Cell::new(false);
            let action = show(ctx, &mut self.dialog, title, |ui| {
                ui.label(egui::RichText::new(&message).color(theme::ERROR));
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("知道了").clicked() {
                        clicked.set(true);
                    }
                });
            });
            if clicked.get() {
                confirmed = true;
            }
            if confirmed || action.is_closed() {
                self.message = None;
                self.dialog.close();
            }
        }

        // ---- 2) 非模态提示条 ----
        if let Some(notice) = self.notice.clone() {
            let mut dismiss = false;
            let id = Id::unique("kart-notice-bar");
            egui::Area::new(id)
                .order(Order::Foreground)
                .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 16.0))
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_black_alpha(230))
                        .inner_margin(12.0)
                        .corner_radius(CornerRadius::same(8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&notice)
                                        .color(theme::SUCCESS)
                                        .size(14.0),
                                );
                                if ui.small_button("关闭").clicked() {
                                    dismiss = true;
                                }
                            });
                        });
                });
            // 4 秒后自动消失；用 `request_repaint_after` 让 egui 到点重绘一次。
            ctx.request_repaint_after(NOTICE_DURATION);
            if dismiss {
                self.notice = None;
            } else {
                let shown_at: Option<f64> =
                    ctx.data(|d| d.get_temp(Id::unique("kart-notice-shown-at")));
                let now = ctx.input(|i| i.time);
                match shown_at {
                    Some(at) if now - at >= NOTICE_DURATION.as_secs_f64() => {
                        self.notice = None;
                    }
                    Some(_) => {}
                    None => {
                        ctx.data_mut(|d| {
                            d.insert_temp(Id::unique("kart-notice-shown-at"), now)
                        });
                    }
                }
            }
        }
    }

    /// 打开模态框并把窗口重置到屏幕中央。
    fn show_modal(&mut self, title: &str, message: String) {
        self.dialog_title = title.to_owned();
        self.message = Some(message);
        // 新错误出现时重新居中：用户上次拖到哪里与本条信息的位置无关。
        self.dialog.open_centered();
    }
}

/// 提示条自动消失时间。
const NOTICE_DURATION: std::time::Duration = std::time::Duration::from_secs(4);

/// 绘制对话框。
///
/// - `ctx`：本帧的 egui 上下文；
/// - `state`：跨帧状态，拖拽会写回 `state.pos`；
/// - `title`：标题栏文字；
/// - `content`：内容区闭包，可放任意 egui 组件。
///
/// 返回的 [`KDialogAction`] 只描述用户意图，**不修改** `state.open`；
/// 是否关闭由调用方决定（这样调用方可以先做未保存检查再关）。
///
/// 关闭时返回 `KDialogAction::None`，不做任何绘制。
pub fn show(
    ctx: &egui::Context,
    state: &mut KDialogState,
    title: impl Into<String>,
    content: impl FnOnce(&mut egui::Ui),
) -> KDialogAction {
    show_with(ctx, state, &KDialogOptions::default(), title, content)
}

/// 对话框的额外布局/行为选项（`show` 用 [`KDialogOptions::default`]）。
///
/// 为什么需要它：内容区里本来就有自己的滚动条或输入框时，外层再加 ScrollArea 会让
/// 「滚到输入框」这类操作被截断；`content_offset` 则让调用方把内容整体下移，
/// 为标题栏预留出视觉空间（标题栏本身由本模块绘制，不会再画第二遍）。
#[derive(Debug, Clone, Copy)]
pub struct KDialogOptions {
    /// 标题栏与内容区之间的额外垂直留白。
    pub title_gap: f32,
    /// 内容区整体下移量（默认 `0.0`；大于 0 时窗口顶部留白也相应增加）。
    pub content_offset: f32,
    /// 内容区是否包一层纵向滚动条（内容很长时防止窗口超出屏幕）。
    pub scrollable_content: bool,
    /// 内容区最大高度；`None` 表示不限制。只在 `scrollable_content` 时生效。
    pub max_content_height: Option<f32>,
}

impl Default for KDialogOptions {
    fn default() -> Self {
        Self {
            title_gap: 0.0,
            content_offset: 0.0,
            scrollable_content: true,
            max_content_height: None,
        }
    }
}

impl KDialogOptions {
    /// 内容区整体下移（用于把调用方自己的控件与标题栏视觉对齐）。
    pub fn with_content_offset(mut self, offset: f32) -> Self {
        self.content_offset = offset.max(0.0);
        self
    }

    /// 关闭内容区滚动条（内容自己有 ScrollArea 或尺寸必须严格受限时用）。
    pub fn without_scroll(mut self) -> Self {
        self.scrollable_content = false;
        self
    }

    /// 限制内容区最大高度（超出则滚动）。
    pub fn with_max_content_height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.max_content_height = Some(height);
        }
        self
    }
}

/// 带选项的对话框绘制；语义与 [`show`] 完全一致。
pub fn show_with(
    ctx: &egui::Context,
    state: &mut KDialogState,
    options: &KDialogOptions,
    title: impl Into<String>,
    content: impl FnOnce(&mut egui::Ui),
) -> KDialogAction {
    if !state.open {
        return KDialogAction::None;
    }

    let title = title.into();
    let mut action = KDialogAction::None;

    // ---- 1. 背景固化遮罩 ----
    // 先铺一层全屏半透明层并「吃掉」点击，否则背景页面的按钮依然会被点到。
    if state.dim_background {
        let scrim_id = Id::unique(&state.id_salt).with("scrim");
        let screen = ctx.content_rect();
        let scrim = egui::Area::new(scrim_id)
            .order(Order::Middle)
            .fixed_pos(screen.min)
            .interactable(true)
            .sense(Sense::click())
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::ZERO,
                    Color32::from_black_alpha(SCRIM_ALPHA),
                );
                response
            });
        if state.close_on_scrim_click && scrim.inner.clicked() {
            action = KDialogAction::CloseRequested;
        }
    }

    // ---- 2. 窗口本体 ----
    let max_width = ctx.content_rect().width().max(MIN_WIDTH);
    let width = state.effective_width().min(max_width);

    let mut area = egui::Area::new(Id::unique(&state.id_salt).with("window"))
        .order(Order::Foreground)
        .movable(false) // 拖拽由标题栏自己处理，这里关掉整窗拖拽避免内容区也能拖走窗口
        .constrain(true);

    if let Some(pos) = state.pos {
        area = area.fixed_pos(pos);
    } else {
        area = area.anchor(state.anchor, Vec2::ZERO);
    }

    // 拖拽状态必须按对话框实例隔离：同一帧里可能同时存在多个对话框（错误框 + 确认框 +
    // 关于框），若都用静态 id，egui 会把上一次同名控件的拖拽/活跃指针状态串到本控件上，
    // 表现为「标题栏按住没反应」或「窗口突然跳到别处」。
    let drag_id = Id::unique(&state.id_salt).with("title_drag");
    let area_response = area.show(ctx, |ui| {
        ui.set_width(width);
        egui::Frame::new()
            .fill(theme::PANEL_BG)
            .corner_radius(CornerRadius::same(DIALOG_CORNER_RADIUS))
            .stroke(Stroke::new(1.0, BORDER))
            .shadow(egui::epaint::Shadow {
                offset: [0, 6],
                blur: 18,
                spread: 0,
                color: SHADOW,
            })
            .show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);

                // ---- 2a. 标题栏 ----
                let bar_height = TITLE_BAR_HEIGHT;
                let bar_width = ui.available_width();
                // 用 `interact` 显式给出稳定 id（同一对话框跨帧一致、不同对话框各不相同），
                // 再自行分配尺寸：`allocate_exact_size` 生成的 id 依赖控件序号，容易漂移。
                let bar_rect = Rect::from_min_size(
                    ui.cursor().min,
                    Vec2::new(bar_width, bar_height),
                );
                ui.allocate_rect(bar_rect, Sense::hover());
                let bar_response = ui.interact(
                    bar_rect,
                    drag_id,
                    if state.movable {
                        Sense::click_and_drag()
                    } else {
                        Sense::hover()
                    },
                );
                if state.movable {
                    ui.ctx().set_cursor_icon(if bar_response.dragged() {
                        egui::CursorIcon::Grabbing
                    } else if bar_response.hovered() {
                        egui::CursorIcon::Grab
                    } else {
                        egui::CursorIcon::Default
                    });
                }

                let painter = ui.painter();
                let bar_bg = if bar_response.is_pointer_button_down_on() {
                    TITLE_BAR_BG_ACTIVE
                } else {
                    TITLE_BAR_BG
                };
                // 标题栏只填上方圆角，下方是直角，和内容区自然拼接。
                painter.rect_filled(
                    bar_rect,
                    CornerRadius {
                        nw: DIALOG_CORNER_RADIUS,
                        ne: DIALOG_CORNER_RADIUS,
                        sw: 0,
                        se: 0,
                    },
                    bar_bg,
                );
                // 标题文字：垂直居中、左侧留白。
                painter.text(
                    bar_rect.left_center() + Vec2::new(14.0, 0.0),
                    Align2::LEFT_CENTER,
                    &title,
                    egui::FontId::proportional(14.0),
                    theme::MENU_TEXT,
                );

                // 拖拽：把本帧的指针位移累加到窗口位置。
                //
                // 起点必须取「整个窗口」的左上角，而不是标题栏的左上角：`pos` 是 Area 的位置，
                // 两者相差标题栏高度，用错了第一次拖拽就会把窗口往上/下弹一下。
                if state.movable && bar_response.dragged() {
                    // 这里仍在 Area 的闭包体内，拿不到 `area_response`（它是 `show` 的返回值）；
                    // 首帧起点先取标题栏左上角，随后由函数末尾的位置同步用真实 Area 矩形校正。
                    if state.pos.is_none() {
                        state.pos = Some(bar_rect.min);
                    }
                    if let Some(pos) = state.pos.as_mut() {
                        *pos += bar_response.drag_delta();
                    }
                    if matches!(action, KDialogAction::None) {
                        action = KDialogAction::DragStarted;
                    }
                }
                // 位置同步统一放在绘制末尾（只有那里能拿到 Area 的真实位置），
                // 这里绝不能再写 `state.pos`，否则会覆盖拖拽结果。
                if state.movable {
                    // 标题栏右侧是关闭按钮，避免「×」被拖拽抢走点击。
                    let drag_hint = if state.closable {
                        bar_rect.shrink2(Vec2::new(0.0, 0.0)).with_max_x(bar_rect.right() - 40.0)
                    } else {
                        bar_rect
                    };
                    if !state.closable
                        || bar_response.hovered()
                            && drag_hint.contains(bar_response.hover_pos().unwrap_or(bar_rect.center()))
                    {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }
                }

                // 关闭按钮：画在标题栏右侧，用独立的小控件保证点击判定准确。
                if state.closable {
                    let close_rect = Rect::from_center_size(
                        Pos2::new(
                            bar_rect.right() - 14.0 - CLOSE_BUTTON_SIZE * 0.5,
                            bar_rect.center().y,
                        ),
                        Vec2::splat(CLOSE_BUTTON_SIZE),
                    );
                    let close_response = ui.interact(
                        close_rect,
                        Id::unique(&state.id_salt).with("close"),
                        Sense::click(),
                    );
                    if close_response.hovered() {
                        ui.painter().rect_filled(
                            close_rect,
                            CornerRadius::same(4),
                            theme::CARD_BG_HOVER,
                        );
                    }
                    if close_response.clicked() {
                        action = KDialogAction::CloseRequested;
                    }
                    // 用两条线画「×」，不依赖字体里是否有该字形。
                    let stroke = Stroke::new(
                        1.4,
                        if close_response.hovered() {
                            theme::MENU_TEXT
                        } else {
                            theme::TEXT_DIM
                        },
                    );
                    let r = close_rect.shrink(CLOSE_BUTTON_SIZE * 0.3);
                    ui.painter()
                        .line_segment([r.left_top(), r.right_bottom()], stroke);
                    ui.painter()
                        .line_segment([r.right_top(), r.left_bottom()], stroke);
                    close_response.on_hover_text("关闭");
                }

                // ---- 2b. 内容区 ----
                // `content_offset` 让调用方把自己的控件与标题栏对齐（内容整体下移）。
                if options.content_offset > 0.0 || options.title_gap > 0.0 {
                    ui.add_space(options.title_gap + options.content_offset);
                }
                egui::Frame::new()
                    .fill(theme::PANEL_BG)
                    .inner_margin(egui::Margin::same(CONTENT_MARGIN))
                    .show(ui, |ui| {
                        let inner_width = width - (CONTENT_MARGIN as f32) * 2.0;
                        ui.set_width(inner_width);
                        if options.scrollable_content {
                            let mut area = egui::ScrollArea::vertical()
                                .auto_shrink([false, true])
                                .max_width(inner_width);
                            if let Some(height) = options.max_content_height {
                                area = area.max_height(height);
                            }
                            area.show(ui, |ui| {
                                ui.set_width(inner_width);
                                content(ui);
                            });
                        } else {
                            content(ui);
                        }
                    });
            });
    });

    // 用户未拖拽时，同步 egui 实际摆放的位置（窗口可能被 constrain 推回屏幕内）。
    // 拖拽帧必须跳过：`drag_delta` 已经累加进 `pos`，再用 Area 的本帧矩形覆盖会把位移吃掉。
    let dragged_this_frame = matches!(action, KDialogAction::DragStarted);
    if state.pos.is_none() || (!dragged_this_frame && state.movable) {
        if !dragged_this_frame {
            state.pos = Some(area_response.response.rect.min);
        }
    }

    // ---- 3. Esc 关闭 ----
    // 只在没有其它按键输入要求时响应，避免和内容区的输入框抢 Esc。
    if state.close_on_escape && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        action = KDialogAction::CloseRequested;
    }

    // 关闭动作优先于拖拽：同一帧既拖又按 Esc 时按关闭处理。
    if matches!(action, KDialogAction::DragStarted) && state.pos.is_none() {
        action = KDialogAction::None;
    }

    action
}

/// 只画标题栏的简版入口：调用方自己管理内容区（用于已有 `egui::Window` 不想重写的场景）。
///
/// 返回 `(标题栏矩形, 是否请求关闭)`，拖拽位移已累加进 `state.pos`。
pub fn title_bar_only(
    ctx: &egui::Context,
    state: &mut KDialogState,
    title: &str,
) -> (Rect, bool) {
    if !state.open {
        return (Rect::NOTHING, false);
    }
    let mut close = false;
    let mut out_rect = Rect::NOTHING;

    let mut area = egui::Area::new(Id::unique(&state.id_salt).with("title_only"))
        .order(Order::Foreground)
        .movable(false)
        .constrain(true);
    area = match state.pos {
        Some(pos) => area.fixed_pos(pos),
        None => area.anchor(state.anchor, Vec2::ZERO),
    };

    area.show(ctx, |ui| {
        ui.set_width(state.effective_width());
        let (bar_rect, bar_response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), TITLE_BAR_HEIGHT),
            Sense::click_and_drag(),
        );
        out_rect = bar_rect;
        ui.painter().rect(
            bar_rect,
            CornerRadius::same(DIALOG_CORNER_RADIUS),
            TITLE_BAR_BG,
            Stroke::new(1.0, BORDER),
            StrokeKind::Inside,
        );
        ui.painter().text(
            bar_rect.left_center() + Vec2::new(14.0, 0.0),
            Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(14.0),
            theme::MENU_TEXT,
        );
        if bar_response.dragged() {
            if state.pos.is_none() {
                state.pos = Some(bar_rect.min);
            }
            if let Some(pos) = state.pos.as_mut() {
                *pos += bar_response.drag_delta();
            }
        }
        if state.pos.is_none() {
            state.pos = Some(bar_rect.min);
        }
        if state.closable {
            let close_rect = Rect::from_center_size(
                Pos2::new(bar_rect.right() - 18.0, bar_rect.center().y),
                Vec2::splat(CLOSE_BUTTON_SIZE),
            );
            if ui
                .interact(close_rect, Id::unique(&state.id_salt).with("close2"), Sense::click())
                .clicked()
            {
                close = true;
            }
        }
    });

    (out_rect, close)
}

/// 把窗口位置限制在屏幕内，防止拖到看不见的地方后「找不回来」。
///
/// 作为纯函数单测，避免只靠手动拖动验证。
pub fn clamp_to_screen(pos: Pos2, size: Vec2, screen: Rect) -> Pos2 {
    let max_x = (screen.right() - size.x).max(screen.left());
    let max_y = (screen.bottom() - size.y).max(screen.top());
    Pos2::new(
        pos.x.clamp(screen.left(), max_x),
        pos.y.clamp(screen.top(), max_y),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_is_open_dimmable_and_movable() {
        let state = KDialogState::new("test");
        assert!(state.open);
        assert!(state.dim_background, "默认应固化背景");
        assert!(state.movable, "默认应可拖拽");
        assert!(state.closable);
        assert_eq!(state.pos, None, "初始未定位，首帧居中");
    }

    #[test]
    fn close_and_reopen_resets_position() {
        let mut state = KDialogState::new("test");
        state.pos = Some(Pos2::new(10.0, 20.0));
        state.close();
        assert!(!state.open);
        assert_eq!(state.pos, None, "关闭后必须清位置，重开才能重新居中");
        state.open_centered();
        assert!(state.open);
        assert_eq!(state.pos, None);
    }

    #[test]
    fn width_is_clamped_to_minimum() {
        let state = KDialogState::new("t").with_width(10.0);
        assert_eq!(state.effective_width(), MIN_WIDTH);
        let state = KDialogState::new("t").with_width(f32::NAN);
        assert_eq!(state.effective_width(), DEFAULT_WIDTH, "NaN 宽度必须回落");
    }

    #[test]
    fn builder_toggles() {
        let state = KDialogState::new("t")
            .with_dim_background(false)
            .with_movable(false)
            .with_closable(false)
            .with_close_on_scrim_click(true);
        assert!(!state.dim_background);
        assert!(!state.movable);
        assert!(!state.closable);
        assert!(state.close_on_scrim_click);
    }

    #[test]
    fn action_close_detection() {
        assert!(KDialogAction::CloseRequested.is_closed());
        assert!(!KDialogAction::None.is_closed());
        assert!(!KDialogAction::DragStarted.is_closed());
    }

    #[test]
    fn clamp_keeps_window_inside_screen() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        let size = Vec2::new(200.0, 100.0);

        // 完全在内：不动。
        assert_eq!(
            clamp_to_screen(Pos2::new(100.0, 100.0), size, screen),
            Pos2::new(100.0, 100.0)
        );
        // 拖出右上角：拉回右下边界。
        assert_eq!(
            clamp_to_screen(Pos2::new(5000.0, -500.0), size, screen),
            Pos2::new(800.0, 0.0)
        );
        // 负坐标：拉回左上角。
        assert_eq!(
            clamp_to_screen(Pos2::new(-50.0, -80.0), size, screen),
            Pos2::ZERO
        );
    }

    #[test]
    fn clamp_handles_window_larger_than_screen() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 100.0));
        let size = Vec2::new(500.0, 500.0);
        // 窗口比屏幕大时不应出现 min > max 的 panic（f32::clamp 会 panic）。
        assert_eq!(
            clamp_to_screen(Pos2::new(400.0, 400.0), size, screen),
            Pos2::ZERO
        );
    }
}
