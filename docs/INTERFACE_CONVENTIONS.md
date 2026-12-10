# Creatiator Suite interface conventions

Chromiator, Toniator, and Bezziator use native GTK4 and the checked-in
`shared/creatiator` crate for system-theme integration and the embedded
`creative-suite.css` baseline. Each application builds independently, with the
common crate included in standalone package snapshots. Chromiator's own CSS
loads above the baseline; its GResource includes the launcher/About icon. Native
system fonts, theme colors, focus indicators, and high-contrast behavior remain
authoritative. Color-picker and artwork rendering retain application semantics.

The titlebar places a native File/Edit/View/Help menu bar on the left, the document
title and save status in the center, and standard window controls on the right.
The document toolbar below it offers labeled Open…, Save Project, Undo, and Redo
at wider sizes, followed by Browse Presets…, Color Settings, and Export Image….
Browse Presets… opens the native browser directly, showing
named built-in and personal looks in a scrollable single-selection list with
explicit Apply and Cancel. Selection shows actual Target swatches, a bounded
processed Source-color ramp and detail sample, transition width, and smoothing
σ in source pixels. The sample uses the unmodified recipe on a worker; newer
selections and closing cancel older results. Highlighting a look never edits the
document, including the initial remembered or first look. Its linked folder-and-arrow menu offers Load Preset…
and Save Preset…, with the accessible name Preset file actions.
The document toolbar is hidden on welcome. Its preset group, settings toggle and
export remain visible at 600 px; compact widths keep Open/Save in File and history
in Edit. Below 540 px, the preset browser button reads Presets… and Export remains
in File. The supported compact minimum is 360 px. Crossing below 760 px starts
on the canvas; explicitly opening Color Settings fills the workspace and its
toggle reads Back to Canvas. Compact resizes and document replacement preserve
that explicit view choice. Widening restores the independent wide inspector
visibility and divider preference. Resample/Attach returns compact settings to
the canvas for source selection. The welcome banner shrinks in compact or short windows so
Open and Try Spectrum Example remain near the top. Hidden document pages do not
set the welcome page's width. Native surface layout changes update responsive layout,
including resizes while the canvas is hidden. The inspector initially uses about 400 px; dragging the divider
sets the preferred width for subsequent resizes and hide/show cycles.
File contains native sections: Open…, Save Project and Save Project As…, Export
Image…, then Quit. Edit contains history. View offers checked Color Settings,
Source/Split/Result radio choices and Fit Image, 100%, Zoom In/Out using the same
handlers as the canvas controls. Help has Keyboard Shortcuts, bundled Help, and
About. F10 focuses File; Down opens it, native arrows navigate and Escape closes menus.
Chromiator has no blank-document New or document Close; unsupported commands are
omitted. Comparison and zoom controls remain visible as separate compact groups.

Shared shortcuts are Ctrl+O/S/Shift+S/E, Ctrl+Z/Shift+Z/Y, Ctrl+Q, Ctrl+, F10,
F1, Ctrl+?, and F6/Shift+F6. Ctrl+Shift+E remains an export alias. Native text
history takes precedence within editable fields. The color picker keeps draft
history separate from the document. Main-window actions do not reach through
modal dialogs. Ctrl+Shift+P opens Browse Presets… through its existing guarded
action, including when the editing controls have keyboard focus.

Dialogs are modal and transient with visible headings. Confirmations focus a
safe response; Escape and window-close cancel. Help uses scrollable, selectable
text and Close. Native file choosers retain platform behavior. Dismissal restores
the prior focused control when available. Cancel never accepts a draft.

Shared presentation does not change color science, source/target semantics,
project schemas, preset formats, or artistic capabilities. See
[accessibility](ACCESSIBILITY.md) and the dated validation report for evidence
and remaining limits. User acceptance remains separate from engineering checks.
