# Chromiator stabilization, 2026-11-28

This records engineering checks of the changes included in 0.3.1. Artifact
identity and fresh package smoke results are recorded separately in the release's
`build-info.json` and `SHA256SUMS`. Earlier 0.3.0 package hashes do not identify
0.3.1. Raw logs, generated fixtures and captures remain local validation records.

## Document and preview state

Save sensitivity and status derive from the document savepoint. Regression
coverage exercises Save → edit → Undo while preview work completes, plus stale
worker results. Opening a fresh image identifies it as an unsaved editable
project; Save remains available. Open accepts images and projects, and the
save-before-replace flow preserves cancellation and failed-save behavior.

## Palette work and replacement Open

Both full-source palette passes receive the actual file-job cancellation token.
They check at bounded pixel intervals and phase boundaries, and publish no
partial palette. Deterministic low-entropy and high-entropy workloads preserve
site selection and output replay. These are CPU measurements on one workstation,
not hardware-independent performance promises.

The generated high-entropy workload is 3840×2160 RGBA8 (8,294,400 pixels), using
xorshift seed `0x4348524f`, including 32,748 fully transparent pixels. Fixture
SHA-256: `92308181fdc8a7f821f82cd9c10a7b8aae1a0a133b92d68e175049245e09e69b`.
The full-source linear RGBA f32 allocation is 132,710,400 bytes (126.56 MiB).
An optimized run measured palette selection at 1,020.8 ms, replay at 1,026.4 ms,
decode at 455.5 ms and file read at 21.3 ms; process peak RSS was 539,696 KiB.
Exact six-site/output replay and an independent nearest-site oracle agreed
(1,018 visible samples and six transparent samples, with all alpha preserved).

Worker-thread cancellation joined in 0.103 ms during pass one and 0.086 ms during
pass two. Replacement palette work took 191–193 ms. Those thread-level numbers
are distinct from desktop responsiveness. A separate optimized, isolated GTK
run used two CPU cores, a 4 GiB address-space limit and no swap: real Cancel →
Open of a replacement image reached Ready in 1,789 ms and 1,822 ms for the two
passes. Cancel acknowledgment was 292/381 ms. Peak process RSS was
742,948/800,540 KiB, versus a 169,636 KiB baseline; post-replacement RSS was
281,884/314,500 KiB. Replacement was selected through the actual desktop chooser.

## Palette understanding and inspection

Help explains that Target colors are exact under the documented matching
conditions. Blend and Hue can introduce intermediate colors; smoothing changes
source sampling, alpha remains independent, empty sites retain source colors,
and scaled previews can visually blend adjacent pixels. Use exact Target colors
is one undoable edit. An artist-facing flow checks these explanations alongside
source/target editing and an exported pixel oracle.

Fit, actual-pixel 100%, zoom and pan share the same coordinate transform with
sampling, site markers and the split divider. Actual Pixels accounts for GTK's
scale factor so one source pixel occupies one physical output pixel. Geometry
regressions cover scale factors one and two, Fit and edge sampling. Equivalent
zoom requests do not restart pending full-resolution work; repeated Fit is
idempotent and releases retained inspection detail.

Both packaged applications were exercised under isolated GNOME 51.1/Mutter
with a generated 2048×1536 pixel-edge fixture. Source and Result 300×300 patches
matched all 90,000 physical pixels at 100%. Ctrl+Right moved 48 source pixels;
middle-button pan reached all four colored edges, and Fit restored the overview.
F6 and Shift+F6 moved between the canvas and the real inspector controls,
including initially collapsed Color mapping. A focused GTK regression checks
this routing without changing history or scheduling new processing.

## Export and real desktop delivery

Repeat export remembers the last successful format and accepts it with Enter.
Names derive from the source image. Format descriptions distinguish sharing
from precision-preserving further editing. Export preferences persist separately
from recipe Undo. Unit and round-trip checks cover cancellation, overwrite,
alpha, PNG precision, EXR and history behavior.

Actual AppImage and Flatpak GNOME workflows covered import, edit, Undo/Redo,
PNG export, repeated export, project Save and cold reopen. Real desktop portal
checks covered the default suffixed name, normalized suffixless names, both
collision branches, overwrite cancellation and successful replacement. A save
requires the portal grant for the final normalized name before writing; a sibling
visible only inside a document mount is not accepted as a delivered file.
Destination bytes and cold reopen were checked outside the app sandbox.
Cancellation left the destination and document savepoint unchanged.

The 2048×1536 fixture's project and exported PNG agreed between package formats;
all 3,145,728 exported RGBA pixels matched the source. Separate transparent
fixture checks preserved all 16,384 alpha samples, including 0/64/128/192/255.
Live GNOME light/dark changes were verified in both formats. AppImage no longer
forces GTK_THEME in its bundled upstream hook; explicit user overrides remain
available. Active bundled Fontconfig configuration and rendered fonts were
inspected; warnings about unused newer host templates remain a documented limit.

## Validation scope

The final stabilization suite passed 140 tests with 17 intentionally ignored
across nine targets; strict all-target Clippy passed. Packaging tests passed
19 with one historical skip, and generated Rust notices covered 132 dependencies.
Fresh release-specific checks belong to the matching release build record.
About verification is described in [the separate report](ABOUT_VALIDATION_2026-11-28.md).

Desktop profiles, file destinations, buses and runtime resources were isolated.
An early chooser route could not prove destination containment and was excluded
from acceptance; subsequent desktop checks used verified owned destinations.
Private sessions and their owned resources were stopped after inspection.
AppImage was exercised through its real outer runtime with
`APPIMAGE_EXTRACT_AND_RUN=1`; normal FUSE mounting is not certified here.

These automated checks do not establish human, screen-reader, physical HiDPI
monitor, physical-output, every-distribution or cross-platform acceptance.
Private Sway evidence alone does not establish GNOME or real portal behavior;
the GNOME workflows above were separate checks. No public release or remote
operation is implied by this engineering report.
