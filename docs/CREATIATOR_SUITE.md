# Creatiator Suite integration — 2026-11-21

Chromiator builds independently with the checked-in `shared/creatiator` path
crate. Common code owns the system-theme bridge, presentation baseline, and
f64 sRGB transfer functions. Chromiator retains its app-specific CSS, widgets,
documents, history, presets, source/target controls, and f32 processing pipeline.
The former `chromiator::theme` API is a compatibility reexport.

GTK-rs is aligned with the other suite consumers at GTK4 0.11.4 (GTK 4.12 API
baseline), GLib/GIO 0.22.8, and GdkPixbuf 0.22.0. Serde 1.0.229 and serde_json
1.0.151 are pinned in the resolved graph. Native library requirements and the
project/preset formats are unchanged by this integration.

The common baseline is embedded from
`shared/creatiator/resources/creative-suite.css`, below the application stylesheet.
The former `resources/creative-suite.css` was retired only after a full byte
comparison showed both copies had SHA-256
`9a6f7db1b90600ba4688697711696b75564a26bcdb37b3902271181d6f5dcf33`.
The refreshed launcher icon is embedded in the GResource icon theme and displayed
by About even when the app has not been installed.

Automatic-site initialization now has `auto_initialize_from_source(&source)`;
the existing two-argument API delegates to it for compatibility. App and bundled
example initialization no longer allocate a bounded preview that the initializer
does not consume. The algorithm and native f32 color transfers remain unchanged.

Both AppImage and Flatpak source staging include the shared crate, embedded
keyboard/help text, and app icon. Package notices include the common crate's
license and provenance. No release package was built, installed, or published
in this validation.

## Checks

- `cargo check --offline --all-targets`, `cargo build --locked --offline`, and
  `cargo clippy --locked --offline --all-targets --all-features -- -D warnings`
  passed.
- `cargo test --locked --offline --all-targets`: 130 passed, 15 ignored. This
  includes the existing release golden-output, color precision, auto-palette,
  project/preset/history, and preview/export checks.
- Packaging tests: 18 run, 17 passed, one existing skip. Both generated source
  snapshots were independently checked with `cargo check --locked --offline`.
- Generated dependency notices match all 132 registry packages in the lockfile;
  common-crate license/provenance are handled separately as a local dependency.
- New Rust hunks were inspected; full-file rustfmt still detects pre-existing
  unrelated formatting drift, which was preserved. `git diff --check` passes.

## Native About lifecycle regression

On the installed Fedora GTK 4.24.1 / GLib 2.90.1, the AT-SPI sequence
Example → Main Menu → Help → About → semantic Close → Settings toggle could
crash during GTK accessibility-cache traversal. A reconstructed pre-migration
binary (GTK-rs 0.10.3 / GLib-rs 0.21.5) also dumped core on the same route;
the migrated pre-fix binary aborted in GTK `collect_object` /
`handle_cache_method`. Both also survived actual Escape dismissal followed by
Ctrl+comma and subsequent Settings readback. The reproduced failure is therefore
bounded to the tested external semantic Close/traversal route; ordinary pointer
input and full screen-reader behavior were not established by this comparison. The baseline was reconstructed from the saved pre-edit
Cargo/lock/theme/color/example/initializer files and exact reversal of the
integration edits; it retains the checkout's earlier independent UI work.

The bounded fix keeps one native About dialog per app window, hides it on close,
and destroys it with the parent. Reopening reuses that dialog, matching the
lifecycle used by GTK-rs's native About helper. This avoids destroying an
AT-SPI-addressable transient between client queries and avoids accumulating
hidden dialogs.

After the fix, the original failing semantic route and four further
reopen/close/Settings cycles passed with readback. Actual Escape dismissal and
Ctrl+comma input also passed through a retained loopback VNC connection. The
native icon, editor, Source view, and 600-pixel compact layout were inspected.
Evidence: `.codex-work/evidence/ui-run-20261121-103837-59774/` (fixed),
`ui-run-20261121-103629-55460/` (migrated pre-fix), and
`ui-run-20261121-103737-58170/` (reconstructed baseline).

This is private headless Sway / AT-SPI / rendered evidence. It does not establish
human, GNOME/Mutter, full screen-reader, or packaged-app acceptance. The retained
theme bridge emits the host GTK warning recommending
`gtk-interface-color-scheme`; following the inherited dark preference worked.
