//! Hello Kart 示例：窗口 + 顶部菜单栏 + 关于对话框。
//!
//! 演示当前工程的 `menu` 与 `kdialog` 组件如何配合：
//! - 窗口顶部是 `menu::kbar::show` 绘制的 VS Code 风格菜单栏；
//! - 菜单只把用户选择折成 [`KMenuAction`] 返回，不产生副作用；
//! - 收到 [`KMenuAction::About`] 后打开 `kdialog::show` 绘制的对话框，
//!   显示 `CARGO_PKG_VERSION` 即当前 kart 版本号。
//!
//! 运行方式：`cargo run --example hello_kart`。

use eframe::egui;
use kart::{
    kdialog, KDialogState, KMenuAction, KMenuBarState, KMenuItem, KMenuSpec, KQuickAction,
    KQuickTint,
};

/// 当前 kart 的版本号（来自 Cargo.toml，随 crate 版本自动更新）。
const KART_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 示例程序入口：打开一个 960×640 的窗口。
fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 640.0])
            .with_title("Hello Kart"),
        ..Default::default()
    };
    eframe::run_native(
        "Hello Kart",
        native_options,
        Box::new(|_cc| Ok(Box::new(HelloKartApp::default()))),
    )
}

/// 示例应用的状态。
struct HelloKartApp {
    /// 菜单栏的跨帧状态（展开哪个菜单、上次的页面标识）。
    menu_state: KMenuBarState,
    /// 关于对话框的跨帧状态（位置 / 是否打开）。
    about_dialog: KDialogState,
}

impl Default for HelloKartApp {
    fn default() -> Self {
        Self {
            menu_state: KMenuBarState::default(),
            // 初始关闭；点「Help -> About」后用 `open_centered` 打开。
            about_dialog: {
                let mut dialog = KDialogState::new("hello_kart_about");
                dialog.open = false;
                dialog
            },
        }
    }
}

impl HelloKartApp {
    /// 本页的菜单结构：一个「Help」菜单，里面有「About」条目。
    fn menus(&self) -> Vec<KMenuSpec> {
        vec![
            KMenuSpec::new("Help").item(
                KMenuItem::new("About", KMenuAction::About).hint("显示当前 kart 的版本号"),
            ),
        ]
    }

    /// 绘制一帧：菜单栏 → 主区域 → 对话框。
    ///
    /// `ui` 是 eframe 传进来的根 `Ui`（无外边距 / 背景），菜单栏与内容区都建在它上面。
    fn ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let menus = self.menus();
        // 菜单栏用 `Panel::top` 建在 `CentralPanel` 之前的同一个根 Ui 上。
        let action = kart::menu::kbar::show(
            ui,
            &mut self.menu_state,
            "hello_kart",
            &menus,
            // 本页不需要右侧主操作位。
            KQuickAction::new("", KMenuAction::None, KQuickTint::Plain).disabled(),
        );

        // main_window 区域：菜单栏下面的主内容区，居中显示 Hello Kart!。
        egui::CentralPanel::default().show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.heading("Hello Kart!");
            });
        });

        // 菜单只返回动作，副作用由调用方处理。
        if action == KMenuAction::About {
            self.about_dialog.open_centered();
        }

        // 对话框浮在 main_window 之上：内容区显示当前 kart 版本号。
        let dialog_action = kdialog::show(&ctx, &mut self.about_dialog, "About Kart", |ui| {
            ui.label(format!("kart version: {KART_VERSION}"));
            ui.add_space(8.0);
            ui.label("Hello Kart! 示例程序");
        });
        if dialog_action.is_closed() {
            self.about_dialog.close();
        }
        // 菜单展开 / 对话框拖拽都需要持续重绘。
        ctx.request_repaint();
    }
}

impl eframe::App for HelloKartApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        HelloKartApp::ui(self, ui);
    }
}
