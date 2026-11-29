# H-1 — wire the AcDbText writer into the corpus builder (packet H gap H-1) — runlog

- Worker: D010 H-1 worker (slot wt_a, branch `parity/packetfix2`). Binding:
  /tmp/opencode/worker_brief.md + dispatch. CODEC/BUILDER-SIDE ONLY (no bridge —
  the packet-H app legs are pending-host separately).
- Base: origin/parity/tin-harvest-fix @ d011af16 (fetched fresh; branch reset -B).
- Artifacts: /tmp/opencode/h1_text/. Oracle Surface-8.dwg copied from the packet-H
  staging (md5 3bb129952c0478abf21e0291a3c2320e — MATCHES the packetH oracle byte
  for byte, and the packetH runlog's recorded prefix).
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0 on
  every cargo line. Disk at start: 68 GB free (> 15 floor).

## What existed vs what was built

- EXISTED (crate src — nothing needed, verified before writing any line):
  the typed AcDbText writer `write_text`
  (src/io/dwg/dwg_stream_writers/object_writer/entities.rs:791, wired at :182
  `EntityType::Text(e) => self.write_text(e)`) and the reader
  (`read_text` / `read_text_entity_data`, dwg_document_builder.rs:4656 decode arm).
  The writer is complete: R2000+ DataFlags presence bits (elevation, alignment
  point, oblique, rotation, width factor, generation/mirror flags, halign/valign),
  TV text, hard-pointer style handle resolved from the text-style table.
- MISSING (the actual H-1 gap, examples/corpus_roundtrip.rs only): the analyze arm
  had no text-family wiring — every model-space AcDbText fell into `native_gaps`
  and surfaced as the recorded gap "AcDbText ×191 no native writer wired into this
  bin"; the build arm had no "text" family — even with a manifest entry, the built
  file dropped them.
- BUILT (example-side wiring, mtext b87397bf-style pattern):
  1. analyze: collect `EntityType::Text` into a `texts` vec (model-space, the same
     ownership filter as the other native families) and harvest a `"text"` family
     with EVERY stored-form field the writer emits: layer, text, position,
     height, rotation, width_factor, oblique_angle, style, halign/valign (the
     writer's own BS 72/73 codes), alignment_point (None for left/baseline — the
     reader's rule), normal, thickness, generation_flags. Full-field harvest on
     purpose: Surface-8's 191 labels are all Center/Middle-aligned WITH alignment
     points — a location/height-only harvest (the bare mtext shape) would have
     silently lost the alignment state.
  2. build: `"text"` arm rebuilds each entity by its stored fields, maps the
     halign/valign codes back through the reader's own tables, and calls the
     existing `ensure_text_style` before `add_entity` (the writer resolves the
     style handle from the table; NULL when absent reads back as Standard). The
     generic layer pre-pass already ensures each item's layer exists in the table.
  3. `"text"` added to the native-family rebuild list.
  No src changes. No PM-file edits.

## Verification (all run by this session at d011af16 + the wiring)

- Example build: green, release/serde/import, 1m35s (sccache). Warnings unchanged:
  the same 6 pre-existing example warnings (none on the touched lines).
- ANALYZE (decode arm) on Surface-8 oracle:
  - census EXACT vs packetH: {AcDbBlockReference 3301, AcDbCircle 1,
    AcDbPolyline 763, **AcDbText 191**, AeccDbSurfaceTin 1}; codec/doc/object
    censuses all IDENTICAL to the committed packetH manifest.
  - text family: 191/191 harvested; style all "Standard", halign 1 (Center),
    valign 2 (Middle), all 191 carry alignment points; layers all
    `_Aerial_C-TOPO-ANNO`.
  - CENSUS GATE: lwpolyline 763, circle 1, block_record 11, insert 3301,
    tin_surface 1 — items BYTE-IDENTICAL to the packetH manifest (per-family
    canonical-JSON compare). The only deltas: +text family, −the AcDbText gap.
    Gaps now: tin triangulation (#11, the recorded known) only.
- TEXT SUBSET BUILD (the full build is the recorded INFEASIBLE one — the
  30.5k-pt tin retriangulation, packetH H-2; subset per the packetH/wiring-round
  verification-table precedent): sub_text.json (text family only) →
  built_sub_text.dwg (31,848 B, build < 1 s) →
  - verify: **ownership leaked_members=0 leaked_into_layout=0**; built census
    {AcDbText 191} exactly.
  - compare_verify (exact f64 ==): **text 191/191 items BIT-EXACT, exit 0**.
- REGRESSION SPOT-CHECKS (the other packet-H carriers, decode arm re-run):
  - Profile-1: manifest BYTE-IDENTICAL to the committed packetH profile_1.json
    (polyline3d 3, lwpolyline 136, block_record 40, tin_surface 1, alignment 1,
    alignment_label_group 3).
  - Survey-4A: manifest BYTE-IDENTICAL to the committed packetH survey_4a.json
    (block_record 35; empty model-space census).
  - No other corpus manifest carries AcDbText (checked all 30) — Surface-8 is the
    only carrier, so no other manifest can drift under this wiring.
- CLIPPY: clean on the touched ranges (the file's 6 pre-existing rustc warnings,
  untouched, are on other lines; no clippy lint points at the new code).
- SUITE: see SHIP below.
- APP legs (L2/L3): OUT OF SCOPE this round per dispatch (pending-host separately).
  The built subset is staged at /tmp/opencode/h1_text/built_sub_text.dwg; any
  app-side worker must attrib -r it before open (brief rule).

## SHIP

- Example-side change per dispatch → commit + push to origin `parity/packetfix2`
  (data/code, NO upstream PR). NO src changes, so no upstream PR either way.
- SUITE: cargo test --features serde,import (sccache, CARGO_PROFILE_TEST_DEBUG=0,
  CARGO_INCREMENTAL=0): **3548 passed / 0 failed, exit 0** (full log
  /tmp/opencode/h1_text/suite_h1.log; packetH's data-only baseline on this arm was
  3452 — the lineage moved, zero failures either way).
- DISK: post-suite prune (cargo clean; sccache makes the rebuild cheap) →
  68 GB free at ship (start 68 GB, suite peak dipped to 57 GB — above the 15 GB
  floor throughout).
- LINEAGE COMMIT: bad3f193 (parity/packetfix2, pushed; origin ref == HEAD verified):
  examples/corpus_roundtrip.rs wiring + corpus/manifests/surface_8.json (refreshed,
  now with the 191-item text family; cross-references the packetH gap log
  corpus/gap_closure_packetH.json H-1, which this commit closes) +
  corpus/manifests/surface_8_sub_text.json (the verify-truth subset) + runlog copy
  corpus/packetfix2_h1_runlog.md.
- App legs (L2/L3) for the built subset remain PENDING-HOST per dispatch — staged
  at /tmp/opencode/h1_text/built_sub_text.dwg (attrib -r before any open).
