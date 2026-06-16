# ADR-0002: ELF/DWARF 解析策略

## Status

Accepted

## Context

ELF 文件是 A2L 生成的数据源。需要从 ELF 中提取：

1. **符号表**（`.symtab`/`.dynsym`）— 变量名、地址、大小、绑定类型
2. **DWARF 调试信息**（`.debug_info` 等）— 类型信息（基本类型、结构体、数组、枚举）
3. **Section 信息** — `.text`、`.data`、`.bss`、`.rodata` 等的地址和大小

目标平台：Infineon TC3xx（TriCore）、ARM Cortex-R/M（TDA4/S32G）、RISC-V 等。

## Decision

**复用现有 Rust crate 和 DanielT/a2ltool 的成熟实现，不自主重新实现 ELF/DWARF/A2L 标准解析层**：

| 层 | Crate | 理由 |
|---|---|---|
| A2L 标准解析/校验/合并 | `a2lfile` (DanielT) | 覆盖 ASAP2 1.7.1，能读、改、写、检查、合并，避免手写脆弱 parser |
| ELF 解析 | `object` (DanielT 同版本线) | 纯 Rust，支持多架构 ELF，维护活跃 |
| DWARF 解析 | `gimli` (DanielT 同版本线) | DWARF 5 支持，`rustc` 和 `addr2line` 同款底层 |
| ELF → A2L 变量/类型抽取 | 适配 DanielT/a2ltool `debuginfo` 思路 | 直接借鉴已验证的数据模型：变量、类型、数组、结构体、枚举、section |

本项目不追求把 `a2ltool` 的输出格式原样搬过来。DanielT 生态负责“标准正确性”和“ELF/DWARF 事实提取”，rust-a2l 负责“面向标定工程师的人类可读输出”，即 MATLAB 风格 writer。

**数据流**：
```
ELF 文件
  → object::File::parse()        // 解析 ELF 头部 + section 表
  → File::symbols()              // 遍历符号表 → SymbolEntry
  → gimli::Dwarf::load()         // 加载 DWARF section，参考 a2ltool/debuginfo
  → 遍历 DIEs                    // 提取类型信息 → VariableInfo
  → 合并 SymbolEntry + VariableInfo → SymbolRecord
  → A2lBuilder                   // 生成内部可编辑模型
  → MATLAB-style Writer          // 输出人类可读 A2L

已有 A2L
  → a2lfile::load()              // 标准解析/校验，替代手写 parser 主路径
  → 内部 UI 摘要模型              // 前端展示/筛选
  → a2lfile merge/check 或 Writer // 合并/更新/导出
```

## Consequences

- ✅ 站在成熟库肩膀上，专注业务逻辑
- ✅ `a2lfile` + `object` + `gimli` 与 DanielT/a2ltool 保持同一技术路线
- ✅ 支持多架构 ELF（TriCore 需确认 `object` 支持情况，可能需要扩展）
- ✅ A2L 标准 parser/merge 不再依赖本项目早期手写 parser
- ⚠️ DWARF 解析逻辑复杂（DIE 树遍历、类型链解析），应以移植/适配 a2ltool `debuginfo` 为主，不另起炉灶
- ⚠️ 某些编译器（如 Tasking for TriCore）的 DWARF 变体可能需要特殊处理

## References

- DanielT/a2ltool：https://github.com/DanielT/a2ltool
- DanielT/a2lfile：https://github.com/DanielT/a2lfile
- `a2lfile` crate docs：https://docs.rs/a2lfile/3.4.0
- `object` crate docs：https://docs.rs/object/0.38
- `gimli` crate docs：https://docs.rs/gimli/0.33
- ELF 规范：Tool Interface Standard (TIS) Executable and Linking Format
- DWARF 5 标准：http://dwarfstd.org/
