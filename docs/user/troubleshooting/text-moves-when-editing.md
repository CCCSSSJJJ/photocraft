---
title: 开始编辑 PSD 文字图层时文字会移动
description: 在 PhotoCraft 0.7.0 中，来自 Photoshop 文件的文字图层用文字工具点击时可能跳动。0.8.2 已修复已知原因；请更新。
order: 20
verified: 0.8.2
---

请更新 PhotoCraft。在 0.7.0 中，来自 Photoshop 文件的文字图层在开始编辑时可能跳动或消失。PhotoCraft 0.8.2 按 Photoshop 保存的方式读取文字样式与位置，因此文字会留在原处。

## 现象

- 打开在 Photoshop 中制作的 PSD，用 **横排文字工具** 点击其中一个文字图层。一开始编辑，文字就会偏移，常常向左移。
- 居中文字在选项栏中可能显示为左对齐。
- 在某些文件中，点击的文字可能消失。

## 解决办法

1. 用 **帮助 › 系统信息…** 查看版本。若低于 0.8.2，下载 [最新发布](https://github.com/storytold/photocraft/releases/latest) 或用 [ArtCraft Launcher](https://getartcraft.com/docs/craft-launcher) 更新。
2. 再次打开 PSD，并用 **横排文字工具** 点击文字图层。

若已在 0.7.0 中于文字移动后保存过文件，移动后的文字已写入文件。若仍有原始 PSD，请回到原文件。

## 原因

用文字工具点击 PSD 文字图层会开始编辑，此时 PhotoCraft 自行排版文字，而不再显示 Photoshop 保存的像素。0.7.0 只从 Photoshop 默认样式读取每段文字的对齐与大小，并忽略了较新 Photoshop 版本存储的部分位置信息。二者均在 0.8.2 中修复（[议题 3795](https://github.com/storytold/photocraft/issues/3795)，[拉取请求 3819](https://github.com/storytold/photocraft/pull/3819)）。

## 仍无法解决？

若在 0.8.2 中文字仍会移动，请用 **文件 › 存储为副本…** 保留原件副本，然后在 [议题跟踪器](https://github.com/storytold/photocraft/issues) 报告，并附上 PSD（打成 zip）以及保存它的 Photoshop 版本。也可在 [Discord](https://discord.gg/artcraft) 询问。参见 [遇到问题时如何求助](get-help.md)。
