# D017 PACKET I — the next three untested-eligible corpus files × full L1/L2/L3 — runlog

- Worker: D010 packet-I worker. Binding: /tmp/opencode/worker_brief.md (bridge
  flock/attrib/close discipline, native-census-first, stop-on-instability) + dispatch.
- Protocol model: packetF (corpus/packetF_runlog.md, packets C/D/E precedents) — per file:
  L1 (analyze → census-gate → build → verify/ownership-guard → compare_verify) ·
  L2 (attrib -r → readOnly app open via ct_seq3 under flock → NATIVE census
  list_entities_by_type, no reflected filtering → audit_drawing → close discardChanges:true) ·
  L3 (oracle-vs-built app census equality — FULL EQUALITY is the standard).
- Branch: `parity/packetI` (worktree /tmp/opencode/wt_c) from `origin/parity/tin-harvest-fix`
  @ **d011af16** (the freshest lineage: tin drawn-subset denominator harvest + #698
  graded-site manifest coverage). No src/ changes planned — data-only packet.
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0 on every
  cargo line. Harness_c [patch] → /tmp/opencode/wt_c verified. L1 runs through the
  worktree's examples/corpus_roundtrip.rs (packetE/F precedent; harness main.rs untouched).
- Bridge: port 7900 ONLY; driver takes /tmp/opencode/bridge.lock ITSELF — run BARE
  (packetE self-deadlock lesson); attrib -r + verify before EVERY built-file open;
  oracle opens readOnly:true; get_civil_context before/mid/after; every close
  discardChanges:true; D008-logged. Stop-on-instability per brief.

## THE PICK — recorded BEFORE building (rationale-first)

Tested set excluded: the 30 corpus/manifests files (pilot/d010 rounds + packets C/D/E/F +
night) + packet G's in-flight re-verify (Assembly-1a) + packet H's in-flight trio
(Surface-8, Survey-4A, Profile-1 — do not pick). The refreshed eligibility table
(corpus/eligibility.json, base bd2492d5 2026-11-27) was cross-checked against the
manifest set: in the ELIGIBLE untested pool, ZERO untested families remain (every
eligible-untested file re-covers tested families only — Align-6A/6B/6D/7C, Parcel-1B/1C/
1D/2A/2B, Points-4b..4e, Surface-1B/4B/4C/4D/5A/5B/5C/6/7, Grading-2, Survey-4B/4C,
Labels-1a/Alignments, Berm Breaklines, Outer Boundary, Project Management-2). The
untested families therefore live in DEFERRED carriers — the round covers those
(precedent: Pipe Networks-3B, Grading-3A, the night packets — DEFERRED files, full
3-layer roundtrips, out-of-scope families gap-logged).

Coverage computation over the 131-file untested pool (64 families with zero tested
carriers): the maximum-coverage COMPOSABLE trio is:

1. **Quantities-6.dwg** — 2208 entities. Carries SIX families with ZERO tested carriers:
   AcDb2dPolyline 57, AcDbHatch 43, AcDbLeader 4, AcDbSolid 1, AcDbText 86, AcDbTable 1
   (AcDbTable has only 2 corpus carriers: Quantities-6/7). All six are entity types the
   composed build rebuilds generically (corpus_roundtrip.rs EntityType → family map,
   lines 49–81) — genuine implementable coverage, not census-only. PLUS the dispatch's
   headline: the network writer's VOLUME shape — 46 AECC_PIPE / 51 AECC_STRUCTURE /
   180 AECC_NETWORK_PART_CONNECTOR / 1 AECC_NETWORK vs the tested Pipe Networks-3B's
   ~11 pipes (post-#743-era network writers at 4× part volume). Dominates Quantities-1
   (same 46-pipe shape + AcDbTable + 3.5× the hatches).
2. **Labels-2b.dwg** — 16 entities. The alignment label-group families the round has
   NEVER carried: AECC_ALIGNMENT_CURVE_LABEL 4 + AECC_ALIGNMENT_TANGENT_LABEL 3 (zero
   tested carriers; 8-file carrier set corpus-wide). Exercises the #688-era label-group
   writer wiring against its first curve/tangent shape; trio (Station/MinorStation/
   GeomPoint 1+1+3) + Alignment 1 + BlockReference 3 are writer-covered regressions.
3. **Grading-6.dwg** — 17 entities. AECC_GENERAL_SEGMENT_LABEL 2: untested family with
   only 5 corpus carriers (Grading-6/7/8, Survey-4D/5B). Grading-6 first-listed and the
   smallest carrier; AECC_FEATURE_LINE 1 + AECC_GRADING 1 (covered by the Grading-3A
   manifest) + Tin 1 as fresh-volume regressions.

Total: 9 untested families (6+2+1) — the widest composable spread available to any
3-file combination (Part Builder-2 nominally carries 16 AECCU_COL_* families but has NO
decoder/writer for any and no composable remainder — pure census, zero implementability;
rationale > names, recorded). Corridor-1a/6a/6b and Pipe Networks-1C/2* carry ZERO
untested families (all covered by Assembly-1a / Pipe Networks-3B manifests) — the
dispatch's alternates lose on coverage. Grading-* ELIGIBLE members (Grading-2) carry
zero untested families.

## Checkpoints

- [start] 2026-11-29: fetched origin parity/tin-harvest-fix (d011af16); branch
  parity/packetI created; disk 89 GB free (>15 floor).

## L1 — per-file results (bin: d011af16 + wiring b87397bf)

- [L1 Labels-2b] analyze: 4 families + codec_census 8/8 EXACT vs eligibility
  (Alignment 1, trio Station/MinorStation/GeomPoint 1+1+3, BlockReference 3,
  CURVE 4 + TANGENT 3 at census); gaps 0.
  build: 6 NOTEs — `alignment West Street: Parse error: a curve has no turn or is not
  positive, or the curves do not fit on the lines` → ALL 5 label groups cascade-skip
  (`alignment West Street missing`). 39507 bytes. The decode emits 4 vertices whose
  v2→v3 segment is ANTI-parallel to v1→v2 (ratio −14.93/−14.97) with curve slots
  [None, None] — the arc-carrying geometry decodes as doubled-back lines; the writer's
  fit validation refuses. This is the recorded alignment curve-fit family, now observed
  as a build REFUSAL + label-group cascade (new shape; see gap L-1).
  verify/ownership: 0/0, inserts 3/3.
  compare: block_record 43/43 BIT-EXACT, insert 3/3 BIT-EXACT; alignment + alignment_
  label_group MISSING in built. census built {AcDbBlockReference: 3}.
  MANIFEST-HARVEST NOTE (recorded honestly): the verify arm's second arg is the BUILT-
  ANALYSIS OUTPUT path — my first pass wrote the built analysis over the oracle manifest
  and the first "compare" was a self-compare; caught, oracle manifest re-harvested
  (analyze re-run), compare re-done. The recorded verdicts are the corrected ones.

- [L1 Grading-6] analyze: 7 families + codec_census 8/8 EXACT vs eligibility
  (incl. AECC_GENERAL_SEGMENT_LABEL 2 + AECC_GRADING 1 at census; no writer families);
  gaps 1 (tin_surface.triangulation — the stored-triangle-list parameter).
  build: ZERO NOTEs (104554 bytes). verify/ownership: 0/0, inserts 0/0.
  compare: lwpolyline 4/4 + circle 3/3 + mtext 3/3 + block_record 40/40 + site 2/2
  BIT-EXACT; tin_surface 1/1 count-exact (EG, 1212 == 1212 triangles) with 3592 derived
  triangle-INDEX diffs (stored list vs writer retriangulation — the pre-existing
  parameter, 0 RAW diffs); feature_line DECODE-ONLY (oracle 1, built 0 — recorded gap).
  Manifest re-harvest under the wired bin: BYTE-IDENTICAL (the wiring does not touch
  this file's families).

- [L1 Quantities-6] analyze (wired bin): 19 families; codec_census 23/23 EXACT vs
  eligibility (2208 entities); gaps 7 (Hatch 43, Table 1 — no pilot-bin carry,
  writers exist in-crate; tin triangulation ×2; Assembly/Corridor/Subassembly —
  PKT-chained; NETWORK_PART_DEF 34).
  build: 19 NOTEs (1536595 bytes): alignment Main Road — the SAME fit-validation
  refusal as Labels-2b (7 vertices, curves [arc,arc,arc,None,None] — 3 arcs decode,
  2 slots None, rebuild refuses) → profiles PF0/PF1 cascade; 14 alignment label groups
  refused (record form not decoded — the analyze-side refused flag);
  assembly no-origin + decode-only layout.
  verify/ownership: 0/0, inserts 227/227.
  compare: **12 families BIT-EXACT — arc 123, lwpolyline 322, line 1032, text 86,
  polyline2d 57, solid 1, leader 4, insert 227, structure 51, pipe 46, pipe_network 1,
  site 1. THE FOUR NEW CARRIES ALL BIT-EXACT FIRST TRY (text 86/86, polyline2d 57/57,
  solid 1/1, leader 4/4) AND THE NETWORK VOLUME SHAPE ROUND-TRIPS BIT-EXACT
  (46 pipes / 51 structures / 1 network vs Pipe Networks-3B's ~11-pipe precedent).**
  Residuals: block_record count 202 != 201 — built-only anonymous *A141 carrying the
  structure writer's SYNTHESIZED sphere-marker Solid3D (ACIS 7.0 sphere, layer 0) —
  the oracle's sphere markers are asmheaded records on C-STRM-STRC and one extra
  synthesized record appears (gap Q-1); alignment 6 != 7 (the Main Road refusal);
  profile 2 != 4 (cascade); alignment_label_group MISSING (14 refused record forms);
  assembly + corridor DECODE-ONLY (no writer); tin derived triangle-COUNT drift
  11684 != 11967, 800 != 818 (~2%, the retriangulation family at new volume);
  built census shows AECC_NETWORK_PART_CONNECTOR 182 vs 180 (+2 — the two refused
  alignments' connectors? recorded as observed; app-side L2/L3 decides).
  census (built): {NETWORK 1, CONNECTOR 182, PIPE 46, STRUCTURE 51, 2dPolyline 57,
  Arc 123, BlockReference 227, Leader 4, Line 1032, Polyline 322, Solid 1, Text 86,
  Alignment 6, Face 1, Tin 2, VAlignment 2}.

ALL THREE L1 DONE — wiring commit **b87397bf** (text/2dPolyline/Solid/Leader carries +
compare_verify FAM2RX). NEXT: L2/L3 bridge legs ×3.

## L2/L3 — bridge legs (driver /tmp/opencode/ct/packetI_verify.py, BARE, flock self-held)

- [L2/L3 Labels-2b] 23:4x UTC: oracle open NO dialog, AUDIT 16/0/0, census 7 classes
  {Alignment 1, CURVE 4, TANGENT 3, trio 1+1+3, INSERT 3}; built open NO dialog, AUDIT
  3/0/0 ZERO exceptions, census {INSERT 3}. L3 = NO equality — exactly the L1-predicted
  set (the curve-fit refusal cascade). Built file CLEAN — the misses are decode-side.
- [L2/L3 Grading-6] oracle AUDIT 17/0/0; built AUDIT 13/0/0 ZERO exceptions. L3: the 5
  written families ALL == (Circle/LwPolyline/MText/Parcel/Tin); delta == exactly the 3
  decode-only classes (GENERAL_SEGMENT_LABEL 2, GRADING 1, FEATURE_LINE 1).
- [L2/L3 Quantities-6] oracle AUDIT 2208/0/0; built open 25.8 s NO wedge, AUDIT 2142,
  nullOrErasedReferences **1** (oracle 0) — LOCALIZED codec-side (harness probe): 2 of
  182 built connectors carry a NULL pair ref (22369/22373, owning parts 22367/22371 both
  AECC_PIPE Corrugated Metal; oracle 180/180 clean). L3: **13/13 written-family classes
  ALL ==** (ARC 123, LINE 1032, LWPOLYLINE 322, POLYLINE 57, SOLID 1, TEXT 86, LEADER 4,
  INSERT 227, PIPE 46, STRUCTURE 51, NETWORK 1, PARCEL 1, TIN 2); deltas: HATCH 43->0 +
  ACAD_TABLE 1->0 (unwired carries, gap I-4), ASSEMBLY/SUBASSEMBLY/CORRIDOR (PKT-chained),
  ALIGNMENT 7->5 + PROFILE 4->2 (the Main Road refusal), label groups 14->0 (refused
  forms), CONNECTOR 180->182 (gap I-3).
- ctx invariants: Drawing1 identical before==after on ALL 3 legs (byte-diff empty);
  6 closes discardChanges:true — ALL returned discardedChanges:false; ZERO dialogs, ZERO
  wedges, no dismissal needed (brief rule held); d008 log
  /tmp/opencode/writere2/d008_log_packetI.jsonl. Serialized behind the concurrent H/J
  workers via the flock — no contention observed.

## SUITE + SHIP

- [SUITE] cargo test (sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0) on
  parity/packetI post-legs: **3452 passed / 0 failed, exit 0** (incl. 14 doc-tests) —
  identical count to packetF's post-ship baseline. Full log:
  /tmp/opencode/packetI_work/suite_full.log. Disk at ship 65 GB free (>15 floor).

- Verdict summary:
  | file | L1 | L2 | L3 | verdict |
  |---|---|---|---|---|
  | Labels-2b | block_record 43/43 + insert 3/3 BIT-EXACT; alignment refused (I-1) + 5 label groups cascade | audit 3/0/0 | 6 classes != (all the cascade) | PARTIAL PASS — graphic layer exact; alignment family rides the curve-fit gap |
  | Grading-6 | zero-NOTE; 5/5 families BIT-EXACT; tin count-exact; feature_line decode-only | audit 13/0/0 | 5 written classes ==; delta == the 3 decode-only classes | PASS at the written families |
  | Quantities-6 | 12 families BIT-EXACT incl. 4 NEW carries + network volume 46/51; residuals I-3/I-4/I-5 + Main Road refusal | audit 2142, nullRef 1 (localized) | 13 written classes ==; deltas all gap-attributed | HEADLINE PASS at the written families |

- [SHIP] data-only commits on parity/packetI: b87397bf (example wiring, pre-legs) +
  the manifests (labels_2b.manifest.json, grading_6.manifest.json, quantities_6.manifest.json)
  + gap_closure_packetI.json + this runlog copy. Pushed schoeller/cadcodec:parity/packetI.
  NO PRs, no matrix/PM edits.
