# Themes

Copied from [gpui-kit](https://github.com/longbridge/gpui-kit)'s `themes/` at
tag `v0.9.0`, licensed under Apache-2.0 (`LICENSE-APACHE`). Each file names
the original theme's author and URL. Our changes: every theme sets
`"shadow": true`; themes without shadows are dropped (macOS Classic and
Mellifluous files, Hybrid Light, Molokai Light).

Not included because of licensing problems, do not add them back: Adventure
and Adventure Time (`adventure.json`), Fahrenheit, Harper, Kibble.

Exception: `night-owl.json` is ours, not from gpui-kit. It maps the colors of
Sarah Drasner's [Night Owl](https://github.com/sdras/night-owl-vscode-theme)
VS Code theme (MIT) onto gpui-kit's keys: Night Owl and Light Owl.

All files are embedded with `include_str!` in `crates/frontend/src/theme.rs`.
To add a theme: put its file here and add a line to `THEME_FILES` there.
Rules for every theme in a file:

- its name is unique across all files: themes are looked up by name;
- it sets `"shadow": true` and `"highlight"`. gpui-kit's built-in Default
  Light / Dark set no shadow and keep the previous value, so no theme may
  turn shadows off;
- it does not set `radius`, `radius.lg`, `font.size`, `mono_font.size`,
  `font.family` or `mono_font.family`.

gpui-kit writes these settings only when a theme sets them, so a theme
without them would keep the value left by the theme picked before it, and a
font family would replace our embedded fonts.
