# ADR-0003: A2L 模块架构设计

## Status

Accepted

## Context

A2L 文件生成是核心输出能力。ASAM MCD-2 MC V1.7.1 定义了几十种元素类型，需要：

1. **完整的 A2L 类型系统** — 标准读写/校验复用 DanielT `a2lfile`，本项目只保留 UI/输出需要的摘要模型
2. **清晰的数据流** — Symbol → A2L Element → A2L Text
3. **格式控制** — 参考 MATLAB 生成的 A2L 风格（可读性优先）
4. **兼容性** — CANape (Vector) 和 INCA (ETAS) 的 IF_DATA 差异

## Decision

### 模块划分

```
src-tauri/src/
├── elf/              # ELF/DWARF 解析（数据源）
│   ├── parser.rs     # ELF 文件加载 + section 解析
│   ├── dwarf.rs      # DWARF 类型信息提取
│   ├── symbols.rs    # 符号表提取
│   └── commands.rs   # Tauri commands
├── database/         # 临时符号 DB（工作台）
│   ├── schema.rs     # 数据结构定义
│   ├── store.rs      # 存储/查询
│   ├── filter.rs     # 筛选/搜索
│   └── commands.rs   # Tauri commands
├── a2l/              # A2L 生成/编辑
│   ├── asap2.rs      # 标准常量/类型映射
│   ├── types/        # A2L 数据结构
│   │   ├── measurement.rs
│   │   ├── characteristic.rs
│   │   ├── axis.rs
│   │   └── compu_method.rs
│   ├── builder.rs    # 从选中符号构建 A2L
│   ├── parser.rs     # A2L 解析（增量更新）
│   ├── merger.rs     # A2L 合并
│   ├── writer.rs     # A2L 文本输出（MATLAB 风格）
│   └── commands.rs   # Tauri commands
└── export/           # 兼容性导出
    ├── canape.rs     # CANape IF_DATA 处理
    ├── inca.rs       # INCA IF_DATA 处理
    └── commands.rs   # Tauri commands
```

### 标准正确性与输出格式分层

- **标准层**：使用 DanielT `a2lfile` 解析、校验、合并已有 A2L，避免维护脆弱的手写 parser
- **抽取层**：ELF/DWARF 变量和类型抽取参考 DanielT `a2ltool`，不重新发明 DIE/type reader
- **展示层**：本项目内部 `A2lProject`/`SymbolRecord` 是面向 UI 和导出摘要的工作模型，不作为完整 ASAP2 AST
- **输出层**：保留自研 writer，目标是 MATLAB 生成风格，而不是 `a2lfile` 默认格式

### 输出格式原则（MATLAB 风格）

- 关键字大写，BEGIN/END 块明确配对
- 每个元素之间空一行
- 带 `/* ... */` 注释（变量名、地址）
- 一致缩进（4 空格层级）
- 地址格式 `0x%08X`

### 兼容性策略

- 核心 A2L 生成不依赖特定工具
- IF_DATA 块通过 `export/` 层按需注入
- CANape → Vector 格式 IF_DATA（XCP/CCP 配置）
- INCA → ETAS 格式 IF_DATA

## Consequences

- ✅ 模块边界清晰，可独立开发和测试
- ✅ `database/` 是前后端交互的核心枢纽
- ✅ `writer.rs` 独立，可随时切换输出格式
- ⚠️ A2L 类型系统庞大，需要渐进式实现
- ⚠️ A2L 解析器（`parser.rs`）复杂度高，优先级低于生成器

## References

- ASAM MCD-2 MC V1.7.1 规范
- MATLAB `rtw` 生成的 A2L 文件样例
- CANape A2L 导入要求文档
- INCA A2L 导入要求文档
