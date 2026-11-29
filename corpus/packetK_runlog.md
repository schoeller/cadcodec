# D017 PACKET K — the next three untested-eligible-pool corpus files × full L1/L2/L3 — runlog

- Worker: D010 packet-K worker. Binding: /tmp/opencode/worker_brief.md (bridge flock/
  attrib/close discipline, native-census-first, stop-on-instability) + dispatch.
- Protocol model: packetJ/packetI — per file: L1 (analyze → census-gate vs
  eligibility.json → build → verify/ownership-guard → compare_verify exact-f64) ·
  L2 (attrib -r the BUILT file + attrib-verify → readOnly app open via ct_seq3
  FileSession under /tmp/opencode/bridge.lock, driver run BARE → NATIVE census
  list_entities_by_type dxfType=* space=* NO reflected filtering → audit_drawing →
  close discardChanges:true) · L3 (oracle-vs-built app census FULL EQUALITY).
- Lineage: worktree /tmp/opencode/wt_c (slot), branch `parity/packetK` from
  **origin/parity/tin-harvest-fix @ d011af16** (freshest lineage — verified tonight:
  no newer origin tip). NO src/ changes planned — data-only packet; harness_c [patch]
  → /tmp/opencode/wt_c verified. L1 through examples/corpus_roundtrip.rs (packetE/F/
  H/I/J precedent — harness main.rs untouched).
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0 on every
  cargo line. Bridge: port 7900 ONLY; driver takes /tmp/opencode/bridge.lock ITSELF
  (run BARE); attrib -r + attrib-verify before EVERY built-file open; oracle + built
  open readOnly:true; get_civil_context before/after every leg; every close
  discardChanges:true; d008 log /tmp/opencode/writere2/d008_log_packetK.jsonl.
  Built files staged to C:\Temp\corpus_built\packetK\. Stop-on-instability per brief.
- Tested set excluded (42): the 33 pre-H tested files (pilot/d010/fix-waves + packets
  C/D/E/F/night) + H (Surface-8, Survey-4A, Profile-1) + I (Quantities-6, Labels-2b,
  Grading-6) + J (Surface-6, Labels-Alignments, Align-6A). Recomputed tonight over
  eligibility.json @ bd2492d5: 29 untested-ELIGIBLE files remain, and every one is a
  census twin/variant of a tested file (Align-6B/6D ≡ 6C; 7C ≡ 7B; Grading-2 ≡ 1;
  Points-4b..4e ≡ 2/4a; Surface-1B ≡ 1A, 4B/4C/4D/5A/5B/5C/7 ≡ 4A; empty-census
  Points-1/1a, PM-2, Survey-4B/4C ≡ Survey-1; Outer Boundary = 1 polyline; Labels-1a =
  single-insert state covered by Labels-2a/Surface-8/Quantities-6; parcel twins 1B..2B
  volume-variants of tested Parcel-2C/1A). Family-NAME coverage stays exhausted in the
  eligible pool → the packet-I precedent applies: cover the ZERO-CARRIER families that
  live in DEFERRED carriers, plus the one eligible writer-path state that is genuinely
  new.

## THE PICK — recorded BEFORE building (rationale-first)

Zero-carrier recompute tonight: 60 families still have zero tested carriers, and they
cluster HARD in one deferred super-family nobody has ever roundtripped: the
SAMPLE-LINE/SECTION stack (AECC_SAMPLE_LINE, AECC_SECTION, AECC_SECTION_CORRIDOR,
AeccDbSampleLineGroup, AeccDbSampleLineLabeling, AeccDbGraphCrossSection,
AeccDbSectionDataBandLabeling, AECC_SECTION_GRADEBREAK_LABEL_GROUP,
AECC_SECTION_VIEW_DEPTH_LABEL, AECC_SHEET, AECC_QUANTITY_TAKEOFF_MATERIAL_SECTION) plus
the VAlignment curve-labeling pair (AeccDbVAlignmentCrestCurveLabeling/
SagCurveLabeling — in 12 deferred files, zero tested). The pilot bin's analyze/build
ALREADY WIRE the implementable core of that stack (sample_line_group / sample_line /
section / section_view / section_data_band families — examples/corpus_roundtrip.rs
1431–1550, 2208–2246; writers add_sample_line_group/add_sample_line/add_sections/
add_section_view/add_section_data_band_label_group all live at d011af16), so this
coverage is implementable WITHOUT new wiring — no src/example edits needed.

1. **Sections-Project-Objects.dwg** (DEFERRED, 202 ents) — FIRST roundtrip of the
   sample-line/section stack, at its SMALLEST corpus carrier: {AECC_SAMPLE_LINE 19,
   AECC_SECTION 38, AECC_SECTION_CORRIDOR 19, AeccDbSampleLineGroup 2,
   AeccDbSampleLineLabeling 2, AeccDbGraphCrossSection 19,
   AeccDbSectionDataBandLabeling 19, VAlignment crest/sag 4+4} + AecDbMvBlockRef 21
   (mv-block refs at real count — never roundtripped; rx_fallback carries the census
   key) + BlockReference 13, Circle 16, 3dPolyline 3, Alignment 3, GraphProfile 2,
   Tin 2, Assembly/Corridor/Subassembly (PKT-chained, recorded). Smallest volume of
   the stack (vs 489–955 elsewhere) = fastest legs, maximum signal per entity.
2. **Sections-Data-Band.dwg** (DEFERRED, 665 ents) — the section stack AT VOLUME
   (SAMPLE_LINE 91, SECTION 273, SECTION_CORRIDOR 91, GraphCrossSection 53,
   SectionDataBandLabeling 53) + THREE zero-carrier families SPO lacks:
   AECC_SECTION_GRADEBREAK_LABEL_GROUP 53, AECC_SECTION_VIEW_DEPTH_LABEL 3,
   AECC_SHEET 14 (census-side coverage; writer-state recorded as gaps if the bin
   doesn't wire them). First at-volume exercise of the wired section writer — the
   L3 equality gate at 665 entities is a new stress state. Dominates its twins:
   Sections-Grade-Label (same stack, no DEPTH_LABEL), Plan Production-Section
   Sheets-Create (same stack + OFFSET_ELEVATION_LABEL − DEPTH_LABEL, 674),
   Earthworks-1/2 (same stack ± material sections, 648/739).
3. **Parcel-1B.dwg** (ELIGIBLE, 16 ents) — the eligible pool's one genuine
   writer-path state: pure parcel-site composition {AECC_PARCEL_SEGMENT 13,
   AeccDbFace 3} with NO alignment/labels/tin/graphic dressing. Per packet G's shape
   taxonomy, parcel_segment present AND >1 parcel item → the composed MULTI-parcel
   MEET path (add_parcel_meeting) — exercised ONLY by Assembly-1a (56 rings) where
   E-2 overshoots (224 vs 57). Parcel-1B is the FIRST parcel_segment>1 manifest
   besides Assembly-1a (Align-2/3/4 are single-parcel; Parcel-2C's manifest carries
   no parcel_segment) and the SMALLEST meet-form carrier: it measures the E-2 delta
   shape at 1/4 volume on the post-#725 writer. Any parcel diffs will be
   E-2-attributed (packet G's recorded finding — NOT re-flagged); with zero other
   families the non-parcel signal is maximally clean. Packet G is complete (E-2
   open, gapped) — its avoidance of the parcel twins no longer applies.

Avoided: Mass Haul-1/2 (their UNIQUE families — MASSHAULLINE, MASS_HAUL_VIEW,
MATERIAL_SECTION 132, VALignment HAGEOMPOINT/minor/station label groups,
HorizontalGeometryBandLabeling — have NO pilot-bin writers, so they would be
census-only gaps; the rest of their census is the section stack covered by picks
1+2 at smaller/equal volume; a 955-ent pure-census roundtrip is weak signal per
bridge-second), Assembly-1b/1c (E-2 ground at 157 segments — G's verdict already
records the meet-form topology gap; volume re-measure, no new shape),
Assembly-2a/2b (zero-carrier VALignment/HorizontalGeometry label fams are
census-only; subassembly PKT-chained, recorded), Part Builder-1b/2 (AECCU_COL_* —
no decoder/writer for any, recorded unimplementable), Intro-2 (2798 ents, all
families covered), and the eligible twins/empty-census files above (twin-avoidance;
Survey-4B/4C left to H's recorded twin-spare ground).

Total: 2 deferred carriers opening the never-roundtripped sample-line/section stack
(11+ zero-carrier families at two volumes) + 1 eligible writer-path state (the
meet-form parcel carrier at minimal volume).

## Checkpoints

- [start] 2026-11-29: fetched origin parity/tin-harvest-fix (d011af16, unchanged at
  fetch); branch parity/packetK created on wt_c (was parked on parity/packetI, clean);
  disk 65 GB free (>15 floor); packetK dirs made (/tmp/opencode/packetK, packetK_work,
  C:\Temp\corpus_built\packetK). Oracle copies + md5 below. Staleness: eligibility.json
  @ bd2492d5 — lineage deltas since are the grading_3a harvest (#698) only, touching
  none of the picks; the L1 analyze arm at d011af16 is the fresh per-file truth and the
  census gate records any drift vs the table.
- [build] example corpus_roundtrip (release, serde,import) OK 5m49s (6 pre-existing
  example warnings; first attempt with the flags on harness_c failed — the example
  builds from the WORKTREE as packetF recorded: `cargo build --release --example
  corpus_roundtrip --features serde,import` in wt_c).
- Oracle copies in packetK_work/, ALL md5-MATCH the tutorials folder byte-for-byte:
  Sections-Project-Objects bbca51ac…, Sections-Data-Band 38eb1560…, Parcel-1B 12b1bc0e….

## L1 — per-file results (bin: d011af16, no wiring changes)

- **[L1 Sections-Project-Objects]** analyze: 15 families + 9 gaps; census gate
  **22/22 EXACT vs eligibility (ZERO drift)** — incl. the never-roundtripped
  AECC_SAMPLE_LINE 19, AECC_SECTION 38, AECC_SECTION_CORRIDOR 19,
  AeccDbSampleLineGroup 2, AeccDbSampleLineLabeling 2, AeccDbGraphCrossSection 19,
  AeccDbSectionDataBandLabeling 19, VAlignment crest/sag 4+4, AecDbMvBlockRef 21.
  The manifest CARRIES the wired stack core: sample_line_group 2, sample_line 19,
  section 38 (+ polyline3d 3, circle 16, line 2, block_record 61, insert 13,
  assembly 1, corridor 1, tin 2, site 1, alignment 3, profile 4, profile_view 2).
  Gaps (9, recorded): tin triangulation ×2 (#11 family), sample_line swath ×19,
  AeccDbSectionCorridor 19 (needs the corridor), AeccDbGraphCrossSection 19 (writer
  exists; section_view_frame() decodes None on THESE records → no section_view
  family), assembly 1 + subassembly 7 (PKT-chained), corridor 1 (decode-only),
  VAlignment crest 4 + sag 4 (no standalone writer in the pilot bin).
  build: **1 NOTE** — `sample line SL19: the station is off the alignment` → 18/19
  lines built (312311 bytes). verify/ownership: leaked 0/0, inserts 13/13.
  compare_verify: **polyline3d 3/3 + circle 16/16 + line 2/2 + block_record 61/61 +
  insert 13/13 + site 1/1 + profile 4/4 + profile_view 2/2 + sample_line_group 2/2
  ALL BIT-EXACT — sample_line_group is a FIRST-EVER carried family and lands
  bit-exact**; assembly 0 RAW (1 derived: origin None — the recorded packet-I note);
  tin 0 RAW (derived 1388≠1444, 3423≠3440 — #11); alignment 2 RAW last-ulp vertex
  pairs (the pre-existing Profile-1-recorded drift family); corridor DECODE-ONLY
  (recorded); sample_line 18≠19 + section 18≠38 — exactly the SL19 refusal cascade
  (NEW: gap K-1, below). Built census {SAMPLE_LINE 18, SECTION 18, + 11 exact
  classes}.
- **[L1 Sections-Data-Band]** analyze: 12 families + 8 gaps; census gate **21/21
  EXACT (ZERO drift)**. The manifest carries the stack AT VOLUME: sample_line 91,
  section 273, sample_line_group 1 — AND **section_view 53 with DECODED FRAMES +
  full band data** (unlike SPO's record form — two GraphCrossSection storage
  variants now characterized). build: **1 NOTE** — `sample line SL91: the station
  is off the alignment` (the SAME shape as SPO's SL19: in both files the LAST
  sample line of the group refuses on the rebuilt alignment) → 90/91 lines
  (434866 bytes). verify/ownership: 0/0. compare_verify: **block_record 32/32 +
  site 1/1 + profile 4/4 + profile_view 2/2 + sample_line_group 1/1 BIT-EXACT**;
  alignment 1 RAW last-ulp pair (same family); tin 0 RAW (3 surfaces, derived —
  #11); assembly 0 RAW/1 derived (recorded); corridor DECODE-ONLY (recorded);
  sample_line 90≠91 + section 90≠273 — the SL91 cascade PLUS a wiring coverage
  gap (K-2: the build writes sections for the FIRST surface only — oracle carries
  one section per line × surface: SPO 19×2=38, SDB 91×3=273); **section_view
  MISSING in built (K-3: the manifest's view items decode group:"" — the group
  NAME is not read — so the builder's group-match silently skips all 53 views;
  the bands data IS decoded and rides in the manifest)**.
- **[L1 Parcel-1B]** analyze: 4 families, **ZERO gaps**; census gate **2/2 EXACT**.
  Manifest {block_record 33, site 1, parcel 2, parcel_segment 13} — the meet-form
  composed shape (parcel_segment present AND >1 parcel item → add_parcel_meeting).
  build: **1 NOTE** — `parcel: the line crosses or touches a member it may not
  meet` — the meet machinery REFUSES one of the 2 parcels (47410 bytes). NOT the
  Assembly-1a overshoot shape (no cell-splitting, 224-style): at 13-segment volume
  a crossing pair is REFUSED instead. E-2-family observed at a new carrier+shape —
  recorded, NOT re-flagged (the no-re-flag rule). verify/ownership: 0/0.
  compare_verify: **block_record 33/33 + site 1/1 + parcel_segment 13/13 ALL
  BIT-EXACT — the parcel-segment carry (E-1/#728 lineage) is clean at 13-item
  volume**; parcel 1≠2 (the refused meet — see above). Built census
  {AECC_PARCEL_SEGMENT 13, AeccDbFace 2}.


## L2/L3 — bridge legs (driver /tmp/opencode/ct/packetK_verify.py, BARE, flock self-held)

All three legs 00:23 UTC, serialized on the flock, ~14 s wall each: 6 opens ALL NO
dialog (oracle + built readOnly:true), 6 closes discardChanges:true ALL
discardedChanges:false, 18/18 d008 ok, audits **0 null-or-erased BOTH sides on ALL
THREE files** (SPO built 85 vs oracle 202; SDB 197 vs 665; Parcel-1B 15 vs 16).
ctx invariant HELD on the SDB + Parcel-1B legs; the SPO leg's ctx0 caught a
concurrent-worker interleave (another worker's drawing active at capture — no
Drawing1 write anywhere, zero dialogs, zero wedges).

- **[L2/L3 Sections-Project-Objects]** FULL-EQUALITY NO — diffs EXACTLY the
  L1-predicted gap set: {SECTION 38→18, SAMPLE_LINE 19→18} (K-1 SL19 cascade),
  {GRAPH_SECTION_VIEW 19→0, SECTIONDATABAND_LABELGROUP 19→0} (the SPO frame-None
  view form — recorded analyze gap), {SECTION_CORRIDOR 19→0, SUBASSEMBLY 7→0,
  VAlignment crest/sag 8→0, SAMPLELINE_LABELING 2→0, CORRIDOR 1→0} (all recorded).
  **ALL 13 BUILT CLASSES ==** — incl. the FIRST-EVER sample_line_group 2==2
  app-exact, insert 13==13, tin 2==2. VERDICT: PASS at L3 on every carried class;
  the stack opens CLEAN.
- **[L2/L3 Sections-Data-Band]** FULL-EQUALITY NO — diffs EXACTLY the L1-predicted
  set: {SECTION 273→90, SAMPLE_LINE 91→90} (K-1 + K-2), {GRAPH_SECTION_VIEW 53→0,
  SECTIONDATABAND_LABELGROUP 53→0} (K-3), {GRADEBREAK 53→0, DEPTH_LABEL 3→0,
  SHEET 14→0} (zero-carrier census families, no bin writers — the pick's recorded
  census-side coverage), {SAMPLELINE_LABELING 1→0, CORRIDOR 1→0, SUBASSEMBLY 7→0,
  VAlignment 8→0} (recorded). **ALL 10 BUILT CLASSES ==** — note ProfileDataBand
  label groups 2==2 through the profile-view band wiring. VERDICT: PASS at L3 on
  every carried class; the at-volume stack opens CLEAN (audit 197/0).
- **[L2/L3 Parcel-1B]** FULL-EQUALITY NO — diffs EXACTLY {AECC_PARCEL: 3 vs 2};
  **AECC_PARCEL_SEGMENT 13==13**. The refused meet parcel is the ONLY diff: at a
  13-segment carrier the meet machinery REFUSES (3−1=2) rather than cell-splitting
  (Assembly-1a's 57→224) — new carrier+shape data for the E-2 record, attributed
  NOT re-flagged. VERDICT: PASS at L3 on the parcel-segment + site state.

## SUITE + SHIP

- [SUITE] cargo test (sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0) on
  parity/packetK post-legs: **3452 passed / 0 failed, exit 0**
  (/tmp/opencode/packetK_work/suite_packetK_full.log) — identical to the packetI/J
  baseline. Data-only commit: 3 manifests + gap_closure_packetK.json + this runlog.
- Verdict summary:
  | file | L1 | L2 | L3 | verdict |
  |---|---|---|---|---|
  | Sections-Project-Objects | gate 22/22 EXACT; 9 families BIT-EXACT incl. FIRST-EVER sample_line_group 2/2; 1 NOTE (SL19 refusal, K-1) | audit 85/0 | 13 built classes ==; diffs == the recorded + K-1 set | PASS at L3 on every carried class |
  | Sections-Data-Band | gate 21/21 EXACT; stack at volume carried; 1 NOTE (SL91, K-1) + K-2/K-3 localized | audit 197/0 | 10 built classes ==; diffs == K-1/K-2/K-3 + census-only + recorded | PASS at L3 on every carried class |
  | Parcel-1B | gate 2/2 EXACT; parcel_segment 13/13 BIT-EXACT; 1 NOTE (meet refusal — E-2 family, refusal shape) | audit 15/0 | diffs == {AECC_PARCEL 3→2} only; SEGMENT 13==13 | PASS at L3 on the carried state; E-2 carrier+shape data recorded |
- [SHIP] pushed origin/parity/packetK (data-only, no src/example changes). Packet K
  COMPLETE.
