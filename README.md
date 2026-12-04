# Valkyrie

**Ride of the Valkyries** — 面向 Windows 终端的防护与事件响应研究平台。

> **状态：骨架 + 基础能力。** 引擎已完成 YARA 规则匹配、文件/目录扫描、SHA-256 取证哈希与 CLI；驱动、行为检测与云端情报仍为占位。

## 许可声明

本项目采用 **PolyForm Noncommercial License 1.0.0**，属于 **source-available（源码可见）**，**不是 OSI 认证的开源软件**。

- **允许**：个人、研究、实验、测试、教育、公益及政府机构等非商业用途的使用、修改与分发。
- **禁止**：商业用途，包括但不限于出售本软件、商业性再许可、以本软件为基础提供收费服务。
- 完整条款见 [LICENSE](LICENSE)。

> OSI 开源定义第 6 条禁止对使用领域歧视，因此"开源 + 严禁商用"在定义上互斥。本项目诚实标注为 source-available，不主张 open source 标签。

**免责声明**：本项目用于安全研究与防御验证，不提供任何安全保证。使用者应自行评估风险，遵守所在地法律法规。

## 项目定位

覆盖事件全生命周期的三阶段能力：

1. **事前 — 规避与防御**：未知风险规避、行为检测、平台加固、签名验证。
2. **事中 — 遏制与恢复**：进程树终止、网络隔离、文件隔离与回滚、响应剧本。
3. **事后 — 修复与取证**：内存与日志留证、时间线重建、根因分析、规则与剧本回灌。

三阶段构成闭环：事后分析产出规则与响应剧本，回灌事前防御与事中处置。

## 架构原则

**非对称装甲**：重装甲只用于信任根与强制响应这条窄路，其余轻装快反。

| 层 | 职责 | 技术 |
|---|---|---|
| 内核窄路 | 策略执行、篡改防护、强制响应 | C + WDK（最小代码量，EV + WHQL 签名） |
| 用户态引擎 | 扫描、规则匹配、行为检测、响应执行、取证采集 | Rust + yara-x（已接入） |

CLI 用法：

```bash
cargo build --release --manifest-path engine/Cargo.toml -p valkyrie-cli
engine/target/release/valkyrie-cli rules/yara/example.yar <file-or-dir>
```
| 规则层 | 可审计、可共享的检测与响应规则 | YARA / Sigma DSL |
| 云端控制面 | 情报、遥测、规则分发 | Go / Rust |

模块命名：Valkyrie Guard（事前）/ Valkyrie Response（事中）/ Valkyrie Custodian（事后）。

## 信任治理

- 驱动签名：EV 证书 + WHQL，私钥离线 HSM 保管，不入库。
- 制品签名：Sigstore keyless + cosign，透明日志可验证。
- 身份隔离：驱动、引擎、规则三套独立签名身份。
- 工程保障：fuzzing、可复现构建、SBOM、第三方审计。

## 目录结构

```
docs/       设计文档、架构决策、威胁模型、响应剧本
driver/     内核窄路（C + WDK）
engine/     用户态 Rust workspace（crates: core/scanner/rules/behavior/response/forensics）
rules/      YARA / Sigma 规则与响应剧本
cloud/      云端控制面（Go / Rust）
signing/    签名材料策略与 SBOM（私钥不入库）
security/   fuzzing、可复现构建、审计
tests/      样本库、集成测试、威胁模拟
scripts/    构建与发布脚本
.github/    CI 工作流与模板
```

## 参与贡献

见 [CONTRIBUTING.md](CONTRIBUTING.md)。所有提交须携带 DCO 签名（`git commit -s`）。商标使用规则见 [TRADEMARK.md](TRADEMARK.md)。
