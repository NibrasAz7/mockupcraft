# Exporting a proof and handoff pack

This tutorial explains how to create a verified review ZIP from the currently selected carton variant.

> **Important:** The pack is for review and communication. It is **not approval for production** and it is not a certified press-ready PDF/X workflow.

## 1. Prepare the project

Before opening the export dialog:

1. Save the project.
2. Select the variant that must be exported. The ZIP captures only the active variant; other variants are not included.
3. Check the artwork on every visible face: front, right, back, left, lid and base where the construction uses them.
4. Confirm the carton dimensions, material, thickness, bleed and safe margin.
5. Decide whether the cutting geometry is authoritative:
   - If using MockupCraft's native construction, confirm that the generated geometry is intended as the cutting reference.
   - If using a supplier diecut, keep the original supplier file. MockupCraft does not silently replace it with native geometry.

## 2. Open the review dialog

Choose **Export review pack…** in the **Folding** section.

Enter:

- **Job name** — client, brand or product name;
- **SKU** — the product or printer reference;
- **Revision** — the revision the recipient should quote, such as `R03`;
- **Client review** or **Printer review**;
- optional **Quantity** and **Minimum DPI** for printer review. Zero means unspecified.

Choose **Check files**. MockupCraft freezes the selected variant at that moment and lists exactly what will be written.

## 3. Read the preflight result

Warnings are shown before saving. Select a face-specific warning to close the dialog, jump to that face, correct the artwork, and run the check again.

Current checks include:

- empty visible panels;
- measured image resolution when a supplier DPI threshold is entered;
- artwork close to trim without the requested bleed;
- uncovered margins inside a panel;
- artwork positioned outside a panel;
- native diecut construction warnings.

> **Boundary:** The checks use the rectangular artwork bounds. They do not inspect transparent pixels, rotated corners, font outlines, barcode readability, colour separations, total ink coverage, or whether text is safe.

If no supplier DPI threshold is entered, resolution is explicitly reported as **not checked**. An absent check must never be read as a pass.

## 4. Tooling inclusion rules

MockupCraft uses strict provenance rules:

| Situation | Printer ZIP result |
|---|---|
| Native construction confirmed | Includes `structure/native.pdf`, `.svg` and `.dxf` |
| Native construction not confirmed | Excludes native tooling and asks for explicit confirmation |
| Supplier diecut attached | Excludes native tooling because it may not match the supplier construction |

When tooling is excluded, **Save ZIP…** remains disabled until **Continue without cutting files** is selected. Send the supplier's original diecut separately; do not rename the review proof as cutting geometry.

## 5. Save the ZIP

Choose **Save ZIP…**, then choose a new filename. MockupCraft will not overwrite an existing ZIP. Increment the revision or choose another filename instead.

The export runs in the background and can be cancelled. Before publishing the file, MockupCraft reopens the archive and compares every member byte-for-byte. If verification fails, the partial archive is removed and no successful result is reported.

## 6. What the recipient receives

A client pack contains four files:

```text
preview/hero.png
preview/faces.png
preview/folding-strip.png
proof/artwork-proof.pdf
```

A printer pack additionally contains:

```text
report/production-spec.pdf
report/preflight.pdf
manifest.json
SHA256SUMS.txt
```

When confirmed native tooling is included, the printer pack also contains:

```text
structure/native.pdf
structure/native.svg
structure/native.dxf
```

Thus a printer pack has eight files without tooling or eleven files with native tooling.

### Meaning of the main files

| File | Purpose |
|---|---|
| `hero.png` | High-resolution presentation image |
| `faces.png` | Contact sheet of the visible outer faces |
| `folding-strip.png` | Four visual folding stages |
| `artwork-proof.pdf` | Flat 1:1 artwork layout with trim, fold, bleed guide and 100 mm calibration bar |
| `production-spec.pdf` | Dimensions, board, coverage, margins, revision and warnings |
| `preflight.pdf` | Measured findings and explicit not-checked notes |
| `manifest.json` | Machine-readable job, revision, variant, file list and UTC export time |
| `SHA256SUMS.txt` | Checksums for verifying the other printer-pack files |

## 7. Review the proof correctly

Before sending files onward:

1. Print the artwork proof at **100% / actual size**, not “fit to page”.
2. Measure the **100 mm** calibration bar with a ruler.
3. Confirm that red trim lines, blue fold lines and dashed bleed guides are understood correctly.
4. Check spelling, barcode content, regulatory copy and panel orientation manually.
5. Make a physical folding dummy when dimensions, flaps or material behaviour matter.

The proof is a visual review file. Do not cut from it.

## 8. Troubleshooting

| Problem | Meaning | Action |
|---|---|---|
| **File exists** | MockupCraft never overwrites a review ZIP | Choose a new name or increment the revision |
| **Confirm export without tooling** | Tooling provenance is not confirmed | Confirm native tooling, attach the supplier file separately, or explicitly continue without cutting files |
| **Reverse/empty face warnings** | A visible construction panel has no artwork | Place artwork or confirm the unprinted panel is intentional |
| **Low image resolution** | Measured DPI is below the entered supplier threshold | Replace the image or reduce its physical print scale |
| **ZIP verification failed** | The archive did not round-trip exactly | Repeat the export; do not send the partial file |
| **No DPI check reported** | No threshold was entered | Ask the printer for a minimum effective DPI and enter it |

## 9. Required professional judgement

MockupCraft does not replace printer approval. The printer or die maker must still confirm:

- final dimensions and tolerances;
- crease correction and board behaviour;
- grain and print direction;
- colour profile, separations, ink coverage and finishing;
- barcode size, contrast and scan performance;
- physical cutting, creasing, folding and gluing.
