---
title: 打开与保存文件
description: 在 PhotoCraft 中打开 PSD 或其他图像，并以带图层方式或平面副本保存。
order: 10
verified: 0.8.2
---

用 **文件 › 打开…** 打开文件，再用 **文件 › 另存为…** 并选择类型为 **PSD 文档** 或 **PhotoCraft** 以保留图层。PNG、JPEG 等格式是平面的：只保存一张没有图层的图像。

## 打开文件

1. 选择 **文件 › 打开…**。
2. 选择文件。对话框中的类型菜单提供 **所有格式**、**PhotoCraft**、**OpenRaster**、**Krita**、**SVG** 与 **Paint.NET**。
3. 在对话框中确认。

也可从 **文件 › 打开最近的文件** 重新打开。Linux 在 Wayland 下尚不支持把文件拖到窗口；参见 [安装 PhotoCraft](../getting-started/install.md)。

PhotoCraft 可打开 PSD 与 PSB（含 16 位、32 位、CMYK 与 Lab）、分层 TIFF、Paint.NET（`.pdn`）、OpenRaster（`.ora`）、SVG，以及平面格式 PNG、JPEG、TIFF、WebP、GIF、BMP、TGA、ICO、QOI、PNM、PCX、OpenEXR、Radiance HDR 与 FITS。Krita 文件（`.kra`）会按 Krita 保存的画面打开为单个图像图层，不含 Krita 图层。也可只读打开 iPhone 与 Mac 的 HEIC/HEIF，以及 DNG、CR2、CR3、NEF、ARW 等相机原始文件。还可只读打开 Affinity 文件（`.af`、`.afphoto`、`.afdesign`、`.afpub`）；PhotoCraft 不能保存 Affinity 文件。无法精确匹配的内容（如部分图层效果与调整）会被近似或省略，并显示警告。

## 带图层保存

1. 选择 **文件 › 另存为…**。
2. 选择 **PSD 文档**（`.psd` 或 `.psb`）以便与 Photoshop 共享，或选择 **PhotoCraft**（`.pcraft`）使用自有格式。
3. 命名并保存。

之后 **文件 › 存储** 会写入同一文件。**文件 › 存储为副本…** 以新名称保存副本。保存大文件时，状态栏与标签标题会显示带百分比的“正在保存”。

**另存为…** 对话框还列出 OpenRaster、PNG、JPEG、WebP、TIFF、Targa、OpenEXR 与 FITS。对已打开的 JPEG 使用 **文件 › 存储** 会保留其质量；对 WebP 会保留有损或无损设置。请检查名称框中的扩展名：PhotoCraft 按扩展名写入对应格式。若需要带尺寸与质量预览的平面 PNG 或 JPEG，请改用 [导出图像](export-an-image.md)。

## 须知

再次保存 PSD 会保留图层与渲染结果，但文件不会与打开时逐字节相同。PhotoCraft 会重写图像资源、图层记录与合成图，并保留尚未建模的部分而不是丢弃。
