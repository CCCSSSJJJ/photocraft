# Vendored craft-i18n (PhotoCraft)

This directory is a build-time embed of [storytold/craft-i18n](https://github.com/storytold/craft-i18n)
pinned by `../../craft-i18n.rev` (`3cce58e1cf01573ef18ab2d80680fa1678045cbb`).

Contents:
- `locales/<locale>/common.tsv` — shared Crafting Apps strings
- `locales/<locale>/photocraft.tsv` — PhotoCraft strings
- `LICENSE-APACHE`, `LICENSE-MIT` — same dual licence as upstream
- `ATTRIBUTION.md` — upstream attribution

Language-data word lists and the rest of the upstream tree are omitted; only what
`crates/ui-base/build.rs` embeds is kept.

When `CRAFT_I18N_DIR` is unset, the PhotoCraft build uses this directory automatically.
Set `CRAFT_I18N_DIR` to another checkout to override.

The `zh-hans` catalogs in this tree include additional Simplified Chinese fill-ins
on top of the pinned upstream commit (see the repository localisation commit).
