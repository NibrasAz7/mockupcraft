# MockupCraft | Mockups first

Planning and implementation baseline, 2026-12-26. A first carton-mockup build exists; current feature availability is tracked in the [English designer review](DESIGNER-EN.md) and [Arabic designer review](DESIGNER-AR.md). Research and reuse decisions remain in [RESEARCH.md](RESEARCH.md).

## What the designer should accomplish

Drop a packaging design onto a blank carton, line it up across two faces, turn the carton under studio lighting, and save a transparent product image. Replace the design with another flavour without moving the camera. Later, use the same project to make a dimensioned cutting sheet. The first milestone is a convincing image, not a CAD editor.

**Confirmed:** open source, local Rust software for graphic designers, mockups first, broad die-cut support over time, SVG/DXF/PDF/STL exports in seconds. Assess existing Craft software before building equivalents.

**Working assumptions, not commitments:** Windows first, one designer per project, no account or network needed after installation, small maintenance team. Begin with one rectangular folding carton because it tests adjacent artwork, orientation, lighting and later usable folds. PNG is an additional proposed deliverable for presentation. A carton preview is not evidence of manufacturability. No hosted library, general illustration tools, arbitrary mesh unfolding or guaranteed press output in the first release.

## Workflow and boundaries

1. Open a sample or choose a carton. Set width, depth and height with a labelled diagram. Start with outside visual dimensions. Never silently reinterpret them as inside measurements.
2. Drop PNG/JPEG artwork on a face or across a flat strip of adjacent faces. Show physical size, fit/fill, crop, snap, rotate, replace and reset. Preserve aspect ratio unless deliberately unlocked. Warn about missing assets, cropping and low resolution at final size.
3. Select a face in either view to highlight the same face in the other. Orbit, zoom, reset and save viewpoints. Offer a neutral studio, matte and satin paper, background colour, transparency and a separately switchable contact shadow.
4. Save a project; export a clean PNG without handles, guides or selection. Duplicate a variant, replace art and export with the same framing. Keep controls usable while rendering. On cancellation keep the last successful file.
5. In the cutting phase, explicitly choose a structural template, material, measured thickness and dimension convention. Show what changes before converting the visual carton. Keep the original version. Review a scale proof before handing over vector files.

## Technical direction

```text
Local project: template/version, measurements, original assets, placements, camera, light
    |-- surface layout (stable face IDs and flat coordinates)
    |     |-- textured preview mesh --> viewport / offscreen PNG
    |     `-- validated carton net --> SVG / DXF / PDF
    `-- optional printable solid --> mesh validation --> STL
```

- Start with a Rust library and native desktop shell in one workspace. Keep model calculations independent of UI and GPU. Use modules before adding more crates. No service, database or mandatory sibling checkout.
- Store physical lengths in millimetres at double precision. Convert inches at entry/display, GPU floats at draw time and PDF points at output. Define sheet origin top left, X right, Y down; map explicitly to right-handed 3D with Y up and front facing +Z. Test Y inversion with asymmetric artwork, not a symmetric logo.
- Give each surface a stable identity, local boundary, print side and artwork-to-sheet transform. Generate texture coordinates from the flat layout before rotating faces. A cross-fold design has one placement, not two independent crops. On resize preserve physical scale and anchor, show newly uncovered areas. Camera changes never alter artwork.
- For cartons, add hinge edges, signed angles, fold order and separate seam joins. Traverse a rooted hinge tree; check closure separately. Distinguish outside contours, internal slots, creases, perforations, glue zones, bleed and safe guides. A hinge shared by two panels appears once, never as two cuts.
- A can needs cylindrical wrapping and a seam, not carton hinges. A pouch needs a deformable or authored surface. Use separate surface models with explicit capabilities; do not infer that every mockup has a cutting sheet or a printable solid.
- Save a versioned manifest plus project-local copies of assets, placement transforms and scene presets. Do not overwrite originals. Use atomic manifest replacement, a separate recovery snapshot and explicit relinking. Refuse unsupported future versions without rewriting. Bound image size and SVG complexity; disallow external resource fetches.
- Treat right-to-left and left-to-right language support as a core interface requirement, not a translation afterthought. Centralize interface strings, keep icons direction-independent unless they represent reading direction, mirror panels and navigation where appropriate, and test Arabic shaping plus mixed Arabic/English measurements and filenames. The first build is English/LTR-only; Arabic UI is an explicit unfinished requirement. Artwork itself remains designer-supplied image data, so embedded packaging text is not converted or retypeset.

## Decision log | proposed, reversible during trials

| Choice | Benefit | Cost or rejected alternative | Reconsider when |
|---|---|---|---|
| D1. Native Rust shell using shared Craft controls | Matches sibling tools and avoids a browser runtime | More initial preview work than forking TypeScript PackBox; a webview adds a second stack | Shared dependencies cannot build from a clean public checkout: use stock egui with original controls |
| D2. Small textured viewport; trial SolidCraft camera and capture first | Avoids writing orbit, picking and offscreen code twice | CAD dependencies and unproven artwork support; full renderer has more lighting features but more integration cost | Reject if it needs branded crates, sibling patches, loses UVs or fails image tests; use a focused wgpu pass |
| D3. Simple built-in carton, not a full template language | Delivers the first useful image earlier | Less extensible than ODL; manually adding hundreds of templates would not scale | Compare a second structural family against ODL resolved JSON before freezing interchange |
| D4. Start with file exchange, not an embedded vector editor | Independent installation and simple designer handoff | No live synchronization; full VectorCraft integration couples document versions | If repeated manual placement is needed, add reload preserving transforms before deeper integration |
| D5. MIT for original code | Fits the local shared libraries and permits broad designer/commercial adoption | Does not require downstream changes to stay open; GPLv3 would | Selected for the first public release; asset-specific licenses remain documented separately |

Doing nothing means combining a vector editor, a renderer and vendor proofs manually. Test whether MockupCraft actually eliminates repeated placement and camera setup before expanding its catalog.

## Delivery sequence

Effort is relative, not a calendar promise. Each row ends in a reviewable result. Steps 3 and 4 can proceed independently after 2; steps 7 and 8 can proceed independently after 6. The printable-solid trial is independent of the vector writers.

| Step | Depends | Work and exit test | Effort |
|---|---|---|---|
| 0. Baseline | None | Prepare original asymmetric artwork with arrows, a corner stripe, transparent edges and outlined Arabic/English lettering. Record manual time for two variants and agree how to score the result using the review sheets. | S |
| 1. Reuse trial | 0 | Test public Craft UI pin, one dock, one shortcut and recovery write. Compare SolidCraft viewport against a minimal textured renderer on the same carton. Record dependency tree, license exceptions, clean build time, frame time and offscreen image. Select the smaller passing route. | M |
| 2. First image | 1 | Render a 100 x 60 x 160 mm visual carton, allow front-face PNG placement, orbit/reset and transparent PNG export. Check correct proportions, upright lettering, alpha edges and no UI in output. This is the first demo. | M |
| 3. Artwork | 2 | Add side/top selection, linked flat layout, wrap across a corner, JPEG, undo/redo and replacement. Check a diagonal stripe at the seam, resize and undo. Reject unreadable files without losing the current scene. | L |
| 4. Studio | 2 | Tune light direction, softness, contact shadow, matte/satin, framing and saved views. Compare same-angle outputs over black and white backgrounds at full size. No halo, clipping, floating carton or unintended mirrored faces. | M |
| 5. Reviewable MVP | 3, 4 | Portable project, recovery, variants and repeat export. Move the project offline to a clean Windows account, reopen without original art, replace a design and reproduce framing. Have a designer deliver two variants without repositioning. | M |
| 5a. Language support | 5 | Add Arabic/English interface strings, RTL layout mirroring, appropriate Arabic font fallback and mixed-language measurement labels. Verify no truncated panel text, correct Arabic shaping, correct numeral/unit order and unchanged packaging geometry. Test keyboard shortcuts in both directions. | M |
| 6. Structural bridge | 5 | Add one straight tuck-end net with glue tab, dust flaps, dimension basis, caliper and a fold slider. Confirm flat and folded art agree. Print, cut and fold three sizes; record actual stock and deviations. Mark untested combinations as proofs. | L |
| 7. Vector handoff | 6 | Deliver true-size SVG first, then DXF and PDF. Test the VectorCraft round trip and independent readers per the table below. Include a visible preflight report; no silent clipping or rescaling. | L |
| 8. Second family | 6 | Add a sleeve and flat hang tag with a hole. Compare shared rules with ODL. Then test cylindrical label wrap as the first non-carton mockup. Require a documented size range and examples for every family. | L |
| 9. Printable geometry | 5 | Create a separate solid display block from outside dimensions. Validate manifoldness, normals, volume and slicer scale before enabling STL. It is not a hollow carton or printable folding mechanism. | M |
| 10. Expand by demand | 7, 8 | Rank mailers, trays, envelopes, custom contour cutting, bottles and pouches using designer feedback. Add explicit layer assignment for imported cutting paths before attempting automatic recognition. | Per family |

## Acceptance and release checks

| Output | Required checks |
|---|---|
| PNG | 2048 px square transparent and opaque exports; inspect top, back and seam with asymmetric fixture. Compare repeated camera and crop after reopening. Use visual tolerance across GPUs, not byte identity. |
| SVG | Explicit physical width/height and matching viewBox; separate cut/crease groups. Open in VectorCraft and Inkscape. A 100 mm control must measure 100 mm within 0.05 mm digitally. |
| DXF | Declare mm, separate CUT and CREASE layers, no hidden artwork or duplicate edges. Inspect in an independent CAD reader. Verify curves against the original within 0.05 mm and check orientation. |
| PDF | Vector paths, actual-size page, separate proof and artwork modes. Offer A4/A3 tiling with overlap for oversized sheets, or custom page size. Check 25.4 mm = 72 points. Print at 100% and measure a calibration bar before judging the fold. Do not label PDF/X without validation. |
| STL | Unitless format: state mm convention. Each edge belongs to two consistently oriented triangles; reject open, intersecting or degenerate solids. Verify 100 x 60 x 160 mm solid in a slicer, volume 960,000 cubic mm. No graphics, paper finishes or cut paths. |

**Proposed performance gates, not measurements:** use a named Windows machine, record CPU/GPU/driver, release build and disk. One carton, one 4096-square texture, 1080p viewport. Log cold start separately; 30 warm runs per format, request to closed file. Target p95 below 2 seconds per typical export and at least 30 fps while orbiting. Report high-resolution studio jobs separately. Never reduce requested output quality silently.

**Failure gates:** no production claim until physical folds and vendor tolerances are documented. No dependency adoption until a clean build works without the sibling directories and its transitive notices are checked. Run `cargo tree -d`, `cargo test --workspace --locked` and `cargo build --release --locked` once a workspace exists. Keep renderer experiments isolated; if a trial fails, retain fixtures and discard only the experimental integration. Do not change sibling projects or their shared contracts to make a trial pass.
