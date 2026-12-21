# AGENTS.md — kart 仓库约定

本文件记录自动化 / AI 工具在本仓库开发时必须遵守的约定。

## 换行符（Line Endings）

- 仓库内 **所有文本文件统一使用 LF**，这是唯一规范；不要在仓库里提交 CRLF 文件。
- 仓库根目录有 `.gitattributes`，其中 `* text=auto eol=lf` 规定了文本文件按 LF 规范化，
  `*.rs`、`*.toml`、`*.lock`、`*.md`、`.gitignore` 等显式 `eol=lf`。
- **不要依赖本机 Git 配置**（如 `core.autocrlf=true`）来决定换行。
  Windows 机器上 `core.autocrlf=true` 会让 `git add` 对换行不一致的文件打印
  `LF will be replaced by CRLF` 之类的 warning；正确做法是遵守 `.gitattributes`，
  而不是修改或依赖 `core.autocrlf`。
- 新增或改写文件时，请以 LF 写入；如发现文件被写成 CRLF，先改回 LF 再提交。
- 需要确认文件换行状态时，可运行：

  ```powershell
  git ls-files --eol
  ```

  输出中 `i/lf`（索引）与 `w/lf`（工作区）应一致为 `lf`；出现 `w/crlf` 说明工作区文件需要修正。
- 若索引里已有历史 CRLF 内容，可用以下命令按 `.gitattributes` 重新规范化（由维护者在确认后执行）：

  ```powershell
  git add --renormalize .
  ```

- `.ps1` / `.bat` / `.cmd` 这类 Windows 脚本按 `.gitattributes` 单独要求 CRLF；
  `.png` / `.ico` / `.ttf` / `.otf` 等二进制不做换行转换。

## 其他

- 本项目是 Rust crate（`cargo`），示例 `hello_kart` 用 `cargo run --example hello_kart` 启动。
- 依赖版本须对齐：`Cargo.toml` 中 `egui` 与 `eframe` 要保持同一个大版本，避免出现两份不兼容的 `egui`。
