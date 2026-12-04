## 下一版发版说明（草稿）

v0.3.10（im、im-sponsor 两份清单 0.3.10，已发）以后的改动。发版时照这里写 Release 的说明，发完清空。新的一条插在这一节最前面。

- 群里有好几个人同时叫 AI 时，AI 偶尔会把同一条消息回两次，现在大幅减少。
- 搭配下一个核心版本时，`miyu im stop` 只停止进程，不再停用整个软件包，停止以后 `miyu im start`、`miyu im status` 等命令照常可用；要停用软件包，请使用 `miyu pkg disable im`。搭配核心 2026.11.0-rc.10 时，`miyu im stop`、`miyu im start` 和以前一样。
