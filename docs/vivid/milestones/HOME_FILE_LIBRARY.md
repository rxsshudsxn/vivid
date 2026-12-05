# Home file library

5 December 2026. Review branch `codex/home-project-library`, based on `83f438dc4e`.

The Home reference calls for a navigation rail, a folder breadcrumb, browsing controls and a grid of file previews. Vivid uses its own components and the user's local files. All projects combines project folders and recent documents. The Recent projects and Project folders destinations narrow that collection. At smaller widths the destinations move above the collection. Existing open documents are accessible from Home.

The gallery uses a single scrolling viewport and renders visible rows. The file preview uses the engine's first-page placement preview on the shared thumbnail store's background queue. Files without a rendered preview have a file icon, and directories have a folder icon. Search works on names in the current collection. The view switch, type filter, sort control, parent navigation and project actions operate on the current library.

Acceptance covers the normal macOS bundle, the folder and recent-file controls, actual artwork previews, switching between grid and list, case-insensitive search and opening the last entry after resizing. Desktop checks use an isolated profile and original synthetic artwork.

## Verification

Built the macOS app with `cargo xtask bundle`. The 1420 × 870 window showed four folders and twelve distinct SVG thumbnails. After resizing to 800 × 550, scrolling reached folder 50 of 50. Opening it by pointer and by the macOS accessibility press action showed its breadcrumb and empty-folder message. The accessibility tree exposed file and folder cards as named buttons. Paired screenshots and accessibility dumps are in the local evidence directory `local-evidence/home-library/`.

All 13 Home tests passed. Formatting and diff checks passed. Clippy completed for all targets of `vectorcraft-ui-egui` with warnings outside the changed Home code. The full workspace suite was not run.
