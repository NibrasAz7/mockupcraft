# MockupCraft | Packaging proof and handoff plan

**Goal:** A designer can send one carton revision to a client for visual approval or to a printer for technical review without exposing other variants.

**Status:** The first M1 implementation exists in the current source. Treat unchecked acceptance items below as audit gaps; start M2 only after a designer/printer reviews a generated pack. Start with a straight-tuck carton. Expand to sleeves and open-top cartons after verifying that missing panels stay out of the proof.

**M1 is complete when** a client can identify the SKU and revision, a printer can check scale and explain any missing tooling, and a failed export leaves the previous pack intact. Neither pack authorizes production.

[Roadmap](#roadmap) | [Export rules](#export-contract) | [Build checklist](#m11-freeze-the-job) | [Workflow](#workflow) | [Pilot jobs](#pilot-jobs)

**Architecture:** Capture one immutable copy of the selected variant for each export. Derive the preview, findings and technical files from that copy, keeping visual face layout separate from manufacturing geometry.

**Tech stack:** Native Rust, egui/eframe, image, Serde and the existing carton and export modules. The project format is unchanged. Archive staging/verification may use reviewed MIT/Apache-compatible Rust libraries rather than an external zip program.

**Scope:** Product roadmap plus an implementation checklist for the first milestone. Based on `main` at `92ca792`, not the downloadable `v0.3.0`. See [current capabilities](README.md#features), [research and reuse decisions](RESEARCH.md), and the designer checklists in [English](DESIGNER-EN.md) and [Arabic](DESIGNER-AR.md).

## Roadmap

Priorities are proposed, not release or calendar commitments. P0 delivers a useful review package. P1 improves daily editing and supplier interchange. P2 needs specialist feedback or equipment.

| ID | Outcome | Priority | Prerequisite |
| --- | --- | --- | --- |
| [M1](#m1-proof-and-handoff-pack) | Proof and handoff pack with basic preflight | P0 | Current native cartons |
| [M2](#m2-interactive-preflight) | Interactive preflight and supplier rules | P1 | M1 findings and report |
| [M3](#m3-supplier-diecut-to-guided-fold) | Guided line, panel and hinge assignment | P1 | M1 geometry-source policy |
| [M4](#m4-designer-editing-and-asset-control) | Independent text, logo and vector objects | P1 | Approved persistence design; parallel to M3 |
| [M6](#m6-structural-library) | Additional validated packaging families | P1 | M3 panel model and physical samples |
| [M7](#m7-revisions-and-approval) | Revision comparison and local approval | P1 | M1 revision identity |
| [M8](#m8-distribution) | Desktop distribution and update reliability | P1 | Independent |
| [M5](#m5-materials-and-finishing) | Interior, board and specialty finish previews | P2 | M4 object masks |
| [M9](#m9-colour-and-prepress-validation) | Colour, separations and professional PDF validation | P2 | M2 rules and print partner |
| [M10](#m10-sheet-planning) | Sheet planning and waste estimates | P2 | M3 confirmed blank and supplier constraints |

## Global constraints

- Work offline. Do not upload artwork, include source projects by default or expose local paths in reports.
- Never silently change dimensions, artwork, orientation, colour, type or the selected variant. Preserve originals and the last good export.
- Keep physical geometry in millimetres. Label inside vs outside, finished size vs blank size, and actual scale vs fit-to-page.
- Support English and Arabic from the first workflow. Mirror controls, not artwork, physical panel order, measurements or file identifiers.
- A visual proof is not a production approval. Do not claim PDF/X, colour accuracy, barcode verification or manufacturability without independent evidence.
- Review reuse options, licensing, redistribution rights and attribution before adopting code, fonts, profiles or sample files. Obtain agreement before changing shared contracts or the project schema.

## Review focus

| Failure a user might miss | Expected protection | Owner |
| --- | --- | --- |
| The designer changes flavour during export | All files still show the selected revision, no other variant leaks | M1.1 |
| A sleeve has no lid, but an old lid image is saved | No false missing-face alert or hidden image in the pack | M1.2 |
| A reverse-tuck reference sits over a straight-tuck model | Never supply the built-in cut file as the imported die | M1.3 |
| Arabic text, Latin SKU and fractional dimensions share a page | Readable labels, correct digit order and no rounded-away corrections | M1.4 |
| Export is cancelled or the destination already exists | No partial ZIP advertised as complete; previous file unchanged | M1.5 |

## M1. Proof and handoff pack

**Build order:** Capture the live job (M1.1), then decide which files are eligible (M1.2). Generate visuals (M1.3) and reports (M1.4) from that decision. Verify and save the archive last (M1.5).

### Export contract

Show the exact file list and exclusions before saving. For example, `Brand_SKU_R03_printer.zip` has 11 files with native tooling or 8 without it.

| Archive entries | Client review | Printer review |
| --- | --- | --- |
| `preview/hero.png`, `preview/faces.png`, `preview/folding-strip.png` | Yes | Yes |
| `proof/artwork-proof.pdf` with job, SKU and revision | Yes | Yes |
| `report/production-spec.pdf`, `report/preflight.pdf` | No | Yes |
| `manifest.json`, `SHA256SUMS.txt` | No | Yes |
| `structure/native.pdf`, `structure/native.svg`, `structure/native.dxf` | No | Only if eligible |

**Tooling decision:** Include all three native files only for printer review when the designer confirms the native construction, no supplier reference is attached (even hidden), and `Studio::dieline()` succeeds. Treat unknown provenance as unconfirmed. Otherwise show the reason and require an explicit choice to continue without tooling or cancel. Do not substitute a native blank size for an unknown supplier dimension.

**Failure after confirmation:** If any promised file fails, stop the export. Never silently downgrade a confirmed package.

- Use fixed internal names; keep the original job name in the document, not as a path. Suggest a new revision on collision.
- Do not bundle `.mcproj`, linked originals, editable SVG sources, fonts or supplier references. Projects can contain hidden faces and unrelated variants. An opt-in source package needs its own rights and privacy review.
- Record application version, job, SKU, variant, revision, export time with zone, locale, geometry source, included paths and exclusions in the printer manifest. Hash every entry except the checksum list itself. Checksums detect changes, not authorship.
- The proof shows the **visual layout**, not a print separation. Show actual artwork extent and requested bleed guides separately. Never invent missing bleed by stretching, mirroring or painting pixels. Keep registration marks and production imposition out until the printer specifies them.

### M1.1. Freeze the job

**Files:** New `src/handoff.rs`, `tests/handoff.rs`; expose the module in `src/lib.rs`. Use the live scene rather than a stale saved variant. Keep export metadata outside `.mcproj` for this milestone.

- [x] Add `snapshot_keeps_selected_variant` in `tests/handoff.rs`: prepare two flavours, edit the second without saving, capture it, then switch and edit again. Assert the original name, revision and visible pixels survive.
- [x] Run `cargo test --locked --release --test handoff snapshot_keeps_selected_variant` and confirm the missing snapshot implementation causes failure.
- [x] Define `JobSnapshot::capture(scene: &Studio, variant: &str, details: JobDetails) -> Result<Self, String>`. Copy the live scene and variant. Capture job name, SKU, revision, audience, language, native-source confirmation and optional supplier settings once. Reject a blank revision. Never serialize the scene into the manifest.
- [x] Repeat the test; require a pass and unchanged project dirty state. Commit the isolated snapshot change.

### M1.2. Check the snapshot

**Files:** New `src/preflight.rs`, `tests/preflight.rs`; use `src/lib.rs` artwork checks and `src/production.rs` validation. `preflight(job: &JobSnapshot) -> ReviewPlan` returns the findings, eligible paths and exclusion reasons used by the dialog, writers and manifest.

- [x] Create fixtures for a missing front, a hidden sleeve lid, both ends of a side band, an internal fold and a 100 mm square with 1000 pixels at exact fit. Expect 254 dpi, below a test threshold of 300, not below 250. These are test settings, not universal press rules.
- [x] Run `cargo test --locked --release --test preflight`; confirm the missing rules fail before implementation.
- [x] Test the export contract: client = 4 files, confirmed valid native printer = 11, hidden reference, unknown source or invalid geometry = 8 for printer review without tooling. Assert the exact paths, not just counts.
- [x] Return stable rule ID, severity, affected output, face/edge if known, measured value, unit, threshold and suggested action. Translate at presentation time. Reuse `has_face`, `artwork_print_check` and `dieline`; do not duplicate geometry formulas.
- [x] Repeat the suite; verify no hidden-face or internal-fold warning and both outer strip edges checked. Commit rules and fixtures together.

| Result | Example | Export action |
| --- | --- | --- |
| Error | Invalid tooling dimensions | Block that output; offer an explicit proof-only path |
| Warning | Empty visible panel, low effective dpi or insufficient outer bleed | Select the face, explain the risk, allow review with warning recorded |
| Not checked | Font in flattened image, barcode grade, transparent edge coverage, unconfigured resolution threshold | State the missing evidence; never display as passed |
| Note | Intentional unprinted face or approximate closure | Include the explanation without hiding the original finding |

### M1.3. Produce visual and technical files

**Files:** New `src/proof.rs`, `tests/proof.rs`; reuse `src/dieline.rs`, `src/production.rs` and `src/lib.rs`. `proof_files(job: &JobSnapshot, plan: &ReviewPlan) -> Result<Vec<(String, Vec<u8>)>, String>` produces only the planned visual and structural entries.

- [x] Write `asymmetric_net_keeps_orientation` with numbered panels and a diagonal stripe. Write `reference_excludes_native_tooling` with a supplier overlay. Assert no `structure/` entries for that case, even when the overlay is hidden.
- [x] Run `cargo test --locked --release --test proof`; verify failure for the missing generator.
- [x] Render a clean 2048 px hero, labelled exterior views and an explicitly approximate folding strip. Use camera copies, not the working view. Omit nonexistent panels.
- [x] Generate a flat visual proof without studio shading. Use left/front/right/back with lid above front and base below when present. Label scale, units, trim, folds and requested bleed. Keep labels outside the artwork. Distinguish a reference ruler from an actual cut edge.
- [x] Use the existing `Dieline` PDF, SVG and DXF writers for eligible tooling. Test that a writer error fails the entire confirmed export.
- [x] Repeat the proof tests and inspect a 100 mm reference in an independent reader within 0.05 mm digitally. Compare folded artwork orientation against the flat proof. Commit the verified exporters.

### M1.4. Explain the job in English and Arabic

**Files:** New `src/report.rs`, `tests/report.rs`; reuse `src/lettering.rs` for shaping and `src/i18n.rs` for interface labels. `report_files(job: &JobSnapshot, plan: &ReviewPlan) -> Result<Vec<(String, Vec<u8>)>, String>` returns named printer reports or no entries for client review. Use the captured language, not the current UI state.

- [x] Add `mixed_script_report_preserves_values` for Arabic product text, `SKU-42`, 139.75 mm, +0.25 mm per panel and enough findings for two pages. Assert values and finding IDs survive pagination.
- [x] Run `cargo test --locked --release --test report` and confirm the missing report path fails.
- [x] Generate the specification from the same snapshot: identity, quantity if supplied, construction/source, measurement basis, finished and blank dimensions, stock/caliper, grain, finish, print side, glue, crease correction, margins, coverage, file legend and outstanding decisions. Mark unknown fields as unconfirmed.
- [x] Generate the findings report from M1.2, with counts, locations, actions, exclusions and a manual checklist for copy, barcode scanning, colour and physical fit. Carry revision and page numbers onto every page.
- [x] Repeat the tests and commit the report change.
- [ ] Have an Arabic reader verify joining, direction, punctuation, numerals, clipping and fallback in the rendered PDF.

### M1.5. Save one complete package

**Files:** `src/handoff.rs`, `src/main.rs`, `src/i18n.rs`, `tests/handoff.rs`, `docs/tutorials/`. Review existing PDF and ZIP capabilities and licences before selecting any new library.

- [x] Test both file lists, including excluded sources, hidden variants, unsafe job names, a corrupted copy, existing destination, cancelled export and simulated write failure. Verify the previous file's bytes remain unchanged.
- [x] Run `cargo test --locked --release --test handoff`; confirm the new archive cases fail.
- [x] Assemble planned entries, adding the manifest and checksums only for printer review. Reject missing, extra, duplicate or unsafe paths before writing.
- [x] Implement `write_pack(destination: &Path, entries: &[(String, Vec<u8>)], cancelled: &AtomicBool) -> Result<(), String>`. Stage beside the destination. Reopen the ZIP and compare paths and contents against the confirmed entries. Check cancellation between files and before publishing without replacement. Discard only this export's staging data.
- [x] Add **Export review pack** with audience, job details, language, file preview, finding links, progress, cancel and open-folder actions. A cancelled job must not show success. Do not change the saved project or recovery state.
- [x] Repeat the archive suite. Extract the generated printer pack, open every file, verify PNG/PDF/SVG/DXF structure and checksums, and document both workflows in English and Arabic. Commit the pack and its instructions.
- [ ] Extract on a clean Windows account, open every file, and compare the displayed findings with the report.

## Workflow

| Stage and owner | Work | Evidence passed to the next person |
| --- | --- | --- |
| Brief - brand owner | Identify SKU, revision, quantity, market, copy owner and required finishes | Job brief with unknowns explicitly marked |
| Structure - die maker | Choose a native family or inspect supplied paths; confirm scale, board, grain, glue and fold directions | Dimensioned reference and named geometry source |
| Design - graphic designer | Place artwork, align across folds, edit copy and inspect each exterior face | Selected variant, flat layout and annotated exceptions |
| Review - client | Compare hero, back, lid, base and folding views; check copy, orientation and product identity | Comments or visual sign-off tied to a revision |
| Preflight - prepress operator | Review effective resolution, trim, bleed, safe content, assets and untested conditions | Findings with measurements, location and proposed action |
| Handoff - printer | Check specifications, layer roles, stock, sheet constraints and reference scale | Request for clarification or accepted production requirements |
| Trial - printer and die maker | Print at actual size, measure, cut, crease and fold real stock | Measured deviations and approved corrections for this job |

Run preflight during editing and again on the export snapshot. Any revision after approval needs a new review. Client approval of appearance does not authorize cutting or printing.

### Starting point

| Available on main | Gap to close |
| --- | --- |
| Straight tuck, sleeve and open top; printer settings and technical SVG, DXF and tiled PDF | No verified match between an arbitrary supplier die and native tooling |
| Six exterior views, separate faces, front/right wrap, side band and six-face net | A rectangular net excludes dust, glue and shaped closure artwork |
| PNG/JPEG placement, direct transforms, variants, editable template copy, palette and badge | No independent general object stack; decorative backgrounds remain flat |
| PDF, SVG, text DXF and limited PDF-compatible AI references; guided reverse-tuck baking | Simple first-page paths and approximate closures, not arbitrary fold reconstruction |
| Effective resolution and rectangular edge checks | Cannot infer safe text, transparent bleed, ink coverage or barcode readability from bounds |
| Arabic shaping, mirrored UI, material previews and folding strip | Native typography review, colour proofing and physical trials still needed |
| Windows installer and portable ZIP; three-platform CI | Unsigned Windows setup; Linux/macOS CI does not establish interactive support |

## Later milestones

Each milestone needs a focused implementation plan before code changes. The exit checks below determine whether to proceed, revise or defer.

### M2. Interactive preflight

- [ ] Add a persistent issue panel with face selection, measured vs required values and a recheck after edits. Keep report and UI rule IDs identical.
- [ ] Add supplier-specific resolution, safe distance, minimum type and line rules with source, units and profile revision. Check live objects only where their geometry is known.
- [ ] Separate transparent-pixel coverage from image bounds. Flag unsupported rotated or masked content as unverified rather than safe.
- [ ] **Exit:** A designer fixes one known low-resolution asset and one bleed fault from the panel. Only those findings disappear; a deliberately unsafe logo remains flagged.

### M3. Supplier diecut to guided fold

- [ ] Preserve original paths and units. Inspect scale, layer names, stroke colours, duplicate segments, open contours, ignored PDF objects and unsupported entities.
- [ ] Assign cut, crease, perforation, glue, no-print and ignore roles. Let the operator select panels, choose the reference face and correct mountain/valley direction and closure order.
- [ ] Start with four-body-panel reverse tuck, both glue orientations. Build a hinge tree, check disconnected panels and distinguish uncertain joins from confirmed folds. Keep complex geometry in reference mode.
- [ ] Save corrections separately from the original. Assess CF2 against actual supplier samples and documented rights before implementing it.
- [ ] **Exit:** Compare a permitted real diecut with a synthetic asymmetric fixture. Check scale and panel order, deliberately reverse a hinge, confirm a warning and reopen the corrected assignment.

### M4. Designer editing and asset control

- [ ] Build on editable template recipes. Add physical text frames, logo/image objects, rectangles and circles, then snapping to folds, trim, centres and safe areas. Include numeric transforms, duplicate, lock, hide, reorder, group and undo.
- [ ] Support Arabic/Latin direction, font availability, tracking, line height, overflow and fallback warnings. Do not reinterpret lettering in placed images.
- [ ] Compare embedded vs linked assets, relink without losing transforms, deduplicate identical images and preserve offline portability. Review a migration proposal before changing project storage.
- [ ] **Exit:** Replace the logo and bilingual copy on a second flavour, undo a drag in one step and reopen offline without moving the camera, folds or unrelated layers.

### M5. Materials and finishing

- [ ] Separate interior and exterior printing. Preview unprinted kraft, white underprint, board edges, flute direction and clear window patches.
- [ ] Add named masks for gloss, soft-touch, foil, spot UV and emboss/deboss. Distinguish visual effects from printable separations in every export.
- [ ] **Exit:** Compare identical scenes with each mask toggled. A finish must not change the cut path, base artwork or stated production capabilities.

### M6. Structural library

- [ ] Validate straight tuck, sleeve and open top physically. Prioritize native reverse tuck next, then rank tray/lid, mailer, crash-lock and display cartons with suppliers.
- [ ] Require a licensed example, parameter limits, grain guidance, blank dimensions, flat/fold tests and recorded physical trial for each validated family.
- [ ] Defer curved pillow boxes, cylindrical labels and deformable pouches until separate surface models are justified.
- [ ] **Exit:** Produce three measured sizes per proposed family. Report closure, flap interference and deviation against the supplier's stated tolerance.

### M7. Revisions and approval

- [ ] Keep local revision snapshots and face-specific comments. Compare copy, artwork, dimensions, board and finish separately.
- [ ] Track draft, client review, visual approval and printer submission. Record revision, reviewer, date and scope; revised copies start unapproved.
- [ ] **Exit:** Change only a barcode or crease setting after sign-off. The change appears in the comparison, and the previous proof remains recoverable and unchanged.

### M8. Distribution

- [ ] Verify upgrade, repair and uninstall on Windows with existing projects and recovery files. Distinguish portable copies from installed copies. Test update refusal and interrupted downloads.
- [ ] Evaluate signing when a certificate is available. Exercise display scaling, drag/drop, fonts, dialogs and offline reopen on Linux and macOS before publishing packages.
- [ ] **Exit:** Record platform, version, installation path and results. A compiled binary alone is not a supported desktop package.

### M9. Colour and prepress validation

- [ ] Inventory source colour spaces and missing profiles. Agree output intent, conversion policy and ink limits with a printer before adding ICC transforms.
- [ ] Inspect named spots, white ink, overprint, knockout, rich black, reversed text, transparency and total ink in independent prepress software. Never estimate actual separations from a shaded RGB preview.
- [ ] **Exit:** Retain independent validation results and printer feedback for each supported configuration. Claim a particular PDF/X standard only for conforming, tested output.

### M10. Sheet planning

- [ ] Enter usable stock size, gripper and side margins, gutters, grain restrictions, permitted rotation and quantity. Start with a rectangular grid, not arbitrary nesting.
- [ ] Report blanks per sheet, required sheets and unused rectangular area separately from actual contour waste. State exclusions such as make-ready spoilage and interlocking layouts.
- [ ] **Exit:** Compare a hand-counted layout, an exact fit, a grain-restricted case and an oversize blank. An impossible fit must not produce a quote.

## Validation and release decisions

### Pilot jobs

| Job | What to verify |
| --- | --- |
| Native 100 x 60 x 160 mm carton | Visual six-face layout is 320 x 280 mm. The production blank is measured independently, including tabs and allowances. |
| Two flavours with Arabic and Latin copy | Correct SKU on every page, no other flavour in the archive, consistent camera and legible type |
| Sleeve and open top | No ghost panels, false lid warnings or unnecessary blank rows |
| Private reverse-tuck PDF and `volcan.jpeg` | Compare panel widths before and after guided warp, disclose approximate closures and exclude unrelated native tooling. Keep private originals outside Git and CI. |
| Incomplete job | Omitted printer settings and unverified artwork remain visible in the report; existing output survives cancellation |

### Independent output checks

| Output | Evidence to record |
| --- | --- |
| PNG | Compare transparent and opaque exports on light and dark backgrounds. Check the seam, back and base for mirrored text, clipping, halos or editor handles. |
| SVG and DXF | Open in independent vector and CAD readers. Measure 100 mm within 0.05 mm digitally; inspect scale, orientation, curves, separate cut/crease roles and duplicate edges. |
| PDF | Confirm 25.4 mm equals 72 points. Check tiled pages for missing edges and overlaps. Print the calibration ruler at actual size, not fit-to-page. |
| STL (outside M1) | Check manifold edges, normals and slicer units. A 100 x 60 x 160 mm sizing block occupies 960,000 cubic mm; it is not a folding carton. |

### Evidence and decisions

1. Ask a designer to produce two variants without coaching. Record time, alignment corrections, unclear controls and which proof they would send.
2. Ask a client to identify the SKU, revision and back-panel copy. Ask a printer which dimensions, layer conventions, file formats and profile fields are missing before quoting.
3. Print at 100%, measure the ruler and critical panels, then cut, crease and fold representative stock. Record intended vs measured values, grain, caliper, errors, operator and date. Keep proposed corrections separate from confirmed printer settings.
4. Compare clarification requests, missed defects and rework against the previous workflow. Record observed results, not invented targets. Treat data loss, unit changes and mixed revisions as blockers.

For implementation changes run `cargo test --locked --release` and `cargo clippy --locked --release --all-targets -- -D warnings`. Keep Windows, Ubuntu and macOS CI green; retain Windows installer and portable verification. Test older projects and recovery before any migration.

**Decision after M1:** Review a real extracted pack with a designer and printer. Choose M2 first if file rejection dominates, M3 if supplier geometry is the obstacle, or M4 if copy and placement cause most rework. Defer cloud collaboration and general illustration tools. Release preparation requires separate explicit approval.

**History:** The [original build plan](https://github.com/NibrasAz7/mockupcraft/blob/92ca7925f45b7020cb2e05490758dd176e303d01/PLAN.md) preserves the first delivery sequence, architecture decisions and proposed performance benchmarks. For the offline copy, run `git show 92ca792:PLAN.md`.
