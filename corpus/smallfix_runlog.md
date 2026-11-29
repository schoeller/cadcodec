# D010 SMALL-FIX ROUND — the four named items — runlog (slot wt_b)

- Worker: D010. Binding: /tmp/opencode/worker_brief.md. Base:
  origin/parity/packetfix2 @ bc6944c2 (the H-1 text-wiring lineage); branch
  `parity/packetfix3` (/tmp/opencode/wt_b). Harness_b [patch] -> wt_b.
- Env: RUSTC_WRAPPER=sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0.
- Artifacts: /tmp/opencode/smallfix/ (harness probes under */probe.txt,
  section/link reconciliation scripts, m3 probe + variants, manifests).

## Checkpoints

- [start] 2026-11-29: fetched origin; packetfix3 = bc6944c2; disk 58G free.

## ITEM 1 — the swath-edge links (verdict: STORED FORM carries them; doc close)

Evidence (no rebuild needed — the live-gates artifacts from 2026-11-29 00:2x
survive: /tmp/opencode/livegates/live_sec_*_chunk*.txt (live
SectionPoint.SegmentTo captures, 9 files) and
/tmp/opencode/livegates_work/codec_sec_*.txt (codec section_geometry dumps);
reconciliation scripts smallfix/link_scope.py / link_summary.py /
link_pattern.py / link_omit.py):

- STORED: **2596/2596 AECC_SECTION sections across the nine sections-family
  files store the full (i, i+1) chain** — the count m and the (from, to)
  pairs are the record's own bits (read by `section::geometry`, no
  synthesis); the ±swath-edge links (0,1) and (n-2, n-1) are stored on every
  section, and points[0]/points[-1] are the offset extremes on 2596/2596.
- LIVE: 2588 sections comparable (8 excluded by the recorded LeftOffset
  InvalidOperationException). The live getter reports a SUBSET of the stored
  chain — **never a link the record lacks (0 extra links)**: full-chain
  agreement on 931 (the surface/EG-carried sections), (0,1) omitted on 1655,
  the last link omitted on 1479, deeper left-prefix runs omitted on 913
  (Mass Haul up to 14+ links). Every coordinate the getter reports is
  bit-exact (the live-gates gate: 110364/110364).
- This REFINES the live-gates runlog's per-carrier summary ("22 first-only,
  160 first+last" on the Sections-family carriers): those numbers are exact
  per carrier, and the deeper left-prefix runs appear on Mass Haul and 42
  Sections-carrier sections — the app-side rule stays unnamed.
- RESOLUTION: reader right; the divergence is the application's live-getter
  exclusion → **doc/comment close**, commit ca818791 (module doc of
  src/classes/civil/section.rs). No decoder change; no PR needed (docs only).

## ITEM 2 — I-5, the synthesized sphere-marker anon record (verdict: REQUIRED; recorded-form note)

Probe (harness_b part-def walk, oracle vs built, both carriers):

- Oracle Quantities-6: 34 AECC_NETWORK_PART_DEF — 32 structure definitions,
  each hard-pointing TWO DISTINCT anonymous single-Solid3D body blocks
  (refs like [*U130, *U131]); 2 pipe definitions with refs=[]. NO "Null
  Structure" definition anywhere. 141 anonymous block records.
- Oracle Pipe Networks-2: 7 defs — 6 structure (2 refs each), 1 pipe; 14 anon.
- Built Quantities-6 (202) / PN-2 (20): +1 anon each = exactly the NULL
  STRUCTURE definition's bounding-shape sphere block, referenced twice by
  its def (refs=[*U201, *U201] / [*U19, *U19]).
- Root cause of the drift: the manifest builder rebuilds the network on the
  writer's default definition pair (Null Structure + 12" CMP) — the oracle's
  catalog definitions are the census-side AECC_NETWORK_PART_DEF gap — so the
  built file carries the default family's bounding shape the oracle never
  needed. The marker itself is the app's extents source: no oracle structure
  definition is body-less; the app "places it at each part of the size and
  takes the part's extents from it" (recorded live API behavior).
- RESOLUTION: **required — recorded-form note**, commit a821648b (body_block
  doc in src/classes/civil/create/network.rs). Removing it would write a
  form the application itself never stores. Packet I's I-5 attribution
  refined: the +1 is not a stray record and packet I's "asmheaded on
  C-STRM-STRC" wording describes the oracle's carried catalog bodies, not a
  marker the writer duplicates.

## ITEM 4 — D-2 residual, Profile-1 units (verdict: CLOSED codec-side)

- D-2 fix commit 186cbc27 lived only on parity/units-header (never on the
  packetfix lineage). Cherry-picked onto packetfix3 as 12aa5fcf (3 manifest
  conflicts resolved: HEAD's re-harvested `source` + the fix's header_units
  block; example + gap log clean).
- Oracle Profile-1 header decodes insertion_units=6, measurement=1
  ('Meters') — harness_b HEADER probe.
- profile_1.json brought onto the lineage from origin/parity/packetH and
  re-harvested under the wired bin: **identical to the packetH manifest
  except the new header_units block {6, 1}** (codec_census, doc_census,
  families, gaps, object_census all SAME; source path provenance).
- Rebuilt Profile-1 (2,217,892 B): built header decodes **6/1 == oracle**
  (INSUNITS 'Meters'); built-side analysis header_units 6/1; ownership 0/0;
  compare_verify reproduces the recorded packetH verdict set exactly:
  polyline3d 3/3, lwpolyline 136/136, block_record 40/40,
  alignment_label_group 3/3 BIT-EXACT; tin_surface derived #11;
  alignment 2 RAW last-ulp (the recorded pre-existing drift).
- Committed: 12aa5fcf (the D-2 fix on this lineage) + 5010231c (the
  refreshed profile_1.json). (A verify-arm mis-aim overwrote the fresh
  manifest once — re-harvested; the shipped manifest is the analyze output.)

## ITEM 3 — M-3, blockDefinitions vs block_record (probe-driven, see below)

Codec-side enumeration (harness_b BLOCK walk):

- **The app's audit `blockDefinitions` == the TOTAL block record table
  (named + anonymous + the 2 layout records) on every app-authored file**:
  oracle PN-2 audit 21 == 5 named + 14 anon + 2 layout; the packetM-built
  Survey-5B 43 == 41 + 2, Parcel-3A 35 == 33 + 2, the s3 subsets 13 == 11 + 2.
  The packetM runlog's counting-scope hypothesis is DISPROVED — the recorded
  "+2 layout scaffold" files were total==audit coincidences of scope, not
  the rule.
- The ONLY divergences are BUILT files: PN-2 built app 10 vs codec 22
  (missing exactly the 12 carried anonymous single-Solid3D records *A7..
  *A18; the writer's own referenced sphere *U19 accounts); i6-fixed built
  Quantities-6 app 139 vs codec 204 — missing exactly **65** = the file's
  65 anonymous single-Solid3D records (204−65=139 exact).
- Rule candidate: the app's table walk drops anonymous records whose sole
  member is a writer-serialized Solid3D (with one survivor on PN-2 — 13
  singles, 12 dropped). Discriminating bridge probe (variants built
  codec-side from the built PN-2: `rt` load-save control, `empty` singles
  emptied, `named` singles renamed+anon-flag-cleared) — results below.

## SUITE + SHIP + DISK

- [SUITE] parity/packetfix3 @ a821648b (the four commits): `cargo test`
  (sccache, CARGO_PROFILE_TEST_DEBUG=0, CARGO_INCREMENTAL=0):
  **3452 passed / 0 failed, exit 0** (incl. 14 doc-tests) — the count
  matches the packetI/packetM-era baseline of this lineage (plain
  `cargo test`; no features beyond default). Clippy --all-targets: 781
  hits repo-wide, ALL pre-existing; **zero hits in the touched files**
  (src/classes/civil/section.rs, src/classes/civil/create/network.rs —
  doc-only changes).
- [BRIDGE — M-3 discriminating probe: PENDING-BLOCKED] Host main thread
  wedged by a PRE-EXISTING job: `job-36772-1 save_drawing` started
  10:19:52Z host-time (before my session), 23+ min elapsed at first check,
  **blockedByDialog: true ('AutoCAD Message')** — user must close it;
  per the brief I did not retry-spam or dismiss. All three of my legs
  (pn2_rt / pn2_empty / pn2_named opens) came back neverStarted,
  safeToRetry; ctx get_civil_context queued behind the same job. The
  variants remain staged (C:\Temp\corpus_built\smallfix\pn2_{rt,empty,
  named}.dwg, attrib 'A'-only, codec-verified) — a successor can fly the
  three-open leg: expected discriminators: rt 10 (control),
  empty→22 = member-content poisoning, named→22 = unreferenced-anon rule,
  both 10 = writer table wiring.
- [SHIP] Lineage commits on parity/packetfix3, pushed to origin
  (schoeller/cadcodec):
  - 12aa5fcf — the D-2 fix cherry-picked onto this lineage (example
    header_units + the packet-C/D manifests; 3 conflicts resolved).
  - ca818791 — item 1 doc close (section.rs stored-form vs live-getter).
  - 5010231c — profile_1.json + header_units (item 4 data).
  - a821648b — item 2 I-5 doc close (network.rs body_block).
  - this runlog copy (data-only).
  NO upstream PRs: all four items resolved as doc closes / recorded-form
  notes / data; the one real divergence found (M-3) is precisely localized
  but its mechanism needs the blocked probe — named follow-up, no fix
  shipped blind (D007).
- [DISK] cargo clean on wt_b target + harness target post-suite; df below.

## FINAL VERDICTS

| item | verdict | ship |
|---|---|---|
| 1 swath-edge links | STORED FORM carries the edge links (2596/2596 full chain; live getter reports a subset, never extra; 931 exact) | doc close ca818791; no PR |
| 2 I-5 sphere marker | REQUIRED (bounding shape; no oracle structure def is body-less); drift = the writer's default definition pair vs the oracle's catalog defs (the census-side AECC_NETWORK_PART_DEF gap) | recorded-form note a821648b; no PR |
| 3 M-3 block scope | NOT counting scope: the app counts the WHOLE table on app-authored files (oracle PN-2 21/21; built 5B/3A/s3 = total). Built-only real divergence: the app drops exactly the carried anonymous single-Solid3D records (PN-2 12; Q6fix 65 — 204−65=139 exact). Mechanism (member poison vs unreferenced-anon rule vs table wiring) unnamed — discriminating probe pending-blocked on the host dialog | probe staged + named follow-up; audit-note correction recorded here |
| 4 D-2 residual Profile-1 | CLOSED codec-side: header_units {6,1} == oracle ('Meters'); built decodes 6/1; compare reproduces the recorded verdict set | 12aa5fcf + 5010231c |

