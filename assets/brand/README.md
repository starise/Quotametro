# Quotametro icons

Every icon asset derives from one parametric generator. Do not edit the generated files by hand.

The generated files depict the Quotametro logo and are not covered by the MIT license. See
[TRADEMARKS.md](../../TRADEMARKS.md).

## Regenerate

```sh
pnpm icons
```

The command runs two steps:

1. `scripts/build-icons.js` writes the SVGs in this folder from shared parameters. The mark has
   three geometric profiles (master, compact and micro), with wider gaps for smaller sizes. Only
   the SVGs the app uses are generated:

   | File                               | Profile | Used for                               |
   | ---------------------------------- | ------- | -------------------------------------- |
   | `quotametro-mark-teal.svg`         | master  | Bundle icons from 128 px               |
   | `quotametro-mark-teal-compact.svg` | compact | Bundle icons up to 64 px, in-app mark  |
   | `quotametro-tray-micro.svg`        | micro   | Tray gauge and macOS menu bar template |

2. `scripts/build-app-icons.js` derives the bundle icons in `src-tauri/icons/` from the two teal
   marks with the Tauri CLI icon command: compact for 16, 24, 32, 48 and 64 px, master for 128,
   256, 512 and 1024 px. The CLI takes one source, so the script rasterises both profiles and
   packs `icon.ico` (16–64 compact, 256 master) and `icon.icns` from the resulting PNGs. The
   output is deterministic for a given `@tauri-apps/cli` version.

Commit the SVGs and the bundle icons together. `pnpm verify:icons` fails when the committed SVGs
differ from the generator output, or when this folder holds an SVG the generator does not produce.

To add another variant, such as a monochrome mark, add an entry to `generateIcons()` in
`scripts/build-icons.js` and run `pnpm icons`.

The in-app mark (`src/lib/QuotametroMark.svelte`) renders `quotametro-mark-teal-compact.svg`
directly. The tray renderer (`src-tauri/src/tray_icon.rs`) embeds `quotametro-tray-micro.svg`.
