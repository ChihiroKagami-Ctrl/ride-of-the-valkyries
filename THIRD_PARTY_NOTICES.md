# 第三方声明 / Third-party notices

## 当前状态

项目已引入以下直接第三方依赖，均经许可审查通过：

| Crate | 版本 | 许可 | 用途 |
|---|---|---|---|
| `yara-x` | 1.25.0 | BSD-3-Clause | `valkyrie-rules` 的 YARA 规则编译与匹配 |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 | `valkyrie-forensics` 的证据哈希 |

Go 控制面目前仅使用标准库，无外部依赖。传递依赖的完整清单须在发布前用下方命令生成并纳入本文件。

## 生成方式

Rust 依赖使用 `cargo-about` 生成完整清单：

```bash
cargo install cargo-about
cargo about generate about.hjson > THIRD_PARTY_NOTICES.md
```

Go 依赖使用 `go-licenses`：

```bash
go install github.com/google/go-licenses@latest
go-licenses report ./... > THIRD_PARTY_NOTICES_GO.md
```

## 许可兼容性策略

本项目采用 PolyForm Noncommercial 1.0.0（source-available，禁止商用）。依赖准入规则：

| 许可类型 | 是否允许 | 说明 |
|---|---|---|
| MIT / Apache-2.0 / BSD / ISC / MPL-2.0 | 允许 | 宽松许可，保留原始声明即可 |
| LGPL | 谨慎 | 动态链接可用，需法务复核 |
| GPL / AGPL / SSPL / BUSL | 禁止 | 强传染或与商用限制冲突，不得直接吸收 |
| CC BY-NC | 禁止 | CC 协议不适用于软件，无专利条款 |

## 审查要求

- 每次引入新依赖前，须确认其许可在本表允许范围内。
- 依赖的传递依赖同样纳入审查，不得只看直接依赖。
- 生成清单须在 PR 中随依赖变更一同更新。
- 发现许可冲突时，停止合入并在 Issue 中讨论替代方案。

## 署名保留

所有第三方依赖的原始版权声明与许可文本须随分发保留，不得移除或修改。
