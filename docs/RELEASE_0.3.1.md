# Chromiator 0.3.1

Pre-alpha patch release · 2026-11-28

## Improvements

- Save status and the Save button follow the current document savepoint,
  including Undo while a preview finishes. Fresh imports clearly distinguish
  an image from a saved editable project.
- Opening an image can be canceled during both full-source palette passes.
  Partial palettes are never published.
- Inspect artwork with Fit, actual-pixel 100%, zoom and pan. F6/Shift+F6 move
  between editing regions even when Color mapping starts collapsed.
- Palette help explains exact Target colors, blending, smoothing, Hue,
  transparency and scaled views. Use exact Target colors is one undoable edit.
- Repeat export remembers the last successful format, accepts it with Enter,
  suggests a source-derived filename and explains sharing versus further editing.
- Project and export saves obtain the final normalized filename from the desktop
  portal before writing, including suffix completion and overwrite confirmation.
- AppImage theme changes follow the desktop unless explicitly overridden.
  About shows the built version, GPL version 3 or later information and the
  direct GitHub repository link.

## Install

```sh
chmod +x Chromiator-0.3.1-x86_64.AppImage
./Chromiator-0.3.1-x86_64.AppImage
```

If the host cannot mount AppImages with FUSE, the runtime supports:

```sh
APPIMAGE_EXTRACT_AND_RUN=1 ./Chromiator-0.3.1-x86_64.AppImage
```

For the Flatpak bundle:

```sh
flatpak install --user ./Chromiator-0.3.1-x86_64.flatpak
flatpak run io.github.chromiator.Chromiator
```

Check downloads with `sha256sum -c SHA256SUMS`. Matching source, third-party
notices and `build-info.json` accompany the packages. Chromiator source uses
GNU GPL version 3 or later; third-party components retain their own licenses.

## Verification and compatibility

The stabilization tests cover savepoint/history, both-pass cancellation,
physical-pixel viewport geometry, PNG/EXR precision and alpha, and export
preferences. Isolated GTK/GNOME workflows cover real file delivery, inspection,
repeat export, cold project reopen, focus and live themes. Package-specific
results and hashes belong to the matching `build-info.json` and checksums;
[the stabilization summary](STABILIZATION_2026-11-28.md) records engineering
measurements and their limits.

AppImage uses the pinned Debian 13/GLIBC 2.41 build baseline; Flatpak uses GNOME
runtime 50. These checks do not certify every distribution, physical HiDPI
monitor, screen reader or human workflow. Older bundled Fontconfig can warn
while scanning unused newer host templates; active bundled configuration and
rendered fonts were inspected separately.

Project format v6 and preset JSON v3 remain unchanged. Earlier pre-alpha formats
are rejected without migration or rewrite. Keep original artwork and backups.
