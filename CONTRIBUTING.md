# 贡献指南

## 项目愿景

Valkyrie 是一个面向 Windows 终端的防护与事件响应研究平台，采用非对称架构：内核窄路执行强制策略，用户态轻装承载检测、规则与取证。贡献应保持这一边界——**不要把智能逻辑搬进内核，不要把强制响应完全交给用户态**。

## 许可与贡献

- 提交 PR 即表示你同意贡献内容按本项目的 [PolyForm Noncommercial License 1.0.0](LICENSE) 许可。
- 你确认有权提交这些贡献，且贡献不引入与本项目许可冲突的第三方代码。
- 请勿混入采用 GPL/AGPL/SSPL/BUSL 或 CC BY-NC 等许可的代码，除非事先在 Issue 中讨论并获得维护者同意。

## DCO 签名要求

所有提交必须携带 Developer Certificate of Origin 签名：

```bash
git commit -s -m "feat(scanner): add PE header parser"
```

签名后每行 commit message 末尾会附加：`Signed-off-by: Your Name <email@example.com>`

DCO 全文见 <https://developercertificate.org/>。CI 将自动校验，未签名的 PR 不予合并。

## 开发环境

- **engine/**：Rust stable + Cargo（`rustfmt`、`clippy` 必须通过）
- **driver/**：Windows Driver Kit（WDK），仅在 Windows 上构建
- **cloud/**：Go 1.22+（或按 crate 实际的 Rust 要求）
- **rules/**：YARA / Sigma 规则，需在测试样本上验证

## 分支策略

- `main`：稳定基线，仅通过 PR 合入
- `dev`：开发集成分支
- `feat/*`、`fix/*`：特性与修复分支

## 提交规范

采用 Conventional Commits：

```
feat(scope): 新功能
fix(scope): 修复
docs: 文档
refactor: 重构
test: 测试
chore: 杂项
```

## 代码规范

- Rust：`cargo fmt --check` 与 `cargo clippy -- -D warnings` 必须通过。
- C/WDK：遵守 SAL 注解、内核代码最小化原则，禁止在内核做复杂解析。
- 新增解析逻辑必须配套 fuzzing 目标，置于 `security/fuzzing/`。
- 所有检测规则须附样本来源与误报评估，置于 `docs/threat-model/` 说明。

## 不接受的 PR 类型

- 将全盘扫描或启发式逻辑迁入内核驱动。
- 移除或削弱签名验证、可复现构建、DCO 检查。
- 引入未经审查的闭源二进制依赖。
- 携带真实恶意样本入库（样本仅存于 `tests/fixtures/` 且须脱敏或非功能性）。
- 以商业化为目的的许可变更请求（请走单独协商渠道）。

## 行为准则

参与贡献即表示遵守友好、尊重、技术导向的协作原则。人身攻击、冒充官方、恶意提交将被拒绝并可能封禁。
