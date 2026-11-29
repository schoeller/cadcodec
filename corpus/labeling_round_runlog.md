# Labeling + unwiring round — runlog (D010 worker, slot wt_a, branch `parity/packetfix4`)

- Binding: /tmp/opencode/worker_brief.md + dispatch. CODEC/BUILDER-SIDE ONLY
  (no bridge — app legs ride a later pending-host round).
- Base: origin/parity/packetfix2 @ bc6944c2 (H-1 text wiring; fetched fresh,
  branch reset -B). Pre-ship fetch: upstream/main @ d7c71f50 — already an
  ancestor of HEAD, nothing to rebase. Artifacts: /tmp/opencode/labeling_round/.
- Oracles (md5-verified vs the C3D tutorials Drawings folder, 2027 install —
  the D013 corpus):
  - Quantities-6.dwg acd7e06cc6f121ba7dff5f89acf62964
  - Grading-6.dwg   1741bb9479726edc8afb519c6f0cebc7
  - Survey-5B.dwg   39af64b1e2570085a7bfc578d05d69f3
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0 on
  every cargo line. Disk: 56–59 GB free throughout (floor 15 GB never hit).

## 1. I-4 — hatch/table wired (Quantities-6: Hatch 43 + Table 1)

- EXISTED in-crate (verified before writing any line): `write_hatch`
  (dwg_stream_writers/object_writer/entities.rs:1964, wired :195) and
  `write_table` (:3996, wired :219); both entities carry full serde derives
  (the gap was example-bin wiring only, exactly the H-1 shape).
- MISSING example-side: the analyze arm's native loop dropped Hatch/Table into
  `native_gaps` ("no native writer wired into this bin"); build had no arms.
- BUILT (the recorded pattern — block_record member carry #703 applied to
  model space):
  1. analyze: `EntityType::Hatch`/`EntityType::Table` collected; a `"hatch"`
     family carries the FULL typed field set through serde with the shared
     `neutralize_handles` pass; an associative hatch's `boundary_handles` are
     stored as `{"family","ordinal"}` tokens over the native families in
     their build order (null when unresolved — Quantities-6: all 34 refs
     resolve to AcDbPolyline/lwpolyline, 33 of 43 hatches associative). A
     `"table"` family carries the same full-field carry plus a
     table-local handle neutralization (`table_style_handle`,
     `block_record_handle`, cell-level handle keys, `dwg_unknown_handle`;
     `field_handles` → [] — a Vec, not an Option) and resolves the content
     block BY NAME (`block_record_name`, canonical anonymous names) — the
     rebuilt table restores the handle through write_table's own
     block_name lookup against the rebuilt block_record family.
  2. build: native loop records fresh handles per family in build order;
     the hatch arm deserializes the typed struct, restores boundary handles
     from the tokens (Handle::NULL for null tokens — never invented), runs
     the block-member-path `ensure_xdata_apps` rule (Quantities-6's hatches
     carry a 2-record EED set whose second application is not otherwise in
     the drawing — without the APPID the writer dropped the record and 31
     raw diffs showed; with it, bit-exact). The table arm sets
     `block_name` when the named record was carried (else notes + null
     reference). Both go through the generic layer pre-pass (extended to
     `common.layer`).
- VERIFY (subset manifest q6_sub_hatchtable: lwpolyline 322 + block_record
  201 + hatch 43 + table 1):
  - build NOTEs zero; ownership guard leaked 0/0.
  - compare_verify (exact f64 ==): **hatch 43/43 BIT-EXACT, table 1/1
    BIT-EXACT, lwpolyline 322/322 + block_record 201/201 BIT-EXACT,
    exit 0**.
- FULL Quantities-6 build (1568687 B): hatch 43/43 + table 1/1 BIT-EXACT in
  the full-file compare; 19 NOTEs all pre-existing packetI residuals (Main
  Road curve-fit refusal + profile cascade, 14 refused alignment label-group
  record forms, assembly decode-only, I-5 synthesized sphere anon record
  block_record 202 != 201, tin retriangulation derived triangle diffs,
  connector 182). Built census carries AcDbHatch 43 + AcDbTable 1 — the I-4
  L3 deltas (HATCH 43→0, ACAD_TABLE 1→0) are closed codec-side.
- CENSUS GATES:
  - quantities_6 fresh analyze vs the packetI-committed manifest
    (origin/parity/packetI): all 15 shared families BYTE-IDENTICAL; the only
    deltas are +hatch +table (this round) and −polyline2d −solid −leader
    (those carries live on the packetI lineage's example commit b87397bf,
    which is NOT in the packetfix2 base — recorded, not re-flagged); codec/
    doc/object censuses identical.
  - Profile-1 + Survey-4A spot checks: families byte-identical, all three
    censuses identical.
  - Grading-3A: families byte-identical; gaps +AECC_GRADING only (the
    intended first-class recording, below).
  - Survey-3: +AECC_GRADING gap (intended) and the manifest predates the
    block_record-refresh round (no block_record family at all — pre-existing
    lineage drift, NOT this round's change; recorded).
  - Grading-6 + Quantities-6 fresh codec censuses == the recorded APP
    censuses (packetI l2l3 oracle census) class-for-class EXACT.

## 2. M-1 + I-2 — the label families

### Corpus-wide census (the D013 corpus, 161 detect runs)

| family | total | carriers |
|---|---|---|
| AECC_PARCEL_SEGMENT_LABEL | 581 | Assembly-1b 182, Assembly-1c 182, Project Management-1 182, Survey-5B 35 |
| AECC_PARCEL_SEGMENT_TABLE | 11 | Labels-4b/5a/5b/5c/6a 2 each, Survey-5B 1 |
| AECC_GENERAL_SEGMENT_LABEL | 80 | Survey-4D 36, Survey-5B 38, Grading-6/7/8 2 each |
| AECC_GRADING | 87 | 11 files (Survey-2B 20, Survey-3 21, Survey-5A 21, Survey-4D 5, Survey-5B 5, Grading-3A 4, Grading-7 3, Grading-8 3, Grading-4 2, Grading-5 2, Grading-6 1) |
| AECC_FEATURE_LINE | 30 | 8 files (Grading-3A 14, Grading-8 4, Grading-3 3, Grading-7 3, Grading-4 2, Grading-5 2, Grading-6 1, Assembly-3a 1) |

- **CORRECTION to packet M's M-1 record** ("Survey-5B — only carrier in the
  corpus" of the label/table pair): the census shows AECC_PARCEL_SEGMENT_LABEL
  also rides Assembly-1b, Assembly-1c and Project Management-1 at 182 each,
  and AECC_PARCEL_SEGMENT_TABLE rides five Labels-* files at 2 each.
  Survey-5B remains the only carrier of BOTH in one file and stays the
  smallest/carried-state witness; the packet-M "only carrier" wording was
  wrong as stated.
- Other label-class families found in the sweep (recorded for the coverage
  math): AECC_ALIGNMENT_TANGENT_LABEL 71/14 files, ALIGNMENT_CURVE_LABEL 32/8,
  SECTION_GRADEBREAK_LABEL_GROUP 265/5, VALIGNMENT_HAGEOMPOINT 43/13,
  VALIGNMENT_STATION 12/12, VALIGNMENT_MINOR_STATION 5/5, STRUCTURE_LABEL
  24/2, PIPE_LABEL 22/2, OFFSET_ELEVATION_LABEL 12/1, MATCHLINE_LABEL_GROUP
  2/1, SPANNING_PIPE_LABEL 2/2, PIPE_PROFILE_LABEL 4/2,
  INTERSECTION_LOCATION_LABEL 1/1, SECTION_VIEW_DEPTH_LABEL 3/1,
  VIEWFRAME_LABEL_GROUP 1/1, AUTO_FEATURE_LINE 2/2.

### Wiring (only families with EXISTING crate writers)

- **AECC_FEATURE_LINE — WIRED (writer exists: `add_feature_line_vertices`,
  site.rs:1136; reader #666).** The family drops its blanket
  decode-only flag: analyze now records per item site (via the feature
  line's container → the site record's refs[5] map, the parcel-segment
  mechanism), layer, and a per-item `"refused"` flag; build rebuilds named
  lines through the writer onto their site (the join re-derives the
  container topology). The family keeps `"write": false` only when NO item
  is writable.
  - VERIFY Grading-3A full build (14 lines): the 2 NAMED lines ("ABC 1",
    "ABC 2") carried **BIT-EXACT — name/site/layer/vertices all equal**
    through the full writer + join path; the other 12 refused with the
    precise NOTE (below); every other family BIT-EXACT (circle 3, mtext 3,
    block_record 33, site 1; tin count-exact with derived triangle diffs —
    the recorded #11); ownership 0/0. compare: `feature_line: count 2 != 14`
    — the honest residual, exactly the name-grammar set.
  - Grading-6 (1 line): the record's name decodes EMPTY — writer requires a
    non-empty name — so the family correctly stays `write: false` there.
  - **PRECISE WRITER/READER GAP (recorded, NOT implemented — scope
    discipline)**: the feature-line NAME-slot grammar. 12 of Grading-3A's 14
    records and Grading-6's record decode `feature_line_name()` = "" — the
    name sits in a record form the reader's name-slot walk does not cover
    (the #688/#724 label-record class). Until that read lands, the corpus's
    feature lines are 3/30 wireable (Grading-3A's named pair + none other).
- **AECC_GRADING — NOT wired; precise gap recorded**: the crate's only
  grading writer (`add_grading_minimal`, grading_entity.rs) is
  construction-shaped — it builds from a `GradingSkeleton` the oracle record
  does not carry — so the record's criteria-dependent form is not a
  field-carry. Recorded first-class in analyze's gaps for every carrier.
- **AECC_PARCEL_SEGMENT_LABEL / AECC_PARCEL_SEGMENT_TABLE /
  AECC_GENERAL_SEGMENT_LABEL — NO crate writer; precise gap recorded.** All
  three decode at census only (generic proxy-form read); no manifest family
  can carry them without the #688/#724-lineage label grammar. Recorded
  first-class in the analyze gaps section (the M-1 "harness-scope" upgrade:
  the gaps now carry per-carrier counts, e.g. Survey-5B: PARCEL_SEGMENT_LABEL
  35 + PARCEL_SEGMENT_TABLE 1 + GENERAL_SEGMENT_LABEL 38 + GRADING 5).
  NO new label grammar implemented (scope discipline held).

## 3. Verification summary

- Suite: `cargo test --features serde,import` (sccache, DEBUG=0,
  INCREMENTAL=0): **3548 passed / 0 failed, exit 0** (+14 doc-tests counted
  inside; full log /tmp/opencode/labeling_round/suite_full.log) — identical
  count to the H-1 baseline (example-side changes only).
- Clippy: zero lints on the touched ranges (examples/corpus_roundtrip.rs,
  corpus/compare_verify.py). Pre-existing lib clippy noise untouched,
  including 2 deny-by-default `approx_constant` errors in src
  (create/profile_view.rs:623, object_writer/mod.rs:1795 — upstream lines,
  NOT this round's scope, recorded for a src-side follow-up).
- Example build: green; the example's pre-existing warnings unchanged (none
  on the touched logic; the mirrored `site_by_container` closure reuses the
  existing pattern verbatim).

## SHIP

- Branch `parity/packetfix4` pushed to origin (schoeller/cadcodec). Data/code
  commit: examples/corpus_roundtrip.rs (hatch/table + feature-line wiring +
  first-class label gaps) + corpus/compare_verify.py (FAM2RX + hatch/table)
  + manifests: quantities_6.manifest.json (new, this lineage's form — 18
  families incl. hatch 43/table 1), quantities_6_sub_hatchtable.json (the
  verify-truth subset), grading_3a.json (refresh: feature_line wiring shape),
  grading_6.manifest.json (new, I-2 carrier evidence),
  survey_5b.manifest.json (new, M-1 carrier evidence) + this runlog copy.
- NO src changes → no upstream PR (the two clippy-deny lib lines are
  recorded above as a separate src-side follow-up).
- App legs (L2/L3) for the built files (q6_built_sub.dwg,
  quantities_6.built.dwg, g3a.built.dwg) are PENDING-HOST per dispatch;
  attrib -r before any open (brief rule).

## DISK

- df at ship: 58 GB free (start 56–59 GB; floor 15 GB respected; no prune
  needed — sccache kept the rebuilds at 2–4.5 min).
