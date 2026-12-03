# gtk4_themes

> **Status: In development — pre-release.**
>
> Theme names and colour schemes may change before the first release.

GTK4 theme resources shared by Game Hacking Dojo desktop applications. The
crate bundles a base GTK4 stylesheet and a set of colour schemes, and exposes a
small Rust API for applying them at runtime.

## What it provides

- `src/styles/look_&_feel.css` — the base widget styling.
- `src/styles/schemes/` — colour schemes including GHD, Midnight Navy,
  Crimson Dusk, Forest, Amber Terminal, Arctic, Sand, Slate Ocean, Rose
  Quartz, Moss & Stone, Violet Dusk, Copper & Ash, Ice & Steel, Ember and
  Teal Fog.
- A Rust crate (`Themes`, `CustomTheme`, `ThemePalette`) for listing and
  applying a scheme from an application.

## Use

While the workspace is in development, applications depend on the local crate:

```toml
[dependencies]
gtk4_themes = { path = "../gtk4_themes" }
```

Pick a scheme or build a custom palette, then apply it through the crate's
theme API. See `src/lib.rs` and `src/custom.rs` for the current interface.

## Licence

GPL-3.0-or-later (GPLv3+). See [LICENSE](LICENSE).
