# Soft Light Theme Implementation Plan

**Goal:** Restyle the light theme of MacroPad Studio after the soft neumorphic blue-gray reference, keeping the dark theme intact.

**Architecture:**
- Update light tokens in `ui/styles/tokens.css` (cool gray-blue background, blue gradient accent, soft shadows) and rewrite the `[data-theme="light"]` layer in `ui/styles/light.css` as the complete neumorphic skin for every screen/component.
- Keep dark theme CSS untouched; overrides only target `[data-theme="light"]`.
- Convert the light-theme sidebar into an icon rail with SVG icons and tooltips in `ui/index.html`, styled via `app.css`/`light.css`.
- Verify with JS syntax checks, release build, and a live WebView screenshot/inspection in both light and dark themes.

**Tech Stack:** static HTML/CSS/ES modules, Tauri/WebView2, Rust toolchain for build only.

**Spec:** approved design in conversation (reference image soft-neumorphic UI: 24px radii, dual soft shadows, blue gradient accent `#0A84FF → #0B4DFF`, pill inputs/toggles, icon rail).

## Global Constraints
- Only light theme visual changes; dark theme must remain visually unchanged.
- All existing Russian labels, functionality, virtual layers, and JS behavior stay intact.
- No external network assets/fonts.
- Preserve focus-visible outlines and readable contrast.

## Review Focus
- Text inputs/selects in every screen must remain legible on soft inset backgrounds.
- Modals, toasts, and disabled states must match the light surface and not inherit dark rgba values.
- Sidebar icons must still be keyboard accessible and show tooltips.
- Long script forms and step cards must not lose layout or overflow.

## Tasks
1. **Tokens + base shell**: update light palette in `tokens.css`, style body/topbar/sidebar/buttons/statusbar in `light.css`; convert sidebar markup to icon rail with SVG icons/tooltips in `index.html`.
2. **Keys & inspector + lighting**: neumorphic device card, keycaps, encoder, inspector, segmented controls, inputs, layer tabs, lighting preview/controls.
3. **Scripts, device, settings, modals, toasts**: override cards, step rows, switches, sliders, snapshot records, modal dialog, toast surfaces for light theme.
4. **Verify**: JS syntax check, `cargo test --workspace`, `cargo build --release`, live screenshots of light screens + dark theme regression.
