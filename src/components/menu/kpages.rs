//! 通用示例：每页该显示哪些菜单（纯数据）。
//!
//! 为什么单独一个文件：菜单结构属于「页面知识」（哪一页能做什么），绘制在 `kbar.rs`。
//! 分开之后，调整菜单项不用碰绘制代码，调整绘制也不影响菜单结构。
//!
//! 三条约定：
//! - 各页保持同一组菜单结构，页面差异只体现在 `enabled` 与悬停说明上；
//! - 每页至多一个「主操作位」（[`KPageMenu::quick`]），所以主入口不会同时出现在下拉菜单里；
//! - 置灰条目必须带 hint 说明原因，否则用户只知道点不动、不知道为什么。
//!
//! 这些页面是组件的**参考用法**：调用方可以照抄结构，也可以完全自定义菜单。

use super::{KMenuAction, KMenuItem, KMenuNode, KMenuSpec, KQuickAction, KQuickTint};

/// 一页的菜单栏内容。
pub struct KPageMenu {
    /// 页面标识：菜单栏据此在换页时自动收起。
    pub tag: &'static str,
    pub menus: Vec<KMenuSpec>,
    /// 右侧主操作位：整页唯一的主入口。
    pub quick: KQuickAction,
}

/// 首页：主操作位是「＋ 新建」，文件菜单里因此不再重复放一份。
pub fn home_menu(recording_active: bool, naming: bool, accounts_open: bool) -> KPageMenu {
    let enabled = !recording_active && !naming;
    let hint = if recording_active {
        "录制中不能新建，请先完成本次录制"
    } else if naming {
        "已经有一个待命名的自动化：先回车创建，或按 Esc 取消"
    } else {
        "新建一个空白自动化并开始录制"
    };
    KPageMenu {
        tag: "home",
        menus: vec![
            file_menu(None, None, accounts_open),
            view_menu(fit_item(false, "先在画布页打开一个自动化，才能适应视图")),
            help_menu(),
        ],
        quick: KQuickAction::new("＋ 新建自动化", KMenuAction::NewAutomation, KQuickTint::Accent)
            .hint(hint)
            .with_enabled(enabled),
    }
}

/// 画布页：主操作位是「● 开始录制」；返回列表放文件菜单（它不是主入口）。
pub fn session_menu(recording_active: bool, has_steps: bool, accounts_open: bool) -> KPageMenu {
    let start_hint = if recording_active {
        "正在录制，请先完成本次录制"
    } else {
        "先保存当前会话，再倒计时开始录制"
    };
    let back = KMenuItem::new("返回列表", KMenuAction::Back).hint(if recording_active {
        "录制中不可返回列表，请先完成录制"
    } else {
        "保存备注后回到自动化列表"
    });
    let back = if recording_active {
        back.disabled()
    } else {
        back
    };
    KPageMenu {
        tag: "session",
        menus: vec![
            // 画布页的会话还开着：此时新建会覆盖它并丢掉尚未落盘的备注，所以只置灰。
            file_menu(
                Some(
                    KMenuItem::new("新建自动化", KMenuAction::NewAutomation)
                        .disabled()
                        .hint("画布页的会话还没关闭：先「返回列表」再新建"),
                ),
                Some(back),
                accounts_open,
            ),
            view_menu(fit_item(has_steps, "当前会话还没有步骤，没有可适应的内容")),
            help_menu(),
        ],
        quick: KQuickAction::new("● 开始录制", KMenuAction::StartRecording, KQuickTint::Danger)
            .hint(start_hint)
            .with_enabled(!recording_active),
    }
}

/// 设置页：主操作位是「← 返回」。
pub fn settings_menu(accounts_open: bool) -> KPageMenu {
    KPageMenu {
        tag: "settings",
        menus: vec![
            file_menu(
                Some(
                    KMenuItem::new("新建自动化", KMenuAction::NewAutomation)
                        .disabled()
                        .hint("设置页不新建自动化：先「返回」再新建"),
                ),
                None,
                accounts_open,
            ),
            view_menu(fit_item(false, "先在画布页打开一个自动化，才能适应视图")),
            help_menu(),
        ],
        quick: KQuickAction::new("← 返回", KMenuAction::Back, KQuickTint::Plain)
            .hint("返回上一页；未保存的改动会被丢弃"),
    }
}

/// `文件`：结构在各页一致，差异只在「新建/返回」是否出现、是否置灰。
fn file_menu(
    new_automation: Option<KMenuItem>,
    back: Option<KMenuItem>,
    accounts_open: bool,
) -> KMenuSpec {
    let mut items: Vec<KMenuNode> = Vec::with_capacity(6);
    for item in [new_automation, back].into_iter().flatten() {
        items.push(KMenuNode::Item(item));
    }
    items.push(KMenuNode::Item(
        KMenuItem::new("设置", KMenuAction::OpenSettings).hint("模型协议、端点、API Key 与模型清单"),
    ));
    items.push(KMenuNode::Item(
        KMenuItem::new("账号与模型…", KMenuAction::OpenAccounts)
            .hint("新增账号、刷新模型、选择默认模型")
            // 窗口已经开着时打勾：让「这一项是把那个窗口叫出来」变得可发现。
            .checked(accounts_open),
    ));
    items.push(KMenuNode::Separator);
    items.push(KMenuNode::Item(
        KMenuItem::new("退出", KMenuAction::Quit).hint("退出程序（录制中会先结束录制再退出）"),
    ));
    KMenuSpec {
        title: "文件",
        items,
    }
}

/// `视图`：适应视图 + 刷新列表。
fn view_menu(fit: KMenuItem) -> KMenuSpec {
    KMenuSpec {
        title: "视图",
        items: vec![
            KMenuNode::Item(fit),
            KMenuNode::Item(
                KMenuItem::new("刷新列表", KMenuAction::RescanStorage)
                    .hint("重新读取磁盘上的列表（不修改任何文件）"),
            ),
        ],
    }
}

/// `帮助`：关于。
fn help_menu() -> KMenuSpec {
    KMenuSpec {
        title: "帮助",
        items: vec![KMenuNode::Item(
            KMenuItem::new("关于", KMenuAction::About).hint("版本号与数据目录"),
        )],
    }
}

/// 「适应视图」条目：只有画布页且已有步骤时才可用。
fn fit_item(enabled: bool, disabled_hint: &'static str) -> KMenuItem {
    let item = KMenuItem::new("适应视图", KMenuAction::FitView);
    if enabled {
        item.hint("把画布缩放到所有卡片都可见")
    } else {
        item.disabled().hint(disabled_hint)
    }
}
