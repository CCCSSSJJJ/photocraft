---
title: PhotoCraft 能打开我的 Photoshop 文件吗？
description: PhotoCraft 可打开并保存带图层的 PSD 与 PSB 文件，并保留尚不理解的部分。
order: 20
verified: 0.8.2
---

可以。PhotoCraft 可打开、编辑并保存带图层的 PSD 与 PSB 文件，包括 16 位、32 位、CMYK 与 Lab 文档。

再次保存时，在项目对照的 psd-tools 测试集 309 个文件中，有 307 个画面渲染一致。PhotoCraft 尚未建模的部分（例如原始块与描述符）会原样保留，而不是丢弃。重新保存的文件不会与原始文件逐字节相同，因为 PhotoCraft 会重写图像资源、图层记录与合成图。

文字图层仍可编辑。在 0.7.0 中，开始编辑时部分文字会位移；0.8.2 已修复，参见 [开始编辑 PSD 文字图层时文字会移动](../troubleshooting/text-moves-when-editing.md)。

效果因文件而异。若某个 PSD 无法打开或显示异常，请在议题跟踪器中搜索，或附带该文件提交报告。

PhotoCraft 还可打开分层 TIFF、Paint.NET、OpenRaster、SVG、Krita 与 Affinity 文件（Krita 与 Affinity 为只读），以及多种平面格式。完整列表见 [打开与保存文件](../guides/open-and-save-files.md)。
