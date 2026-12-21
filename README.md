# kart

基于 Rust 的 GUI 跨平台开发组件库（egui 0.38）。

当前版本 `0.0.1`，提供：

- `kdialog` — 自绘对话框基座：可拖拽标题栏、背景固化（遮罩）、Esc / 遮罩关闭、
  内容区滚动与偏移，以及全局提示器 `Notifier`（模态错误 / 警告框 + 非模态提示条）。
- `menu` — VS Code 风格的自绘顶部菜单栏：菜单条、下拉面板、右侧主操作位，
  状态由调用方跨帧持有（`KMenuBarState`），只把选择折成 `KMenuAction` 返回。
- `theme` — 组件共用的配色与尺寸常量。

```rust
use kart::{KDialogAction, KDialogState};

let mut dialog = KDialogState::new("confirm");
let action = kart::kdialog::show(ctx, &mut dialog, "确认删除", |ui| {
    ui.label("确定删除吗？");
});
if action.is_closed() {
    dialog.close();
}
```
