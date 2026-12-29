---
title: PhotoCraft 无法启动
description: PhotoCraft 在配备 Intel 显卡的 Windows 电脑上启动时可能关闭或崩溃（它使用 DirectX 12，并在崩溃后改用更安全的图形模式）；在较旧的 Intel Mac 上也可能如此（0.8.2 修复了一类原因；经 OpenCore Legacy Patcher 修补的 Mac 尚无修复）。
order: 30
verified: 0.8.2
---

在 Windows 上，PhotoCraft 会在 Intel 显卡上以 DirectX 12 启动。若启动过程中关闭，请再启动一次：崩溃后它会改用更安全的图形模式。在显示 `Device(Lost)` 错误的较旧 Intel Mac 上，请更新到 0.8.2（修复了一类原因）；经 OpenCore Legacy Patcher 修补的 Mac 尚无修复。

## 现象

- 配备 Intel 显卡的 Windows（例如 Intel UHD Graphics 630）：启动后立刻关闭或崩溃。Windows 事件查看器显示 `igvk64.dll` 中的应用程序错误，异常 `0xc0000005`（[议题 2320](https://github.com/storytold/photocraft/issues/2320)、[议题 4](https://github.com/storytold/photocraft/issues/4)）。
- Intel Mac：程序坞中图标跳动后应用消失。从终端启动会打印 `Error: Wgpu(RequestDeviceError(RequestDeviceError { inner: Core(Device(Lost)) }))`（[议题 1859](https://github.com/storytold/photocraft/issues/1859)）。

## 解决办法

### Windows

1. 使用 PhotoCraft 0.7.0 或更高版本。更早构建没有下列步骤。
2. 再次启动 PhotoCraft。双击图标或 `.pcraft` 文件均可。PhotoCraft 会发现上次启动未完成，并改用下一档更安全的图形模式：
   - 在 Vulkan 上启动失败后，下次改用 DirectX 12。
   - 在 DirectX 12 上启动失败后，下次改用 CPU。CPU 模式不依赖图形驱动。
3. 若已成功启动，无需再做。PhotoCraft 会记住可用模式。可在 **编辑 › 偏好设置 › 性能…**（macOS 上为 **PhotoCraft › 设置 › 性能…**）中查看或重置。

若每次启动仍关闭，可从 PowerShell 强制 DirectX 12：

1. 在含 `photocraft.exe` 的文件夹中打开 PowerShell。
2. 运行以下三行：

        $env:WGPU_BACKEND = "dx12"
        & .\photocraft.exe
        Remove-Item Env:WGPU_BACKEND

最后一行清除设置，使之后启动恢复默认。每次用此方式启动都需要前两行。设置了 `WGPU_BACKEND` 时，PhotoCraft 会使用它，不会自行降级到更安全模式（[议题 2320](https://github.com/storytold/photocraft/issues/2320)）。

### Intel Mac

1. 更新到 PhotoCraft 0.8.2 或更高。在 Intel Mac 上会跳过一组在较旧 Intel 显卡（如 macOS Monterey 上的 Intel Iris Pro）上无法编译的图形检查（[议题 3107](https://github.com/storytold/photocraft/issues/3107)）。
2. 再次启动 PhotoCraft。

若仍失败，目前尚无修复。这见于经 OpenCore Legacy Patcher 修补的 Mac；设置 `WGPU_BACKEND`、`--safe-gpu` 与 `PHOTOCRAFT_CPU_CANVAS=1` 均未改变错误（[议题 1859](https://github.com/storytold/photocraft/issues/1859)）。请把 Mac 型号、macOS 版本与 PhotoCraft 版本补充到该议题。

## 原因

在 Windows 上，PhotoCraft 通过图形驱动绘制。Intel 的 Vulkan 驱动（`igvk64.dll`）曾在 UHD 630 电脑上使 PhotoCraft 0.6.0 崩溃，上述 DirectX 12 设置可避开崩溃（[议题 2320](https://github.com/storytold/photocraft/issues/2320)）。自 0.7.0 起，PhotoCraft 在 Intel 显卡上优先 DirectX 12。打开窗口前，它会在设置文件夹写入小文件 `gpu-starting.json`，并在首帧绘制完成后删除。崩溃的启动会留下该文件，下次启动读取后改用下一档更安全模式。

## 仍无法解决？

参见 [遇到问题时如何求助](get-help.md)。请说明显卡型号、PhotoCraft 版本与启动方式，并附上：

- 若能打开 PhotoCraft：来自 **帮助 › 系统信息…** 的文本。
- 若完全打不开：日志文件 `photocraft.log`，以及 Windows 事件查看器中的故障模块与异常代码。PhotoCraft 将其保存在设置文件夹内的 `logs` 中：
  - Windows：`%APPDATA%\Photocraft\logs\photocraft.log`
  - macOS：`~/Library/Application Support/Photocraft/logs/photocraft.log`
  - Linux：`~/.config/photocraft/logs/photocraft.log`
  - 便携版（程序旁有 `portable.txt`）：程序旁的 `PhotoCraftData\logs` 文件夹。

  每次启动会把上一份日志移到 `photocraft.1.log`。若崩溃后已再次启动，请同时附上 `photocraft.1.log`，因为它保存了崩溃那次运行。
