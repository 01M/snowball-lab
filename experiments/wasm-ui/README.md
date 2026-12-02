# Snowball Lab — native WASM UI preview (2.0.0-alpha.1)

**Source prototype; not compiled or visually verified yet.** The stable JavaScript observer is unchanged. This separately named plugin uses fixed sample numbers only, no live data, gateway listener, storage, transport, or extra permissions.

## What to verify

- A separate Snowball Lab UI Preview header button.
- Native colored heading text and two-column metric layout.
- Five active navigation buttons; the page stays open while its content tree changes.
- A native toggle on Leaderboard changes only the display of the example change column.
- Close and reopen without a duplicate window. The preview always starts on Overview.

No game actions or automatic updates are implemented.

## Build on Windows

Prerequisites: Git, Rust installed via rustup (with the Windows linker / Visual Studio C++ Build Tools as appropriate), Binaryen's `wasm-opt` on PATH. The script installs the upstream pinned Rust nightly and clones the pinned SDK into a fresh temporary directory; it doesn't modify your existing Sunbird or Snowball Lab checkout except for the output directory. First build needs network access and disk space.

From the Snowball Lab repository:

```powershell
git pull --ff-only
pwsh -File .\experiments\wasm-ui\build.ps1
```

Expected output: `experiments/wasm-ui/out/snowball-lab-ui-preview.wasm`. The upstream packer converts the core module into a component and validates it; raw cargo output is not the final installable file.

Try installing the resulting file through Sunbird Settings → Plugins → local file, if the installed loader supports WASM components. No need to remove the stable JS observer. If the file picker rejects the extension, do not rename the file to .js: report the loader version/error.

## SDK references (pinned revision)

- [UI WIT](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/wit/ui.wit)
- [View Raw example](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/plugins/view-raw/src/lib.rs)
- [Desktop renderer](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime-desktop/src/modal.rs)
- [Component packer](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/plugin-pack/src/main.rs)

The current WIT exposes rows, columns, colored text, headings, scroll grids, toggles, buttons and dividers; it does not expose arbitrary CSS/card styling or a general chart canvas. Actual cell widths and typography depend on the desktop renderer. This is a feasibility prototype, not a feature-complete port.
