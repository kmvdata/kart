//! VS Code 风格的窗口顶部菜单栏：类型与动作定义。
//!
//! 职责与边界：
//! - 本模块只描述「有哪些菜单 / 条目」并（在 `kbar.rs` 里）绘制菜单栏与下拉面板，
//!   产出一个 [`KMenuAction`]；
//! - 展开 / 收起状态由调用方跨帧持有（[`KMenuBarState`]），绘制函数保持无状态、可重复调用；
//! - 菜单本身不执行任何副作用：它只把用户的选择折成一个动作交回调用方。
//!
//! 文件划分：
//! - `mod.rs`：类型与动作；
//! - `kbar.rs`：菜单条 + 下拉面板的绘制与交互；
//! - `kpages.rs`：每页显示哪些菜单（纯数据）。

pub mod kbar;
pub mod kpages;

/// 菜单栏产出的动作。
///
/// 组件不关心动作的语义，只负责把「用户点了哪一项」折叠成一个枚举值；
/// 具体如何处理由调用方决定，这样菜单不会成为第二条副作用路径。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KMenuAction {
    /// 本帧没有选择任何条目。
    #[default]
    None,
    /// 新建（内联命名条由调用方展开）。
    NewAutomation,
    /// 打开设置页。
    OpenSettings,
    /// 打开「账号与模型」窗口。
    OpenAccounts,
    /// 返回上一页。
    Back,
    /// 重新扫描存储 / 刷新列表。
    RescanStorage,
    /// 开始录制当前会话。
    StartRecording,
    /// 适应视图。
    FitView,
    /// 关于对话框。
    About,
    /// 退出程序。
    Quit,
}

/// 下拉面板里的一个可点击条目。
///
/// 为什么置灰条目不隐藏：隐藏会让菜单位置每帧变化，用户下一次找不到它；
/// 置灰 + [`KMenuItem::hint`] 才能回答「为什么点不动」。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KMenuItem {
    pub label: &'static str,
    pub action: KMenuAction,
    /// 置灰时仍然绘制，只是点击不生效。
    pub enabled: bool,
    /// 打勾（例如窗口已经打开时）。
    pub checked: bool,
    /// 悬停说明；置灰时这里是用户唯一的解释来源。
    pub hint: &'static str,
}

impl KMenuItem {
    pub fn new(label: &'static str, action: KMenuAction) -> Self {
        Self {
            label,
            action,
            enabled: true,
            checked: false,
            hint: "",
        }
    }

    /// 悬停说明（禁用时写清禁用原因）。
    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

/// 下拉面板里的一行：条目或分隔线。
pub enum KMenuNode {
    Item(KMenuItem),
    /// 分组用的分隔线（不参与交互）。
    Separator,
}

/// 一个下拉菜单（标题 + 条目列表）。
pub struct KMenuSpec {
    pub title: &'static str,
    pub items: Vec<KMenuNode>,
}

impl KMenuSpec {
    pub fn new(title: &'static str) -> Self {
        Self {
            title,
            items: Vec::new(),
        }
    }

    /// 追加一个条目。
    pub fn item(mut self, item: KMenuItem) -> Self {
        self.items.push(KMenuNode::Item(item));
        self
    }

    /// 追加一条分隔线。
    pub fn separator(mut self) -> Self {
        self.items.push(KMenuNode::Separator);
        self
    }
}

/// 右侧主操作位的配色倾向。
///
/// 本模块只表达「这是主按钮 / 危险操作 / 普通按钮」，具体颜色由 `kbar.rs` 映射到 theme。
pub enum KQuickTint {
    /// 主行动（强调色底）。
    Accent,
    /// 危险 / 高强度操作（红色文字）。
    Danger,
    /// 普通按钮。
    Plain,
}

/// 菜单栏右侧的主操作位。
///
/// 为什么单独存在：设置、开始录制、返回这类「必须有主入口」的操作放在这里，
/// 下拉菜单里就不再重复出现，避免同一动作有两个按钮。
pub struct KQuickAction {
    pub label: &'static str,
    pub action: KMenuAction,
    pub enabled: bool,
    pub tint: KQuickTint,
    /// 悬停说明；置灰时写清原因。
    pub hint: &'static str,
}

impl KQuickAction {
    /// 一个可用的普通主操作位。
    pub fn new(label: &'static str, action: KMenuAction, tint: KQuickTint) -> Self {
        Self {
            label,
            action,
            enabled: true,
            tint,
            hint: "",
        }
    }

    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    /// 按条件设置是否可用；`false` 时置灰。
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 无主操作位时使用。
    pub fn none() -> Self {
        Self {
            label: "",
            action: KMenuAction::None,
            enabled: false,
            tint: KQuickTint::Plain,
            hint: "",
        }
    }
}

/// 菜单栏的跨帧状态（由调用方持有）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KMenuBarState {
    /// 当前展开的菜单下标（`menus` 里的位置）；`None` 表示全部收起。
    pub open: Option<usize>,
    /// 上次绘制菜单栏的页面标识：换页时据此自动收起，
    /// 免得「上一页某个位置展开着」在新页面上误展开另一个菜单。
    pub page: Option<&'static str>,
}
