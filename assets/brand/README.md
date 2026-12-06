# Quotametro icons

Every icon asset derives from one parametric generator. Do not edit the generated files by hand.

## Regenerate

```sh
pnpm icons
```

The command runs two steps:

1. `scripts/build-icons.js` writes the mark and tray SVGs in this folder from shared parameters.
   Each mark comes in three profiles (master, compact and micro) and three colours (teal, dark
   and light).
2. `scripts/build-app-icons.js` derives the bundle icons in `src-tauri/icons/` from the teal
   marks with the Tauri CLI icon command. Each size uses the profile that keeps the gaps
   visible:
   - compact (`quotametro-mark-teal-compact.svg`) for 16, 24, 32, 48 and 64 px;
   - master (`quotametro-mark-teal.svg`) for 128, 256, 512 and 1024 px.

   The CLI takes one source, so the script rasterises both profiles and packs `icon.ico`
   (16–64 compact, 256 master) and `icon.icns` from the resulting PNGs. The output is
   deterministic for a given `@tauri-apps/cli` version.

Commit the SVGs and the bundle icons together. `pnpm verify:icons` fails when the committed
SVGs differ from the generator output.

## Where each profile is used

| Use                                   | Profile |
| ------------------------------------- | ------- |
| Bundle icons up to 64 px, in-app mark | compact |
| Bundle icons from 128 px              | master  |
| Tray icon and macOS menu bar template | micro   |

The in-app mark (`src/lib/QuotametroMark.svelte`) renders `quotametro-mark-teal-compact.svg`
directly. `reference/` holds the approved Python reference generator and its output, used only
to prove that the Node port is exact.
