# Building Chromiator

Use Linux with GTK 4.12 or later and a recent stable Rust toolchain. Fedora
GNOME/Wayland is the primary target. No GPU compute setup is required.

```sh
sudo dnf install gcc git cargo rust gtk4-devel pkgconf-pkg-config
cargo build --locked
cargo test --locked --all-targets
cargo clippy --locked --all-targets --all-features -- -D warnings
```

Run `target/debug/chromiator`. Release build and installation instructions are in
[Get the app](../README.md#get-the-app). Package evidence is in
[DISTRIBUTION.md](DISTRIBUTION.md).

The checked-in `shared/creatiator` crate supplies Creatiator Suite presentation,
system-theme subscriptions, and double-precision sRGB transfers. Its embedded
`shared/creatiator/resources/creative-suite.css` loads below
`resources/chromiator.css` at GTK application priority minus one. There is no
sibling-checkout or registry-publication dependency. Keep local color-picker
styling in the application stylesheet; coordinate common crate changes across
the suite. The app icon is embedded in GResource and resolved through the
application resource icon theme, including in source builds.

Both package source snapshots include the common crate, its license/provenance,
and embedded help. Packaging regression checks are headless:

```sh
python3 -m unittest discover -s tests -p 'test_packaging.py'
python3 scripts/generate_license_notices.py --check
```

See [the suite integration record](CREATIATOR_SUITE.md) for the bounded validation
and the About-dialog lifecycle regression.

For GTK checks use `.agents/skills/gtk-wayland-debug/SKILL.md`: private headless
Sway, isolated D-Bus/AT-SPI and loopback WayVNC. Never use the personal desktop.
Rendered screenshots and semantic readbacks are both required for UI changes.
Private Sway evidence does not establish GNOME/Mutter or human acceptance.
