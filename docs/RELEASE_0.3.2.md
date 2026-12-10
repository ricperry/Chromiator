# Chromiator 0.3.2

Pre-alpha patch release · 2026-12-09

## Improvements

- Browse Presets… is directly available in the document toolbar and through
  Ctrl+Shift+P. The scrollable browser shows built-in and personal looks with
  actual Target swatches, a processed illustrative sample, transition width,
  and input smoothing. Browsing leaves the document unchanged until Apply;
  applying a look is one undoable edit. Load Preset… and Save Preset… remain
  available in the adjacent menu.
- File, Edit, View, and Help are visible at the upper left. The toolbar labels
  Color Settings and Export Image…; wider windows also show Open, Save Project,
  Undo, and Redo. View includes comparison and zoom controls. Site rows label
  coverage and attachment, and Add Site… has a visible name.
- Narrowing the window keeps artwork visible. Color Settings opens a full-width
  inspector with Back to Canvas at compact sizes. Widening restores the previous
  wide sidebar visibility and divider width. Controls support widths down to
  360 px; at the narrowest widths, image export stays in File and on Ctrl+E.
- Drag between markers on zoomed artwork to pan in Source, Result, or Split.
  Space+drag pans over markers and the Split divider; scrolling pans on both
  axes. Click-to-add, marker editing, source sampling, and keyboard navigation
  remain available, and panning does not add sites or create undo history.

## Install

```sh
chmod +x Chromiator-0.3.2-x86_64.AppImage
./Chromiator-0.3.2-x86_64.AppImage
```

If the host cannot mount AppImages with FUSE, the runtime supports:

```sh
APPIMAGE_EXTRACT_AND_RUN=1 ./Chromiator-0.3.2-x86_64.AppImage
```

For the Flatpak bundle:

```sh
flatpak install --user ./Chromiator-0.3.2-x86_64.flatpak
flatpak run io.github.chromiator.Chromiator
```

Check downloads with `sha256sum -c SHA256SUMS`. Use the matching source,
third-party notices and `build-info.json` accompanying the release packages.
Chromiator source uses GNU GPL version 3 or later; third-party components retain
their own licenses.

## Verification and compatibility

Development checks exercised preset application, Target editing, history,
full-resolution PNG export, keyboard menu navigation, source sampling, canvas
panning and compact layouts from 360 to 1440 px in private Sway/Wayland sessions.
The locked Rust suite and strict all-target Clippy passed during that work.
These checks do not establish human GNOME/Mutter or screen-reader acceptance.
A GTK diagnostic when tabbing through the expanded settings inspector after
closing the preset browser remains tracked as THR-088.

Package-specific verification and build provenance are recorded in the matching
`build-info.json`; `SHA256SUMS` identifies the release assets. Consult those
records for the exact packages and checked workflows. Older package results do
not identify these builds.

AppImage retains the pinned Debian 13/GLIBC 2.41 build baseline; Flatpak targets
GNOME runtime 50. Compatibility with every distribution or physical HiDPI setup
is not certified. Older bundled Fontconfig can warn while scanning unused newer
host templates.

Project format v6 and preset JSON v3 remain unchanged. Earlier pre-alpha formats
are rejected without migration or rewrite. Keep original artwork and backups.
