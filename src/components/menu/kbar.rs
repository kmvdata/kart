//! 顶部菜单栏的绘制：菜单条 + 下拉面板。
//!
//! 职责与边界：
//! - 只把用户的选择折叠成一个 [`KMenuAction`] 返回，不执行任何动作；
//! - 颜色与尺寸一律取 [`crate::theme`] 的常量（theme 是唯一配色来源），本模块不写字面量配色。
//!
//! egui 0.38 的两个要点：
//! 1. 菜单条用 `egui::Panel::top` 建在页面 `CentralPanel` **之前**的同一个根 `Ui` 上，
//!    否则页面的面板会先占满空间、把它盖在下面；
//! 2. 下拉面板用 `Area` + `Order::Foreground` 单独成层，才能浮在页面内容之上
//!    （`egui::Window` 自带标题栏与关闭按钮，不适合做菜单）。

use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Margin, Order, Pos2, Rect, Sense, Stroke, Vec2,
};

use super::{KMenuAction, KMenuBarState, KMenuItem, KMenuNode, KMenuSpec, KQuickAction, KQuickTint};
use crate::theme;

/// 菜单条左右留白。
const BAR_PADDING: f32 = 6.0;
/// 单个菜单标题的左右内边距（文字之外的可点击余量）。
const TITLE_PADDING: f32 = 12.0;
/// 右侧主操作按钮的左右内边距。
const QUICK_PADDING: f32 = 14.0;
/// 下拉面板最小宽度。
const POPUP_MIN_WIDTH: f32 = 180.0;
/// 勾选列宽度：所有行的文字都从这一列之后开始，勾选与否不会让文字左右跳。
const POPUP_CHECK_COLUMN: f32 = 24.0;
/// 勾选标记的水平中心（相对行左边界）。
const POPUP_CHECK_ICON_X: f32 = 12.0;
/// 下拉面板右侧留白。
const POPUP_RIGHT_PADDING: f32 = 14.0;
/// 分隔线占用的行高。
const SEPARATOR_HEIGHT: f32 = 9.0;

/// 绘制一帧菜单栏，返回本帧用户选中的动作（没有则 [`KMenuAction::None`]）。
///
/// - `state`：跨帧状态（展开哪个菜单、上次的页面标识）；
/// - `page_tag`：页面标识，用于换页自动收起；
/// - `menus`：本页的菜单列表（见 [`super::kpages`]）；
/// - `quick`：右侧主操作位，每页至多一个主入口；不需要时传 [`KQuickAction::none`]。
pub fn show(
    ui: &mut egui::Ui,
    state: &mut KMenuBarState,
    page_tag: &'static str,
    menus: &[KMenuSpec],
    quick: KQuickAction,
) -> KMenuAction {
    // 换页自动收起：菜单记录的是「上一页某个位置展开着」，跨页保留会误展开另一页的菜单。
    if state.page != Some(page_tag) {
        state.page = Some(page_tag);
        state.open = None;
    }

    let mut action = KMenuAction::None;

    let frame = egui::Frame::NONE.fill(theme::MENU_BG);
    egui::Panel::top("kart_menu_bar")
        .frame(frame)
        .show(ui, |ui| {
            let (bar_rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), theme::MENU_BAR_HEIGHT),
                Sense::hover(),
            );
            let font = FontId::proportional(theme::MENU_FONT_SIZE);
            let title_rects = layout_titles(ui, bar_rect, menus, &font);

            // 指针/键盘状态只读一次：标题点击与「点击面板外收起」必须基于同一份判断，
            // 否则会出现同一帧既展开又立刻收起。
            let (pointer_pos, pointer_pressed, escape) = ui.ctx().input(|input| {
                (
                    input.pointer.interact_pos(),
                    input.pointer.any_pressed(),
                    input.key_pressed(egui::Key::Escape),
                )
            });
            let mut opened_this_frame = false;
            let painter = ui.painter().clone();

            // ---- 菜单标题 ----
            for (index, spec) in menus.iter().enumerate() {
                let rect = title_rects[index];
                // egui 0.38 把 `Ui::id` 改名为 `Ui::scope_id`：用旧名会留下弃用警告。
                let response = ui.interact(
                    rect,
                    ui.scope_id().with(("kart_menu_title", index)),
                    Sense::click(),
                );

                // 已展开时把鼠标滑到别的标题 → 直接切换（VS Code 行为），
                // 用户不必先点一下收起、再点一下展开。
                let mut switched = false;
                if response.hovered() && state.open.is_some() && state.open != Some(index) {
                    state.open = Some(index);
                    switched = true;
                }
                let is_open = state.open == Some(index);

                if is_open {
                    painter.rect_filled(rect, CornerRadius::same(4), theme::MENU_ITEM_ACTIVE);
                } else if response.hovered() {
                    painter.rect_filled(rect, CornerRadius::same(4), theme::MENU_ITEM_HOVER);
                }
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    spec.title,
                    font.clone(),
                    theme::MENU_TEXT,
                );
                if is_open {
                    // 展开时在菜单条底边画强调色下划线：最省字的「当前展开哪一个」指示。
                    let y = bar_rect.bottom() - 1.0;
                    painter.line_segment(
                        [Pos2::new(rect.left() + 4.0, y), Pos2::new(rect.right() - 4.0, y)],
                        Stroke::new(2.0, theme::ACCENT),
                    );
                }

                if response.clicked() {
                    if is_open && !switched {
                        state.open = None;
                    } else {
                        state.open = Some(index);
                        opened_this_frame = true;
                    }
                }
            }

            // ---- 右侧主操作位 ----
            if quick.label.is_empty() && !quick.enabled && matches!(quick.action, KMenuAction::None) {
                // 没有主操作位：不画任何东西，但仍要往下走下拉面板逻辑。
            } else {
                let quick_width = text_width(ui, quick.label, &font) + QUICK_PADDING * 2.0;
                let quick_rect = Rect::from_min_size(
                    Pos2::new(
                        bar_rect.right() - BAR_PADDING - quick_width,
                        bar_rect.top() + (bar_rect.height() - theme::MENU_ROW_HEIGHT) * 0.5,
                    ),
                    Vec2::new(quick_width, theme::MENU_ROW_HEIGHT),
                );
                let quick_response = ui
                    .interact(
                        quick_rect,
                        ui.scope_id().with("kart_menu_quick"),
                        Sense::click(),
                    )
                    .on_hover_text(quick.hint);
                let (fill, text_color) = quick_colors(&quick, quick_response.hovered());
                painter.rect_filled(quick_rect, CornerRadius::same(4), fill);
                painter.text(
                    quick_rect.center(),
                    Align2::CENTER_CENTER,
                    quick.label,
                    font.clone(),
                    text_color,
                );
                if quick_response.clicked() && quick.enabled {
                    action = quick.action;
                }
            }

            // ---- 下拉面板 ----
            let Some(open) = state.open else {
                return;
            };
            let Some(spec) = menus.get(open) else {
                // 页面换了菜单数量（例如新增组），旧下标失效：直接收起。
                state.open = None;
                return;
            };
            let popup_pos = Pos2::new(title_rects[open].left(), bar_rect.bottom() + 1.0);
            let width = popup_width(ui, spec, &font);
            let ctx = ui.ctx().clone();
            let (popup_rect, picked) = show_popup(&ctx, open, popup_pos, width, spec);
            if let Some(picked) = picked {
                action = picked;
                state.open = None;
                return;
            }

            // 收起条件：Esc，或点击既不在面板内、也不在任一菜单标题上的位置。
            // 用「排除法」而不是「点到了空白」，是因为面板里的行点击必须留给行本身处理：
            // 同一帧既展开又立刻收起，往往就是漏掉了「点击点在面板内」这条判断。
            let clicked_outside = pointer_pressed
                && !opened_this_frame
                && pointer_pos.is_some_and(|pos| {
                    !popup_rect.contains(pos) && !title_rects.iter().any(|r| r.contains(pos))
                });
            if escape || clicked_outside {
                state.open = None;
            }
        });

    action
}

/// 计算每个菜单标题的矩形：宽度按文字实际宽度 + 左右内边距。
fn layout_titles(ui: &egui::Ui, bar: Rect, menus: &[KMenuSpec], font: &FontId) -> Vec<Rect> {
    let mut rects = Vec::with_capacity(menus.len());
    let mut x = bar.left() + BAR_PADDING;
    for spec in menus {
        let width = text_width(ui, spec.title, font) + TITLE_PADDING * 2.0;
        rects.push(Rect::from_min_size(
            Pos2::new(x, bar.top() + (bar.height() - theme::MENU_ROW_HEIGHT) * 0.5),
            Vec2::new(width, theme::MENU_ROW_HEIGHT),
        ));
        x += width;
    }
    rects
}

/// 文字宽度（点）：自绘菜单需要先知道多宽，才能给出正确的可点击矩形。
fn text_width(ui: &egui::Ui, text: &str, font: &FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font.clone(), theme::MENU_TEXT)
        .size()
        .x
}

/// 主操作位的 (底色, 文字色)。
fn quick_colors(quick: &KQuickAction, hovered: bool) -> (Color32, Color32) {
    let hovered = hovered && quick.enabled;
    match quick.tint {
        KQuickTint::Accent => (
            if hovered {
                theme::ACCENT
            } else {
                theme::ACCENT_DIM
            },
            theme::MENU_TEXT,
        ),
        KQuickTint::Danger => (
            if hovered {
                theme::CARD_BG_HOVER
            } else {
                theme::CARD_BG
            },
            if quick.enabled {
                theme::ERROR
            } else {
                theme::TEXT_DIM
            },
        ),
        KQuickTint::Plain => (
            if hovered {
                theme::MENU_ITEM_HOVER
            } else {
                theme::CARD_BG
            },
            theme::MENU_TEXT,
        ),
    }
}

/// 绘制下拉面板，返回 (面板矩形, 被点击的条目动作)。
///
/// 面板矩形要交回调用方：判断「点击是否在面板外」只能用它，
/// 不能用「有没有悬停」之类的近似判断（那会把面板内的行点击误判成外部点击）。
fn show_popup(
    ctx: &egui::Context,
    index: usize,
    pos: Pos2,
    width: f32,
    spec: &KMenuSpec,
) -> (Rect, Option<KMenuAction>) {
    let mut picked = None;
    let area = egui::Area::new(Id::unique(("kart_menu_popup", index)))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            let frame = egui::Frame::new()
                .fill(theme::MENU_POPUP_BG)
                .stroke(Stroke::new(1.0, theme::MENU_POPUP_STROKE))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(4, 5));
            frame.show(ui, |ui| {
                // 行间距交给每行自己留白，否则 hover 高亮块之间会出现缝隙。
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.set_width(width);
                for node in &spec.items {
                    match node {
                        KMenuNode::Separator => paint_separator(ui, width),
                        KMenuNode::Item(item) => {
                            if picked.is_none() && paint_item(ui, width, item) {
                                picked = Some(item.action);
                            }
                        }
                    }
                }
            });
        });
    (area.response.rect, picked)
}

/// 绘制一个条目，返回是否被点击（置灰条目永远返回 false）。
fn paint_item(ui: &mut egui::Ui, width: f32, item: &KMenuItem) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, theme::MENU_ROW_HEIGHT), Sense::click());
    let painter = ui.painter().clone();

    if response.hovered() && item.enabled {
        painter.rect_filled(rect, CornerRadius::same(4), theme::MENU_ITEM_HOVER);
    }

    let color = if !item.enabled {
        theme::TEXT_DIM
    } else if item.action == KMenuAction::Quit {
        // 危险项（退出）用错误色，和「删除」的视觉约定一致。
        theme::ERROR
    } else {
        theme::MENU_TEXT
    };
    let font = FontId::proportional(theme::MENU_FONT_SIZE);
    if item.checked {
        painter.text(
            rect.left_center() + Vec2::new(POPUP_CHECK_ICON_X, 0.0),
            Align2::CENTER_CENTER,
            "✓",
            font.clone(),
            theme::ACCENT,
        );
    }
    painter.text(
        rect.left_center() + Vec2::new(POPUP_CHECK_COLUMN, 0.0),
        Align2::LEFT_CENTER,
        item.label,
        font,
        color,
    );

    // 置灰时 hint 是用户唯一的信息来源，必须挂在悬停上（空 hint 不弹空提示框）。
    let response = if item.hint.is_empty() {
        response
    } else {
        response.on_hover_text(item.hint)
    };
    response.clicked() && item.enabled
}

/// 绘制分组分隔线。
fn paint_separator(ui: &mut egui::Ui, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, SEPARATOR_HEIGHT), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment(
        [
            Pos2::new(rect.left() + 6.0, y),
            Pos2::new(rect.right() - 6.0, y),
        ],
        Stroke::new(1.0, theme::MENU_POPUP_STROKE),
    );
}

/// 面板宽度：最长条目 + 勾选列 + 右侧留白，并保证不低于最小宽度。
fn popup_width(ui: &egui::Ui, spec: &KMenuSpec, font: &FontId) -> f32 {
    let mut width = POPUP_MIN_WIDTH;
    for node in &spec.items {
        if let KMenuNode::Item(item) = node {
            let needed = text_width(ui, item.label, font) + POPUP_CHECK_COLUMN + POPUP_RIGHT_PADDING;
            width = width.max(needed);
        }
    }
    width
}
