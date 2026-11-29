# D010 PACKETFIX — the packet I/K/L implementable-defect wave — runlog

- Worker: D011-slot worker (wt_f). Binding: /tmp/opencode/worker_brief.md.
- Base: origin/parity/tin-harvest-fix @ **d011af16**; branch `parity/packetfix`
  (/tmp/opencode/wt_f). Carriers (oracle copies md5-verified vs the tutorials
  folder): Quantities-6 acd7e06c, Sections-Project-Objects bbca51ac,
  Sections-Data-Band 38eb1560, Survey-4D b2df1402.
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0.

## THE FIVE — root causes (probe-verified BEFORE the fix, harness_f probes)

1. **I-3 (Quantities-6, connector null-pair refs)** — the oracle holds 180
   connectors, ZERO with a null pair; pipes PP33/PP34 (one open end each)
   carry ONE connector each (one per CONNECTED end). `connect_pipe` wrote a
   connector for BOTH ends of every pipe, pair=0 for an open end → built 182
   connectors, 2 with null pair refs → the app audit's single
   nullOrErasedReference. Fix (src create/network.rs): one connector per
   connected end; an open end writes nothing. Built count 180, pairs 180/180.
2. **K-1 (SPO SL19 / SDB SL91)** — NOT last-ulp drift: the station check
   compared against a plain CHORD sum of the alignment pieces. The oracle's
   last sample line stands at the alignment's ARC length: SPO AL0 chord
   1729.048554433 vs arc 1729.048573328, SL18's recorded station =
   1729.048573328 exactly (arc-aware `corridor::alignment_length` formula
   agrees with the application to the printed digit). Diff 1.9e-5 ≫ the
   1e-9 epsilon → refused. Fix (src create/sample_lines.rs): use the
   arc-aware length. Test `the_last_line_stands_at_the_arcs_length`.
3. **K-2 (SPO/SDB sections)** — the build looped `surface_handles[0]` only;
   the oracle carries one section per line×surface (SPO 19×2=38, SDB
   91×3=273). Fix (example): loop every surface.
4. **K-3 (SDB section_view ×53)** — NOT a name-slot form: the group name
   decodes fine ("SLG-1"); the VIEW's references never carry the group
   handle at all — the view names its SAMPLE LINE (refs[3], kind 5) plus the
   line's sections. The example matched view refs against group handles → ""
   → all 53 views silently skipped. Fix (example): resolve the view's group
   THROUGH its line (analyze; symmetric on the built file), join views to
   built lines by the oracle line handle (family-level "lines", never
   compared).
5. **L-1 (Survey-4D)** — the oracle's site[158] is UNNAMED (name "",
   desc "Administrator"); all 8 parcels + 33 lot lines sit on it.
   `add_site` refused empty names; the example keyed sites by name →
   "site missing" ×33 + a synthesized 'SITE' site. Fix: src add_site accepts
   an empty name (the record form holds it; test
   `an_unnamed_site_stands_and_keeps_its_description`); the example resolves
   sites by ordinal key SITE{i} (name stays a second key for manifest
   compatibility) and preserves the description.

## Checkpoints

- [start] 2026-11-29: branch created at d011af16; disk 54G free (>15 floor).
- [probes] harness_f rebuilt against the worktree; oracle probes recorded above.
- [src+example fixes] commit be299045 (network.rs, sample_lines.rs, site.rs,
  rt_infra_networks.rs, corpus_roundtrip.rs).

## L1 — census gate + build + compare (bin be299045)

- Census gate vs eligibility.json: Quantities-6 **23/23**, SPO **22/22**,
  SDB **21/21**, Survey-4D **8/8** — ZERO decode drift (decode untouched).
- Builds: SPO **ZERO NOTEs** (was 1, SL19); SDB **ZERO NOTEs** (was 1,
  SL91); Survey-4D only the recorded E-2 meet-refusal family (5 NOTEs — the
  'site missing' ×33 and 'a site needs a name' notes are gone);
  Quantities-6 only the recorded Main Road/label-group set (the
  pipe/connect notes gone).
- compare_verify (exact f64):
  - SPO: **sample_line 19/19 + section 38/38 BIT-EXACT** (were 18/18-!=);
    9 further families BIT-EXACT; residuals = the recorded set (alignment
    last-ulp RAW ×2, tin derived #11, assembly origin derived, corridor
    decode-only).
  - SDB: **sample_line 91/91 + section 273/273 + section_view 53/53
    BIT-EXACT** (views were MISSING entirely); residuals = the recorded
    set.
  - Survey-4D: **parcel_segment 33/33 + site 159/159 BIT-EXACT** (segments
    were 0; site carried 'SITE' + dropped desc); parcel 3≠8 = the recorded
    E-2 meet-refusal family (unchanged count).
  - Quantities-6: **pipe 46/46 + structure 51/51 + pipe_network 1/1
    BIT-EXACT**, connectors 180; residuals = the recorded set (block_record
    202≠201 = I-5 sphere marker, alignment 6≠7 Main Road refusal, profile
    cascade, label groups refused, tin derived).

## L2/L3 — bridge legs (driver /tmp/opencode/ct/packetfix_verify.py, BARE,
flock self-held; attrib -r verified 'A'-only before every built open)

- 8 opens ALL NO dialog, 8 closes discardChanges:true ALL
  discardedChanges:false, d008 log
  /tmp/opencode/writere2/d008_log_packetfix.jsonl; ctx invariants held.
- SPO: audit 202/0 vs 106/0 — L3 diffs = EXACTLY the recorded gap set
  (SPO frame-None view form, SECTION_CORRIDOR/SUBASSEMBLY/VAlignment/
  SAMPLELINE_LABELING/MVBLOCK_REF); SAMPLE_LINE + SECTION left the diff
  set (K-1 + K-2 app-exact).
- SDB: audit 665/0 vs built 0/0 — L3 diffs = EXACTLY the recorded
  zero-carrier set (GRADEBREAK 53, DEPTH_LABEL 3, SHEET 14,
  SECTION_CORRIDOR 91, VAlignment 8, CORRIDOR, SUBASSEMBLY,
  SAMPLELINE_LABELING); **GRAPH_SECTION_VIEW 53==53 and
  SECTIONDATABAND_LABELGROUP 53==53 app-exact** (K-3).
- Survey-4D: audit 0/0 — L3 diffs = {AECC_PARCEL 167 vs 162 (the recorded
  E-2 family), GRADING 5, SVFIGURE 8, GENERAL_SEGMENT_LABEL 36 (census-side,
  no writers)}; **AECC_PARCEL_SEGMENT left the diff set (33==33)** (L-1).
- Quantities-6: audit oracle 2208/0, built 1992/**1** — L3: CONNECTOR
  **180==180**, PIPE 46==46, STRUCTURE 51==51, NETWORK 1==1, ARC 123==123,
  LINE 1032==1032, LWPOLYLINE 322==322, INSERT 227==227, PARCEL 1==1, TIN
  2==2 app-exact; diffs = the packetI-branch graphic carries not on this
  base (TEXT/POLYLINE/SOLID/LEADER/HATCH/TABLE) + the recorded
  Main-Road/label-group set.
- **AUDIT ATTRIBUTION CORRECTION (I-6, new — recorded)**: the built
  Quantities-6's single nullOrErasedReference is NOT the connectors.
  Isolation builds through the app: no-network build (no
  pipes/structures/connectors at all) still audits **1**; no-alignment/
  no-profile build audits **0**; profiles-only-removed still audits 1 →
  the flag localizes to the carrier's REBUILT ALIGNMENT records (the
  #735-adjacent curve-fit family). Packet I's attribution ("2 of 182
  connectors") is disproved; the residual pre-exists every build of this
  carrier and is NOT one of the five dispatched defects — recorded, not
  fixed. The five fixes themselves are all app-exact on their classes.

## I-6 — the rebuilt-alignment null reference (this round, follow-up)

- **REPRODUCE**: the alignment-only carrier (manifest reduced to the
  `alignment` + `block_record` families) audits **1**; per-alignment
  single-item carriers: Main Road **0** (refused at build, 0 entities),
  Side Road **0**, Existing-Road-Northwest **0**, Lot Entrances **0** —
  **"Existing Road - Southeast" audits 1 with ZERO model-space
  entities**: its alignment is written but the application erases it on
  load (codec-side the file carries the AECC_ALIGNMENT at 0x4efb,
  properly chained into the Model block record; the app census keeps 0).
- **ROOT CAUSE**: the oracle stores this alignment as a best-fit — ONE
  fixed line through the fit's endpoint projections (762-byte record;
  the 2027 CreateBestFitAlignment behavior, test
  `reads_the_application_best_fit_line_stored_as_a_line`). The analyze
  arm's PI walk cannot reduce that record, so it fell back to the stroked
  preview polyline — 747 source vertices — and the writer faithfully
  rebuilt it as **746 line elements** (a 32.7 KB record). The
  application's stored record keeps every element id inside a byte: a
  chain whose ids reach 256 (the 8-bit BS form's ceiling) is a record the
  application discards — 746 ids erased silently (the audit's single
  nullOrErasedReference), and a 256-element chain (se_256) left the open
  itself stuck on the host (HOST_BUSY, modal-blocking the queue;
  pending-blocked leg, not retried). App-verified ceiling: 128 ids audit
  clean (se_64/se_128 carriers); the recorded corpus reaches 71
  (Assembly-1c Main Street); NO recorded application example stores an
  id above 255 — the 16-bit id form is unrecorded territory (D007).
- **FIX** (src/classes/civil/create/alignment.rs): the writer refuses a
  chain whose element ids would leave 1..=255 — refused BEFORE anything
  is written (early check in `add_alignment_of_kind` so no companion/
  node child dangles; the funnel check in `write_alignment_of` backs
  every other caller, same message). "Existing Road - Southeast" now
  refuses with the honest NOTE (like Main Road's recorded curve-fit
  refusal) instead of writing a record the application erases.
  Fixture test
  `an_element_chain_beyond_the_applications_byte_ids_is_refused`
  (257 vertices refused; 256 vertices stand and round-trip ids 1..=255).
- **VERIFY (codec-side)**: rebuilt Quantities-6 — 5 alignments (was 6
  written/5 app-visible), zero dangling refs (the class-body scan that
  was already empty on both the built and the oracle), every other
  family count unchanged (arc 123, line 1032, lwpolyline 322, insert
  227, pipe 46, structure 51, connector 180, tin 2, parcel 1, block
  records 202, profiles 2); ownership inserts 227==227. The app-visible
  census cannot change: the erased record was already invisible to the
  application, so the refusal trades a silent erase for an honest NOTE.
- **SUITE**: 3455 passed / 0 failed (baseline 3454 + the fixture test).
  clippy -D warnings: 619 hits before and after (all pre-existing).
- [SHIP] PR branch d011/alignment-byte-ids (off upstream/main,
  file-clean): only the guard + its fixture test.

## SUITE + SHIP

- [SUITE] parity/packetfix @ be299045: **3454 passed / 0 failed, exit 0**
  (baseline 3452 + 2 new regression tests:
  the_last_line_stands_at_the_arcs_length,
  an_unnamed_site_stands_and_keeps_its_description). PR branches (off
  upstream/main d7c71f50, file-clean separation): connector 3446/0,
  arcaware 3447/0, unnamed-sites 3449/0. clippy -D warnings: touched-file
  hits all pre-existing (verified against the base).
- [SHIP] pushed origin: parity/packetfix (be299045 + data 26c0f3f9:
  4 manifests + gap_closure_packetfix.json + this runlog) and 3 PR
  branches. PRs (base upstream/main, all MERGEABLE, CI started):
  - **#751** I-3 connector-per-connected-end —
    https://github.com/hakanaktt/acadrust/pull/751
  - **#752** K-1 arc-aware station bound —
    https://github.com/hakanaktt/acadrust/pull/752
  - **#753** L-1 unnamed sites —
    https://github.com/hakanaktt/acadrust/pull/753
  K-2/K-3 (example/builder wiring) ride parity/packetfix per dispatch.
- [DISK] target pruned after the suite passed (11G freed); **df: 69G
  free** on /tmp at close (95%→93%); CI check-back automation scheduled
  (aut_225111eef001Nb2mAgwZNLTZpb).
