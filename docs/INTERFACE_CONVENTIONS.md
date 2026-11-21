# Creatiator Suite interface conventions

Chromiator, Toniator, and Bezziator use native GTK4 and the checked-in
`shared/creatiator` crate for system-theme integration and the embedded
`creative-suite.css` baseline. Each application builds independently, with the
common crate included in standalone package snapshots. Chromiator's own CSS
loads above the baseline; its GResource includes the launcher/About icon. Native
system fonts, theme colors, focus indicators, and high-contrast behavior remain
authoritative. Color-picker and artwork rendering retain application semantics.

The header places Open, Save, Undo, and Redo on the left; Settings and Main Menu
are on the right. At compact widths Save/Undo/Redo remain available in the menu.
Main Menu has File, Edit, View, and Help, in that order. File contains project
commands, Chromiator presets, Export, and Quit; Edit contains history; View has
Settings; Help has Keyboard Shortcuts, native bundled Help, and About.
Chromiator has no blank-document New, document Close, or zoom command; unsupported
commands are omitted. The canvas fits the image automatically.

Shared shortcuts are Ctrl+O/S/Shift+S/E, Ctrl+Z/Shift+Z/Y, Ctrl+Q, Ctrl+, F10,
F1, Ctrl+?, and F6/Shift+F6. Ctrl+Shift+E remains an export alias. Native text
history takes precedence within editable fields. The color picker keeps draft
history separate from the document. Main-window actions do not reach through
modal dialogs.

Dialogs are modal and transient with visible headings. Confirmations focus a
safe response; Escape and window-close cancel. Help uses scrollable, selectable
text and Close. Native file choosers retain platform behavior. Dismissal restores
the prior focused control when available. Cancel never accepts a draft.

Shared presentation does not change color science, source/target semantics,
project schemas, preset formats, or artistic capabilities. See
[accessibility](ACCESSIBILITY.md) and the dated validation report for evidence
and remaining limits. User acceptance remains separate from engineering checks.
