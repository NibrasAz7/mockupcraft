# Guided reverse-tuck diecut workflow

This tutorial explains the current practical workflow for using an existing reverse-tuck-end diecut and a flattened artwork sheet in MockupCraft.

> **Important:** MockupCraft does not claim that every arbitrary diecut can be reconstructed automatically. The guided baker currently recognizes the common glue-left reverse-tuck layout: back, right, front and left body panels from left to right, with the upper main tuck attached to the back panel and the lower main tuck attached to the front panel.

## 1. Supported diecut inputs

| Format | Status | Notes |
|---|---|---|
| PDF | Supported | First page, simple vector paths. Complex Form XObjects and advanced colour spaces are not fully supported. |
| SVG | Supported | Vector shapes in millimetres, including common cut/crease layer names. |
| DXF | Supported | Text DXF in millimetres with `LINE`, `LWPOLYLINE`, legacy `POLYLINE`, `ARC` and `CIRCLE`. CAD positive-Y-up coordinates are normalized for preview. Binary DXF is not supported. |
| AI | Limited | Only PDF-compatible `.ai` files can be read through the PDF importer. Legacy/private Illustrator data is not supported. |
| CF2 | Not yet | Do not rename CF2 as another format; it needs a dedicated parser. |

For professional work, ask the die maker for a **vector PDF, SVG or text DXF in millimetres**. Keep cut and crease geometry on named layers where possible (`CUT`, `CREASE`, `FOLD`, `GLUE`, `BLEED`, `SAFE`).

## 2. Prepare the artwork sheet

The automatic panel detector works best when:

- the artwork sheet is a flattened reverse-tuck layout;
- panels are filled to their trim edges;
- the sheet has a light or empty background outside the blank;
- the layout uses the common orientation described above;
- the image is PNG or JPEG.

Sparse artwork floating on a white canvas is rejected rather than guessed. In that case, return to Illustrator/Photoshop and export the full flat layout with the panel backgrounds included.

## 3. Load or import a reverse-tuck diecut

Either:

1. open **Diecut library** and load one of the built-in starter references; or
2. choose **Import diecut PDF/SVG/DXF…** and select your own vector diecut.

When MockupCraft recognizes the layout, the reference panel shows **Reverse-tuck structure detected** with the estimated width, depth and height.

If it does not recognize the layout, the file can still be displayed as a visual reference, but the automatic artwork baker will not guess the panels.

## 4. Apply the flattened artwork sheet

1. Choose **Apply artwork sheet…**.
2. Select the flattened PNG/JPEG artwork sheet.
3. MockupCraft detects the artwork panel grid, crops the four body panels, warps each panel independently to the physical diecut dimensions, assigns them to front/right/back/left, and approximately maps the two main tuck closures to the lid and base.
4. Existing face artwork is replaced for this operation. Use **Undo** immediately if the result is not correct.

The operation intentionally warps panels independently. It is a structural remapping tool, not a logo-preserving resize. If the source carton proportions differ from the target diecut, check type, logos and regulatory text carefully.

## 5. Inspect and adjust like a designer

- Drag artwork directly on a carton face to move it.
- Drag a cyan corner handle for uniform scale.
- Drag the upper rotation handle to rotate.
- Use `Ctrl` + scroll for scale and `Shift` + scroll for rotation.
- Use the flat view for exact numeric offsets, rotation and scale.
- Check edge distances and safe margins before client review.

## 6. Review the folding process

1. Open the **Folding** section.
2. Move **Fold amount** from `0` (open layout) to `1` (closed carton).
3. Choose **Export folding strip…** to save four process snapshots in one transparent PNG.

The folding preview is a visual communication aid. It is not a mechanical simulation of board behaviour, crease cracking, flap collisions or glue interference.

## 7. Save handoff files

Recommended project handoff:

1. Save the `.mcproj` project.
2. Export a high-resolution PNG client mockup.
3. Export the folding strip for process review.
4. Export or supply the original production diecut separately.
5. Confirm dimensions, bleed, creases and material behaviour with the printer/die maker.

## Troubleshooting

| Problem | Likely cause | Action |
|---|---|---|
| “Reverse-tuck panels not recognized” | Unsupported orientation, missing glue flap, nonstandard body construction, or insufficient vector line geometry | Use the common reverse-tuck layout or keep the file as a visual reference only. |
| “Sparse artwork” / artwork grid rejected | Artwork does not reach panel edges or contains too little evidence | Export the complete flat sheet with filled panel backgrounds. |
| Panels appear shifted by one or two pixels | Raster edge anti-aliasing or source/target rounding | Inspect at 100%; adjust individual faces only if visible in output. |
| Artwork looks distorted | Source and target carton proportions differ | Prefer a diecut matching the original design proportions, or revise artwork for the new carton. |
| AI file fails | It was not saved with PDF compatibility | Save/export as PDF, SVG or text DXF. |
| DXF fails | Binary DXF, unsupported entities, or non-millimetre units | Export a text DXF in millimetres with standard vector entities. |

## Current safety boundaries

- Built-in library references are simplified starter geometry, not printer-certified dies.
- The guided baker handles the four body panels and approximates the two main tuck closures as rectangular lid/base artwork; small side dust flaps are not mapped.
- Automatic reconstruction of arbitrary PDF/SVG/DXF files into foldable 3D geometry remains future work.
- Always verify final production files with the printer or die maker.
