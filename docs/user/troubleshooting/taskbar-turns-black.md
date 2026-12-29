---
title: 最大化 PhotoCraft 时 Windows 任务栏变黑
description: 在 Windows 11 上，PhotoCraft 0.7.0 最大化时可能使任务栏变黑或隐藏。0.8.2 已修复；请更新。
order: 10
verified: 0.8.2
---

请更新 PhotoCraft。在 Windows 11 上，0.7.0 在窗口最大化时可能使任务栏变黑或隐藏。PhotoCraft 0.8.2 已包含修复。

## 现象

- 最大化 PhotoCraft 窗口，或切换到全屏后，Windows 任务栏完全变黑或被隐藏。
- 调整窗口大小后再次最大化，屏幕底部仍留下与任务栏同高的黑条。

## 解决办法

1. 用 **帮助 › 系统信息…** 查看版本，开头为 “PhotoCraft” 与版本号。
2. 若低于 0.8.2，下载 [最新发布](https://github.com/storytold/photocraft/releases/latest) 或用 [ArtCraft Launcher](https://getartcraft.com/docs/craft-launcher) 更新。参见 [安装 PhotoCraft](../getting-started/install.md)。
3. 重新启动 PhotoCraft 并最大化窗口。

曾在 0.7.0 看到黑任务栏的用户确认 0.8.2 中已消失（[议题 3864](https://github.com/storytold/photocraft/issues/3864)）。

## 原因

PhotoCraft 绘制自己的标题栏。此类窗口最大化时，Windows 会把它尺寸设为覆盖含任务栏的整屏，当作全屏应用并去掉任务栏背景。修复后，最大化的 PhotoCraft 窗口会避开任务栏（[议题 3144](https://github.com/storytold/photocraft/issues/3144)，[拉取请求 3308](https://github.com/storytold/photocraft/pull/3308)）。

## 仍无法解决？

若在 0.8.2 上仍出现，请把 Windows 版本与 PhotoCraft 版本补充到 [议题 3864](https://github.com/storytold/photocraft/issues/3864)，或在 [Discord](https://discord.gg/artcraft) 询问。也可作为测试，在 **编辑 › 偏好设置 › 界面…** 中开启 **系统标题栏**，点击 **应用** 并重启 PhotoCraft，改由 Windows 绘制标题栏。应包含的信息见 [遇到问题时如何求助](get-help.md)。
