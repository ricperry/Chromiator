# Chromiator issue tracker

This editable tracker uses stable `THR-NNN` IDs. Check an item only when its acceptance note is verified. Status is `open`, `in-progress`, `blocked`, or `done`; priority is `P0`–`P3`. Completion notes should name the verifying test, artifact, or review and the completion date.

Repository steering policy: newly reported issues are logged here and remain queued; they are not implemented immediately unless the user explicitly requests that issue as the active work.

Current implementation acceptance (2026-10-07): the user accepted the
implemented Voronoi-only GTK4 application and current editing, preset, smoothing,
preview/export, and layout work. This records product acceptance only; technical
and package evidence remains bounded by its stated environments, and deferred
features remain open.

Unresolved issues are grouped by their primary ownership area and ordered by severity and creator impact: `P0` blocks a core workflow, `P1` materially affects correctness or a primary workflow, `P2` is an important improvement or preventative safeguard, and `P3` is low-impact polish. Cross-cutting dependencies remain explicit in each issue's cross-references.

## Unresolved — UI/UX

- [x] **THR-067** - `done` · P2 · Accessibility - Complete the requested
  keyboard/AT-SPI pass. Mnemonics, F6 region navigation, and concise names are
  implemented; native inspection found Source/Target captions overriding
  site-qualified names, arrow/Export naming gaps, and unconfirmed focus/relation
  readback. Corrected and verified 2026-09-19: unique per-site names, named arrow
  and Export, persistent-input F6/Shift+F6 and mnemonic focus readback, and
  independent UI/UX screenshot review. Raw AT-SPI relation lists remain a GTK
  bridge limitation, not claimed evidence. See
  `docs/ACCESSIBILITY_VERIFICATION_2026-09-19.md` for evidence and limits.

- [x] **THR-068** - `done` · P1 · Color picker - Opening the saturated-blue
  Source picker from the native transition fixture aborts in the OKHSL conversion
  at `src/color.rs:108`. Reproduced during private-Sway accessibility testing;
  corrected 2026-09-19 with fixed-lightness/hue chroma contraction at the blue
  boundary and intermediate samples. Two new regressions, all 105 tests, strict
  Clippy, three release checks, and native blue-picker rendering pass. See
  `docs/ACCESSIBILITY_VERIFICATION_2026-09-19.md` and its preserved stderr log.

- [ ] **THR-069** - `open` · P3 · Accessibility polish - Expose picker Original
  and New swatches as named color samples with dynamic color descriptions;
  include the new F6 navigation guidance in the canvas accessible description
  as well as its tooltip. Nonblocking follow-up from independent UI/UX review;
  no full screen-reader acceptance is claimed by the current private-Sway pass.

- [ ] **THR-998** — `open` · P1 · Thresholds — In the hue mapping editor, the first and last bands should be linked/wrap around so they share the same level.

### P1 — High impact

- [x] **THR-059** — `done` · P1 · Thresholds — Added a per-component **Automatic baseline** action that preserves the current 2–32 Band count while rebuilding RGB/Saturation/Value as equal-width input bands with scalar endpoint levels and Hue as equal circular bands with seam-straddling center levels. Process, locks, Link, Working space, and Hue Origin remain independent; ordinary linked propagation reaches only eligible unlocked peers; locked and already-automatic actions are no-ops. Completed 2026-07-18. Evidence: exact n=2/3/8/32 scalar and circular formula fixtures, authoritative RGB black/white plus HSV Saturation/Value endpoint processing, Hue seam processing at 0° and 30° origins, link/lock/Process/model tests, 127 passing native tests, strict Clippy, optimized build, warning-clean 13/13 GTK audit with a 151-event Threshold inspector scenario covering history/preview/no-op/undo/redo/editor resync, and inspected `threshold-auto-rgb-720.png` plus `threshold-auto-hue-1024.png` artifacts with asserted/actual formula sidecars. Cross-reference THR-006, THR-022, THR-031, and THR-034.

- [x] **THR-999** — `done` · P1 · Voronoi UI — Correct the apparent Source/Target picker reversal in compact site rows. `AdwExpanderRow::add_suffix` prepends individually added suffixes, so Source/Target bindings were already correct but their rendered order was reversed. Each row now adds one explicit, stable **Source → Target** container with persistent labels, then attachment/coverage and lock. Completed 2026-07-18 with native audit clicks on both rendered swatches proving the exact picker title, initial color, and Source-versus-Target commit destination; standard and narrow artifacts were inspected.

- [x] **THR-037** — `done` · P1 · Dialogs — Threshold Mapping and the custom color picker are separate modal transient `AdwWindow`s with their own title bars, Escape/close transaction handling, duplicate guards, stable focus transfer, and top-level screenshot capture. Completed 2026-07-16 after the user manually confirmed under GNOME/Wayland that the dialogs move independently of the parent; automated modal/transient, lifecycle, parent-block, focus, and 8/8 GTK audit evidence remains green.
- [x] **THR-006** — `done` · P1 · Editing — Document-level Undo/Redo now covers every committed recipe and Voronoi sampling mutation, restoring the full Recipe plus selected group/site and expanded detail state. Locked, refused, no-op, selection, comparison, and divider changes add nothing; new edits clear redo; Smooth, Influence, picker sliders/wheel, and marker drag coalesce at interaction boundaries. Undo/Redo cancels armed sampling and schedules exactly one latest-result preview. Save/Save As preserves both stacks and moves a recipe savepoint, so history away from it is dirty and redo back to it is clean. Threshold Mapping and the color picker expose separate visible local histories with modal feedback; Done/Select add exactly one global transaction only when changed, while Cancel adds zero. Completed 2026-07-18 with focused savepoint/coalescing tests, native action-state and modal-history audit coverage, strict Clippy, and 8/8 GTK audit evidence. 2026-11-28 follow-up (THR-083): completed preview status and Save sensitivity now derive from the session savepoint; a real asynchronous Save → edit → Undo → preview regression confirms disk recipe equality, clean status and disabled Save. Successful export preferences are independently saved project metadata. Cross-reference THR-034 and `docs/STABILIZATION_2026-11-28.md`.
- [x] **THR-015** — `done` · P1 · Threshold visualization — Put an alpha-aware histogram of the actual source image behind every component's mapping graph so the editor explains both the source distribution and the resulting transformation; an empty abstract graph is not acceptable. Each component owns its own histogram. In RGB, editing Red, Green, or Blue alone shows only that channel's histogram over a black-to-that-channel-color ramp. Editing linked/all RGB channels simultaneously shows one combined map with distinct red, green, and blue histogram overlays in the same plotting area; do not multiply, average, or otherwise collapse them into a distribution that hides channel occupancy. In HSV, inspect the demonstrator's histogram behavior before implementation and retain useful distribution semantics, but correct its misleading colors: Hue density belongs on a circular hue-colored input strip with explicit 0°/360° seam behavior, Saturation belongs on a neutral-to-chroma ramp at a clearly identified representative/reference hue, and Value belongs on a black-to-bright ramp. Keep the source histogram visually distinct from Boundary dividers and from the piecewise Output mapping; for Hue, the output strip must show each cropped source band rotated or flattened to its mapped hue. Preserve direct Boundary/Output handles, exact numeric editing, Process/Bypass and Link semantics, accessible non-color-only cues, and responsive rendering. Histogram/ramp generation must use authoritative source and working-space semantics, run off the GTK main thread or use a bounded cache, update after source/space/component/link changes, and never alter processing results. Acceptance requires known per-channel and combined-RGB distribution fixtures, RGB selection/link transitions, correct HSV ramp-color fixtures including the hue seam, grayscale/transparent inputs, demonstrator comparison captures, standard/narrow layout, keyboard/accessibility evidence, and visual comparison between the displayed mapping and processed output. Completed 2026-07-16. Evidence: a bounded 512-bin alpha-weighted RGB/HSV cache is built from the authoritative full-resolution unsmoothed source in the cancellable background-open job; independent RGB and linked RGB retain distinct distributions, Hue excludes achromatic pixels and rotates around the visible origin/seam, Saturation uses an alpha-times-saturation representative hue, Value uses neutral ramps, and linked S/V remain separate labeled dashed/dotted distributions and strips. Exact alpha/bin/non-zero-seam/weighted-mean/strip/immutability/cancellation fixtures, 111 native tests, strict all-target Clippy, and the 8/8 GTK audit pass. Inspected standard/narrow RGB plus Hue/linked-SV/narrow-Value artifacts, and a matching processed-Result capture. Archive comparison retained useful log-density and additive-RGB ideas while rejecting transparent counting, achromatic Hue pollution, and collapsed S/V. Independent review found no P0/P1 issues, and the remaining clarity/evidence notes were resolved before closeout.
- [x] **THR-051** — `done` · P1 · Color picker — Replaced the OKLab/OKLCH panel with bounded-sRGB OKHSL as the default artist-facing picker while retaining HSV and HSL. The complete OKHSL disk has no gamut holes, picker representation remains independent from Voronoi Matching, Source/Target transactions preserve canonical floats, and latent neutral Hue is stable per model. Completed 2026-07-16 by product decision that OKHSL is the right default for this app; conversion/domain/keyboard/transaction fixtures and GTK evidence cover the result. THR-058 keeps OKHSL processing research parked separately.
- [x] **THR-013** — `done` · P1 · Color picker — Finalized OKHSL, HSV, and HSL as three bounded-sRGB views of one canonical floating-point color. Model switching is non-mutating; all three resolve through the same `f64` encoded-sRGB transfer path, preserve independent latent Hue at neutrals, and reproduce `#509BB4` plus dense round trips without numeric drift. Replaced the fixed 42×42 tile renderer with allocation/scale-keyed device-pixel rasters and a vector-clipped circular edge, eliminating the Minecraft-like HSL/HSV treatment without introducing gaps. Completed 2026-07-16 with focused conversion, model-cycle, domain, device-scale, and transaction tests plus standard/narrow visual evidence. Extended-gamut selection is intentionally outside the finalized product contract; THR-045 and THR-027 record the display/output boundary.
- [x] **THR-052** — `done` · P1 · Color picker rendering — Replaced the fixed 42×42 painted-cell grid with allocation/scale-keyed rasters, full device-pixel HSV/HSL sampling, a bounded accelerated OKHSL raster, and one shared vector circular clip/marker geometry. Boundary colors extend under the antialiased clip so filtered edges cannot acquire black seams. Completed 2026-07-16 after inspecting standard HSV/HSL/OKHSL, narrow HSV, and explicit `GDK_SCALE=2` HSL captures: all are continuous, crisply round, gap-free, and free of Minecraft-like blocks. Device-size/domain tests and the full GTK audit cover regeneration and interaction.
- [ ] **THR-034** — `in-progress` · P1 · Information architecture — Reorganize common finishing controls, method-specific controls, progress, dirty state, errors, and status feedback so the inspector reads as an intentional workflow rather than accumulated panels. Scoped progress 2026-07-15: replaced the scrolling PreferencesPage with compact collapsible Method and active-method sections; Method now owns the engine toggle, Presets, and Voronoi Matching; Smooth moved to the canvas toolbar; Color sites owns remaining sidebar height; Pipeline/profile data moved to the footer's far right; and the main inspector no longer exposes Hue Rotation. Scoped progress 2026-07-16: compacted the Threshold inspector into activatable one-line Link/component summaries with hover and accessible detail, moved Reset under terse disclosure, and made every component row open its exact target; the Link summary opens its linked target when enabled or its Red/Saturation anchor when disabled so Link remains directly reachable. Rebuilt the mapping window graph-first around one Target/Link/icon-Reset row, target-driven histograms, a short hint, precise handles, responsive two-column management tiles, and conditional Copy. Explicit linked targets retain individual inspection while Link is on, use Red/Saturation anchors, and disclose mixed peer state without pretending Process or Lock is shared. Scoped progress 2026-07-18: the main header now has compact, accessible Undo/Redo controls whose sensitivity follows open/edit/undo/redo/save state, while Threshold Mapping and color-picker modals own visible local history controls and feedback instead of sending all history state to the parent footer. Evidence: action-state/savepoint and modal-isolation audit assertions, 8/8 GTK audit, and inspected standard/narrow history artifacts. Scoped HIG milestone 2026-07-18: welcome now hides document-only actions and technical feedback, document Open/Save and Undo/Redo are visibly grouped, Save As lives in a labeled document menu, Export uses ordinary header treatment, the preset/matching rows are explicit, the inspector restores native metrics and spacing, site summaries expose Site/attachment/coverage/Source→Target/lock without a full-width destructive bar, and modal-local history is labeled **Changes in this dialog**. The bottom toolbar shows creator-readable pipeline/profile metadata only for documents. Evidence: focused contextual/preset/focus tests and a warning-clean 9/9 GTK audit including exact 1024×600. Scoped Threshold milestone 2026-07-18: replaced the flat summary launchers with a native **Threshold mappings** hierarchy—persistent Working space, direct future-edits Link, conditional linked editor, and three single-open component cards owning Process, mapping-preserving Bands, Lock, Hue Origin where applicable, and exact component editor actions. Link/Lock remain no-preview document changes; Process is component-local; linked Bands preserve independent Process flags and skip locked peers; all controls resync through document and modal history. Evidence: 124 native tests, a 108-event targeted GTK scenario, warning-clean 13/13 full audit, strict Clippy, and inspected RGB 1180/1024/720, HSV, dark-mode, and exact component-editor artifacts. Scoped Automatic baseline progress 2026-07-18: each component card now owns a lock-aware, accessible one-click baseline action with scalar or circular creator-facing semantics, ordinary Link behavior, and complete document-history resynchronization. Evidence: THR-059 formula fixtures, 127 native tests, a 151-event targeted audit, and inspected RGB 720/Hue 1024 artifacts. 2026-11-28 scoped follow-up: savepoint-truthful preview/Save feedback and palette behavior explanations are implemented and verified through THR-083/085; the bounded export workflow is implemented through THR-086 and tracked for acceptance in THR-035. Broader document identity and progress/error presentation review remain open; this scoped stabilization does not close the complete information-architecture review.
- [ ] **THR-032** — `in-progress` · P1 · Sampling — Make direct Voronoi placement and explicit Source replacement legible. Clicking empty visible artwork immediately creates an unlocked site from that sample, while clicking a fixed-pixel-radius marker selects it; Threshold mode must never create sites. Reattach/Resample remains an explicit armed operation with persistent cursor/canvas/status feedback and an obvious Escape/cancel path. Do not restore separate Add Site or Add Color actions. Scoped progress 2026-07-15: direct empty-artwork creation, marker selection, the Threshold guard, and actionable transparent-area feedback are implemented; complete armed-state cursor/canvas/toolbar feedback remains open.
- [x] **THR-030** — `done` · P1 · Documents — Welcome and header now share Open image or project. The header names the active source/project, distinguishes Image/Example · Project not saved from Project · Saved/Unsaved changes, and exposes its path/save target in the title tooltip. Fresh images can Save immediately to a source-derived editable project; originals remain unchanged. Replacement prompts use the same project identity and name the actual save destination. Real private GNOME/Nautilus image/project opening, chooser cancellation, Save, cold reopen and packaged alpha/export flows pass; see `docs/STABILIZATION_2026-11-28.md` for artifacts and environment limits.
- [ ] **THR-035** — `in-progress` · P1 · Export — Creator-facing sharing/editing explanations, a focused remembered format for Enter, source-derived suggested names, plain-stem suffix completion with actual-destination confirmation, and project-persisted successful defaults are implemented through THR-086 (2026-11-28). Native contained chooser cancellation/fresh export/repeat-format readback, persistence, and real exporter precision/alpha/cancellation/overwrite tests pass. Remaining criterion: user review of the downstream handoff and current GNOME/portal workflow; successful GUI Replace acceptance was not performed after automatic approval review rejected that validation step. The native PNG/EXR color boundary remains THR-027; no new codec or gamut policy is implied. See `docs/STABILIZATION_2026-11-28.md`.
- [ ] **THR-036** — `in-progress` · P1 · Workspace — Add direct in-canvas Split manipulation and redesign the narrow workspace so comparison and creative controls do not compete for the same drawer. Scoped progress 2026-07-15: removed the below-canvas slider; Split now has a canvas-drawn divider/grip, 12-pixel drag hit geometry, focused keyboard adjustment, and gesture arbitration that preserves site interaction away from the divider. Scoped HIG milestone 2026-07-18: removed the 640×480 canvas minimum pressure, reduced utility-pane width pressure, and rebuilt the viewer toolbar as a centered comparison overlay with Smoothing aligned independently. Exact 1024×600 is warning-free. At widths through 1100 px, comparison modes and the complete Smoothing label/spin use separate end-aligned rows. Isolated root-relative audits at 720×700 and 1024×600 cover both methods and prove all controls remain inside the window, mutually non-overlapping, and beyond the actual inspector edge (Thresholds 408 px; Voronoi 325 px at 720 and 295 px at 1024). Threshold and picker remain separate movable modal transient windows but now fit within 600 px with scrollable content. 2026-11-28 follow-up: THR-085 adds background full-resolution zoom/pan and physical-pixel 100%, with an inspected 600 px Settings-hidden canvas; comparison and zoom controls remain accessible. Remaining criterion: human GNOME/Wayland workspace review with Settings shown/hidden and pointer gestures. Cross-reference THR-019 and THR-013.

### P2 — Important improvements

- [ ] **THR-019** — `in-progress` · P2 · Comparison — Direct Split-divider dragging retains its visible canvas grip, bounded hit geometry and keyboard fallback. Fit, physical-pixel 100%, zoom and pan are now implemented through THR-085 (2026-11-28), using one source-coordinate transform for drawing, sampling, marker hits and drags. Private scale-2 native readback, full-resolution detail/Fit-buffer tests, real keyboard 1/Ctrl+Right/0 and unchanged history pass; the rendered 600 px compact view was inspected. Remaining criterion: human GNOME/Wayland comparison/navigation acceptance, including pointer zoom/pan interaction. See `docs/STABILIZATION_2026-11-28.md`.
- [ ] **THR-011** — `open` · P2 · Color picker — Evaluate perceptual gamut-boundary caching and richer numeric validation messaging after real-user testing.
- [x] **THR-026** — `done` · P2 · Research — Completed the native picker research and selected an in-tree Rust implementation: OKHSL is the familiar default, HSV/HSL remain alternate views, every plane is continuous over bounded sRGB, model changes share one canonical draft, and neutral Hue memory is model-specific. The final renderer uses device-pixel cached rasters with vector circle geometry; no external picker dependency or additional user-facing model is needed. Completed 2026-07-16 with reference values, dense domain/round-trip fixtures, and the implemented THR-013/051 evidence.
- [ ] **THR-007** — `open` · P2 · UX writing — Replace the technical “Influence” label with creator-facing wording after testing alternatives.
- [ ] **THR-008** — `open` · P2 · UX writing — Review “Voronoi”, “Color group”, and “Add Color” terminology with creative users; preserve precision in help text.

## Unresolved — Engine, color pipeline, and platform

### P1 — High impact

- [x] **THR-045** — `done` · P1 · Display color delivery — Finalized the application boundary: Chromiator supplies a bounded encoded-sRGB GTK preview and delegates monitor-profile selection and final display transformation to the OS, window manager, and compositor. The app will not query EDID/colord, implement display profiling, or claim HDR/wide-gamut presentation. Palette-reduced results that need display-specific grading belong in a purpose-built downstream application. Closed by explicit product decision on 2026-07-16; README and the final PNG/EXR contract state the boundary.
- [ ] **THR-017** — `in-progress` · P1 · Color pipeline — Design, process, and expose alpha quantization and input smoothing while preserving straight-alpha precision and cancellation. Update 2026-10-07: Smooth source uses Gaussian σ in original source-image pixels from 0 to 10,000; initial and scheduled previews process the full source through the same pipeline as export, then reduce the processed result to the 1600-pixel preview bound. The legacy exact FIR and output are preserved for σ 0.5–10; smaller σ uses a stable exact kernel, and a cancellable three-box approximation is blended in from σ 10–12 for bounded large-radius work. The existing setting remains in project v6 and preset v3 without a schema change. Numeric parity tests cover PNG8 export downsampling at σ 0, 0.1, 10, 11, 25, and 10,000. Private-Sway review `ui-run-20261007-192021-355905` opened a σ=25 project, set/read back 10,000, then verified Undo=25 and Redo=10,000 with clean stderr. At the time of that review, the 1024×768 smoothing controls were readable after moving the divider to 570; THR-065's default-divider follow-up is now separately verified below. The user accepted the smoothing and preview/export parity work on 2026-10-07. The published 0.2.0 AppImage was unchanged at that review; a new internal candidate is recorded under THR-071 and `docs/DISTRIBUTION.md`. Alpha quantization remains open, so this combined issue remains in progress.
  Release-readiness evidence, 2026-10-07: optimized synthetic 2MP and 8MP fixtures matched the full-source bounded preview and PNG8 export samples exactly at σ 0, 10, 11, 25, and 10,000. At 8MP, σ=11 preview/full processing/export took 3,439/3,430/303 ms and isolated peak RSS was 679,992 KiB; σ=25 took 1,571/1,555/297 ms with 549,656 KiB peak RSS. At σ=10,000 an 8MP cancellation at 2.00% progress exited in 9.15 ms; a 512×256 replacement result was ready 15.28 ms after superseding in-flight 8MP work. Measurements and per-case JSONL are in `target/validation/release-readiness-20261007/large-image-benchmark/`; they are synthetic workload results, not a guarantee for every image or system.
  The native workflow also passed import → Desert Dusk preset → σ=25 edit → Split comparison → PNG8 export → project save → native reopen. The saved project retained the imported source bytes and its reopened render matched the exported PNG and preview samples exactly; cancellation, malformed raster, and malformed project checks preserved the prior UI state. Artifacts are under `target/validation/release-readiness-20261007/`. Subsequent isolated GNOME/Mutter portal checks are recorded above and in the functional audit; package validation is tracked separately under THR-071. THR-065 layout verification is tracked separately.
- [x] **THR-018** — `done` · P1 · Import/export — Finalized native file support without a browser compatibility layer: project v5 and preset JSON v2 are the only accepted editable formats; legacy browser JSON/PNG recipes are not imported or embedded. Older pre-release versions are rejected with actionable diagnostics and never migrated or rewritten. Completed 2026-07-16 with exact-version, missing-field, unknown-field, strict-archive, and unchanged-incompatible-preset tests.

### P2 — Important improvements

- [ ] **THR-024** — `open` · P2 · Documents — Replace the Threshold dialog's heuristic source context guard with a unique document generation or identity token before document replacement can occur asynchronously while dialogs are open.
- [ ] **THR-023** — `open` · P2 · Reliability — Audit repeated Threshold-dialog open/close cycles for GTK/Rust strong-reference cycles and break any retained dialog/widget/session graph without weakening transaction behavior.
- [ ] **THR-009** — `in-progress` · P2 · Performance — Local benchmarking and cancellation implementation are complete on this workstation. The actual owning file token reaches both full-source passes with 1,024-pixel and phase-boundary checks, and no partial palette publication. The representative 8MP Spectrum release run took 1.199 s for palette selection with 305 MiB whole-process peak RSS; the optimized packaged GNOME follow-up now measures actual chooser-selected replacement Open in 1.789/1.822 s after Cancel in the two source passes, with 292/381 ms UI acknowledgment, 781.78 MiB fresh whole-process peak and zero swap (GTK/read/decode/preview included). The deterministic high-entropy 8,294,400-pixel RGBA workload now also passes: 7.999975–7.999978 bits/channel, 1.021 s palette / 1.026 s exact replay, 126.56 MiB canonical source buffer, 527.05 MiB process peak already reached during decode, zero swaps under a 2 GiB cap. Complete output replay fingerprints, all source alpha values and a direct-distance spot oracle pass. Independent-thread cancellation in pass 1/2 joined in 0.103/0.086 ms, with expected replacement palettes ready in 191–193 ms. No further high-entropy measurement is outstanding for the approved workstation scope. Remaining acceptance criterion: user responsiveness review on ordinary target hardware; this machine's one bounded run is not a consumer-hardware or packaged-GTK certification. See THR-084 and `docs/STABILIZATION_2026-11-28.md`.
- [x] **THR-027** — `done` · P2 · Color output — Finalized the bounded-sRGB output contract: PNG RGBA8/RGBA16 is encoded and tagged sRGB; OpenEXR RGBA32F is a linear-sRGB high-precision intermediate with no ICC/HDR claim. JPEG and other export formats remain unavailable rather than silently down-converted. Wide-gamut intent, PQ/HLG, Rec.2020, tone mapping, and display-specific grading are outside this palette-reduction app and belong downstream. Completed by explicit product decision and existing PNG/EXR precision/alpha fixtures on 2026-07-16.
- [ ] **THR-021** — `open` · P2 · Evidence — Programmatically compare asserted and actual sidecar semantics and improve detection of blank or semantically incomplete light-colored captures.

- [ ] **THR-079** — `open` · P2 · Image I/O — Add JPEG XL (`.jxl`) support
  for source-image import and full-resolution result export. Requested
  2026-10-14; tracker-only entry, with implementation not authorized. Before
  implementation, settle supported precision/profile behavior and lossless/lossy
  export options within the existing bounded-sRGB output policy; codec selection
  remains open. Acceptance requires integrated open-file filters and export
  format selection, background decoding/encoding, and preservation of alpha,
  profile interpretation, and supported precision through the canonical
  floating-point pipeline. Verify representative import → edit → export →
  reopen cases, preview/output agreement within the selected encoding policy,
  clear unsupported/corrupt-input errors that preserve the active document,
  and codec availability in both AppImage and Flatpak packages. Animation and
  expanded HDR/wide-gamut features are outside this issue. Cross-reference
  THR-027, THR-035, THR-071, and THR-075.

### P3 — Parked research

- [ ] **THR-058** — `open` · P3 · Voronoi color matching research — **Perceptual (OKHSL)** processing is abandoned for the current product direction after the corrected HSV cone matched the intended dark-value behavior without adding another creator-facing model. Current parked state: OKHSL matching is absent from the GTK menu while its enum, conversion, processing, CLI fixture path, persistence support, and focused tests remain as dormant code; the OKHSL picker does not select this processing mode. Reconsider the experiment only with a named creative advantage, representative image corpus, explicit endpoint-aware geometry, and comparisons against corrected HSV and Cartesian OKLab. Until that future research is intentionally activated, it must not reappear in the normal Matching workflow. Cross-reference THR-051, THR-056, and THR-057.

## Completed

- [x] **THR-001** — `done` · P1 · Welcome — Responsive native welcome, embedded Spectrum example, and command-driven welcome evidence. Completed 2026-07-13.
- [x] **THR-002** — `done` · P1 · Projects — Distinct image/project routing, suffix enforcement, and save-aware replacement guard. Finalized 2026-07-16 on strict project v5: exactly `manifest.json` plus `source/original`, complete current fields, no unknown archive entries, and no pre-release migration path. Current round-trip, version/missing-field rejection, and embedded-source evidence pass.
- [x] **THR-003** — `done` · P1 · Color picker — Draft HSV/HSL/OKLab picker with precision controls, hex, fixed-scale a/b geometry, gamut-projected pointer/keyboard input, and commit/cancel semantics. Verified by color-plane identity/boundary/marker, keyboard, and transaction tests plus wide/narrow picker evidence; completed 2026-07-13.
- [x] **THR-004** — `done` · P1 · Voronoi — Deterministic alpha-weighted initialization, representative full-resolution sampling, and rare-artifact exclusion. Completed 2026-07-13.
- [x] **THR-005** — `done` · P1 · Evidence — App-owned screenshots with asserted/actual metadata and damage rejection. Completed 2026-07-13.
- [x] **THR-010** — `done` · P2 · Color pipeline — Expose per-component Process/Bypass, variable Bands, and exact Boundary/Output editing for RGB and HSV. Verified with focused state/processing tests and readable standard/narrow GTK artifacts; completed as part of THR-014 on 2026-07-13.
- [x] **THR-012** — `done` · P0 · Color picker — Fix OKLab Lightness becoming unresponsive because each value event reconfigured and rewrote the active GTK Adjustment. Model configuration now runs only when the model changes; active drags perform lightweight draft/output refresh. Verified across five 120-update GTK-main-loop sequences from L=0.05 through 0.95, all completing with successful captures and sub-millisecond worst plane renders; completed 2026-07-13.
- [x] **THR-014** — `done` · P1 · Feature parity — First native Threshold/Voronoi parity slice: method-owned RGB+HSV state, encoded-sRGB float processing, degree-correct circular hue, edit-only Link controls, 2–32 Bands, three Voronoi metrics, v3 projects, exact v2 migration, native component UI, and deterministic evidence. Final review correction standardized HSV degrees at processing boundaries, added known-hue/seam/Voronoi regressions, compacted Link controls, and added explicit atomic Apply for exact fields. Verified by 50 native tests, strict Clippy, release and archive gates, sidecars, and standard/narrow GTK review; completed 2026-07-13.
- [x] **THR-016** — `done` · P1 · Presets — Built-ins now use one stable-ID native Recipe registry: eight Threshold looks (the five exact originals plus Hue Poster, Neon Shadows, and Pastel Bands) and five Voronoi looks (Ink & Paper, Desert Dusk, Blueprint, Arcade Four, and Night Neon). Every entry validates, produces multiple colors on the embedded Spectrum source, uses detached Voronoi sites where applicable, and is labeled `(t)`/`(v)`. Finalized 2026-07-16 without copying built-ins into or modifying the user preset directory; reset and preset-history behavior remains covered.
- [x] **THR-020** — `done` · P2 · Projects — After THR-044, validate unique Voronoi site IDs plus finite Source center, Target color, Influence, optional position/sample metadata, and lock invariants in the current project schema. Completed 2026-07-15. Evidence: v4 load/save validates unique nonzero IDs and order, collision-safe next ID, finite/ranged Source, Target, Influence and normalized optional positions; typed sampling/lock metadata round-trips. Current-schema, malformed and v3-flatten migration tests pass.
- [x] **THR-022** — `done` · P1 · Threshold editor — Boundary and Output editing lives in the complete **Edit Threshold Mapping** workspace with Working space, individual component inspection, Process/Bypass, safe Bands controls, persistent Lock mapping, future-edit Link mappings, direction-named one-shot copy, Reset, a focusable Input → Output transfer plot, and precise normalized/Hue-degree editing. HSV Hue exposes a lock-aware Hue origin; plot axes, precise values, and accessibility descriptions identify Hue values as relative degrees from that visible origin. Every primary row is associated with its explicitly labeled control. Pointer motion is draft-only with one preview on release; every discrete action has local undo/redo; Done creates one creative-history transaction; Cancel/Escape/window close restore the complete opening Threshold state and dirty flag. The inspector is now a synchronized read-only summary plus launcher. Verified by model, migration, history and accessibility regressions, strict Clippy, expanded GTK preview-count/lock/origin/focusability/rollback assertions, and inspected standard/narrow artifacts; expanded 2026-07-15.
- [x] **THR-025** — `done` · P0 · Threshold editor — Removed callback-driven `GtkStringList` replacement from the Component `selected-notify` path and separated stable target membership from render refresh. The exact Hue ↔ linked Saturation & Value GTK signal path completed 40 alternating selections with continuous heartbeat, precise edits, and dialog closure in `threshold-dialog.jsonl`; completed 2026-07-13.
- [x] **THR-028** — `done` · P0 · I/O ownership — Open/save/export now make the document workspace insensitive while a job owns the document and leave footer Cancel usable. A creative modal blocks job start so it cannot cover an unreachable Cancel control; a second job is also rejected without `expect`/panic. The isolated `io-workflow` audit verified dialog-conflict rejection, creative-stack lock, an actual Cancel click, cancellation/finish restoration, unchanged dirty state, and second-job rejection; completed 2026-07-13.
- [x] **THR-029** — `done` · P1 · Stability audit — Added the app-owned widget/signal runner, 100 ms JSONL heartbeat, per-process external watchdog, seven-scenario standard/narrow audit, diagnostic capture, and candid manual-coverage matrix. Verified by `tests/artifacts/audit/summary.json` with 7 pass, 0 fail, and no GTK critical/panic; completed 2026-07-13.
- [x] **THR-031** — `done` · P1 · Thresholds — Bands-count changes are now staged in the complete Threshold Mapping dialog and never rebuild an even mapping implicitly. Add splits the selected Output interval (or the widest interval) at its midpoint and duplicates its Output for pixel-exact preservation; Remove merges the selected Boundary (or the deterministic least-output-error pair), retaining the larger interval's Output with a lower-band tie break. Exact 2–32 entry repeats those safe operations as one local-history and preview action. Dialog-local Ctrl+Z/Ctrl+Shift+Z restores reductions, Cancel restores the complete opening Threshold state, and Done contributes one document-level creative-history transaction. Completed 2026-07-15. Evidence: split exactness, deterministic merge, bounds, linked/locked propagation and migration tests; expanded GTK audit assertions for add/one-preview/local undo/lock/Sync/global undo; inspected standard and narrow dialog captures. Cross-reference THR-006.
- [x] **THR-033** — `done` · P1 · Voronoi UX — Replace the disconnected Color group/Source sample controls with a legible list of independent Voronoi sites. Each site row must present its Source center color, Target color, Influence, lock state, and selection/marker identity as one coherent object, with direct selection feedback and progressive disclosure for precise controls. Completed 2026-07-15. Evidence: independent site rows show labeled Source/Target swatches, attachment, Influence, coverage, lock and stable selection identity; precise editing remains in the selected-site disclosure. Standard/narrow site artifacts, 80 tests, and the 8/8 GTK audit passed independent review.
- [x] **THR-038** — `done` · P1 · Canvas overlays — Render Voronoi sites as independent markers only; remove persistent segments between markers and do not draw Source-to-Target connections. Those lines imply an ordered path or a requirement that the desired Target color exists in the source image, neither of which belongs to the free Target-color model. First reproduce the supplied overlay and identify its current owning path, since the present marker drawing code appears marker-only; do not alter linework that is genuinely part of the source artwork. Also hide all Voronoi site indicators whenever Threshold is the active Method, including Result, Split, and Source comparison views. Switching to Threshold must remove the Voronoi-only overlay immediately without discarding site selection; switching back may restore independent markers. Keep all markers and interaction affordances out of exports. Acceptance includes an overlay-versus-source pixel comparison proving no app-drawn connecting segments, method/view transition checks, multiple independent sites, selected/unselected and locked/unlocked markers, and standard/narrow screenshots covering Result, Split, and Source in both Methods. Completed 2026-07-14. Evidence: fresh Cairo paths eliminate marker connections; six-view Voronoi/Threshold matrix verifies independent markers in Result/Split/Source only for Voronoi; standard/narrow locked and unlocked captures plus audit lock toggles verify marker states and feedback; exports remain overlay-free by architecture.
- [x] **THR-039** — `done` · P0 · Voronoi HSV — Investigate and correct the visibly wrong HSV Color matching output. The archived webapp classifies in a true three-dimensional HSV cylinder using `x = S·cos(H)`, `y = S·sin(H)`, and `z = V`; the native path currently uses a different ad hoc sum of circular Hue, Saturation, and Value deltas. Value is present in the native formula, so the observed failure must not be described as proven H/S-only binning, but the geometry is confirmed not to match the demonstrated engine and can materially change regions. Reproduce the supplied HSV/RGB/Source comparison with identical samples and Influence, isolate distance geometry from weighting, then restore the intended cylindrical 3D behavior or document and justify any deliberate deviation. Preserve circular Hue, stable behavior near zero Saturation, Value discrimination, deterministic ties, alpha handling, and floating-point precision. Acceptance requires archived/native reference assignments at hue seams, neutrals, equal-H/S differing-Value colors, differing-S/V colors, and representative image fixtures; inspected HSV/RGB/Source captures; full-resolution preview/export agreement; and a regression in the interactive audit. Completed 2026-07-14. Evidence: neutral-Influence archived geometry table covers 359/1 seam, neutrals by Value, equal H/S differing Value, differing S/V, cylinder discriminator, stable order independent of vector order, low alpha and transparent canonicalization; >1600px preview/full and PNG16 full-resolution/alpha agreement pass; Source/RGB/HSV captures were inspected. Influence formula is tested natively but no archived weight-parity claim is made. The archived-parity cylinder was later superseded by THR-057 after real-image testing exposed its near-black endpoint bug.
- [x] **THR-040** — `done` · P1 · Presets — Finalized human-readable preset JSON v2 as the only accepted user-preset format. It stores the complete intentional processing recipe, detaches image positions, excludes artwork/paths/export/UI/job state, and uses atomic XDG writes. Version 1 and malformed/incomplete files remain byte-for-byte untouched and appear as actionable diagnostics; no migration, rename, or automatic rewrite exists. Finalized 2026-07-16 with exact-version/missing-field/unknown-field, leak, round-trip, duplicate, atomic failure, and unchanged-file evidence; the user preset directory was hash-checked before and after this work.
- [x] **THR-041** — `done` · P1 · Voronoi site editing — Treat each site's Source center color as authoritative and editable, with its image-picker coordinate retained only as optional provenance/convenience. Each site owns its own Target color. Present separate Source and Target swatches on the same site row and open the transactional custom color picker for either; Target edits affect classification output only, while Source edits move the cell center and follow THR-042 reset behavior. Derive OKLab, encoded-sRGB, and cylindrical HSV coordinates from the site's one canonical Source color so changing Color matching never uses stale per-space coordinates. After manual Source editing, visibly detach or clear the old image position; resampling or moving a marker explicitly reattaches it. Persist Source, Target, optional position, Influence, and lock together per site. Acceptance includes transparent/low-alpha sampling policy, color-picker precision/transactions, matching-mode transitions, detach/reattach, project/preset round trips, deterministic preview/export agreement, and unambiguous Source versus Target labeling. Cross-reference THR-013, THR-033, THR-040, and THR-044. Completed 2026-07-14. Evidence: canonical Source with derived OKLab/encoded-RGB/HSV coordinates, separate transactional Source/Target edits, detached/attached marker state, v4 persistence, and focused core plus GTK evidence.
- [x] **THR-042** — `done` · P1 · Voronoi site replacement — Treat replacing a site's Source center as replacing that site's Source+Target pairing. A newly created site initially uses its sampled Source color as its Target. Thereafter, dragging, nudging, resampling, or directly color-editing that unlocked Source must always overwrite that same site's Target with the new Source color—even when the user previously customized the Target—and refresh the preview. Do not add follow/detach state or a confirmation: moving the center means abandoning the prior pairing and trying a new site+target. Merely selecting a site changes nothing. Make the reset immediately legible by updating both swatches during the completed adjustment; document undo belongs to THR-006, while THR-043 supplies deliberate protection. Acceptance includes create→move, nudge, resample, direct Source edit, customized Target overwrite, independent multi-site behavior, selection no-op, dirty/preview coalescing, project/preset round trips, and inspected Source/Result transitions. Cross-reference THR-038, THR-041, THR-043, THR-044, and THR-006. Completed 2026-07-14. Evidence: centralized create, drag, nudge, footprint, resample, and direct-Source replacement resets Target to Source; selection is a no-op. Expanded 2026-07-18: each replacement path now contributes one THR-006 document transaction; presets remain covered by THR-040.

Historical clarification (2026-10-03): the current implementation preserves the
authored Target when `VoronoiState::set_source` or `set_size` changes Source
(`src/document.rs`; regression `site_mutations_preserve_target_and_lock_protects_every_parameter`
in `tests/core.rs`). The completion narrative above records the earlier
behavior and is stale as a description of current behavior; preserve it as
history and reconcile the active product contract separately.
- [x] **THR-043** — `done` · P1 · Voronoi locks — Give every site one visible lock protecting the complete Source-center+Target-color pair—the immutable site definition the creator has dialled in. A locked site remains selectable and inspectable but cannot be dragged, nudged, resampled, Source-edited, Target-edited, have its Influence changed, or be deleted until explicitly unlocked. Disable all relevant controls and give immediate explanatory feedback rather than silently ignoring input. Be mathematically honest: the lock freezes that site's own parameters, not its exact pixel-membership boundary, which can still move when another unlocked site or the global matching mode changes. New sites default unlocked; locking/unlocking alone does not change processing values or schedule a preview. Persist the lock with the site in projects and presets. Acceptance covers every pointer, keyboard, color-picker, Influence, and deletion path; accessible lock state; standard/narrow layouts; no mutation under lock; unlock→edit; global/neighbor changes without locked-parameter mutation; undo/dirty behavior; and project/preset round trips. Cross-reference THR-033, THR-041, THR-042, THR-044, THR-006, and THR-040. Completed 2026-07-14. Evidence: visible persisted site lock disables Source, Target, Influence, footprint and deletion; pointer/keyboard movement is rejected; lock toggles dirty state without scheduling preview. Expanded 2026-07-18: lock/unlock is undoable, while every refused locked mutation adds no history entry.
- [x] **THR-044** — `done` · P1 · Voronoi data model — Refactor the native Voronoi recipe around independent sites rather than `ColorGroup { output_color, samples[] }`. Each site is the atomic cell definition: stable ID/order, canonical Source centerpoint in the selected three-dimensional color space, its own Target color, optional competitive weight (currently exposed as Influence), lock, and optional source-image position/sample metadata. For every visible pixel, compute the selected metric against the complete site set, apply the defined weight rule when enabled, choose the nearest eligible site, and assign that site's Target; cell boundaries are therefore derived from surrounding centerpoints, their weights, and the global metric rather than stored as site data. Ties remain deterministic and alpha policy remains deliberate. Locking freezes a site's centerpoint, weight, and Target but never promises a fixed boundary while neighboring sites, weights, or the metric change. Do not retain Color groups as a hidden processing abstraction unless they become purely optional organization with no shared Target semantics. Migrate existing v3 groups by flattening every sample into a site that inherits the former group's Output and preserves its own Source/Influence/position; define empty-group handling and bump/version the project schema safely. Update auto-initialization, processing, coverage, selection, editing, presets, export, CLI evidence, and tests together so preview/full export cannot disagree. Acceptance includes one-site-one-cell fixtures, unweighted/default-weight geometry, controlled weighted-boundary shifts, surrounding-site edits, multiple former samples sharing an inherited Target but becoming independently editable afterward, migration round trips, stable IDs/ties, all matching modes including THR-039 cylindrical HSV, locks, and inspected standard/narrow workflows. Completed 2026-07-14. Evidence: independent VoronoiSite model, site-ID coverage, stable order/ID ties, preserved weighted distance and alpha policy, true HSV cylinder, deterministic v3 flatten migration, v4 validation, 55 core tests, strict build gates, audit, and inspected standard/narrow captures.
- [x] **THR-046** — `done` · P1 · Color pipeline — Audited the native and archived perceptual paths before implementation. Tagged RGB inputs transform from embedded ICC to canonical encoded sRGB in floating point with relative-colorimetric intent before linearization and OKLab; invalid/non-RGB profiles fail explicitly. The finalized current-only project v5 path always uses that managed decode, and THR-018 removed the former pre-release unmanaged reopen path. Perceptual matching remains exactly Cartesian OKLab `dL² + da² + db²` without axis normalization or UI-space distance. Automatic sites cluster an alpha-weighted bounded histogram of the complete source distribution and choose actual full-resolution Point samples, eliminating nearest-neighbor proxy phase loss. Influence scales the complete squared metric by `2^-clamp(Influence,-4,4)`, with its radial meaning documented. The current bounded linear-sRGB display/PNG/EXR policy is explicit; OKHSL UI and extended-gamut delivery remain correctly owned by THR-051/013/027/045. Completed 2026-07-15 and reconciled with the final format contract on 2026-07-16. Evidence: independent Display-P3 matrix fixture, tagged-sRGB/current-project tests, known OKLab colors/round trips, axis-discriminator and ±4 Influence assignments, checkerboard distribution regression, strict all-target Clippy, release build, 8/8 GTK audit, inspected standard Result and narrow Split artifacts with perceptual sidecars, and independent closeout review.
- [x] **THR-047** — `done` · P1 · Thresholds — Replaced the inspector's insensitive Link, Process/Bypass, and Bands widgets with synchronized plain-text summaries; **Working space** is the one editable inspector control and **Edit mapping…** is an explicit focusable launcher for detailed edits. State refresh remains authoritative after dialog transactions, presets, history, and space changes. Completed 2026-07-15. Evidence: the inspector ownership audit verifies one-preview RGB→HSV switching, synchronized Hue summary, focusable Working space and launcher, 91 native tests, strict Clippy/release gates, 8/8 GTK audit, and inspected 1180×760 plus 720×700 captures.
- [x] **THR-048** — `done` · P2 · Threshold dialog — Removed the redundant **Remove Band** and **Add Band** buttons. One compact 2–32 Bands numeric stepper now owns plus/minus changes while retaining exact safe split/merge behavior, selected-handle semantics, locks, linked propagation, local history, and one preview per completed change. Completed 2026-07-15. Evidence: focused split/merge model tests, live increase/decrease/undo/locked audit paths, and inspected standard/narrow dialog captures.
- [x] **THR-049** — `done` · P2 · Threshold dialog — Removed **Working space** from **Edit Threshold Mapping** and made the inspector selector authoritative. A newly opened dialog inherits the active RGB or HSV space; the modal parent lock plus an explicit live-dialog guard prevents ambiguous external space changes, while retained per-space mappings and dialog Done/Cancel behavior remain intact. Completed 2026-07-15. Evidence: inspector switch→HSV dialog reopen→Hue edit, global dialog undo, whole-state Cancel, focus/accessibility audit, and inspected standard/narrow captures.
- [x] **THR-050** — `done` · P2 · Threshold dialog — **Synchronize mappings** continues to name its source and every destination, now striking through each locked destination immediately. Its non-visual accessible label and description explicitly name writable and locked-skipped channels. Hue remains excluded and label refresh does not schedule processing. Completed 2026-07-15. Evidence: zero/one/two locked RGB and locked Saturation→Value presentation fixtures, existing synchronization/lock model tests, live GTK lock-change markup assertion, one-preview copy assertion, strict gates, and inspected narrow layout.
- [x] **THR-053** — `done` · P1 · Voronoi inspector — Consolidated site browsing and editing into one **Color sites** section. Every row directly exposes labeled Source and Target swatches, lock, Influence, attachment, and coverage; either swatch opens the transactional picker and selected-site precision actions remain directly beneath the list. Removed the redundant Add Site action: clicking empty visible Voronoi artwork now samples and creates a site, while a 14-pixel marker hit selects the existing site and Threshold mode ignores the gesture. Moved Color matching directly below Smooth, made it Voronoi-only, placed Presets after active creative controls, and removed Hue Rotation from the main inspector in every mode. Completed 2026-07-15. Evidence: 97 native tests, strict all-target Clippy, optimized build, 8/8 GTK audit including Target-picker and direct-add paths, and inspected standard/narrow Voronoi plus Threshold artifacts.
- [x] **THR-054** — `done` · P1 · Desktop workspace — Rebuilt the inspector around compact, keyboard-collapsible desktop sections. Method now combines the engine toggle, auto-apply Presets and Voronoi Matching without explanatory-card overhead; Smooth lives beside the comparison controls; Color sites receives the bulk of sidebar height with compact master/detail rows; Pipeline/profile data occupies the footer's far right. Split manipulation is direct on the canvas through a visible divider and grip, with a 12-pixel drag target, cursor feedback, bounded geometry and keyboard fallback; the separate lower slider is gone and site interactions remain available away from the divider. Completed 2026-07-15. Evidence: 98 native tests, strict all-target Clippy, 8/8 GTK audit, optimized build, standard Result/Split, narrow Split and Threshold artifacts, and independent UX review.
- [x] **THR-055** — `done` · P1 · Voronoi site details — Replaced the detached global Site details panel and selection-dependent Influence row with one concise accordion tile per site. Each visible title is only its sequential number; aligned Source and Target swatch columns, attachment/coverage, lock, and disclosure remain in the primary row. Influence, Source position, Footprint, and Delete live inside the expanded tile, with zero-or-one open and an open panel following row/canvas selection by stable site ID. Removed the Marker/ID/coordinate block while retaining internal IDs for processing and persistence. Completed 2026-07-16. Evidence: 98 native tests, an explicit live accordion identity/single-open audit, 8/8 GTK scenarios with no critical diagnostics, and inspected 1180×760 plus 720×700 expanded-site captures.
- [x] **THR-056** — `done` · P1 · Voronoi color matching — Added explicit **Perceptual (OKHSL)** matching beside Perceptual (OKLab), RGB, and HSV. Bounded canonical Source/pixel colors compare in the seam-safe unit cylinder `(S·cos(2πH), S·sin(2πH), L)` with ordinary squared Euclidean distance; zero Saturation erases Hue, and Influence scales the complete metric without per-axis weights. OKLab remains the default. The UI and documentation deliberately describe this as perception-informed cylindrical matching rather than ΔE-grade uniformity. Completed 2026-07-16. Evidence: canonical coordinate, seam, neutral, Saturation, Lightness, Influence, tie, alpha, project/preset, legacy-HSV serialization, and preview/full fixtures; 100 native tests; strict Clippy; optimized build; 8/8 GTK audit visiting all four modes; inspected standard/narrow OKHSL artifacts with actual/asserted sidecars; and independent review with no P0/P1 findings. Directional release startup-to-screenshot timing on the embedded 1254×1254 example had a 1.60s median for OKHSL versus 1.36s for HSV across three runs; one OKHSL screenshot-retry outlier took 3.17s, so these numbers bound end-to-end interaction cost rather than isolate the matching kernel. THR-057 later changed only HSV processing geometry; THR-058 then removed OKHSL matching from the creator-facing menu while retaining the dormant implementation for possible research.
- [x] **THR-057** — `done` · P0 · Voronoi HSV — Replace the archived unit-cylinder HSV metric with an endpoint-aware cone because relative Saturation and unstable Hue retained full radial weight near black, overwhelming a much smaller Value difference and sending dark pixels to brighter sites. HSV now compares `(S·V·cos(H), S·V·sin(H), V)`, which is equivalent to using encoded-RGB chroma as the radial coordinate and naturally collapses Hue at black. OKHSL processing is deliberately unchanged while real-image comparison determines whether that separate matching mode remains useful. Project and preset serialization remain compatible, but existing HSV cell boundaries intentionally change. Completed 2026-07-16. Evidence: the sampled `#010101` → `#010322` versus `#509bb4` regression now selects the darkest site; seam, neutral, Value, deterministic tie, Influence, alpha, preview/full and PNG16 export coverage remain green; 100 native tests, strict Clippy, optimized build, and an inspected live HSV render pass with the darkest example site increasing to 24.6% coverage.
## THR-060 - Voronoi-only GTK4 refactor

Status: implemented work accepted by the user on 2026-10-07; technical verification remains partial.

User-directed scope: remove Thresholds and mode switching; remove libadwaita;
adopt Toniator-style GTK4 presentation; extract authoritative document/session,
job, picker, and processing boundaries; preserve retained creative capabilities.
Project v6 and preset v3 deliberately reject older files without rewriting them.

The architecture checkpoint passed 88 tests before the final GTK4 edits.
Resource/template/dialog compilation, final regression and native UI checks,
and measured performance decisions remain unverified. See
`docs/FUNCTIONAL_AUDIT.md` for evidence and remaining checks. User acceptance
covers the current implementation, not technical evidence that was not collected.

Thresholds-only THR-998, THR-024, and THR-023 are superseded by the explicitly
requested feature removal, not fixed in their former implementation. Their
historical entries remain intact. Other issues remain open unless separately
resolved with evidence; this refactor does not imply blanket closure.

## THR-061 - Voronoi boundary blending / color transition

Status: implementation present; verification in progress, not complete or accepted.
Priority: P1.

User-approved direction: one global Transition width, Oklab/Linear RGB mixing,
Multisite/Shared borders scope, and smooth multiway junctions. Hard mapping and
coverage remain unchanged at width zero. Shared borders requires actual weighted
region contacts, not a nearest-two shortcut. Existing current-format files remain
readable; no legacy preset conversion is included.

Initial implementation passes 105 tests, strict Clippy and the app build. One new
whole-project round-trip test fails on existing f64 site-position JSON precision.
Rendered evidence also exposes an overly conservative coplanar contact fallback;
its correction is identified but pending approval. See
`docs/TRANSITION_VERIFICATION.md` for evidence and remaining work.
## THR-062 - Existing-project Save holds a read borrow while starting a job

Status: fixed and verified; existing-path Save completed in private Sway on 2026-09-19. See `docs/BUG_HUNT_FOLLOWUP_2026-09-19.md`.
Priority: P1.

In `src/shell_actions.rs`, `prompt_project_save` reads `project_path` in an
if-let condition and calls `start_project_save` from its body. The temporary
RefCell read guard survives into a path requiring mutable state in `begin_job`.
Copy the path to a local before the conditional, then exercise Save on an
already-named project. Not yet reproduced through a native file workflow.

## THR-063 - Drag completion does not enable document Undo

Status: fixed and verified; canvas drag enables Undo, with native Undo/Redo and savepoint readback. See `docs/BUG_HUNT_FOLLOWUP_2026-09-19.md`.
Priority: P1.

After moving a source marker in a clean Spectrum Example, pixels, coverage, and
dirty state update, but Undo stays disabled. `canvas_sampling` completes the
session gesture and schedules preview without synchronizing document history
controls. The session-level drag regression passes, demonstrating the missing
GTK projection coverage. See `docs/BUG_HUNT_2026-09-13.md` and `drag-result.png`.

## THR-064 - Picker local Undo does not restore expected displayed Lightness

Status: fixed and verified; rounded picker display input no longer adds spurious local edits. See `docs/BUG_HUNT_FOLLOWUP_2026-09-19.md`.
Priority: P2.

In Choose Target Color, set Lightness from approximately 1.7168 to 45. Activating
local Undo and reading Lightness still returned 45; Redo also returned 45.
Cancel and reopening returned 1.7168, so the tested draft did not leak into the
document. Diagnose gesture coalescing, rounding/no-op steps, and widget refresh
before choosing a fix. Do not infer global history failure from this result.

## THR-065 - Enforce application layout minimums and right-pinned side panel

Status: automated layout verified on private Sway and isolated GNOME/Mutter; current layout accepted by the user on 2026-10-07. Broader desktop and assistive-technology review remains open.
Priority: P3 (low).

This is an application layout enforcement issue, not merely inspector clipping.
The inspector is the side panel. With it visible, enforce its minimum width and
keep it pinned to the right window border. The overall window minimum width
should accommodate the minimum canvas width plus the minimum side-panel width,
including the divider and relevant spacing. With the panel hidden, allow a
smaller window consistent with the canvas minimum. Preserve vertical scrolling
for settings that exceed the available height.

The visible inspector should remain right-pinned, with its width preserved when
the window is resized. Hiding the inspector should permit a narrower window;
compact header controls must remain available through the Document menu.

Historical report (2026-09-19): resizing the private output from 1440x1000 to
1024x600 clipped side-panel controls, and the attempted fix did not resolve it
in that check. Manual panel hiding yielded a usable 720x600 canvas. See
`docs/BUG_HUNT_FOLLOWUP_2026-09-19.md` and `responsive-1024.png` /
`responsive-720-hidden.png` in the earlier bug-hunt evidence.
Completed 2026-10-07. The workspace now keeps a minimum 344 px canvas and
360 px right-pinned inspector, with a 716 px visible-workspace minimum. When
the inspector is hidden, Save/Undo/Redo move into the Document menu and the
window can shrink to 600 px. The preferred inspector width survives temporary
minimum-size clamps, hiding/showing, and window resizing.

Evidence: private-Sway readback moved the divider to 500 at 1024 px, hid the
inspector and resized to 600 px, showed it again (the window returned to its
visible-workspace minimum), then grew to 1180 px and restored divider position
656 with the same chosen inspector width. A follow-up extreme-drag run clamped
the divider at 344 after dragging to 0 and at 808 after dragging to the far
right at 1180 px; shrinking to 716×450 kept the inspector controls visible and
vertically scrollable with Site 5 expanded. Captures include
`divider-hidden-600-final.png` and `divider-hidden-menu.png` from
`ui-run-20261007-211111-471880`, `divider-restored-preferred.png` from
`ui-run-20261007-211456-488880`, and `divider-short-fixed.png` /
`divider-scrolled.png` from `ui-run-20261007-212156-527488` under
`.codex-work/evidence/`. An automated isolated GNOME 50.5/Mutter check also
maximized at 1280×800 and restored to 1144×736 with the mapping and five-site
inspector visible; see `target/validation/release-readiness-20261007/gnome/`.
The portal open/cancel and PNG8 export/source/project pixel verifier passed in
that isolated run; `final-debug-app.log` is empty. The focused split-bound test,
strict Clippy, and build passed. The user's 2026-10-07 acceptance covers this
current layout; broader desktop and assistive-technology review remains open.

Follow-up 2026-10-07: the user found that dragging the workspace divider beyond
its limits with the mouse held made it alternate between GTK's dragged position
and the application's idle clamp. The earlier extreme-drag checks read the
position only after release, so they missed this. The pane now assigns its
start/end children without GtkBuilder's bare-child defaults overriding the
non-shrink settings; the viewer requests its 344 px minimum, and position
notifications record the preferred inspector width without scheduling a clamp.
When the window is too narrow to fit that preferred width, only a real pointer
drag or focused-pane key action can replace it; GTK's resize notifications
cannot silently erase it.
In a private-Sway held-drag comparison at 1180 px, the previous binary's 100
rightward held samples included 808, 1117, and 1125, then returned to 808 on
release. The current binary held at 815 for all 100 moving and 30 stationary
samples and remained there on release; a leftward run held and released at 346.
The 1024/500 to 1180/656 width-restoration check still passed. Raw traces are
under `target/validation/divider-drag-20261007/`. The canvas border now has
square corners, as inspected in `.codex-work/evidence/ui-run-20261007-220459-591391/fixed-ready.png`.
A final real-pointer workflow chose 500 at 1024 px, hid the inspector, shrank
the window to 600 px, showed the inspector, and grew to 1180 px; it restored
656. After narrowing to 800 px, an intentional pointer drag chose 420, and
growing back to 1180 px placed the divider at 800. The focused split test,
strict binary Clippy, and current debug build passed after this input-origin
change. The final debug rebuild repeated the held-drag check: all 100 moving,
30 stationary, and release samples stayed at 815 on the right and 346 on the
left (`final-right.json` and `final-left.json` in the same validation directory).

The final-source AppImage at
`target/distribution/0.2.0-icn3p06p/appimage/output/Chromiator-0.2.0-x86_64.AppImage`
passed AppDir and extracted-payload audits (119 ELF files, zero errors) and a
normal FUSE private-Sway launch with saved project and populated Color sites.
Its held pointer traces stayed at 1073 right and 346 left through all 100
moving, 30 stationary, and release samples of a 1438 px pane; the inspected
`ui-run-20261007-222015-660143/packaged-corners.png` shows square canvas corners.
Packaged stderr was empty. This scoped package smoke did not rerun the prior
candidate's clean-Debian project workflow or GNOME portal export; see
`docs/DISTRIBUTION.md`. Final-source isolated GNOME maximize/restore kept the
pane and Color sites/Site 1 available through semantic readback, but its portal
screenshot request failed, so GNOME visual acceptance remains pending.
> THR-061 status update (2026-09-19): implemented and verification complete;
> artistic user acceptance pending. Priority P1. This supersedes the earlier
> implementation-in-progress and solver/serialization blocker notes below.
> Evidence: 111 tests, strict Clippy and build; three opt-in release checks;
> twelve inspected fixtures; native width, blend-space/scope, Undo/Redo,
> save/reopen and PNG 16-bit export checks. The dropdown harness failure is
> corrected and verified. See `docs/TRANSITION_SOLVER_CORRECTION.md` for paths,
> limits, and the measured high-site-count Shared borders cost. THR-065 remains
> deferred; no layout or user-owned CSS changes were made for this closeout.
## THR-066 - Pre-alpha file-format and preset cleanup

- Status: open; required before alpha, not part of the current mode removal.
- Priority: P1, pre-alpha readiness.
- Context: the user confirmed that file formats are not final and compatibility
  breaks are acceptable during this pre-alpha development phase.
- Scope: reconcile project/preset schemas with the final supported controls,
  refresh bundled fixtures and examples, inventory obsolete personal presets,
  and document the supported format and rejection policy before alpha.
- Preserve user-owned files; inventorying obsolete files is not permission to
  rewrite or delete them. Agree on cleanup handling before changing user data.
- Completion evidence: current-format round trips and rejection tests, valid
  bundled presets/examples, and an explicit documented alpha format decision.

> THR-061 follow-up: Shared borders, its scope control/state, and its contact
> solver were removed by user decision. Multisite blending is now the only
> behavior. No compatibility shim was added. The user accepted this work. Test
> cleanup and verification are complete: 103 tests, strict Clippy, build, three
> opt-in release checks, inspected images and a focused private-Sway transition
> check pass. See `docs/TRANSITION_TEST_CLEANUP.md`; earlier records below are
> historical. THR-066 remains open for pre-alpha format/preset cleanup.

## Unresolved — release verification and distribution

- [ ] **THR-080** — `open` · P2 · Windows distribution — Add a Windows version
  of Chromiator. Requested 2026-10-14; tracker-only, implementation not started.
  Plan the supported Windows versions, architectures, native GTK dependencies,
  and distribution format before implementation. Preserve the existing editing,
  color-processing, project/preset, and image-format capabilities. Acceptance
  requires a reproducible package and testing on Windows: launch, import, edit,
  compare, export, save/reopen, user preset storage, file dialogs, keyboard
  navigation, and display scaling. Cross-reference THR-071 and THR-079.

- [ ] **THR-081** — `open` · P3 · Deferred macOS distribution — A Mac version
  is explicitly deferred by the user (2026-10-14), who does not have a Mac
  available for testing. Do not start implementation or release work. Revisit
  only when Mac testing is available and the user reactivates this work;
  building alone would not establish native runtime or UI compatibility.

- [ ] **THR-070** — `in-progress` · P1 · Release evidence — Freeze v0.2.0, project v6,
  preset v3, and all 19 built-ins as read-only golden anchors; generate compact
  deterministic ramp, boundary, saturated/neutral, 256-alpha, and flat-art
  fixtures. Record full winner-site IDs per pixel as well as rendered pixels;
  coverage counts alone cannot establish partition identity. Compare preview,
  export, PNG8 alpha/RGB, dimensions, embedded source bytes, reopened recipe,
  width 0/100, smoothing, ordered hue operations, zero-site pass-through,
  Desert Dusk, and target-only edits. Old v5/v2 files must still reject without
  rewrite. User decision (2026-10-03): preserve existing rendering and saved
  compatibility; document and test the exact conditions for source-alpha and
  selected-Target preservation. This supersedes THR-066's earlier permission
  for compatibility breaks within this task. No implementation or acceptance
  is implied. Cross-reference
  THR-061 and THR-066. Stage 0 is authorized for headless characterization;
  GUI verification and acceptance remain pending. Headless result
  (2026-10-03): five focused regressions pass with the first-capture generator
  ignored. The 19 serialized presets and applied recipes, v6 project/source
  reopen, hard and blended output, PNG8 alpha/Target membership, matching-space
  and edit winner maps, smoothing, hue ordering, and zero-site behavior are
  frozen. See `tests/fixtures/release-0.2.0/SHA256SUMS` and
  `target/validation/stage-0/release-anchor-candidate/`. No GUI/Sway or clean
  system launch was attempted, so THR-070 remains in progress.

  Stage 0 update (2026-10-03): the user accepted the headless regression
  evidence. GUI and workflow coverage was not accepted and remains open; THR-070
  stays `in-progress`.

- [ ] **THR-071** — `v0.3.0 package checks complete; broader environment certification remains open` · P0 · Distribution/runtime — Establish a reproducible
  x86_64 package on a pinned build environment for the proposed Debian 13 /
  glibc 2.41 minimum and current Fedora 44 native Wayland. Audit the complete
  AppImage ELF/helper closure and host Fontconfig, HarfBuzz, and glycin
  providers. The current artifact hash
  `e5005adb8ed75796bbf222f919d3821695eb18bdcbec719a00aaa828e6168c70` matches
  published v0.2.0; static inspection found seven bundled libraries requiring
  GLIBC_2.43, while the main executable requires at most 2.35. Fontconfig and
  HarfBuzz providers are host-resolved. This is a package-compatibility failure
  against the proposed floor, not a clean Debian runtime reproduction. Verify
  welcome decode fallback without masking artwork or Spectrum Example errors.
  On a clean minimum-baseline machine, use a smoke harness with explicit
  package/output paths and prebuilt fixtures, no Cargo build or `target/debug`
  assumption; test default welcome launch, FUSE and extracted `AppRun`
  separately, PNG import/export, and project save/reopen through the GUI.
  Retain dependency reports, logs, screenshots, and output hashes. Cross-reference
  THR-034, THR-035, and THR-066. The user authorized Stage 1 packaging build
  and headless audit implementation in this turn. At that implementation
  stage, fresh GUI and clean-Debian runtime verification were still pending;
  current-candidate results are recorded below. The embedded welcome decoration now
  uses the Rust raster decoder and can be omitted on decode failure. Both
  headless welcome tests pass, including valid Spectrum pixel-byte equality.
  A pinned Debian 13 x86_64 builder, explicit Fontconfig/HarfBuzz closure, and
  fail-closed AppDir ABI audit are implemented; the retained v0.2.0 AppDir fails
  the audit for seven GLIBC_2.43 libraries and missing providers as expected.
  Planning-time status before the pinned runtime was supplied (2026-10-03):
  the builder had not run and no compatible AppImage existed; see the current
  Stage 1 result below.

  Earlier Stage 1 result (2026-10-04; supersedes the planning-time statement
  above that the pinned builder had not run): the Debian 13 x86_64 image
  `3e74a6b29fcfaa36ce01a16c40f356ba68509920002a37360129defbf09ec537` built
  with glibc 2.41, the Rust 1.97.1 archive hash verified, and offline release
  compilation passed. The staged AppDir audit passed for 119 ELF files, maximum
  GLIBC 2.39, zero errors against 2.41, Debian `ldd -r` resolution, and
  loadable bundled Fontconfig/HarfBuzz providers. Its report is
  `target/distribution/0.2.0-kj2p818g/appimage/output/abi-audit.json`.
  The official AppImage type-2 runtime input is now versioned and hash-pinned:
  release 20251108, source commit
  `dd6cebedcbddde9c82f89b011e8e1d40b6e43868`, release ID 260789861, asset ID
  326011592, 944632 bytes, SHA-256
  `2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d`.
  Local verification matched the GitHub API digest; the release is versioned
  but is not marked immutable. Host and builder verify the input, stage it
  read-only, and pass it to the output plugin with network disabled. The
  2026-10-03 attempt using the prior path failed on appimagetool's mutable
  runtime fallback. The attempted command `python3 -B scripts/build_distributions.py
  appimage > target/distribution/stage1-build-5.log 2>&1` was rejected before
  execution with `approval required by policy, but AskForApproval is set to
  Never`; it was not retried. No candidate/hash or extracted
  payload audit exists. Packaging tests passed 13/13; AppImage `--check`,
  Python compile, smoke-script syntax, and diff checks passed in the writer's
  recorded results.
  GUI was authorized but remains blocked by the execution-policy gate. The
  Earlier (2026-10-03), inventory/preflight and SquashFS inspection attempts
  were rejected with
  `approval required by policy, but AskForApproval is set to Never`; they were
  not retried, and current VM/runtime availability is unresolved. See
  The prior attempt is recorded in `target/distribution/stage1-build-4.log`.
  no `stage1-build-5.log` result exists. Runtime retrieval, exact CLI use, and
  Runtime retrieval and provenance instructions are in `docs/DISTRIBUTION.md`;
  verification history is in `docs/FUNCTIONAL_AUDIT.md`. This dated planning
  status predates the completed current-candidate package checks below; no
  publication or Stage 2 work is implied.

  Candidate continuation (2026-10-04): the supported new-task approval path
  permitted the pinned pipeline. Build 5 was rejected by the strict audit for
  Vulkan-loader reinsertion; build 6 stopped on CLI syntax. The bounded final-pass
  exclusion fix now uses repeated options verified with the pinned binary;
  all 13 packaging tests pass. Build 7 produced a 28,228,088-byte AppImage,
  SHA-256 `a123e544a6069701235a338c2a0174a972db1fe7e5a0a2f782318732c3bdf621`. Post-output AppDir and
  extracted-payload audits both pass: 119 ELF files, maximum GLIBC 2.39,
  zero errors against 2.41. Evidence: `target/distribution/0.2.0-vsd173k4/appimage/output/`
  and `target/distribution/stage1-build-7.log`. Base `425760c` plus local packaging
  fix and the preserved local icon input are recorded in candidate provenance.
  Fedora GUI control is unavailable through native CUA in this task;
  FUSE/GUI and clean-Debian runtime checks remain pending. THR-071 stays
  `in-progress`; this is test readiness, not acceptance. No further commit,
  push, release, or Stage 2 work is implied.

  Bounded cloud update (2026-10-04): the unchanged candidate SHA-256
  `a123e544a6069701235a338c2a0174a972db1fe7e5a0a2f782318732c3bdf621`
  passed extracted GUI testing on Debian 13.6/glibc 2.41, XFCE/X11 with a
  Cairo renderer environment override and no host-library replacement. All
  five 256 × 128 GUI exports matched golden RGBA exactly; hard output used
  five RGB colors with exact source alpha at smoothing/hue 0. Save, close,
  relaunch, and reopen preserved golden v6 source bytes and recipe. Static
  audit: 119 ELF files, zero errors, maximum GLIBC 2.39. Evidence reported by
  the cloud test handoff: ChatGPT Library `libfile_edc44f21a56c81918da4a0391cefe8ec`;
  detailed qualifications are in `docs/FUNCTIONAL_AUDIT.md`.
  Ordinary FUSE launch failed because `/dev/fuse` was absent; stock extracted
  launch aborted on missing `libGLESv2.so.2`. Development tools were installed,
  so the Cairo pass is not pristine-runtime acceptance. THR-071 stays
  `in-progress`: stock extracted dependency/prerequisite verification, clean
  minimum-runtime workflow, FUSE-capable launch, and Fedora GNOME/Wayland GUI
  verification remain open. Fedora native CUA was unavailable. Cross-reference
  the newly recorded chooser mismatch THR-075. No implementation is authorized
  by this evidence-recording update.

  Previous internal candidate update (2026-10-07; the q93 candidate is superseded
  by the current-source rebuild, whose final evidence is recorded separately):
  pinned build candidate
  `target/distribution/0.2.0-q93_3i2j/appimage/output/Chromiator-0.2.0-x86_64.AppImage`,
  29,583,864 bytes, SHA-256
  `6919478aa842246f16f871ae254da54d78f35274e6f6c97daeb088ef136b45a5`, based on
  HEAD `aff7001ed23e3d3ac63cdec39cd5e57fba17e3c0` plus retained dirty Ctrl+O and
  packaging edits. Both final AppDir/payload audits pass for 119 ELF objects,
  zero errors, maximum GLIBC 2.39 against the 2.41 ceiling. Clean Debian 13.7 /
  glibc 2.41 stock AppRun testing used a runtime-only image (no compiler,
  `pkg-config`, GTK development package, launch network, or GPU device). Direct
  runtime packages: `fontconfig`, `fonts-dejavu-core`, `libegl1`, `libgbm1`,
  `libgl1-mesa-dri`, `libgles2`, `libvulkan1`, `mesa-vulkan-drivers`,
  `shared-mime-info`, and `xkb-data`; see the retained full package manifest.
  Adwaita icons are bundled. An A/B run established that host
  `shared-mime-info` supplies required MIME data for SVG icons. The hook loaded
  the relocated SVG loader/librsvg; with `GSK_RENDERER` unset, process maps
  showed EGL/GLES/Mesa userspace, without GPU passthrough (no hardware
  acceleration claim).

  The clean runtime rendered welcome and Spectrum, imported the raw PNG fixture,
  opened and saved/reopened the v6 project with matching source bytes and full
  manifest, and exported 256 × 128 RGBA pixels exactly matching the hard golden.
  Ordinary FUSE launch on the Fedora host mounted and rendered welcome and
  Spectrum. The helper's AT-SPI name query first timed out because it queried
  `Chromiator` while the package root was `AppRun.wrapped`. Explicitly selecting
  `AppRun.wrapped` still exposed only a top-level frame; the cause is unconfirmed
  and is recorded under THR-077. Spectrum selection used the screenshot. The
  package GUI launch succeeded, but its AT-SPI readback remains unverified.
  Logs, screenshots, manifests, artifact hashes, and provenance are under
  `target/distribution/0.2.0-q93_3i2j/appimage/`. All GUI evidence for q93 is
  private Sway; Fedora GNOME/Mutter and portal checks were not performed on
  that candidate. The later isolated debug-app GNOME checks do not transfer to
  q93 or any AppImage. Current-source package runtime checks are recorded
  below; human acceptance remains pending. The general smoke script was not used.
  Cross-reference THR-073 and THR-077; no separate issue ID was added for the
  unconfirmed packaged-tree observation.

  Superseded source-pixel candidate (2026-10-07):
  `target/distribution/0.2.0-zdff2hnm/appimage/output/Chromiator-0.2.0-x86_64.AppImage`,
  29,608,440 bytes, SHA-256
  `2de350f485847f2df97a8991393c6b1e6d009a6d281d5e14d43d2697b41f97e5`, based
  on checkpoint `98c28be` plus retained worktree changes. Its captured
  `src/main.rs` matched the file at that build and includes the deferred
  GtkPaned position clamp later replaced for held-drag behavior. AppDir and
  packaged-payload audits pass for 119 ELF
  objects, zero errors, and maximum GLIBC 2.39 against 2.41; both SHA256SUMS
  checks pass.

  On Fedora's isolated GNOME 50.5/Mutter session, ordinary FUSE launch and
  AppRun.wrapped AT-SPI readback passed; five color sites remained visible after
  maximize/restore. Portal Open/Cancel and PNG8 export/save passed, with
  byte-identical portal and native outputs and empty packaged-app stderr. In
  clean Debian 13.7/glibc 2.41, stock AppRun used the default renderer without
  `GSK_RENDERER` override, compiler, `pkg-config`, host Adwaita theme, or
  launch-time network. The packaged project loaded, exported PNG8, saved with
  Save As, and reopened through the native chooser; verification confirmed
  exact source bytes and pixel equality between reopened processing, export,
  and preview samples. Evidence is under
  `target/validation/release-readiness-20261007/` and
  `.codex-work/evidence/ui-run-20261007-212156-527488/`. The full preset/edit/
  compare/reopen workflow passed in private Sway; GNOME only exercised portal
  open/cancel and export/save, not project choice and editing. Human acceptance
  remains pending; see `docs/DISTRIBUTION.md` for artifact details.

  Current-source divider-fix candidate (2026-10-07):
  `target/distribution/0.2.0-icn3p06p/appimage/output/Chromiator-0.2.0-x86_64.AppImage`,
  29,608,440 bytes, SHA-256
  `aac5f8904f65321b573414656c5ece703054585d0ba0b802ab8c6ee40f4eff69`.
  The captured main source, UI template, and stylesheet hashes match the final
  local files; all 22 unrelated worktree file hashes remained unchanged from
  the preflight inventory. Both AppDir and extracted-package audits pass for
  119 ELF files, zero errors
  against the proposed GLIBC 2.41 baseline. Ordinary FUSE launch in private
  Sway loaded a saved project and a populated Color sites inspector; package
  held-drag readback stayed at 1073 right and 346 left across 100 moving,
  30 stationary, and release samples at a 1438 px pane. The inspected package
  screenshot shows square canvas corners, and packaged stderr was empty.
  This smoke did not repeat the predecessor's GNOME portal/export or
  clean-Debian project workflows; their results remain historical to that
  earlier source. Human desktop review and user acceptance remain pending;
  see `docs/DISTRIBUTION.md` for exact artifacts.

  Current v0.3.0 package results (2026-10-07): the x86_64 AppImage is
  `target/distribution/0.3.0-8xyav9nb/appimage/output/Chromiator-0.3.0-x86_64.AppImage`,
  29,608,440 bytes, SHA-256
  `d885280be5a8865ae0233f5b48828542adcd3244ac10bb83da0de8cc738572a7`.
  Its AppDir and extracted-package audits each pass with 119 ELF files, zero
  errors, and GLIBC requirements within the 2.41 ceiling. The x86_64 Flatpak is
  `target/distribution/0.3.0-0y94c7xc/flatpak/Chromiator-0.3.0-x86_64.flatpak`,
  3,332,168 bytes, SHA-256
  `61d0ddd54174df564063f2782d1e4492e166c96cfa9264ca4c62890c655dfb1e`.
  Each exact bundle passed all six private-Sway audit routes: shell, Voronoi,
  presets, picker, I/O, and responsive. Both logs had empty stderr with no
  warning, GTK critical, or panic. Parent-inspected captures
  `target/validation/release-0.3.0/appimage-example.png` and
  `flatpak-example.png` show the square canvas corners and six-site inspector.
  These package checks are complete. They do not certify a clean-Debian desktop,
  GNOME/Mutter, or full assistive-technology behavior; keep those limits
  explicit in release claims. See `docs/DISTRIBUTION.md` for snapshot evidence.

  Current pending-source follow-up (2026-11-28): real AppImage runtime
  extract-and-run and disposable Flatpak GNOME 51/Mutter portal workflows now
  cover source import, edit/Undo/Redo, exact Targets, actual host-file save/export,
  cold project reopen, remembered format/Enter and live themes. Both package
  snapshots match current compilation inputs; both AppImage audits pass 119 ELF
  files with zero errors. The launcher no longer forces a launch-time theme and
  includes the matching pinned Fontconfig configuration. Residual warnings come
  from the older library scanning unused newer host templates; active rules and
  rendering were verified separately. Normal AppImage FUSE mounting, clean
  minimum-baseline and human/screen-reader certification remain separate from
  this contained current-host evidence. Exact hashes and limits are in
  `docs/STABILIZATION_2026-11-28.md`.

- [ ] **THR-072** — `open` · P1 · Editing workflow proposal — After THR-070 and
  THR-071 review, observe small-palette remapping, Target edits, independent
  Source/Target editing, Influence, geometry, and hard/blended artwork results.
  Present a bounded proposal around the existing Transition width, with one
  undo transaction and clear Source-anchor/output, matching/blend-space, and
  marker/export explanations. Make conflicting smoothing, hue, and empty-site
  settings visible rather than promising exact tones or unchanged alpha when
  those conditions are not met. Do not add a serialized mode, change defaults or
  presets, claim a Target swatch always equals final output, or redesign the
  engine here. THR-034, THR-035, and THR-061 are related; implementation needs
  separate scope approval. Guidance update (2026-11-28): the separately approved
  THR-085 work adds native Palette behavior help covering hard Targets, blending,
  smoothing, post-map Hue, zero-site pass-through and alpha/precision caveats.
  This closes the missing in-product explanation in this proposal. Remaining
  criterion: the broader observed editing-workflow proposal and user review;
  no strict-palette mode, defaults or engine semantics were changed.

- [ ] **THR-073** — `verified; user accepted 2026-10-07` · P1 · Integrated workflow verification — After
  separate scope approval, verify welcome → import → edit → compare → export →
  save → reopen with preset and regression cases. Compare full output pixels,
  dimensions, embedded source bytes, and reopened recipe; inspect marker-free
  exports beside editor screenshots. Snapshot document, selection, history,
  redo, dirty state, and output around dialog cancellation. Actual long-running
  render/export cancellation remains a separate follow-up; ordinary dialog
  cancellation does not prove it. Invalid raster/project input must leave the
  active document intact. Keep focused tests, full locked-suite results, strict
  Clippy/build, screenshots, and artifacts; distinguish automated evidence from
  human GNOME acceptance. Cross-reference THR-006, THR-034, THR-035, THR-061,
  and THR-066.

  Verification update (2026-10-07): the full GUI workflow passed on private
  Sway: import, apply Desert Dusk, edit σ, compare in Split view, export PNG8,
  save, and reopen. The verifier confirmed exact embedded source bytes and
  pixel equality between reopened processing, export, and sampled preview;
  cancellation and malformed raster/project cases preserved the active state.
  The isolated GNOME 50.5/Mutter run additionally passed portal open/cancel and
  native PNG8 export/source/project verification, but did not repeat the full
  preset/edit/reopen path. Artifacts are under
  `target/validation/release-readiness-20261007/`; automated checks passed and
  the user accepted the current implemented workflow on 2026-10-07. Long-running
  render/export cancellation and broader desktop/assistive-technology coverage
  remain separate follow-ups.

- [ ] **THR-074** — `open` · P2 · Deferred strict-palette mode — User-requested
  follow-up (2026-10-03), outside the current implementation scope. Design an
  opt-in strict-palette mode with explicit processing order, smoothing/alpha,
  hue, empty-site, serialization, and compatibility behavior before coding.
  Acceptance requires a separately approved contract and all-visible-pixel
  palette/alpha tests; never reinterpret existing projects. Depends on THR-070
  characterization and THR-072 conflict feedback.

- [x] **THR-075** — `done` · P2 · File-opening UX — Ctrl+O's tooltip advertises
  opening an image or project, but the invoked image-only chooser rejects
  `.chromiator` files. Reproduced in the bounded Debian 13.6/XFCE/X11 Cairo
  cloud test of the Stage 1 candidate; the dedicated Open Project action
  successfully opened the same project. Evidence: ChatGPT Library
  `libfile_edc44f21a56c81918da4a0391cefe8ec`. Implementation update
  (2026-10-07): the header Open/Ctrl+O chooser now accepts the supported raster
  types and `.chromiator`, then routes by the selected path. The welcome Start
  New Project action remains image-only and the dedicated Open Project action
  remains project-only. Pure routing and dirty-replacement guard tests pass;
  all four display-backed chooser/preset filter tests pass. The debug binary
  builds and focused strict Clippy passes. Private-Sway keyboard Ctrl+O opened
  the combined chooser and loaded both `stage0-scene.png` and the v6
  `desert-dusk-v6.chromiator` fixture; the dedicated Open Project menu retained
  its project-only chooser. Cancel preserved the active project, and dirty
  Cancel/Discard plus invalid-project error paths preserved the active
  document. Screenshots and runtime logs are under
  `.codex-work/evidence/ui-run-20261007-145946-166754/` and
  `.codex-work/evidence/ui-run-20261007-150424-172142/`. This is private-Sway
  evidence only; the later GNOME/portal checks follow below. Cross-reference
  THR-071, THR-073, and THR-077. Follow-up (2026-11-28): welcome and header
  now use one combined image/project flow, and the redundant ordinary Open
  Project menu entry is removed. Current-source private GNOME 51/Nautilus
  portal checks open source images and actual saved projects, cancel without
  replacement, and cold-reopen both real package formats. Final-filename
  Flatpak grants are obtained before writing. THR-030 covers document/save
  identity; current evidence and remaining environment limits are in the
  stabilization report.

- [x] **THR-076** — `done` · P1 · Preset menu and Color mapping workspace —
  Move Select Preset, Load Preset, and Save Preset from the inspector to the
  header menu. Selection combines built-in looks with the XDG personal
  PresetStore and requires explicit Apply; Cancel leaves the document alone.
  Load current preset v3 JSON or a validated project v6 as processing settings
  only, preserving the active source, project association, viewport, and export
  defaults; application is one DocumentSession undo operation. Save writes only
  current processing settings. Make Color mapping collapsible and move its
  explanatory subtext into control tooltips. The implementation and headless
  loader/history tests are present. Private-Sway evidence verifies standard
  and narrow collapsed/expanded layouts, built-in and personal preset
  application, Cancel/reopen, JSON load, and saving the current recipe. The
  project-as-preset reader is headlessly tested with a v6 fixture; its chooser
  workflow was not independently verified. Narrow 1024×600 screenshots use a
  semantic pane adjustment to position 610; default splitter placement remains
  tracked under THR-065. Full AT-SPI readback and real GNOME/portal acceptance
  remain unverified; see THR-077. The user accepted the accumulated work and
  confirmed the intended UI behavior on 2026-10-07. This closes the product
  change without claiming the separate automation or packaging gates passed.

- [ ] **THR-077** — `in-progress` · P2 · GTK/AT-SPI audit crashes during dynamic UI
  queries — On GTK 4.22.5, GLib 2.88.3, and AT-SPI 2.60.7, the blanket semantic
  query can segfault around a disappearing/rebuilt widget during preset or file
  chooser transitions. The retained gdb trace reaches AT-SPI
  `handle_accessible_method` → `g_variant_new` → SIGSEGV at
  `.codex-work/evidence/ui-run-20261007-121617-32737/app.stdout.log`. A second
  probe with accessibility relations disabled and dispatch-only reads also
  failed during an asynchronous chooser transition. A fatal-critical gdb run
  isolated GTK's application-root `GetChildAtIndex` branch: it obtains a
  top-level window context with a NULL object path and passes that path to
  `g_variant_new` during chooser removal
  (`.codex-work/evidence/ui-run-20261007-145840-165580/app.stdout.log`).
  The private harness now enumerates application and descendant children from
  public AT-SPI `GetChildren` snapshots, with local indexing and native
  Action/Value/Text/Selection/Relation readbacks. A bus trace shows five
  application-root `GetChildren` and zero application `GetChildAtIndex` calls.
  Eighty concurrent full-tree polls and 12 chooser open/Cancel cycles passed
  with fresh editor readback and no GTK critical; preset Cancel/reopen/Apply
  and Ctrl+O dirty/error transitions also passed in private Sway. Evidence:
  `.codex-work/evidence/ui-run-20261007-150424-172142/`. No app accessibility
  relations or descriptions changed. Real GNOME/portal and broader assistive
  technology acceptance remain pending. Packaging observation (2026-10-07):
  the superseded q93 FUSE candidate rendered normally, but the AT-SPI view
  exposed only a top-level frame even after selecting `AppRun.wrapped`; the
  helper's `Chromiator` name query also timed out. On the current-source
  candidate, ordinary FUSE launch and explicit `AppRun.wrapped` readback found
  the mapping and five-site controls through maximize/restore. This supersedes
  the q93 packaged-root observation for that path; broad assistive-technology
  acceptance and remaining dynamic-widget scenarios are still pending. See
  `target/validation/release-readiness-20261007/gnome/` and
  `target/distribution/0.2.0-q93_3i2j/appimage/runtime-clean-debian-20261007/host-fuse-evidence/`.
  Cross-reference THR-071, THR-076, and THR-073.

- [ ] **THR-078** — `in-progress` · P2 · Automatic site initialization — Nearby
  dominant shades could consume the initial site budget before small, distinct
  highlights and accent colors were considered. Initialization now uses the
  full-resolution alpha-weighted source distribution in a bounded equal-volume
  40³ OKLab grid. The strongest complete-link color family anchors the palette;
  additional sites come from compact local density modes measured with a
  normalized 0.05 core and 0.10 shell, and are chosen from real source pixels
  only when actual swatches remain at least 0.05 apart. Connected plateaus are
  collapsed, diffuse low-density fields do not fill slots, smooth gradients fall
  back to coalesced families, and six remains a cap rather than a target. The
  second full-source pass now chooses the actual pixel nearest the voxel's
  alpha-weighted OKLab center; this intentionally replaces the former local
  3×3 exact-color-support tie-break. Tests cover merged dominant shades, compact
  accents spread across voxels with at most two pixels each, an equal-mass
  diffuse field with more than two pixels in every bin at two grid phases,
  white/cyan patches, singleton noise, transparent pixels, flat plateaus,
  gradient fallback, a distinct-tone chain, and cap/no-padding behavior. Seven
  focused tests and all 80 core tests pass; the artifact generator is the one
  ignored test. Strict binary Clippy and the debug build pass. Evidence under
  `target/validation/auto-palette-diversity/` includes the source fixture,
  `after-identity.png` with the initial identity Targets, and a separately
  labeled `diagnostic-recolored.png` with artificial Targets. Native review
  passed in private Sway using the rebuilt debug binary. The synthetic source
  moved from one site to three (dominant brown family, white, cyan); Spectrum
  moved from four sites to six. Native site readback exactly matches
  `after-identity.png.json`, and each initial Target equals its sampled Source
  color. The raw 100×100 export preserves source alpha byte-for-byte and has 40
  white pixels, 40 cyan pixels, 9,919 brown pixels, and one transparent black
  pixel. Screenshots and sidecars are under
  `target/validation/auto-palette-diversity/`; correlated run logs are under
  `.codex-work/evidence/ui-run-20261007-182741-323846/` and
  `.codex-work/evidence/ui-run-20261007-182807-324545/`, both with empty app
  stderr. The prior AppImage was not rebuilt for this initializer, so this is
  not packaged-app evidence. Real GNOME/portal and user acceptance remain
  pending. Follow-up 2026-11-28: both-pass file-token cancellation and the
  bounded 8MP Spectrum palette/UI replacement measurements now pass under
  THR-084/009; source-site and processed-pixel parity tests pass. Remaining
  high-entropy measurement is now also complete under THR-009: the generated
  8.294 MP RGBA workload passed exact palette replay, output/alpha checks and
  independently cancelled source passes. Broader ordinary-hardware/user/desktop
  acceptance stays in THR-009 and this original issue. See `docs/STABILIZATION_2026-11-28.md`.
  Cross-reference THR-046.

- [x] **THR-082** — `done` · P1 · About/accessibility lifecycle — Private native
  testing reproduced a GTK accessibility-cache crash after semantic About Close
  and Settings toggle, both before and after Creatiator Suite dependency
  alignment. About is now cached per app window, hidden on dismissal, and
  destroyed with its parent. The original route, four repeated cycles, native
  Escape/Ctrl+comma input, and a 600 px compact layout passed with readback and
  rendered inspection; strict Clippy passes. See
  `docs/CREATIATOR_SUITE.md` for reconstructed-baseline provenance, evidence,
  checks, and limits. This is an engineering fix, not GNOME/Mutter, full
  screen-reader, user, or package acceptance. Metadata follow-up: About now
  reads its version, source-license identifier and direct GitHub URL from Cargo
  metadata. Four normal Close → Settings → reopen cycles and a 600×700 About
  capture pass; source-cache behavior is unchanged. See
  `docs/ABOUT_VALIDATION_2026-11-28.md`.

- [x] **THR-083** — `done` · P1 · Preview/savepoint truth — Current preview status
  and Save sensitivity derive from DocumentSession; Save remains protected during
  file jobs, and replaced-document previews are invalidated. Real asynchronous
  Save → edit → Undo → preview readback passes. See
  `docs/STABILIZATION_2026-11-28.md` for evidence and acceptance limits.
- [x] **THR-084** — `done` · P1 · Palette cancellation — Actual open-job tokens
  reach both full-source palette passes, checked every 1,024 pixels, with no
  partial publication. Both-pass cancellation/replacement and example parity
  tests pass. The bounded 8MP release measurement records 1.199 s palette time,
  305 MiB peak process RSS and 202–204 ms checkpoint-cancel to replacement palette;
  it excludes decoding/GTK/preview latency. The optimized packaged GNOME follow-up
  cancels within both source-pass progress bands and selects real replacement
  files through Nautilus: 292/381 ms to UI acknowledgment and 1.789/1.822 s to
  replacement Ready. Fresh whole-process peak is 781.78 MiB with zero swap,
  including GTK/read/decode/preview. The final license-only repack has identical
  runtime bytes and separately passes the real cancel/Open smoke. The follow-up 8.294 MP high-entropy
  RGBA test measured 1.021 s palette time, 126.56 MiB source allocation and
  527.05 MiB decode-inclusive peak RSS, with exact site replay/output checks and
  separate-thread cancellation in both passes. See the stabilization report;
  THR-078/009 retain only their broader ordinary-hardware/user acceptance scope.
- [x] **THR-085** — `done` · P2 · Palette guidance and canvas navigation — Native
  palette help explains hard Targets, blending, smoothing, Hue, empty sites and
  alpha. Fit/actual pixels/zoom/pan preserve one source-coordinate transform and
  plain-arrow editing. Full detail is prepared off-thread only when requested.
  Scale-2 native readback and real keyboard pan screenshots/numeric checks pass.
  Review follow-up: equivalent pending zoom requests now share work, repeated
  Fit is idle, and actual source/recipe/dimension changes still replace stale
  work. Focused scheduler/export parity tests and the native burst audit pass
  with only detail → Fit → detail generation changes and no history mutation.
  Both current package formats now pass GNOME 100% inspection with all 90,000
  pixels of a physical screenshot patch matching source pixels, a 48-pixel
  Ctrl+Right pan, all four pointer-panned source edges, Fit, export and cold
  project reopen. The discovered F6 failure from collapsed Color mapping is
  fixed by retaining its expander directly: GTK unparents collapsed contents,
  so ancestry search was insufficient. Both real key directions and seven GTK
  focus/history assertions pass. Human acceptance remains separate; see the
  stabilization report.
- [x] **THR-086** — `done` · P2 · Repeat export workflow — Remember successful
  format in project metadata, focus it for Enter, derive source filenames,
  explain sharing/editing choices, and safely confirm suffixed final destinations.
  Persistence, cancellation, overwrite, alpha and precision integration tests
  pass. Real GNOME/Nautilus portal checks now cover final-filename grants,
  host-file cancellation and replacement, and remembered PNG8 + Enter through
  cold project reopen. A suffix added after a Flatpak grant no longer produces
  a false Saved result: the canonical shared chooser obtains the final grant
  before writing. Both package formats preserve every alpha value and produce
  identical six-color PNG8 output. Earlier test limits/artifacts remain recorded
  separately in the stabilization report.

- [ ] **THR-087** — `in-progress` · P2 · Preset discovery and File organization —
  Implemented 2026-12-09: the header features Browse Presets… (Ctrl+Shift+P)
  beside a separate folder-and-arrow menu for Load Preset… and Save Preset….
  The native browser immediately shows built-in and personal looks, selected
  Target swatches, a processed illustrative sample, transition width, and
  smoothing. Selection stays read-only until explicit Apply; Cancel, modal
  protection, source preservation, and document history remain intact. File
  separates Open…, project saves, Export Image…, and Quit into native sections.
  Engineering evidence: 143 `cargo test --locked` passes, four display-dependent
  chooser tests checked separately, and strict all-target Clippy. Private-Sway
  comparison and 600×450/1440×1000 screenshots are under
  `.codex-work/evidence/preset-workspace/`; controlled raw sample renders are
  under `target/validation/preset-workspace/`. User acceptance and human
  GNOME/assistive-technology review remain separate from these checks.

- [ ] **THR-088** — `open` · P2 · Keyboard focus in the settings inspector —
  Tabbing through the expanded editor after dismissing the preset browser can
  produce a GTK critical diagnostic. A private Sway trace on 2026-12-09
  reached `gtk_root_get_focus` through `focus_sort_up_down`,
  `gtk_expander_focus` and `gtk_scrolled_window_focus` in the main shell.
  The standard build continued and restored focus to Browse Presets on the
  next open and dismissal. The diagnostic run used `G_DEBUG=fatal-criticals`
  to capture the stack in
  `.codex-work/evidence/preset-workspace/ui-run-20261209-175856-191402/app.stdout.log`.

- [ ] **THR-089** — `in-progress` · P2 · Menu and workspace discoverability —
  The native title bar shows File, Edit, View, and Help at the upper left.
  The document toolbar labels Browse Presets…, Color Settings, and Export Image….
  Wide windows also show Open, Save Project, Undo, and Redo. A first compact
  document opens on the canvas, with Back to Canvas available from settings.
  Site rows label coverage and attachment, and View exposes comparison and zoom.
  Inspection on 2026-12-09 covered menu navigation, a built-in preset, a Target
  color edit, history, and a full-resolution PNG export in private Sway.
  Screenshots, size checks, test results, and the exported sample are in
  `target/validation/layout-review/report.md`. Human workflow acceptance is open.

- [ ] **THR-090** — `in-progress` · P2 · Zoomed canvas panning — A primary
  drag between markers used to add a color site. Clicks now commit on release,
  and dragging zoomed artwork pans in Source, Result, and Split. Space+drag
  pans across markers and the Split divider. Scrolling pans on both axes.
  Private Wayland checks on 2026-12-09 measured an exact 96 × 48 px drag
  with Undo still disabled. Panning while resampling kept the next sampling
  click armed. Normal marker and divider drags, click-to-add, keyboard panning,
  and a 600 × 450 canvas were also exercised. Gesture measurements are in
  `target/validation/canvas-pan/gestures.json`. Human GNOME/Wayland interaction
  review remains open under THR-019.

- [ ] **THR-091** — `in-progress` · P2 · Keep the artwork visible when narrowing
  the window. Crossing below 760 px now shows the canvas. Artists can open
  Color Settings at the same width and use Back to Canvas or Ctrl+, to return.
  Widening restores the previous sidebar visibility and divider width.
  Private Sway checks on 2026-12-09 exercised 360, 400, 600, and 1440 px
  widths, keyboard focus, source sampling, and both sidebar preferences.
  Measurements and screenshots are in `target/validation/narrow-canvas/report.md`.
  Human GNOME/Wayland review remains open under THR-019.
