# About metadata verification, 2026-11-28

The rebuilt pre-release native application showed its Cargo version, the direct
clickable **https://github.com/ricperry/Chromiator** link, and:

> Source code: GNU GPL version 3 or later (GPL-3.0-or-later).
> Third-party components retain their respective licenses.

Version, SPDX identifier and repository URL use Cargo package metadata. The
existing icon, description, native GPL-or-later license information and cached
GtkAboutDialog lifecycle are preserved. GTK's `Gpl30` enum means version 3 or
later; it is distinct from `Gpl30Only`. Current first-party Cargo, README,
AppStream and shared provenance declarations agree on GPL-3.0-or-later.
Third-party licenses and historical release material remain unchanged.

The native application ran with an empty private profile in an isolated
headless Sway/GTK session and filesystem/network sandbox. Main Menu → Help →
About exposed the metadata. The accessibility Hyperlink URI exactly matched
the visible GitHub URL, inspected without opening a browser. Four normal
About Close → Settings toggle → About reopen cycles succeeded; metadata stayed
correct and application stderr was empty. Screenshots at 1440×1000 and 600×700
were inspected: About's text, icon and links fit. This does not establish whole
workspace acceptance at a 600-pixel desktop width.

The native build, strict all-target Clippy and generated dependency-license
check passed. Accessibility object-path equality across hide/remap is not used
as a dialog-identity test. A separate VNC probe failed to establish input delivery
and is excluded from acceptance; normal Close and Settings are the verified
lifecycle. All owned session resources were stopped after inspection.

These were native pre-release checks. Fresh 0.3.1 package verification and hashes
belong to the release's `build-info.json` and `SHA256SUMS`. Automated Sway checks
are not human, screen-reader or GNOME/Mutter certification.
