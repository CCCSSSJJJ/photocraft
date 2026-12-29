---
title: 安装 PhotoCraft
description: 从 getartcraft.com 或 GitHub 下载适用于 Windows 10/11、macOS 或 Linux 的 PhotoCraft，或使用 ArtCraft Launcher 安装。
order: 10
verified: 0.8.2
---

最简便的方式是打开 [getartcraft.com 上的 PhotoCraft 页面](https://getartcraft.com/apps/photocraft)。也可以用列出了 PhotoCraft 的 [ArtCraft Launcher](https://getartcraft.com/docs/craft-launcher/guides/install-and-update-apps) 安装。若需要特定构建或文件格式，请从 GitHub 的 [最新发布](https://github.com/storytold/photocraft/releases/latest) 获取。下列文件名中的 `<version>` 表示版本号，例如 `0.8.2`。

## Windows

PhotoCraft 需要 Windows 10 或更高版本。在 Windows 7 与 8 上，安装程序会停止并提示 “PhotoCraft needs Windows 10 or later.”

1. 打开 [最新发布](https://github.com/storytold/photocraft/releases/latest)。
2. 下载 `photocraft-<version>-windows-x64.msi`。适合大多数电脑（64 位 Intel 与 AMD）。
3. 运行该文件并按安装向导操作。

若不想安装，可改为下载 `photocraft-<version>-windows-x64-portable.zip` 并解压。

| 你的电脑 | 安装包 | 便携版 |
|---|---|---|
| 64 位 Intel 或 AMD | `photocraft-<version>-windows-x64.msi` | `photocraft-<version>-windows-x64-portable.zip` |
| Arm（骁龙等 Arm 电脑） | `photocraft-<version>-windows-arm64.msi` | `photocraft-<version>-windows-arm64-portable.zip` |
| 32 位 | `photocraft-<version>-windows-x86.msi` | `photocraft-<version>-windows-x86-portable.zip` |

安装包与可执行文件均经过代码签名。

## macOS

1. 下载 `photocraft-<version>-macos-universal.dmg`。适用于 Apple 芯片与 Intel Mac，并已经过 Apple 签名与公证。
2. 打开磁盘映像，将 PhotoCraft 拖到“应用程序”。

## Linux

从发布页选择一个文件。Intel/AMD 用 `x86_64`，Arm 用 `aarch64`。

| 格式 | 文件 | 说明 |
|---|---|---|
| AppImage | `photocraft-<version>-linux-x86_64.AppImage` | 随处可运行，无需安装。 |
| Debian 与 Ubuntu | `photocraft-<version>-linux-x86_64.deb` | |
| Fedora 与 openSUSE | `photocraft-<version>-linux-x86_64.rpm` | |
| Flatpak | `photocraft-<version>-linux-x86_64.flatpak` | 运行 `flatpak install --user <file>`，再运行 `flatpak run ai.storyteller.photocraft`。 |
| 压缩包 | `photocraft-<version>-linux-x86_64.tar.gz` | 可解压到任意位置。 |

首次运行 AppImage 时，会在 `~/.local/share` 下添加图标与菜单项。设置 `PHOTOCRAFT_NO_DESKTOP_INTEGRATION=1` 可跳过。RISC-V 请使用 `riscv64` 文件：`photocraft-<version>-linux-riscv64.tar.gz`、`.deb` 或 `.rpm`。RISC-V 压缩包需要 glibc 2.39 或更高。

在 Wayland 会话中，拖放到 PhotoCraft 窗口的文件尚不能打开。请改用 **文件 › 打开…**，或在文件管理器中复制图像后用 Ctrl+V 粘贴。若要拖放，可用 `WAYLAND_DISPLAY= photocraft` 在 XWayland 下启动。在你关闭提示前，PhotoCraft 会显示适合当前安装方式的正确命令。

## FreeBSD 与网页版

FreeBSD 发布提供 `amd64` 与 `aarch64` 压缩包。网页（WebAssembly）构建可在支持的浏览器中打开，无需安装。

## 从源码构建（本汉化分支）

本仓库已内置 `vendor/craft-i18n` 界面翻译。默认构建会嵌入这些目录，默认界面语言为简体中文（可在偏好设置中切换）：

```sh
git clone <你的仓库地址>
cd photocraft
cargo run --release -p photocraft
```

也可设置 `CRAFT_I18N_DIR` 指向其他 craft-i18n 检出以覆盖内置翻译。
