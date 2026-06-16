# ADR-0001: Rust + Tauri 技术栈选型

## Status

Accepted

## Context

需要开发一个 A2L 文件制作工具，核心需求：

1. **ELF/DWARF 解析** — 从编译产物提取变量符号、类型、地址信息
2. **A2L 文件生成** — 符合 ASAM MCD-2 MC 标准，兼容 CANape/INCA
3. **GUI 界面** — 现代桌面应用，支持变量浏览、筛选、选择
4. **跨平台** — 主要面向 macOS，预留 Windows/Linux 支持
5. **性能** — 处理大型 ELF 文件（TC3xx/TDA4 等 SoC 的产物可达数十 MB）

## Decision

选择 **Rust + Tauri 2** 技术栈：

- **Rust 后端**：内存安全 + 原生性能，成熟的 ELF/DWARF 解析生态（`object`、`gimli` crate），对标定工程师"踩内存"零容忍
- **Tauri 2**：前端用 React + TypeScript（Web 技术栈人才充裕），后端纯 Rust，前后端通过 IPC 命令通信，架构清晰
- **不选 Electron**：Tauri 打包体积小（~5MB vs ~150MB），内存占用低，不捆绑 Chromium
- **不选 纯 CLI**：标定工程师需要可视化浏览变量树、搜索筛选、预览 A2L 输出

## Consequences

- ✅ 前后端严格分离，后端可独立测试（`cargo test`），前端可独立开发（Vite dev server）
- ✅ Tauri 的 Rust 后端天然支持多线程，ELF 解析不阻塞 UI
- ⚠️ Tauri 2 仍处于活跃开发期，部分 API 可能变动
- ⚠↔ 团队需要 Rust + React/TS 两种技能栈
- ⚠️ 应用签名和公证（macOS Notarization）需要额外配置

## References

- Tauri 2 文档：https://v2.tauri.app/
- `object` crate：https://docs.rs/object
- `gimli` crate：https://docs.rs/gimli
- ASAM MCD-2 MC V1.7.1 规范
