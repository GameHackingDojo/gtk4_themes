# gtk4_themes

> **Status: In development — library/theme resources, no releases.**
>
> `gtk4_themes` is a shared GTK4 theme/style crate used by Game Hacking Dojo
> desktop applications. There are no releases, no binaries to download, and it
> is not published on crates.io — consume it from source.

GTK4 theme resources shared by Game Hacking Dojo desktop applications. The
crate bundles a base GTK4 stylesheet and a set of colour schemes, and exposes a
small Rust API for applying them at runtime.

## Relationship to Muramasa and other GHD projects

- [Muramasa](https://github.com/GameHackingDojo/muramasa) depends on
  `gtk4_themes` for its GTK4 look-and-feel (it is a required sibling source
  dependency of Muramasa).
- Other GHD GTK4 desktop apps may use the same theme resources to stay
  consistent.
- It is consumed as a **source dependency** (sibling working tree / git/path
  dependency), not as a released crate.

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

## Project status

Early-stage, pre-1.0. Theme names and colour schemes may change. There are
**no releases** — this crate is built and versioned from source alongside the
applications that use it.

## Licence

GPL-3.0-or-later (GPLv3+). See [LICENSE](LICENSE).
