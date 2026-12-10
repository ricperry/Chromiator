# Chromiator

Part of [**Creatiator Suite**](https://ricperry.github.io/CreatiatorSuite/), alongside Toniator and Bezziator.

Chromiator is an artist-directed perceptual color-space partitioning and remapping
application for Linux. It uses editable Voronoi sites in color space to simplify,
segment, recolor, and blend an image's color structure while preserving its
spatial structure.

Use it for limited-palette artwork, grayscale studies, graphic posters, print-like
color reduction, or softly blended recoloring. You control which Source colors
define the regions and which Target colors replace them. Regions are determined
by color similarity, not by a pixel's location on the canvas.

## Get the app

**Linux downloads:** [Chromiator 0.3.2 preview](https://github.com/ricperry/Chromiator/releases/tag/v0.3.2)
provides x86_64 AppImage and Flatpak packages, source, license notices, and
checksums. This is a pre-alpha release; see the [release notes](docs/RELEASE_0.3.2.md)
for installation instructions, verification scope, and compatibility limits.
See [distribution details](docs/DISTRIBUTION.md) for package evidence.

Chromiator uses native GTK4 widgets and runs on Linux, with Fedora and
GNOME/Wayland as its primary environment. It requires GTK 4.12 or newer and a
recent stable Rust toolchain to build from source. No GPU compute setup is needed.

On Fedora, install the build prerequisites:

```sh
sudo dnf install gcc git cargo rust gtk4-devel pkgconf-pkg-config
```

Download and build the application:

```sh
git clone https://github.com/ricperry/Chromiator.git
cd Chromiator
cargo build --release --locked
./target/release/chromiator
```

Optionally install the executable for your user:

```sh
install -Dm755 target/release/chromiator ~/.local/bin/chromiator
```

Run `chromiator` when `~/.local/bin` is on your `PATH`, or open a file directly:

```sh
chromiator --open /path/to/artwork.png
chromiator --open /path/to/project.chromiator
```

## First steps

1. Open an image, browse an existing project, or try the Spectrum Example from
   the welcome screen.
2. Choose a preset for a starting point, or edit the automatically created sites.
3. Select a site and change its Target swatch to recolor the colors it represents.
4. Adjust Matching, Influence, and Transition width to control the result.
5. Compare Source and Result, save a project to keep editing, or export an image.

A new image starts with up to six sites chosen from its visible colors. Nearby
dominant shades share a site, while compact, distinct highlights and accents can
keep their own. Each site attaches to a real source pixel, and its Target starts
at that sampled color. Transparent pixels and isolated single-pixel noise do not
add sites on normal-sized images.

## Creative workflows

### Canvas and color sites

**Source** displays the original image. **Result** displays the processed image.
**Split** displays Result on the left and Source on the right; drag the divider
to reveal either side. Hide Settings when you want more canvas space.
File, Edit, View, and Help stay visible on the left of the titlebar. The document
toolbar keeps Browse Presets…, Color Settings, and Export Image… close at hand;
at wider sizes it also offers Open…, Save Project, Undo, and Redo. File and Edit
keep those commands available at compact widths. Narrowing below 760 px keeps
the artwork visible; explicitly opening Color Settings fills the workspace.
Choose Back to Canvas to return to the artwork. Widening restores your previous
wide inspector visibility and divider preference. The compact view supports
widths down to 360 px; below 540 px, Presets… keeps preset browsing available
and Export Image… remains in File (Ctrl+E).

Use **Fit** to see the whole image, **100%** for one source pixel per physical output pixel, and **−/+** or Ctrl+wheel to zoom. When zoomed, drag between markers on the artwork or scroll in either direction to pan. Hold Space while dragging to pan over site markers or the Split divider. Middle-button drag and Ctrl+arrow keys also pan. The view changes leave artwork and sites unchanged; a drag never adds a site.

Click visible artwork to create a site from that color. A Source sample attaches
to the original image; a Result sample uses the processed color and is detached.
Clicking an existing site marker selects it. To sample the original image, expose
it with Source or Split first.

The **Add Site…** button in Color sites opens the picker for a detached Source color.
A new site's Target initially matches its Source. Canceling the picker adds nothing.

Expand a site to edit its controls:

| Setting | What it does |
| --- | --- |
| Source | The color used to determine which image colors belong to this site. Editing it directly detaches the site from the image. |
| Target | The replacement color. Editing or moving Source does not change Target. |
| Arrow between swatches | Explicitly assigns the Source color to Target. |
| Influence | Expands or contracts the site's reach in color space. Higher values attract more colors; this is not a spatial brush radius. |
| Source position | Moves an attached sample within the original image. |
| Footprint | Samples a point or averages a 3 x 3 or 5 x 5 neighborhood in the original image. |
| Lock | Protects the site's local settings and prevents its deletion. |

Source and Target pickers support perceptual color controls as well as RGB values
and hexadecimal input. Changes are committed when you select a color; Cancel
leaves the original value alone.

### Color mapping settings

| Setting | What it does |
| --- | --- |
| Matching | Chooses the color-distance model for assigning pixels to sites. Perceptual (OKLab) is a useful starting point; RGB and HSV produce different partitions. |
| Smoothing σ (source px) | Smooths the input before color mapping. Zero preserves fine detail; higher values favor broader structures. Values run from 0 to 10,000 source pixels; above 10, a fast Gaussian approximation is blended in. |
| Transition width | At 0%, each pixel takes its winning site's Target color. Increasing the width blends competitive sites across color-space boundaries. This is not an image blur. |
| Blend space | Mixes Target colors in Oklab or Linear RGB, independently of Matching. Available when Transition width is greater than zero. |

These settings are grouped under **Color mapping**, collapsed by default to leave
more room for Color sites. Expand the group to edit them; point to a control for
its explanation.

Blending can produce more output colors than the number of Target swatches.
For exact Target colors, also keep Hue at 0°. Smoothing changes winners rather than Target colors under hard mapping. With zero sites, source colors pass through while Smoothing and Hue still apply; mapping preserves alpha, while smoothing can soften transparency. **Palette behavior…** beside the site controls explains these choices.

Hard transitions are useful for strict palette reduction; wider transitions are
useful for smooth recoloring. Smoothing σ is measured in original source-image
pixels. Both the initial and scheduled previews process the full source before
the result is reduced to fit the 1600-pixel preview limit. A PNG8 export reduced
with the same sampling therefore matches the preview's displayed pixels.

Scaled views can mix neighboring pixels at edges; use 100% or a full-resolution export to check Target RGB.

Exports suggest a filename derived from the source artwork and offer the last successful format first. PNG 8-bit suits sharing, PNG 16-bit retains finer color steps for editing, and OpenEXR retains linear floating-point colors for compatible tools. A successful format choice becomes project metadata and enables Save when changed; cancellation and failed exports leave it alone. Save the project to preserve the choice across reopening.

### Presets

The built-in library offers nineteen starting points:

| Character | Presets |
| --- | --- |
| Graphic and colorful | Ink & Paper, Desert Dusk, Blueprint, Arcade Four, Night Neon, Teal and Tangerine, Primary Print |
| Muted and organic | Moss and Clay, Soft Pastel, Watercolor |
| Tonal and monochrome | Graphite, Sepia Press, Smudged Graphite |
| Reduced-ink looks | Mimeograph, Photocopy, Carbon Copy, Old Newsprint, Two-Color Press, Risograph |

Presets are editable recipes, not separate processing modes. Some deliberately
discard subtle color information; others use smoothing and soft transitions.
Print-inspired names describe the palette and reduction style, not simulated
paper texture, halftones, or physical ink behavior.

Choose **Browse Presets…** in the document toolbar or press **Ctrl+Shift+P** to browse built-in and personal looks in a
scrollable list. The selected look shows its actual Target colors, a processed
ramp-and-detail sample, transition width, and input smoothing. The sample is
illustrative: smoothing is measured in the sample’s source pixels, so its
effect on your full-size artwork can differ. Browsing does not change your
artwork. This button stays available when Settings is hidden.
Select a look and choose **Apply** to replace the processing settings; Cancel
leaves the current settings unchanged. The change is one undoable edit. Choose
**Load Preset…** from the folder-and-arrow menu next to **Browse Presets…** to apply a current `.chromiator` project's
processing recipe or a current preset `.json` file without replacing the open
artwork or project. **Save Preset…** in the same menu stores the current processing
settings for reuse; it does not include source artwork or image-marker
positions. Built-ins are not overwritten when you save a personal preset.

Personal presets live in `$XDG_DATA_HOME/chromiator/presets`, normally
`~/.local/share/chromiator/presets`. The Select Preset dialog can open the
personal preset folder or refresh its list after external changes. The app
reports invalid preset files without preventing valid presets from loading.

### Projects and export

**Save Project** writes a `.chromiator` file containing the original artwork and
editable processing settings. **Save Project As...** creates another project file.
Recent projects appear on the welcome screen. The same Open command accepts source artwork and editable projects. The header names the active image or project and shows whether its project is saved; hover the title for its path and save target. A fresh image can Save immediately to create a separate editable project while keeping the original image unchanged.

Open PNG, JPEG, TIFF, WebP, BMP, or still GIF images. SVG and animated GIF input
are not supported. Embedded RGB color profiles are interpreted on import; the
working image uses floating-point linear sRGB with transparency preserved.

Export the full-resolution result without editor markers:

| Format | Use |
| --- | --- |
| PNG 8-bit | Everyday sharing and viewing. |
| PNG 16-bit | Higher-precision integer output for further editing. |
| OpenEXR 32-bit float | Linear-sRGB floating-point output for compatible creative tools. |

Exporting an image does not replace saving an editable project. Project and
preset formats are still pre-alpha and may change; keep original artwork and
backups. Older unsupported formats and the former project extension are not
automatically migrated. Application data is stored under
`$XDG_DATA_HOME/chromiator`, normally `~/.local/share/chromiator`.

## Keyboard and accessibility

| Shortcut | Action |
| --- | --- |
| Ctrl+O | Open artwork or a project. |
| Ctrl+S | Save project. |
| Ctrl+Shift+S | Save project as. |
| Ctrl+E | Export image (Ctrl+Shift+E is retained). |
| Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y | Undo / Redo / Redo. Focused text fields keep native text history. |
| Ctrl+Q | Quit after resolving unsaved changes. |
| Ctrl+, | Show or hide Color Settings. |
| F10 | Focus File; Down opens it, arrow keys move through menus. |
| F1 / Ctrl+? | Bundled Help / Keyboard Shortcuts. |
| Escape | Cancel or close a dialog. |
| Tab / Shift+Tab | Move between controls. |
| F6 / Shift+F6 | Move between the canvas, mapping controls, and site list. |
| Alt+M / S / T / B | Focus Matching, Smoothing, Transition width, or Blend space. |
| Alt+I / P / F | Focus Influence, Source position, or Footprint in an expanded site. |
| Alt+C / H | Focus Color model or Hex in a color picker. |

The titlebar shows File, Edit, View, and Help beside the document title and save
status. File groups Open…, Save Project, Save Project As…, Export Image…, and Quit
into native sections. View offers a checked Color Settings toggle, Source/Split/Result
comparison choices, and Fit, 100%, Zoom In, and Zoom Out. Focused text fields retain their native editing shortcuts; dialogs
keep local edits separate from document history. Use Fit, 100%, +/− and Ctrl+wheel to zoom. With canvas focus, 0 fits, 1 shows actual pixels, and Ctrl+arrow keys pan. Middle-button drag also pans; plain arrows retain marker and Split-divider editing. Large pixel views prepare full-resolution buffers in the background; Fit releases them.

Controls expose GTK accessible names and state through AT-SPI2. The target is
WCAG 2.2 AA interpreted for desktop software with WCAG2ICT; this is not a
compliance certification. See [accessibility scope and gaps](docs/ACCESSIBILITY.md).

## Documentation

- [Using Chromiator](docs/USING_CHROMIATOR.md): workflow guide and linked references.
- [Interface conventions](docs/INTERFACE_CONVENTIONS.md): shared Creatiator Suite controls.
- [Accessibility](docs/ACCESSIBILITY.md): keyboard behavior, verification, and limits.
- [Architecture](docs/ARCHITECTURE.md): document and processing ownership.
- [Distribution](docs/DISTRIBUTION.md): package evidence and compatibility.
- [Issue ledger](ISSUES.md): tracked work and known issues.

## Development

Build with `cargo build --locked`; check with `cargo test --locked --all-targets`
and `cargo clippy --locked --all-targets --all-features -- -D warnings`.
See [building](docs/BUILDING.md) for prerequisites and private GTK validation.
The checked-in `shared/creatiator` crate supplies common system-theme integration,
GTK presentation, and double-precision sRGB transfers. Application resources embed
Chromiator's stylesheet, icon, and help text; no sibling checkout or published
shared crate is required to build or run it. The native f32 processing pipeline
and app-owned documents, presets, history, and color-site controls remain local.

## License and credits

Chromiator is free software under the GNU General Public License, version 3 or
any later version. See [LICENSE.md](LICENSE.md) for the unmodified license text
and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for library and color-science
credits. Third-party components retain their respective licenses.
Help → About Chromiator shows the built version, source-code license, and direct GitHub repository link.

### Support development

If you find Chromiator useful, you can support development with an optional
[tip on Ko-fi](https://ko-fi.com/silentbutdigitaldesigns).

For artwork and design products, visit
[Silent But Digital Designs](https://silentbutdigitaldesigns.com).
