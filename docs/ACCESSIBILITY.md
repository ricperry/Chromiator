# Accessibility

Chromiator targets native [GTK4 accessibility](https://docs.gtk.org/gtk4/section-accessibility.html)
through GtkAccessible and AT-SPI2. Its design target is
[WCAG 2.2 AA](https://www.w3.org/TR/WCAG22/), interpreted for non-web software
using [WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/). This target is not a
compliance certification or a claim of complete assistive-technology support.

## Keyboard and semantics

Tab/Shift+Tab uses native traversal. F6/Shift+F6 cycles the canvas, mapping
controls, and site list; with Settings hidden it returns to the canvas. F10
focuses File in the visible File/Edit/View/Help menu bar (Down opens it) and Ctrl+, toggles Color
Settings. Its View check state follows the toolbar toggle. Native menu arrows, Enter and
Escape apply. F1 and Ctrl+? open bundled native help and shortcuts.

Visible labels, accessible names, descriptions, native roles, enabled states,
values and label relations identify controls. Icon buttons have tooltips and
accessible names. Processing state is exposed alongside status text. Read all
shortcuts in [README](../README.md#keyboard-and-accessibility).

Dialogs are transient and modal. Escape/window-close cancels, destructive
confirmations default to Cancel, and dismissing a dialog restores available
prior focus. Focused editable controls retain native text history. Color-picker
history remains local until Select; Cancel leaves the document unchanged.

## Scope and known gaps

The custom image comparison canvas exposes an image label and keyboard marker
movement, but does not provide a complete semantic description of the image,
site geometry, or split-divider position. In Split view Left/Right moves the
divider; other canvas arrow keys move an attached selected Source marker.
Pointer sampling still requires spatial interaction; the site list provides
parameter editing.
No claim is made that every artistic canvas task is possible with a screen
reader or keyboard alone. Fit, actual pixels and interactive zoom are available
through View, canvas buttons, and canvas keyboard shortcuts.

Private Sway checks combine rendered output and AT-SPI state, including narrow
layout, larger fonts and theme variants. They do not establish human keyboard,
Orca/screen-reader, physical-device, GNOME Shell/Mutter, or all-theme acceptance.
Contrast ratios and all WCAG success criteria have not been comprehensively
audited. See `target/validation/suite-ui-20261028/report.md` for this change's
actual evidence and limitations. Historical accessibility evidence remains in
[ACCESSIBILITY_VERIFICATION_2026-09-19.md](ACCESSIBILITY_VERIFICATION_2026-09-19.md).
