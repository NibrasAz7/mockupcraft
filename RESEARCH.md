# MockupCraft | Evidence and reuse assessment

Checked 2026-12-26. Initial workspace empty. Scope: public product descriptions, GitHub metadata, license files, selected source and local manifests. No accounts, uploads, executable downloads, commercial code extraction, builds or export tests. The following describes evidence and proposals, not working integrations.

## Reference products

| Source | What the publisher describes | Implication for MockupCraft |
|---|---|---|
| [DieCutMaker, Italian page](https://diecutmaker.com/it/) | Template selection, mm/inches, flat and folded views, paper size, margins, bleed, actual-size printing. FAQ distinguishes 2D PDF/SVG/DXF/PNG/JPG from printable STL/3MF. Free personal use, no account stated. | Give each template a clear list of outputs. Show flat size separately from assembled size. Do not take personal-use templates as open-source assets. |
| [Pacdora mockups](https://www.pacdora.com/) | Select a product and upload a design for a 3D preview. Categories include cartons, cans, pouches and bottles. | First value is seeing the designer's own artwork on the product. Use local placement, not upload. |
| [Pacdora dieline generator](https://www.pacdora.com/tools/dieline-generator) | Select box, customize dimensions, paper thickness and material, then download AI, PDF or DXF. | Make structural settings explicit but keep them out of the path to a first image. AI export is not requested. |

The [specific Pacdora carton](https://www.pacdora.com/dielines-detail/custom-dimensions-tuck-end-boxes-double-tray-dieline-100010?key=package) returned only its title in the static text pass. No conclusions about live controls, paid limits, internal formulas, renderers or file accuracy. Suggested next observation: on permitted sample exports compare two widths while holding height, depth and stock constant; then change stock alone. Record measured panel positions and fold shifts, not inferred formulas. Do not distribute sample artwork.

Craft Anything 0.7.0 read the [public excerpts](public-observations.txt) collected from published HTML, not a live session. Finding `fnd_1`, evidence `ev_5bffa8807507ec0e2ca9e0a1d873d9cbc70fc1af426866a10f50e7c917d1053f`. REA tool discovery failed twice; no REA result. Crates.io responses did not parse as JSON, so no registry version or compatibility claims.

## GitHub shortlist

GitHub CLI repository queries included `dieline`, `dieline language:Rust`, `papercraft language:Rust` and `mockup generator 3D`. The Rust dieline query returned no matches, not proof none exist. Stars are not a quality test. No upstream projects were run.

| Project and evidence | Best use | Drawback / decision |
|---|---|---|
| [PackBox Studio](https://github.com/sbarrak/packbox/tree/3b1b33e34500e1fe615dbfe2d486e818696c0c78) (MIT, TypeScript) | Closest complete workflow. [Panel model](https://github.com/sbarrak/packbox/blob/3b1b33e34500e1fe615dbfe2d486e818696c0c78/src/geometry/types.ts) shares a tree between flat and folded states. [Fold check](https://github.com/sbarrak/packbox/blob/3b1b33e34500e1fe615dbfe2d486e818696c0c78/scripts/verify-fold.ts) replays hinge math without a GUI. | Best behaviour benchmark, not a Rust fork. Axis-aligned parent edges are too narrow for arbitrary shapes. Add independent physical checks rather than only replaying renderer math. |
| [Open Dieline Language](https://github.com/packative/open-dieline-language/blob/0b9cc8613a25301c7ebdfca795963bba4df81fc3/docs/spec/11-resolved-dieline.md) (Apache-2.0, Python tooling) | Parameter ranges, material binding, fold semantics, resolved JSON and invalid examples. | Strong future interchange candidate. A full parser and solver do not improve the first render. Test a bounded subset later. |
| [Packaging Dieline Generator](https://github.com/NealZhouPanda/packaging-dieline-generator) (MIT, JavaScript) | Offline proofing, board types and real-scale SVG. | Reference for production checks, not a studio. Bundled fonts have separate OFL terms. |
| [Packform](https://github.com/PraiseKeyz/Packform) (MIT, TypeScript) | Describes PDF/AI to textured GLB and inferred folds. Useful later for imported designs. | Inferred folds can be ambiguous. Prefer explicit hinges and user confirmation. Not a Rust runtime. |
| [Papercraft](https://github.com/rodrigorc/papercraft/tree/c804c938646896d500834cdbb8d4423c89900b11) (Rust, GPL-3.0-or-later per manifest) | Adjacent desktop tool: unwrap an existing 3D mesh. | Opposite starting point. Do not incorporate into a permissively distributed combined application without resolving GPL obligations. |

PackBox already advertises offline use. Local storage alone is not a distinguishing feature. Test the more specific benefit: can a designer replace art, keep a consistent campaign shot and send a measured sheet to a vector editor without rebuilding the layout?

## Local reuse map

Paths relative to `C:/Users/utente/Desktop/Projects/`. Read only; no changes to these checkouts. Recheck revisions and file-specific terms before implementation.

| Checkout | Concrete starting point | Trial and rejection criterion |
|---|---|---|
| `playground/craft-libs-rebase` at [a3e0b5a](https://github.com/storytold/craft-libs/tree/a3e0b5a9440d18f19422a9dca13516747b7d3181) | `crates/ui/src/lib.rs` exposes docking, panes, tabs, direction and theme. Also `crates/keymap`, `crates/atomic` and later `crates/prepress`. Workspace MIT OR Apache-2.0. | First choice for generic controls, keyboard actions and safe writes. Use a public pinned revision, not a local path. Check icons/fonts individually. Do not put packaging logic in the shared library. |
| `playground/vectorcraft` at `92129254` | `crates/ui-egui/Cargo.toml:22-41` shows shared UI plus many editor dependencies. `crates/svg/src/lib.rs:357-369,543-571` has import/export reports and bounded import. `crates/cad/src/lib.rs:405` exports DXF. `crates/pdf/src/lib.rs:1-13` describes artboard output. Workspace MIT OR Apache-2.0. | Reuse the interaction pattern, not the whole editor. First exchange an SVG with physical units and named groups, reload only artwork. Compare conversion through its Document type with a small direct writer. Reject adapters losing units, paths or layer roles. |
| `solidcraft` at `7d1176dca` | `crates/viewport/src/lib.rs:1-9` lists camera, rays, projection and CPU rendering. `crates/viewport-gpu` includes offscreen capture. `crates/render` has product lighting and textures. `crates/io` supports STL. | Trial viewport first. Check UVs, alpha, depth, shadow and colour with an original labelled carton. Viewport depends on solidcore-record/tess and solidcraft-color; render adds solidcraft-geom. Avoid pulling in the CAD document/kernel solely to save STL. |

**Reuse trial result, 2026-12-26:** the first implementation uses the planned stock-egui fallback and `craft-atomic`. The pinned public `craft-ui` revision did not compile against stock egui because it expects Craft-fork text-input and right-to-left APIs. This does not remove the RTL requirement; it means language support must either use the compatible Craft fork stack after a clean pinned trial or implement and test direction-aware layout directly.

**Compatibility trap:** VectorCraft and craft-libs patch egui 0.37 to [a specific fork revision](https://github.com/storytold/egui/commit/6d518fc799681571963842f95b55a6b68431b15a). VectorCraft pins different craft-libs commits for UI and keymap. SolidCraft declares egui 0.37 and wgpu 30. Matching version strings do not guarantee identical Rust types. Check lockfile sources and duplicate packages, then run the trial from a clean checkout. Keep renderer inputs independent of editor types. No shared dependency upgrade is assumed.

**License boundary:** SolidCraft `LICENSE-BRAND:10-21,33-43` requires written permission even for linking its UI kit, look or theme outside SolidCraft. Exclude those crates, branded assets and confusingly similar styling. CLI evidence `ev_02e92cc8aecd20b25d8e2dbb01061324adf0088c6bfac8466b5fa29055ce5aef` covers lines 33-46. Check the entire dependency path, not just the root MIT/Apache declaration.

Before redistribution retain applicable MIT notices; for Apache-2.0 include the license, preserve required notices, mark modified files and review the patent grant and termination conditions. Check assets independently. Keep a dependency/asset register with revision, source, license, use and notices. No third-party code or assets selected for redistribution in this draft.
