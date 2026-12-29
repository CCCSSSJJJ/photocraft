<p align="center">
  <a href="https://getartcraft.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/brand/artcraft-logo-white.svg">
      <img alt="ArtCraft" src="docs/brand/artcraft-logo.svg" width="200">
    </picture>
  </a>
</p>

<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.photocraft.png" width="128" height="128" alt="PhotoCraft 图标：蓝底上的雕刻九尾狐">
</p>

<h1 align="center">PhotoCraft</h1>

<p align="center">
  <b>图像编辑；用纯 Rust 从零实现的开源、洁净室 Adobe Photoshop 再实现。</b><br>
  图层、蒙版、调整图层、图层样式、文字、矢量、画笔与真正的 PSD 文件，<br>
  全部在原生应用中完成。开源、离线、属于你。
</p>

<p align="center">
  <a href="README.en.md"><b>English README</b></a> ·
  <b>简体中文（本页）</b>
</p>

<p align="center">
  <img alt="100% Rust" src="https://img.shields.io/badge/100%25-Rust-b7410e?style=flat-square&logo=rust">
  <img alt="macOS · Windows · Linux · FreeBSD · Web" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20Web-native-2f7bf5?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-3a3a3a?style=flat-square">
  <img alt="Status: early alpha" src="https://img.shields.io/badge/status-early%20alpha-d69e2e?style=flat-square">
  <br>
  <a href="https://sonarcloud.io/project/overview?id=storytold_photocraft"><img alt="Scanned by SonarCloud" src="https://img.shields.io/badge/Scanned_by-SonarCloud-4b9fd5?style=flat-square&logo=sonarqubecloud&logoColor=white"></a>
  <a href="https://coderabbit.ai"><img alt="Reviewed by CodeRabbit" src="https://img.shields.io/coderabbit/prs/github/storytold/photocraft?style=flat-square&label=Reviewed%20by%20CodeRabbit&logo=coderabbit"></a>
</p>

<p align="center">
  <a href="https://discord.gg/artcraft"><img alt="在 Discord 加入 ArtCraft 社区" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<p align="center">
  <a href="https://getartcraft.com/apps/photocraft"><b>getartcraft.com 上的 PhotoCraft</b></a> ·
  <a href="https://getartcraft.com/">ArtCraft</a> ·
  <a href="https://getartcraft.com/apps">全部 Crafting Apps</a>
</p>

<br>

<p align="center">
  <img src="docs/images/photocraft-demo.jpg" alt="PhotoCraft 编辑葛饰北斋《神奈川冲浪里》：带投影的说明卡片、标题与署名文字图层，以及图层与属性面板" width="90%">
</p>

> **本仓库汉化说明：** 默认界面语言为简体中文（可在 **编辑 › 偏好设置 › 界面** 切换）。界面翻译内置于 `vendor/craft-i18n`，默认构建即可嵌入，无需再单独检出 craft-i18n。英文原文 README 见 [README.en.md](README.en.md)。面向使用者的文档见 [`docs/user/`](docs/user/)。

## 功能

PhotoCraft 面向熟悉 Photoshop 工作流的用户：菜单、面板、工具与快捷键沿用相近布局，同时以纯 Rust 原生应用运行，可离线使用。

- **图层与蒙版** — 图层组、剪贴蒙版、图层蒙版与矢量蒙版
- **调整图层** — 曲线、色阶、色相/饱和度等，不破坏原图像素
- **图层样式** — 投影、描边、斜面和浮雕等
- **文字** — 点文字与段落文字，可编辑，支持图层样式
- **矢量** — 形状与路径
- **画笔与绘画** — 压力感应、笔刷预设
- **滤镜** — 含实时预览
- **真正的 PSD / PSB** — 打开、编辑并保存带图层的文件（含 16/32 位、CMYK、Lab）
- **多平台** — macOS、Windows、Linux、FreeBSD，以及浏览器中的 WebAssembly 版本

项目仍处于 **早期 alpha**：功能面很广，但尚不能替代日常专业工作中的 Photoshop。详见 [PhotoCraft 能否替代 Photoshop？](docs/user/faq/replace-photoshop.md) 与上游 [ROADMAP.md](ROADMAP.md)。

## 盒子里有什么

引擎优先：纯数据文档模型与命令引擎，其上是较薄的 egui 界面。CPU 与 GPU（wgpu）两套合成器相互对照测试。写时复制的稀疏图块让撤销更便宜、大画布更轻。整套引擎与界面可编译为 WebAssembly。实现遵循洁净室原则：仅依据公开规格与可观察行为，不含专有代码、着色器或资源。

## 面向代理（Agent）

无界面 CLI 与 MCP 可驱动打开、编辑、保存与批处理。详见上游文档 [`docs/mcp.md`](docs/mcp.md) 与 [`docs/development.md`](docs/development.md)。

```sh
# 无界面：打开、编辑、保存
cargo run -p photocraft-cli -- --help

# 对文件夹中的图像应用动作列表
# ……

# 每个子命令都有说明
# ……

# 让代理通过 MCP 驱动（也可桥接到正在运行的应用）
```

## 底层技术

- **引擎优先：** 纯数据文档模型与命令引擎，其上是较薄的 egui UI。24 个 crate 在构建时强制分层。
- **两套合成器：** CPU 合成器作为参考预言机，wgpu 合成器把画布放到 GPU 上，二者相互测试。
- **写时复制图块：** 256² 稀疏图块让撤销更便宜、大画布更轻，并按图层状态缓存效果图。
- **可在浏览器运行：** 整套引擎与 UI 编译为 WebAssembly。
- **洁净室：** 仅依据公开规格与可观察行为实现。
- **测试：** 超过 1,700 项测试，包括 PSD 往返、合成器预言机与多深度检查。

## 开始使用

```sh
git clone <本仓库地址>
cd photocraft
cargo run --release -p photocraft -- image.psd   # 桌面应用（默认简体中文界面）
cargo test --workspace                           # 测试套件
```

本汉化分支已将 craft-i18n 界面目录放在 `vendor/craft-i18n`。未设置 `CRAFT_I18N_DIR` 时，构建会自动使用该目录。若要覆盖，可指向其他检出：

```sh
CRAFT_I18N_DIR=/path/to/craft-i18n cargo run --release -p photocraft
```

日文字体等可选构建输入来自 [craft-fonts](https://github.com/storytold/craft-fonts)。没有它时，PhotoCraft 使用系统 CJK 字体：

```sh
git clone https://github.com/storytold/craft-fonts ../craft-fonts
CRAFT_FONTS_DIR="$PWD/../craft-fonts" cargo run --release -p photocraft
```

新贡献者与 AI 代理：先看 [`AGENTS.md`](AGENTS.md)，再看 [`docs/`](docs/)。

使用 Nix 时可用 `nix develop`、`nix build` 或 `nix run`。参见 [Nix 开发与打包](docs/nix.md)。

各平台安装包附在每个 [GitHub Release](https://github.com/storytold/photocraft/releases)。面向使用者的安装说明见 [安装 PhotoCraft](docs/user/getting-started/install.md)。

## 文档

- **使用者文档（已译为简体中文）：** [`docs/user/`](docs/user/) — 入门、指南、疑难排除、常见问题
- **英文 README：** [README.en.md](README.en.md)
- **开发与内部文档（多数仍为英文）：** [`docs/`](docs/) 其余部分
- **上游站点：** [getartcraft.com/apps/photocraft](https://getartcraft.com/apps/photocraft)

## 安全

请负责任地披露安全问题。细节见上游安全策略与发行说明。

## 测试语料

大型 PSD 等测试语料按文档单独获取，不全部打进默认检出。参见仓库中关于 test corpora 的说明。

## 下载

安装包见 [GitHub Releases](https://github.com/storytold/photocraft/releases/latest)。Windows / macOS / Linux / FreeBSD / Web 的文件名与步骤见 [安装 PhotoCraft](docs/user/getting-started/install.md)。

### Windows / macOS / Linux / FreeBSD / Web

完整平台说明与文件名表见中文安装文档；社区包与发行渠道说明见英文 [README.en.md](README.en.md) 对应章节。

## Crafting Apps

PhotoCraft 是 ArtCraft 团队 Crafting Apps 之一，与 VectorCraft、FilmCraft 等并列。更多应用见 [getartcraft.com/apps](https://getartcraft.com/apps)。

## 许可与致谢

PhotoCraft 采用 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 双许可，由你选择。
版权所有 (c) 2026 ArtCraft Team 与 PhotoCraft 贡献者。必要声明见 [NOTICE](NOTICE)。

捆绑字体、图标、图像与其他资源保留各自开源许可；作者、来源与许可列于 [ATTRIBUTION.md](ATTRIBUTION.md)。

展示的作品均为公有领域；来源见 [`docs/images/SOURCES.md`](docs/images/SOURCES.md)。

[`docs/brand/`](docs/brand/) 中的 ArtCraft 名称、字标与标识是 ArtCraft Team 的商标，不受本许可覆盖。仅可未修改地、且仅作为本仓库与 PhotoCraft 的一部分使用，规则见 [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)。分支与修改版本必须移除它们。

界面翻译数据来自 [storytold/craft-i18n](https://github.com/storytold/craft-i18n)（钉在 `craft-i18n.rev`），以 MIT OR Apache-2.0 许可放入 `vendor/craft-i18n`。许可证原文见该目录中的 `LICENSE-MIT` 与 `LICENSE-APACHE`。

<sub>Adobe、Photoshop、Illustrator、Premiere Pro、Lightroom、Acrobat、After Effects 与 InDesign 是 Adobe Inc. 在美国和/或其他国家的商标或注册商标。PhotoCraft 是独立开源项目，与 Adobe Inc. 无关联、未获其赞助或背书；上述名称仅用于描述其兼容的工作流。</sub>

<p align="center">
  <a href="https://getartcraft.com/"><img alt="ArtCraft" src="docs/brand/artcraft-mark.svg" width="28"></a><br>
  <sub>由 <a href="https://getartcraft.com/">ArtCraft</a> 团队与社区制作。</sub>
</p>

## Star 历史

[![Star History Chart](https://api.star-history.com/svg?repos=storytold/photocraft&type=Date&legend=top-left)](https://www.star-history.com/?repos=storytold%2Fphotocraft&type=date&legend=top-left)
