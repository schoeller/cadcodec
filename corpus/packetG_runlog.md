# D017 PACKET G — the E-2 verification (Assembly-1a post-#725) — runlog

- Worker: D010 packet-G worker (full 3-layer roundtrip on Assembly-1a + twins regression +
  suite; NO PRs; data-only push; findings to the orchestrator).
- Binding: /tmp/opencode/worker_brief.md + dispatch (D017 PACKET G).
- Protocol model: packetF_runlog.md (packets C/D/E precedents) — L1 (analyze → census-gate →
  build → verify/ownership-guard → compare_verify, against the refreshed manifests) ·
  L2 (attrib -r the BUILT file → readOnly app open via ct_seq3 under flock → NATIVE census
  list_entities_by_type, NO reflected filtering → audit_drawing → close discardChanges:true)
  · L3 (oracle-vs-built app census FULL EQUALITY is the standard).
- Branch: `parity/packetG` (worktree /tmp/opencode/wt_d), created from
  **origin/parity/tin-harvest-fix @ d011af16** (the FRESHEST lineage), then
  `git merge origin/d010/parcel-meet-writer` (PR #725's branch, tip 92356ec4, NOT yet merged
  upstream) → merge commit **d2d2ef0e**. THREE content conflicts, all resolved taking BOTH
  sides' intent (per the dispatch: "take BOTH sides' intent, prefer #725's meet machinery
  where they overlap" — they did not textually overlap; both writers are kept):
  1. src/classes/civil/create/mod.rs re-export list — UNION:
     `add_parcel_meeting` + `add_parcel_without_segment` + `add_parcel_segment_record`.
  2. src/classes/civil/mod.rs re-export list — UNION (same three).
  3. src/classes/civil/create/site.rs — BOTH functions kept verbatim: HEAD's
     `add_parcel_without_segment` + `ring_is_the_extents` (E-1, #728) AND theirs'
     `add_parcel_meeting` (#725). One mechanical adaptation: #725's `add_parcel_meeting` was
     written against the pre-E-1 `add_lot_line_on` signature (6 args); E-1 changed it to
     `(doc, site, points, closed, meet, layer, member_record, record)`. The merged call
     passes `member_record=None` + the `write_lot_line` default closure — the meet/split
     machinery itself is #725's verbatim; the E-1 signature is kept. Post-merge lib + example
     build green (3m44s / 5m34s, sccache warm). NOTE of record: the merge commit d2d2ef0e
     alone misses a one-character fix (the `pub use create::{...}` statement's continuation
     tail needs the trailing comma kept — the union of the two re-export lists collapsed
     them onto one line); the fix rides the follow-up wiring commit a1badb76, the branch
     TIP compiles clean (lib + example + full suite below).
- Wiring (the eb6326e1 precedent, manifest-shape keyed): `examples/corpus_roundtrip.rs`
  parcel build now routes on the manifest shape:
  - composed MULTI-parcel survey-set shape (parcel_segment family present AND >1 parcel
    item) → `add_parcel_meeting`. Assembly-1a is the ONLY corpus manifest of that shape
    (56 parcels / 102 records; Align-2/3/4 are 1 parcel; Labels-Parcels/Parcel-2C carry no
    parcel_segment family in their manifests).
  - single-parcel composed shape → `add_parcel_without_segment` (E-1's closed form KEPT —
    flipping it to the meet form would regress the VERIFIED adoption behavior).
  - solo shape → `add_parcel` (unchanged).
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0. Disk 91 GB
  free at start. L1 through the worktree's `examples/corpus_roundtrip.rs` (packetE/F
  precedent: harness src/main.rs not used).
- Corpus: Civil Tutorials Drawings (D013 rule), AutoCAD 2027 folder; oracle copies 444 in
  /tmp/opencode/packetG_work/, md5-MATCH the tutorials folder byte-for-byte:
  Assembly-1a bdfffe6b…, Align-2 6056dcfe…, Align-3 c3a66f2a….
- Bridge: port 7900 ONLY; driver /tmp/opencode/ct/packetG_verify.py (packetH_verify pattern)
  takes /tmp/opencode/bridge.lock ITSELF — run BARE; attrib -r via cmd.exe + attrib-verify
  (only 'A') before the built open; oracle + built open readOnly:true; every close
  discardChanges:true; get_civil_context before/after; d008 log
  /tmp/opencode/writere2/d008_log_packetG.jsonl; NO auto-dismisser (brief's wedge rule).
  Bridge-active workers tonight: flock serialized cleanly (leg ~14 s wall, 9 calls).
- Built files staged to C:\Temp\corpus_built\packetG\.

## Checkpoints

- [start] 2026-11-28 ~23:0x UTC: fetched origin (d010/parcel-meet-writer + parity/tin-harvest-fix);
  branch + merge d2d2ef0e (3 conflicts above); oracle copies md5-verified; disk 91 GB.
- [WIRING COMMIT] example wired (see diff); build green.
- [L1 Assembly-1a] ~23:1x UTC — POST-#725:
  - analyze: 13 families; census gate EXACT (13/13: PARCEL_SEGMENT 102, 3dPolyline 3, Arc 1,
    Line 1, LwPolyline 136, Alignment 2, Minor 2, Station 2, Face 57, GraphProfile 2,
    ProfileDataBand 2, Tin 1, VAlignment 4); the manifest REPRODUCES the committed
    corpus/manifests/assembly_1a.manifest.json byte-for-byte (only the source path differs);
    gaps 1 (tin #11 only).
  - build: 17.9 s, **6 NOTEs, all identical**: `parcel : Parse error: a parcel's label is in
    no face of its own` (the join_site_as re-derivation gate) — DOWN from packet E's 38
    identical meet-rejections, NOT zero. Bytes 2318184.
  - verify/ownership guard: leaked_members=0 leaked_into_layout=0, inserts 0/0.
  - compare_verify: **arc 1/1 + polyline3d 3/3 + lwpolyline 136/136 + line 1/1 +
    block_record 40/40 + site 1/1 + profile 4/4 + profile_view 2/2 +
    alignment_label_group 4/4 ALL BIT-EXACT — the 9 non-parcel families UNCHANGED post-merge
    (regression gate holds)**; tin derived (45934→46094 tris — #11 pre-existing) +
    alignment 6 RAW (2 last-ulp pairs + curves[1..2] None≠arc — EXACTLY packet E's
    pre-existing numbers).
  - **THE GATE**: parcel 223 != 56; parcel_segment 152 != 102 (= 102 decoded + 50, one
    record per BUILT ring); codec census AeccDbFace 224 != 57. Rings BUILT 50/56 (vs 18/56
    pre-#725).
- [L1 twins regression — Align-2 + Align-3] ~23:2x UTC: BOTH reproduce packet F's post-fix
  results EXACTLY (zero build NOTEs; circle/mtext/block_record/cogo/site/parcel_segment/
  alignment_label_group all BIT-EXACT; census AECC_PARCEL_SEGMENT 1==1, AeccDbFace 2;
  guard 0/0; pre-existing tin/parcel-name/curve-fit notes unchanged). **E-1's closed
  behavior UNDISTURBED by the merge and the wiring split.**
- [L2/L3 Assembly-1a] 23:27–23:28 UTC — attrib -r verified ('A', no R) before the built open;
  driver BARE (took the flock itself); one first-leg abort (built staged under the wrong
  name — bridge NOT_FOUND, no dialog, no side effects; re-staged, leg re-run clean).
  - oracle open readOnly:true NO dialog (2.1 s); audit **315 entities / 0 null-or-erased**.
  - built open readOnly:true NO dialog (3.8 s); audit **532 entities / 0 null-or-erased** —
    the 223-parcel arrangement is ACCEPTED by the application, zero repair, zero exceptions
    (the app-side leg #725's PR body recorded as NOT run — now run, live).
  - closes discardChanges:true BOTH (discardedChanges:false — nothing was ever flagged);
    ctx invariants Drawing1 held before==after; 9 calls + the aborted leg's 2, ALL
    done/ok=True (d008: /tmp/opencode/writere2/d008_log_packetG.jsonl).
  - **L3 = FULL-EQUALITY NO — DIFFS EXACTLY {AECC_PARCEL: 57 vs 224,
    AECC_PARCEL_SEGMENT: 102 vs 152}; ALL other 11 classes app-EXACT** (Alignment 2,
    MinorStation 2, Station 2, Profile 4, ProfileDataBand 2, ProfileView 2, Tin 1, Arc 1,
    Line 1, LwPolyline 136, Polyline 3). Codec compare and app census AGREE on every count.
- [SUITE] **3453 passed / 0 failed** (82 ignored, 342 test binaries, exit 0) on
  parity/packetG post-legs — ≥ #725's branch baseline 3447, ≥ packet F's 3452. Full log:
  /tmp/opencode/packetG_work/suite_packetG_full2.log. NOTE of record: a first counting run
  was killed mid-way (no error in its log — host memory/disk pressure with ~28 concurrent
  rustc from cross-worker builds); the authority run completed clean.

## Verdict

**E-2 does NOT close. The gate misses BOTH ways and the miss is a DIAGNOSIS:**

- `Face 19→57?` NO — **19→224** (built AECC_PARCEL 224 vs oracle 57). The meet machinery
  resolves the crossings (38 refusals → 6) but its semantics — inherited from add_lot_line's
  global arrangement — make every crossing ring SPLIT the site's faces: the built parcel set
  becomes the arrangement's 223 CELLS. The oracle's 56 parcels are the 56 DRAWN RINGS: this
  assembly-phase file's rings genuinely overlap as drawn, yet the application stores 57
  parcels (1 site + 56) with 102 bounding records — the app does NOT re-arrange them into
  cells. Overshoot in the other direction from packet E's 19.
- `LotLine 102==102?` NO — **102→152** (+50, one AECC_PARCEL_SEGMENT per BUILT ring: the meet
  writer's write_lot_line closure neither adopts the file's decoded records for crossed
  rings nor writes per-split-piece records).
- Everything else is EXACT at all three layers: 9/9 non-parcel codec families BIT-EXACT,
  11/11 other classes app-EXACT, audits 0/0 both sides. The built file is a VALID drawing.
- This confirms, at Assembly-1a's full volume, the trade PR #725's own body recorded on
  Labels-Parcels (383 face-parcels vs 54 drawn rings): the faces-vs-rings delta transfers.
  The closing shape for E-2 needs per-parcel face carry (each drawn ring = exactly one
  parcel with its own face, overlapping neighbours WITHOUT cell-splitting) + record reuse
  for ring boundaries — a different topology form from add_lot_line's arrangement, not a
  parameter of it.
- No #725 closure comment posted (the dispatch gates the comment on FULL equality; it did
  not land). Findings → the orchestrator. Per the dispatch this is a VALID packet result.

## STATE SNAPSHOT (pre-ship)

- Branch parity/packetG: merge d2d2ef0e + the example wiring + packet data commits; suite
  recorded in gap_closure_packetG.json; disk fine; zero dialogs, zero writes, zero leaks.
- Artifacts: /tmp/opencode/packetG_work/ (manifests, built files, logs, suite log),
  /tmp/opencode/packetG/ (L2/L3 JSON + ctx invariants),
  C:\Temp\corpus_built\packetG\Assembly-1a.dwg (the built file, attrib -r carried),
  d008 log /tmp/opencode/writere2/d008_log_packetG.jsonl.
