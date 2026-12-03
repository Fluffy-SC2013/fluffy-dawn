<!--
感谢贡献！请先阅读 CONTRIBUTING.md 的 Commit 规范与 PR 规范。
标题必须符合 Conventional Commits，例如：
  feat(scp): record native package origin
  fix(ui): keep title bar controls visible after theme switch
-->

## 摘要

<!-- 用 1–3 句话说明这个 PR 解决什么问题，以及用户可见的行为变化。 -->

## 关联 Issue

<!-- 使用 Closes #123 / Fixes #123；没有 Issue 时说明背景与动机。 -->

Closes #

## 变更类型

- [ ] `feat`：新功能
- [ ] `fix`：缺陷修复
- [ ] `refactor`：不改变行为的重构
- [ ] `perf`：性能优化
- [ ] `test`：测试
- [ ] `docs`：文档
- [ ] `build` / `ci`：构建或 CI
- [ ] `chore`：维护

## 具体改动

<!-- 列出关键模块、数据/接口/`.scp` schema 变化，以及为什么这样改。 -->

-

## 验证

<!-- 粘贴实际运行的命令与结果；没有运行的检查请注明原因。 -->

- [ ] `cargo fmt --all --check`
- [ ] `cargo check --workspace`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test -p dawn-app -p dawn-store -p dawn-theme -p dawn-scp -p dawn-platform`
- [ ] 手动 UI 检查：深/浅主题、zh-CN/en-US、1024×680 最小窗口
- [ ] 未启动游戏；未写入真实存档

命令与结果：

```text
# paste output here
```

## UI 变更截图

<!-- 仅 UI 变更需要；请附亮色与暗色主题截图，标注窗口尺寸。 -->

## 风险与回滚

<!-- 是否修改 .scp / 库存 / 原生包目标目录 / 主题 token？如何回滚？ -->

- 风险：
- 回滚方式：

## 检查清单

- [ ] PR 标题符合 Conventional Commits，且与最终 squash commit 标题一致
- [ ] 一个 PR 只做一件逻辑上的事；格式化/重构没有和功能混在一起
- [ ] 未提交 `.context/`、`tmp/`、`target/`、日志、绝对路径、密钥或 EA 凭据
- [ ] 未提交游戏原始包、专有资产或用户存档
- [ ] 行为变化已同步更新 README 与 `docs/design/` 对应章节
- [ ] `.scp` / 库存 / 主题 token / i18n 变更已考虑兼容与回归
- [ ] 新增用户可见文本同时提供 zh-CN 与 en-US
- [ ] 新增 UI 使用 `dawn-theme` token，不硬编码颜色/尺寸
- [ ] 文件写入有路径边界、回读或回滚策略
- [ ] 已阅读并遵守 [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md)
- [ ] 贡献内容同意以 MIT 许可发布
