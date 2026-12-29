---
title: 另存为在“文档”或“图片”中提示“找不到文件”
description: 在 Windows 上，当 Windows 安全中心的受控文件夹访问阻止 PhotoCraft 时，保存或导出到“文档”“图片”或“桌面”可能失败并提示“找不到文件”。请允许 PhotoCraft 通过，或保存到其他文件夹。
order: 25
verified: 0.24.6
---

最可能的原因是 Windows 安全中心的 **受控文件夹访问**，它会阻止未知应用写入“文档”“图片”和“桌面”。请允许 PhotoCraft 通过，或保存到这些文件夹之外。

## 现象

- 在 Windows 10 或 11 上，选择 **文件 › 另存为…** 或导出，选中“文档”或“图片”等文件夹（包括 OneDrive 托管的路径，如 `OneDrive\Pictures`），然后点击 **保存**。
- Windows 保存对话框显示 “找不到文件。请检查文件名，然后重试。” 且未保存任何内容（[议题 5750](https://github.com/storytold/photocraft/issues/5750)、[议题 7600](https://github.com/storytold/photocraft/issues/7600)、[议题 7999](https://github.com/storytold/photocraft/issues/7999)）。
- 对已位于上述文件夹中的文件使用 **文件 › 存储** 会失败，并提示文件夹不可写（拒绝访问）。
- 将同一文件保存到其他文件夹（如 `C:\Temp`）可以成功。

## 解决办法

先确认是否为此原因：

1. 从开始菜单打开 **Windows 安全中心**。
2. 选择 **病毒和威胁防护**，再打开 **保护历史记录**。
3. 查找名为 `photocraft.exe` 的 “受保护文件夹访问已阻止” 条目。若有，继续下面步骤。

然后允许 PhotoCraft：

1. 在 **Windows 安全中心** 中选择 **病毒和威胁防护**。
2. 在 **勒索软件防护** 下，点击 **管理勒索软件防护**。
3. 点击 **通过受控文件夹访问允许应用**，再 **添加允许的应用**。
4. 从 **最近阻止的应用** 中选择 PhotoCraft，或选择 **浏览所有应用** 并选中 `photocraft.exe`。若未改安装位置，仅为当前用户安装时一般在 `%LOCALAPPDATA%\Programs\ArtCraft\PhotoCraft`，为所有用户安装时在 `C:\Program Files\ArtCraft\PhotoCraft`。便携版则在你解压的文件夹中。
5. 先把未保存的工作存到“文档”“图片”和“桌面”之外的文件夹。Windows 要等到下次启动才让 PhotoCraft 生效。
6. 关闭并重新打开 PhotoCraft，再保存。

若电脑由单位或学校管理，你可能无法更改此项。请改为保存到受控文件夹访问不保护的文件夹：**管理勒索软件防护** 下的 **受保护文件夹** 会列出它们，管理员可能还加了比“文档”“图片”“桌面”更多的路径。若找不到可用文件夹，请联系管理员。

## 原因

受控文件夹访问是 Windows 勒索软件防护的一部分。它会阻止 Windows 尚不识别的应用写入受保护文件夹，而 PhotoCraft 这类新应用尚未被识别。在保存对话框返回你的选择之前，Windows 会先在该处试创建文件。试创建被阻止时，对话框会报告“找不到文件”而不是拒绝访问，并关闭且不把文件交给 PhotoCraft。当 PhotoCraft 不经对话框保存时（例如对已有路径的文件使用 **文件 › 存储**），Windows 会阻止 PhotoCraft 自己的写入，PhotoCraft 则报告文件夹不可写。其他图像编辑器在被阻止时也会在保存对话框中看到同样的“找不到文件”。

## 仍无法解决？

若 **保护历史记录** 中没有任何记录，或允许 PhotoCraft 后仍无效，请在 [议题 5750](https://github.com/storytold/photocraft/issues/5750) 补充 Windows 版本、PhotoCraft 版本与保存文件夹。应包含的信息见 [遇到问题时如何求助](get-help.md)。
