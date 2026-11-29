# D017 PACKET L — the next three untested-eligible corpus files × full L1/L2/L3 — runlog

- Worker: D010 packet-L worker. Binding: /tmp/opencode/worker_brief.md (bridge flock/
  attrib/close discipline, native-census-first, stop-on-instability) + dispatch.
- Protocol model: packetK/packetJ/packetI — per file: L1 (analyze → census-gate →
  build → verify/ownership-guard → compare_verify exact-f64) · L2 (attrib -r the
  BUILT file + attrib-verify → readOnly app open via ct_seq3 FileSession under
  /tmp/opencode/bridge.lock, driver run BARE → NATIVE census list_entities_by_type
  dxfType=* space=* NO reflected filtering → audit_drawing → close
  discardChanges:true) · L3 (oracle-vs-built app census FULL EQUALITY).
- Lineage: worktree /tmp/opencode/wt_c (slot), branch `parity/packetL` from
  **origin/parity/tin-harvest-fix @ d011af16** (fetched at start; = the packetK
  base — the freshest origin tip). NO src/ changes planned — data-only packet;
  harness_c [patch] → /tmp/opencode/wt_c. L1 through examples/corpus_roundtrip.rs
  (packetE/F/H/I/J/K precedent — harness main.rs untouched).
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0 on
  every cargo line. Bridge: port 7900 ONLY; driver takes /tmp/opencode/bridge.lock
  ITSELF (run BARE); attrib -r + attrib-verify before EVERY built-file open;
  oracle + built open readOnly:true; get_civil_context before/after every leg;
  every close discardChanges:true. Built files staged to
  C:\Temp\corpus_built\packetL\. Stop-on-instability per brief.
- Tested set excluded (45): the 33 pre-H tested files + packets C/D/E/F (9) + night
  + H (Surface-8, Survey-4A, Profile-1) + I (Quantities-6, Labels-2b, Grading-6) +
  J (Surface-6, Labels-Alignments, Align-6A) + K (Sections-Project-Objects,
  Sections-Data-Band, Parcel-1B).

## COVERAGE SWEEP (codec analyze @ d011af16 on 37 remaining-pool candidates, BEFORE the pick)

Bin: release example corpus_roundtrip @ d011af16 (build 5m41s, 0 errors, 6
pre-existing warnings). Censused 37 untested files (all of the pool the dispatch
named plus its neighbors). Findings vs the tested twins' manifests:

- Align-6B ≡ Align-6D ≡ **tested Align-6C** exactly (alignment 3, alg 7, br 54,
  parcel_segment 1, site 1, tin 1). Align-7C ≡ **tested Align-7B** exactly
  (circle 5, mtext 5, br 45, alignment 1, alg 3, tin 1).
- Points-4b/4c/4d/4e all ≡ tested Points-2/3/4a (cogo 2405 + br 54).
- Surface-1B ≡ **tested Surface-1A** (br 52, circle 7, lwpoly 1, polyline3d 3,
  tin 1). Surface-5A/5B/5C/7 ≡ **tested Surface-4A** (polyline3d 33, lwpoly 1,
  insert 1, cogo 2405, tin 1, br 49–50).
- Pipe Networks-1C (pipe 5/structure 6) and Pipe Networks-2 (pipe 9/structure 10)
  have a family SET identical to **tested Pipe Networks-3B** (12/11) — dispatch
  condition "only if a state differs": NO state differs → dropped.
- Parcel twins: re-analyzed **tested Parcel-2C @ current arm** = {br 33, site 1,
  parcel 11, parcel_segment 30} — IDENTICAL to Parcel-2B {11/30}; 1C/1D/2A are
  volume variants; 1E/3A are 3070-ent cogo-dominated variants of Intro-2's state.
- Grading-2 ≡ **tested Grading-1**. Grading-4/5 (FL 2, site 1, tin 2) ≡
  **tested Grading-3a** state at small volume. Grading-7 (FL 3) / Grading-8 (FL 4,
  lwpoly 3) ≡ **tested Grading-6** (site 2, FL 1, lwpoly 4) at FL-volume variants.
- Empty/trivial census: Points-1/1a, PM-2, Survey-4B/4C (block_record only),
  Labels-1a (single insert), Outer Boundary (1 lwpolyline) — twin-covered.
- Survey-5A ≡ **tested Survey-3** exactly (cogo 538, site 163, survey_figure 85).
- Survey-5B ≡ Survey-4D census-exact (twin of my pick 2 — 5B avoided).
- Intro-2 / Parcel-1E / Parcel-3A: mutual ~3070-ent variants (cogo 2405 dominates).

**Only two genuinely state-unique compositions remain in the whole pool**:
Intro-1 and Survey-4D. Everything else is a census twin or volume variant of a
tested file. The third slot therefore goes to the pool's one remaining state
that is unique on the VOLUME/SCALE axis.

## THE PICK — recorded BEFORE building (rationale-first)

1. **Intro-1.dwg** (DEFERRED "HARNESS-SCOPE AECC_NETWORK=1", 713 ents, 18
   families, 5 analyze gaps) — the pool's only INTEGRATION composition: parcel
   meet-form at 56 parcels / 102 segments (the largest parcel-composed state in
   the corpus: 5× tested Parcel-1B's 2/13, vs tested Assembly-1a's RING-form
   56/157), coexisting with the pipe stack (pipe 7, structure 8, pipe_network 1 —
   first carrier where the network lives inside a parcel/alignment site),
   corridor + assembly, alignment 2 / profile 4 / profile_view 2, tin 2,
   lwpolyline 136. No tested file composes these stacks together — L3 equality
   across ~713 entities is a new writer-interaction state. Deferral reason is
   now-covered: pipe_network is wired and carried (Pipe Networks-3B). Dominates
   Intro-2 on composition (Intro-2 has no pipe/structure/corridor).
2. **Survey-4D.dwg** (DEFERRED "HARNESS-SCOPE AECC_GENERAL_SEGMENT_LABEL=36",
   612 ents, 8 families, 0 analyze gaps) — FIRST carrier combining survey
   figures with the parcel machinery: survey_figure 8, site 159, parcel 8,
   parcel_segment 33, insert 26, mtext 8. vs tested Survey-3 (survey figures at
   85, but ZERO parcels/segments) and tested Parcel-2C (parcel/segment, but no
   figures) — the composition is state-unique. GENERAL_SEGMENT_LABEL 36 is a
   zero-carrier census family → recorded census-side (no bin writer expected);
   manifest recorded either way. Twin Survey-5B avoided (census-identical).
3. **Intro-2.dwg** (DEFERRED "AeccDbProfileDataBandLabeling=7", 3101 ents, 13
   families, 3 analyze gaps) — the at-scale state: the LARGEST doc ever
   roundtripped (4.4× Sections-Data-Band's 665): cogo_point 2405 (tested scale
   in Points-2/3/4a, but never inside this composition), parcel 34 / segment 78
   (3× tested Parcel-2C's 11/30 — E-2 meet-form at scale), profile 14 /
   profile_view 7 (3.5× the tested max profile stack of 2), alignment 7, arc 62,
   line 144. Deferral reason covered: ProfileDataBand label groups carried
   BIT-EXACT 2==2 in packet K's SDB leg. Packet K avoided this file on cost
   alone; with the rest of the pool exhausted, the at-scale stress state is the
   strongest remaining signal per the packet-I/K coverage math.

Avoided: every twin/variant documented in the sweep above (rationale recorded per
file); Mass Haul-1/2 and Assembly-2a/2b/Part Builder-1b/2 (packet-K avoidance
stands: no bin writers for their unique families — pure census-gaps);
Assembly-1b/1c (packet G's ground); Corridor-* (not in the eligible pool).

## Checkpoints

- [start] 2026-11-29: fetched origin parity/tin-harvest-fix (d011af16); branch
  parity/packetL created on wt_c (was parked on packetK tip, clean); disk 65 GB
  free (>15 floor); dirs made (/tmp/opencode/packetL, packetL_work,
  C:\Temp\corpus_built\packetL). Oracle copies + md5 in packetL_work/oracle_md5.txt.
- [build] example corpus_roundtrip (release, serde,import) OK 5m41s, 0 errors,
  6 pre-existing warnings.

## L1 — per-file results (bin: d011af16, no wiring changes)

- **[L1 Intro-1]** census gate **20/20 EXACT (ZERO drift)**; 18 manifest families.
  compare_verify: **arc 1/1 + polyline3d 3/3 + lwpolyline 136/136 + line 1/1 +
  structure 8/8 + pipe 7/7 + pipe_network 1/1 + site 1/1 + parcel_segment
  102/102 + profile 4/4 + profile_view 2/2 + alignment_label_group 4/4 ALL
  BIT-EXACT — parcel_segment is the largest segment carry ever verified, and the
  whole pipe-network stack lands bit-exact in its new in-site composition**;
  block_record 57≠56 = +1 anon '*A20' (the I-5 sphere-marker residual —
  attributed, NOT re-flagged); assembly/corridor DECODE-ONLY (recorded); tin 2
  derived-only (#11); alignment 6 RAW: 2 last-ulp pairs (recorded drift family)
  + alignment[1] curves[1..2] None vs arc (the #735 rebuild variant on a carried
  alignment); parcel 18≠56 (38 meet-refusal NOTEs — E-2 at 102-segment volume).
  Build NOTEs: 38× E-2 meet refusal + assembly origin-None/decode-only (1+1).
  verify/ownership: leaked 0/0.
- **[L1 Survey-4D]** census gate **8/8 EXACT (ZERO drift)**; 8 families, 0
  analyze gaps. compare_verify: **line 1/1 + mtext 8/8 + block_record 41/41 +
  insert 26/26 ALL BIT-EXACT**; site 159 items, 2 RAW diffs confined to
  site[158] (oracle name '' + desc 'Administrator' → built 'SITE' + ''); parcel
  3≠8; **parcel_segment MISSING in built — all 33 refuse 'site  missing' + 1
  site refuse 'a site needs a name' → NEW gap L-1 (the unnamed-site parcel
  carrier)**; survey_figure 8 DECODE-ONLY (no writer — census-side).
  verify/ownership: 0/0, inserts 26/26.
- **[L1 Intro-2]** census gate **14/14 EXACT (ZERO drift)**; 13 families.
  compare_verify: **arc 62/62 + lwpolyline 3/3 + circle 21/21 + line 144/144 +
  block_record 33/33 (exact — no anon marker on this carrier) + cogo_point
  2405/2405 (largest cogo carry verified, in a mixed composition) + site 1/1 +
  parcel_segment 78/78 BIT-EXACT**; tin 1 derived-only (#11); alignment 1≠7 —
  6 refusals 'a curve has no turn or is not positive, or the curves do not fit
  on the lines' = the **#735 refusal-cascade residual at its largest observed
  cascade** (6 alignments → 12 profiles → 6 profile_views + their data-bands +
  VAlignment crest/sag 7+7 label groups); profile 2≠14, profile_view 1≠7 (same
  cascade); parcel 16≠34 (13 E-2 meet refusals at 78-segment volume).
  verify/ownership: 0/0.

## L2/L3 — bridge legs (driver /tmp/opencode/ct/packetL_verify.py, BARE, flock self-held)

All three legs 00:49–00:51 UTC, serialized on the flock, 8–13 s wall each: 6
opens ALL NO dialog (oracle + built readOnly:true, attrib -r + attrib-verify
'A'-only before every built open), 6 closes discardChanges:true ALL
discardedChanges:false, 18/18 d008 ok, audits **0 null-or-erased BOTH sides on
ALL THREE files** (Intro-1 built 201 vs oracle 327; Survey-4D 197/284; Intro-2
2682/2790). ctx0 on all three legs caught a concurrent-worker interleave
(Drawing1 active at capture — same benign pattern as packetK-SPO; no Drawing1
write anywhere).

- **[L2/L3 Intro-1]** FULL-EQUALITY NO — diffs EXACTLY the L1-predicted set:
  {AECC_PARCEL 57→19} (E-2), {AECC_ASSEMBLY 1→0, AECC_CORRIDOR 1→0,
  AECC_SUBASSEMBLY 8→0} (decode-only/PKT-chained, recorded). **ALL 16 OTHER
  CLASSES ==** — incl. AECC_NETWORK 1==1 + AECC_NETWORK_PART_CONNECTOR 28==28
  (pipe-network stack app-exact in-site), AECC_PARCEL_SEGMENT 102==102,
  AECC_TIN_SURFACE 2==2, both alignment label groups, PROFILEDATABAND 2==2.
  VERDICT: PASS at L3 on every carried class.
- **[L2/L3 Survey-4D]** FULL-EQUALITY NO — diffs EXACTLY the L1-predicted set:
  {AECC_PARCEL_SEGMENT 33→0, AECC_PARCEL 167→162} (L-1 unnamed-site refusal;
  app counts sites in AECC_PARCEL: 167 = 8 parcels + 159 sites → built 3+159),
  {AECC_GENERAL_SEGMENT_LABEL 36→0, AECC_SVFIGURE 8→0, AECC_GRADING 5→0} (no
  bin writers — census-side recorded). **ALL 3 GEOMETRY CLASSES == (INSERT 26,
  LINE 1, MTEXT 8)**. VERDICT: PASS at L3 on the geometry+insert state; the
  parcel delta is fully accounted by L-1 + E-2.
- **[L2/L3 Intro-2]** FULL-EQUALITY NO — diffs EXACTLY the L1-predicted set:
  {AECC_ALIGNMENT 7→1, AECC_PROFILE 14→2, AECC_PROFILE_VIEW 7→1,
  AECC_PROFILEDATABAND_LABELGROUP 7→1, VAlignment crest 7→0 + sag 7→0} (#735
  cascade + dependents), {AECC_PARCEL 35→17} (E-2). **ALL 8 OTHER CLASSES ==
  incl. AECC_COGO_POINT 2405==2405, AECC_PARCEL_SEGMENT 78==78,
  AECC_TIN_SURFACE 1==1**. VERDICT: PASS at L3 on every carried class — the
  at-scale state opens CLEAN.

## SUITE + SHIP

- [SUITE] cargo test (sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0) on
  parity/packetL post-legs: **3452 passed / 0 failed, 0 FAILED lines**
  (/tmp/opencode/packetL_work/suite_packetL_full.log) — identical to the
  packetI/J/K baseline. (A foreign `cargo test --release reads_the_type_after_a_lanes_only`
  from a concurrent worker was still running during my tally — not this slot's.)
- Verdict summary:
  | file | L1 | L2 | L3 | verdict |
  |---|---|---|---|---|
  | Intro-1 | gate 20/20 EXACT; 12 families BIT-EXACT incl. parcel_segment 102/102 (largest-ever) + pipe stack in-site; diffs = E-2 + recorded residuals | audit 201/0 | 16/20 classes == incl. NETWORK 1==1 + PART_CONNECTOR 28==28 | PASS at L3 on every carried class |
  | Survey-4D | gate 8/8 EXACT; insert 26/26 + mtext/line/block_record BIT-EXACT; NEW gap L-1 (unnamed-site parcel carrier) | audit 197/0 | 3/3 geometry classes ==; parcel delta == L-1 + E-2 | PASS at L3 on the carried state |
  | Intro-2 | gate 14/14 EXACT; cogo 2405/2405 + parcel_segment 78/78 + arc 62/62 BIT-EXACT at scale; #735 cascade at its largest (recorded) | audit 2682/0 | 8/11 classes ==; diffs == the #735 cascade + E-2 | PASS at L3 on every carried class |
- [SHIP] pushed origin/parity/packetL (data-only: 3 manifests + gap_closure_packetL.json
  + this runlog; commit 4b7f5118 on d011af16). Packet L COMPLETE.
- [DISK] target pruned after suite pass; df reported in the final message.
