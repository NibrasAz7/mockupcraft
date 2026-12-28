<!-- markdownlint-disable MD033 MD041 -->
<div align="center">
  <img src="docs/icon.svg" width="92" alt="MockupCraft icon">
  <h1>MockupCraft</h1>
  <p><strong>Offline carton mockups and production-oriented dielines for packaging designers.</strong></p>
  <p><em>Created with LOVE and AI — dedicated to my creative wife, the inspiration behind this project.</em></p>
  <p>
    <a href="https://github.com/NibrasAz7/mockupcraft/releases"><img src="https://img.shields.io/github/v/release/NibrasAz7/mockupcraft?style=flat-square" alt="Latest release"></a>
    <a href="https://github.com/NibrasAz7/mockupcraft/actions/workflows/ci.yml"><img src="https://github.com/NibrasAz7/mockupcraft/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-yellow?style=flat-square" alt="MIT license"></a>
    <a href="https://github.com/NibrasAz7/mockupcraft"><img src="https://img.shields.io/badge/status-beta-orange?style=flat-square" alt="Beta status"></a>
    <a href="https://github.com/NibrasAz7/mockupcraft/releases"><img src="https://img.shields.io/badge/platform-Windows-blue?style=flat-square" alt="Windows platform"></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-2024%20edition-orange?style=flat-square" alt="Rust 2024 edition"></a>
  </p>
</div>

<p align="center">
  <a href="#about">About</a> •
  <a href="#workflow-load-inspect-export">Workflow</a> •
  <a href="#features">Features</a> •
  <a href="#download">Download</a> •
  <a href="#build-from-source">Build</a> •
  <a href="#documentation">Docs</a> •
  <a href="#roadmap">Roadmap</a>
</p>

![MockupCraft carton studio](docs/project-ui.png)

## About

MockupCraft is a local Rust desktop application for creating carton mockups, adapting packaging templates, previewing board materials, and generating starter production geometry. It is designed for graphic designers who need client-ready carton images without uploading artwork or depending on a web service.

Its philosophy is deliberately simple: **load or shape a carton, inspect it from every side, then export the right proof, mockup, or handoff package**. It is not a general-purpose illustration program, a web service, or a substitute for printer approval.

The current Windows download supports straight-tuck-end cartons, open-top cartons and sleeves. It is unsigned: Windows SmartScreen may ask for confirmation.

## Workflow: load, inspect, export

### 1. Load and shape the carton

- Choose the construction before sizing the carton. Switching to a sleeve hides the lid and base without deleting their artwork.
- Enter width, depth and height in millimetres. Drag for quick resizing or type exact values into the dimension fields. Use the visible carton presets as starting points, or enable **Lock proportions** to scale all three dimensions together.
- Open a template, type a brand and product in Arabic or Latin script, then apply it to one face or the coordinated carton. Select a face and open **Edit template layers** to adjust text, palette or a movable badge. **Apply face** commits the draft; use **Save As** to keep the original project.
- Import a PDF, SVG or DXF diecut as a scalable visual reference. For common glue-left reverse-tuck layouts, **Apply artwork sheet…** can detect a flattened artwork sheet and warp its four body panels onto the physical panel sizes. Read the guided workflow tutorial before relying on this for production.

### 2. Inspect and refine

- Choose **Coverage**: separate faces, front + right, a continuous side band around all four vertical faces, or a six-face net. MockupCraft shows the required artwork-sheet dimensions. For a six-face net, use artwork shaped like the flat layout—transparent PNG corners outside the panels work well. The row order is **left → front → right → back**, with the lid above the front and the base below it. Six-face mode covers outer faces only; dust and glue flaps are not artwork surfaces yet.
- Drag artwork directly on the carton or flat view. Use corner handles for uniform scale and the top handle for rotation; Ctrl/Shift + scroll provide the same adjustments. Empty canvas space still orbits the camera.
- Use one-click front, right, back, left, lid and base views. Check the flat net beside the 3D preview instead of guessing what happens on hidden faces.
- Use **Centre and fill bleed** for a full-bleed image. It may crop the image. The flat view marks risky edges red and the safe area teal. **Edge distances** reports signed millimetres; negative values extend past trim. These checks measure the image rectangle, not transparent pixels or individual logos.
- Under **Printer profile**, save or load a named JSON file containing board, finish, thickness, margins, flap settings and a signed crease correction in millimetres per body panel. A +0.25 mm correction adds 1 mm across four panels without changing the product mockup. Use only values approved by your printer.

### 3. Export the result

- Use **Export review pack…** to freeze the active variant, preflight it, and save a verified client or printer ZIP. The printer pack can include proof images, a 1:1 artwork proof, production/preflight reports, native tooling when eligible, a manifest and checksums.
- Use **Export PNG** for presentation images, **Export artwork SVG** for the editable template source, or the standalone **Print file** commands for native SVG, DXF, tiled PDF and blank STL output. Install Montserrat and Noto Sans Arabic before editing exported template SVG text.
- Keep the original project. Client visual approval is not printer approval, and a review pack is not authorization to manufacture.

> [!IMPORTANT]
> Main reads v1-v3 projects and writes v3 projects. Earlier builds cannot open v3. Built-in templates now save their settings and regenerate on open; imported PNG/JPEG artwork remains embedded. Older flattened artwork stays flat.

## Features

| Area | Current capabilities |
|---|---|
| Carton mockups | Exact width/depth/height entry, visible size presets, optional proportional resizing, interactive 3D orbit, one-click front/right/back/left/lid/base camera views, zoom, contact shadows, transparent or coloured backgrounds |
| Artwork | PNG/JPEG placement, drag and drop onto faces, direct on-carton move/scale/rotation handles, numeric fit/align controls, separate-face/front-right/side-band/six-face-net coverage modes |
| Template studio | Eight curated offline packaging templates, carton size presets, brand/product text, selected-face or coordinated-carton application |
| Materials | SBS whiteboard, natural kraft, recycled greyboard, premium black board and microflute kraft presets with visual and production defaults |
| Production | Three native constructions, reverse-tuck starter library, guided reverse-tuck artwork baking, folding snapshot strips, thickness conversion, bleed, safe margins, flap clearance, corner radius, glue-flap controls, and PDF/SVG/DXF diecut reference import |
| Export | Verified client/printer review ZIPs, high-resolution PNG, SVG, DXF, tiled actual-size PDF and blank carton STL |
| Projects | Versioned `.mcproj` files, named variants, undo, autosave recovery, saved camera views |
| Interface | English and Arabic interface labels with mirrored RTL panel layout |

<table>
  <tr>
    <td><img src="docs/template-gallery.png" alt="Curated packaging template gallery"></td>
    <td><img src="docs/material-gallery.png" alt="Board material comparison"></td>
  </tr>
</table>

## Download

Download the current build from [GitHub Releases](https://github.com/NibrasAz7/mockupcraft/releases):

- **`MockupCraft-*-Windows-x64-Setup.exe`** — per-user installer with a Start menu shortcut; it does not require administrator rights.
- **`MockupCraft-*-Windows-x64-Portable.zip`** — extract and run `mockupcraft.exe` without installing.

Verify downloads against the release checksums before use.

### In-app updates

MockupCraft checks the public GitHub latest-release feed when it starts. The check sends only the application name/version required by GitHub; projects and artwork are not uploaded. When a newer stable release exists, the **Update** button opens a guided dialog. On Windows it can download the setup executable, verify it against the release `SHA256SUMS.txt`, require unsaved work to be saved, close MockupCraft, and open the installer. The installer is still unsigned, so Windows may ask for confirmation.

Automatic installer download currently supports the Windows x64 setup asset. Portable ZIP users should note that the installer updates the Start-menu installation; replace the portable folder manually if they continue using that copy. Linux and macOS users can use the dialog to open the release notes, but no verified packages are published for those platforms yet.

## Build from source

### Prerequisites

- A current stable Rust toolchain with Cargo
- Git
- Ubuntu: `pkg-config libwayland-dev libxkbcommon-dev libx11-dev libgl1-mesa-dev`

### Build and run

```bash
git clone https://github.com/NibrasAz7/mockupcraft.git
cd mockupcraft
cargo run --locked --release
```

### Verify

```bash
cargo test --locked --release
cargo clippy --locked --release --all-targets -- -D warnings
```

The current test suite covers carton rendering, project persistence, malformed project rejection, materials, templates, folding geometry, diecut-reference import, STL output, and SVG/DXF/PDF structural output.

## Production output

MockupCraft separates production geometry into cut, crease/fold, glue, bleed, safe-margin and dimension layers where the format supports them. PDF export is tiled at actual size and includes a scale-check ruler. The review pack adds a flat 1:1 artwork proof, folding and face previews, English or Arabic production/preflight reports for printer review, a manifest and SHA-256 checksums. It never overwrites an existing ZIP and excludes unconfirmed native tooling rather than guessing its provenance.

A representative straight-tuck-end SVG is available at [`docs/carton-dieline.svg`](docs/carton-dieline.svg).

> [!IMPORTANT]
> MockupCraft produces a technical starting point, not a certified press-ready die. Always confirm final measurements, crease allowances, material behaviour, and export interpretation with the printer or die maker before production.

## Current limitations

- Folding is a visual approximation. STL is a solid sizing block even for open constructions.
- Applied template copy and badges remain editable, but photos and decorative backgrounds are flattened. SVG text metrics depend on the receiving editor and installed fonts.
- The Arabic/RTL interface is operational, but detailed text editing and mixed Arabic/English typography need further review.
- Material ink behaviour is a visual approximation, not ICC/CMYK colour-managed proofing.
- Review-pack preflight uses rectangular artwork bounds; it does not inspect transparent pixels, font outlines, barcode readability, separations, ink coverage or text safety.
- Specialty print processes such as white ink, foil, spot UV, embossing and debossing are not modelled.
- Imported diecuts are primarily visual reference overlays. The guided reverse-tuck baker handles only the common four-body-panel layout, approximates the two main tuck closures as lid/base artwork, ignores small dust flaps, and does not reconstruct arbitrary diecuts. PDF import reads the first page and simple vector paths; DXF support is limited to text files with standard entities; AI support requires PDF compatibility.
- Perforations, windows, mailers, trays, bottles, cans and pouches are not implemented yet.

## Documentation

- [Product and architecture plan](PLAN.md)
- [Research notes and reuse decisions](RESEARCH.md)
- [English designer feature checklist](DESIGNER-EN.md)
- [Arabic designer feature checklist](DESIGNER-AR.md)
- [Guided reverse-tuck and review-pack tutorials](docs/tutorials/README.md) (English and Arabic)
- [Diecut library and licensing guide](docs/diecut-library/README.md)
- [Bundled template attribution](assets/templates/ATTRIBUTION.md)
- [Third-party notices](NOTICE)

## Roadmap

- Mailers and trays, additional vector shapes and editable photo crops
- Content-aware preflight and supplier-approved production profiles
- Interactive desktop testing beyond Windows

## Asset and attribution notes

Bundled template photographs are used under the Unsplash License as transformed packaging templates; they are not a standalone stock-photo library. [Montserrat](assets/fonts/OFL.txt) and [Noto Sans Arabic](assets/fonts/NotoSansArabic-OFL.txt) are under the SIL Open Font License. Packaging-layout ideas adapted from PackBox Studio are credited in [`NOTICE`](NOTICE). See [`assets/templates/ATTRIBUTION.md`](assets/templates/ATTRIBUTION.md) for source URLs and restrictions.
