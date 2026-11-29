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
- [src+example fixes] (this commit).
