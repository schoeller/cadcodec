# D017 PACKET H — the next three untested-eligible corpus files (3 × L1/L2/L3) — runlog

- Worker: D010 packet-H worker (per-file L1/L2/L3 + gap log + suite; NO PRs, data-only push).
- Binding: /tmp/opencode/worker_brief.md + dispatch (D017 PACKET H — "the next three
  untested-eligible corpus files, full 3-layer roundtrip"). Tonight's user directive
  authorizes autonomous packet continuation (recorded in STATE; findings reported per packet).
- Protocol model: packetF_runlog.md (packets C/D/E precedents) — per file: L1 (analyze →
  census-gate → build → verify/ownership-guard → compare_verify, against the freshly-
  refreshed manifests as harvest truth) · L2 (attrib -r the BUILT file → readOnly app open
  via ct_seq3 under flock → NATIVE census list_entities_by_type, NO reflected filtering →
  audit_drawing → close discardChanges:true) · L3 (oracle-vs-built app census FULL EQUALITY).
- Lineage: worktree /tmp/opencode/wt_e (slot, created this round — /tmp is volatile, the
  slot did not survive), branch `parity/packetH` created from **origin/parity/tin-harvest-fix
  @ d011af16** (the FRESHEST lineage: the denominator-rule harvest a8d55227/bdec1522 + the
  16 refreshed manifests incl. grading_3a @ d011af16). upstream/main @ d7c71f50 = the slot
  base; the lineage branch is ahead of it by the harvest + manifest commits. NO merges
  needed (no fix branches pending on this lineage; #735's BestFitArc branch NOT in lineage —
  if the curve-fit tail reproduces, note as the recorded pending-merge fix).
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0 on every
  cargo line. Disk at start 90 GB free (>15 floor). L1 through the worktree's
  `examples/corpus_roundtrip.rs` (packetE/F precedent: harness src/main.rs not used).
- Corpus: Civil Tutorials Drawings (D013 rule), AutoCAD 2027 folder; oracle copies 444 in
  /tmp/opencode/packetH_work/, ALL md5-MATCH the tutorials folder byte-for-byte:
  Surface-8 3bb12995…, Survey-4A 6baf45a1…, Profile-1 ddad5423….
- Bridge: port 7900 ONLY; driver /tmp/opencode/ct/packetH_verify.py takes
  /tmp/opencode/bridge.lock ITSELF (run BARE — packetE self-deadlock lesson); attrib -r +
  attrib-verify before EVERY built-file open; oracle + built open readOnly:true; every
  close discardChanges:true; get_civil_context before/after every leg; d008 log
  /tmp/opencode/writere2/d008_log_packetH.jsonl. NO auto-dismisser this round: on any
  wedge the brief's rule applies (poll get_job_status, never retry-spam, report
  pending-blocked). Built files staged to C:\Temp\corpus_built\packetH\.
- Bridge coordination: multiple bridge-active workers tonight (host freshly updated +
  stable; the host job queue serializes; sequences kept short — one FileSession per file,
  oracle+built in the same lock hold, ~9 calls per file).

## THE PICK — rationale FIRST (from the eligibility table + manifests, untested-set computed)

Tested set reconstructed from TASKS.md + the packet artifacts (33 files): pilot 3 (Berm
Breaklines, Grading-1, Sections-Project-Objects) · C = Parcel-1A/Align-6C/Points-3 ·
D = Labels-2a/Surface-4A/Profile-4A · E = Align-2/Assembly-1a/Profile-4B ·
F = Align-3/Align-4/Align-7B · night 6 = Grading-1/Breaklines/Survey-5C/Align-7A/
Labels-Surface/Surface-3 · fix-wave files = Points-4a, Surface-2, Survey-2a,
Labels-Parcels, Part Builder-1a, Survey-1, Parcel-2C, Points-2, Surface-1A, Survey-3,
Grading-3A, Pipe Networks-3B. Computed against eligibility.json (62 ELIGIBLE @
bd2492d5): 29 of the tested files are in the ELIGIBLE set → **33 UNTESTED-ELIGIBLE
files remain**. Family-level coverage check over that set: the ONLY family name never
covered by any tested file is **AcDbText** (Surface-8's alone) — every other untested
file is a census twin or variant of tested shapes. So "maximize untested-family
coverage" resolves at the family NAME level for one pick and at the family STATE level
(distinct family combinations / storage variants never roundtripped) for the rest:

1. **Surface-8.dwg** — the ONLY untested-eligible carrier of a never-tested family
   (AcDbText; eligibility: "WIRING-CLOSED as Labels-1a at volume (3301 model-space
   inserts, 4k+ block members)"). Double coverage: the novel family AND the
   block-insert AT-VOLUME state (the #703/#704 insert/mv-block writers under 3301
   inserts + 4k+ members — the largest insert census ever roundtripped). Families
   {AcDbBlockReference, AcDbCircle, AcDbPolyline, AcDbText, AeccDbSurfaceTin}.
2. **Survey-4A.dwg** — the Survey-lineage state that has NEVER been roundtripped:
   eligibility census EMPTY (no model-space AECC/native entities at the bd2492d5
   analyze). The recorded list may be STALE — #664 (survey figure geometry decoder)
   and tonight's #738 (the SVFIG straight-2D writer, ADOPTED on the live host)
   landed in the lineage; the dispatch's own rule says run the analyze arm when the
   recorded lists are stale. If the current analyze surfaces survey-DB families
   here, this pick opens a whole untested family group; if it stays empty, the
   EMPTY-CENSUS roundtrip state (build-an-empty-drawing → app open → census 0==0)
   is itself never-tested. Twin spares Survey-4B/4C recorded.
3. **Profile-1.dwg** — the LEANEST alignment carrier: {3dPolyline, Polyline,
   Alignment, GeomPoint/MinorStation/Station label trio, Tin} with NO circles, NO
   MText, NO graph profile — the station-label-trio + alignment + TIN combination in
   a form no tested file has (every tested trio carrier also carries circles/MText
   and/or profiles). First fresh-alignment L1 on the post-#746/#747 type-walk lineage
   (TYPE_NONE 10→0, 293/293 alignments decode). Eligibility note on record:
   "tin #11 (23126/23130); alignment vertices last-ulp drift (pre-existing)".
   NOT picked to avoid collisions: the Parcel-1B/1C/1D/2A/2B twins (packet G is
   verifying E-2 parcel meet-economy NOW — parcel carriers are its ground), the
   Align-6A/6B/6D twins (Align-6C tested; leave for packets I/J), Align-7C (7B's
   twin), Grading-2/Labels-1a/Outer Boundary (pure twins of tested files).

## Checkpoints

- [start] 2026-11-29 UTC: fetched origin (parity/tin-harvest-fix @ d011af16) + upstream
  (main @ d7c71f50); slot wt_e created + branch parity/packetH; oracle copies md5-
  verified; disk 90 GB free; driver staged; d008 log fresh.
- [BUILD] example build green in 10m05s (release, serde,import; 6 pre-existing example
  warnings, untouched).

## RESUMPTION + RECONCILIATION (2026-11-29 ~02:3x UTC)

- The FIRST Surface-8 full build (spawned in a looped shell, PIDs 221031/221037, started
  00:30:37Z) became an ORPHAN during the session handoff and was KILLED by the dispatched
  successor after 2h02m stalled (past the recorded 45-min threshold). **The Surface-8
  full-build stall is REAL** (~20 min into the stall at kill time) — the recorded
  super-linear finding applies. Per the brief's recorded wiring-round pattern, the
  SUBSET-BUILD verification fallback is in use for Surface-8's families.
- ADOPTED from the successor (stood down cleanly: no worktree edits, no commits, no
  bridge calls; credit for the Profile-1/Survey-4A L1 analyses + subset manifests):
  - refresh_profile_1.json + refresh_survey_4a.json — analyze-arm refreshes, SEMANTIC-EXACT
    under the current arm.
  - Profile-1 L1 = PASS (analysis_profile_1.json; only the two recorded residuals).
  - Survey-4A L1 = FULL PASS (analysis_survey_4a.json; block_record 35/35 BIT-EXACT,
    ownership 0/0).
  - Subset manifests sub_s1_lwpolyline / sub_s2_circle / sub_s3_blocks_inserts.
- MY INDEPENDENT RE-VERIFICATION (D007 — adopt only what verifies):
  - compare_verify refresh_profile_1 vs analysis_profile_1 (run by me): polyline3d 3/3 +
    lwpolyline 136/136 + block_record 40/40 + alignment_label_group 3/3 BIT-EXACT; tin
    derived diff ONLY (triangles 45934 vs 46094 — #11); alignment 2 RAW last-ulp vertex
    diffs (the recorded pre-existing drift). Matches the successor's report EXACTLY.
  - compare_verify refresh_survey_4a vs analysis_survey_4a (run by me): block_record 35/35
    BIT-EXACT; census {} == {}. Matches EXACTLY.
  - Re-ran `verify` on both staged built files to FRESH outputs (myverify_*.json):
    ownership leaked_members=0 leaked_into_layout=0 BOTH; the fresh analyses are
    canonical-JSON IDENTICAL to the adopted ones (deterministic rebuild of the verify leg).
- CENSUS GATES (my analyze run @ d011af16, codec census vs eligibility.json families):
  - Surface-8: EXACT {BlockReference 3301, Circle 1, Polyline 763, Text 191, Tin 1};
    gaps: **AcDbText ×191 "no native writer wired into this bin" (NEW — H-1)** +
    tin triangulation (#11, known).
  - Survey-4A: EXACT {} (model-space empty — the recorded EMPTY census is NOT stale
    codec-side even post-#664/#747: no survey figures surface in model space; the
    survey-DB storage stays outside the analyze arm's model-space census; only the
    count-only block_record family appears, 35); gaps: none.
  - Profile-1: EXACT (3dPolyline 3, Polyline 136, Alignment 1, label trio 1+1+1, Tin 1);
    gaps: tin triangulation (#11) only.
- [L2/L3 Profile-1] 01:34:13–01:34:21Z: attrib -r verified ('A' only) BEFORE open; open
  oracle readOnly (Meters) NO dialog; oracle audit 144/0/0; open built readOnly NO dialog;
  built audit 144/0/0 — ZERO exceptions, nullOrErasedReferences 0 BOTH; **L3 = FULL
  EQUALITY — ALL 7 CLASSES ==** {AECC_ALIGNMENT 1, GEOMPOINT/MINOR_STATION/STATION label
  groups 1+1+1, TIN_SURFACE 1, LWPOLYLINE 136, POLYLINE 3}; built units 'Undefined' vs
  oracle 'Meters' (D-2 repeats, 5th packet); close discardChanges:true (discardedChanges:
  false — never flagged modified); ctx Drawing1 all-0 before==after. VERDICT: PASS at L3.
  NOTE: the post-#747 alignment decode + the trio's app-side adoption clean on the lean
  carrier — no MinorStation erase, the E-3 fix behavior holds.
- [L2/L3 Survey-4A] 01:34:23–01:34:32Z: attrib -r verified BEFORE open; oracle audit
  0/0/0 (model space EMPTY, 76 layers, 38 block defs); built audit 0/0/0 (1 layer, 37
  block defs — empty-build norm); **L3 = FULL EQUALITY (0==0) — the EMPTY-CENSUS
  roundtrip state passes in-app: an empty-census file builds, opens CLEAN in C3D 2027,
  audits clean, census equality holds**; units built 'Feet' == oracle 'Feet' (units
  carried correctly here); close discardChanges:true (false); ctx all-0. VERDICT: PASS
  at L3. No survey-DB families surfaced — the Survey-4x figure/point databases remain
  outside codec model-space decode (recorded as an H-item observation, not a new gap:
  the #664 figure decoder is Survey-3-container-scoped and these files' DBs are not
  model-space entities; analyze census stays empty == eligibility EXACT).
- [SUBSET BUILDS Surface-8, in flight] sub_s1_lwpolyline (763 lwpolys): BUILT 887,428 B,
  verify ownership 0/0, **compare_verify 763/763 lwpolyline BIT-EXACT** ✓. sub_s2_circle
  (1 circle): BUILT 20,907 B, ownership 0/0, **circle 1/1 BIT-EXACT** ✓. sub_s4_tin +
  sub_s3_blocks_inserts (11 block_records + 3301 inserts) building; the FULL build
  (restarted 02:33Z, PID 443697) continues under a 45-min watch — results below.

- [INFEASIBILITY FALLBACK — Surface-8] Recorded dead end CONFIRMED on fresh data; both
  remaining Surface-8 builds KILLED per dispatch (kill verified: 0 corpus_roundtrip procs
  remain; the partial built_Surface-8.dwg DISCARDED — incomplete infeasible computation):
  - FULL build (PID 443697): killed at **32.5 min CPU by this session's own ETIME/CPU
    sampling** (relay reported ~8 h wall — clock-source disagreement with the local UTC
    clock recorded honestly; the VERDICT is identical either way and matches the wiring-
    round record: the 30,550-pt/60,030-tri tin retriangulation is computationally
    INFEASIBLE in this builder — artifact 11-5x_wiring_round '>35 min CPU, stopped
    honestly').
  - sub_s4_tin (tin-only subset, PID 510027): killed at ~6.5 min elapsed/40% CPU, NO
    output file (also SIGTERM-confirmed). Same knee, same family — the tin builder is
    the super-linear leg, NOT the inserts (sub_s3 did 3301 inserts + 11 block_records
    in ~2 min).
  - SUBSET VERIFICATION TABLE (tin-EXCLUDED — all builds + verifies run by THIS session
    on the current lineage; the wiring-round's recorded subset evidence reproduced):
      | subset | built bytes | ownership | compare_verify |
      | sub_s1_lwpolyline | 887,428 | leaked 0/0 | lwpolyline 763/763 BIT-EXACT |
      | sub_s2_circle     |  20,907 | leaked 0/0 | circle 1/1 BIT-EXACT |
      | sub_s3_blocks_inserts | 159,400 | leaked 0/0, inserts 3301==3301 | insert 3301/3301 + block_record 11/11 BIT-EXACT |
    AcDbText 191: no build leg possible (H-1, no writer). tin_surface: INFEASIBLE-BUILD
    (H-2, the recorded limitation, cited — the honest close, NOT a new gap).
- [HOST BLOCK — subset L2/L3 legs PENDING-HOST] The three tin-excluded subset built
  files were staged to C:\Temp\corpus_built\packetH\ and attrib-verified ('A' only, no
  R — fresh Linux-side copies), but the FIRST subset open returned
  **HOST_BUSY** ('AutoCAD did not start the request within 30 s — a command or modal
  dialog may be blocking the main thread; withdrawn, drawing NOT modified, safe to
  retry'). Job-ledger forensics inside the flock: jobs 6–10 (my subset open ×2 incl. the
  client's transparent reconnect, plus probe calls) ALL failed-withdrawn; the last
  SUCCESSFUL host op was >1 h prior (job-14204-1/-2 @ 23:44Z, NOT this session). The
  host main thread has been blocked since before my subset leg — NOT by this session's
  calls (every one of mine was withdrawn before execution). Per the binding brief:
  NO retry-spam (one poll cycle + two spaced get_job_status probes only — status calls
  succeed, the tail is unchanged), NO dismissing a dialog this session did not cause;
  codec-side work finished; **the Surface-8 subset app legs are reported PENDING-HOST**.
  Re-run path for any later worker: files staged + attrib-clean;
  /tmp/opencode/ct/packetH_sub_verify.py (self-flocking, d008-logged) runs all three
  subset L2 legs + expected-census checks in one lock hold; expected: sub_s1
  {LWPOLYLINE 763}, sub_s2 {CIRCLE 1}, sub_s3 {AcDbBlockReference 3301} == each
  subset's codec census (the full oracle-vs-built L3 standard was ACHIEVED on
  Profile-1 and Survey-4A this packet).

## SHIP

- Suite: cargo test (sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0, isolated
  CARGO_TARGET_DIR — the long tin builds were still running when it started): **3452
  passed / 0 failed, exit 0** — EXACTLY the packetF baseline (data-only packet, zero src
  changes). Full log: /tmp/opencode/packetH_work/suite_packetH_full.log.
- Committed (data-only) on parity/packetH: corpus/manifests/surface_8.json +
  survey_4a.json + profile_1.json (fresh analyze-arm manifests @ d011af16) +
  corpus/gap_closure_packetH.json + the runlog copy → pushed schoeller/cadcodec:
  parity/packetH; origin ref == HEAD verified. NO PRs, NO matrix/PM edits.
- Disk at ship: see final report line (df /).
