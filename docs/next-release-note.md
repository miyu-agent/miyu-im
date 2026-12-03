## 下一版发版说明（草稿）

v0.3.10（im、im-sponsor 两份清单 0.3.10，已发）以后的改动。发版时照这里写 Release 的说明，发完清空。新的一条插在这一节最前面。

- `miyu im stop` 现在只停止进程，不再停用整个软件包，停止以后 `miyu im start`、`miyu im status` 等命令照常可用。要停用软件包，请使用 `miyu pkg disable im`。需要搭配支持这项功能的核心版本。
