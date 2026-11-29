# E-2 DRAWN-RINGS WRITER — runlog (packetfix5)

- Worker: D010, slot wt_f, branch `parity/packetfix5` = origin/parity/packetG
  (merge d2d2ef0e + wiring a1badb76 + data 290a2304). Base for E-2 ground.
- Binding: /tmp/opencode/worker_brief.md + dispatch. Disk at start: 57 GB free.
- Mission: close E-2 — the parcels family's last open item, named by packet G:
  **per-parcel face carry + record reuse** — each drawn ring its own parcel
  (no cell-splitting arrangement), parcel-segment records REUSED from the
  decoded set, WITHOUT the meet/split machinery.

## [start] 2026-11-29 — state

- `git fetch origin parity/packetG parity/packetfix2`; upstream fetch unreachable
  by the name `hakanaktt` (remote is `upstream`; `git fetch upstream` clean).
- `git checkout -B parity/packetfix5 origin/parity/packetG` @ 290a2304. Clean tree.
- Open PRs checked: #725/#728 still OPEN; #751-#753 open (cross-ref list per dispatch).

## [DESIGN] — recorded before coding (dispatch step 2)

### How the ORACLE stores overlapping drawn rings (evidence, all from
### corpus/manifests/assembly_1a.manifest.json + packet G)

- The census "AeccDbFace 57" = **records**, not container faces: AECC_PARCEL
  holds sites and parcels in one record form and the app shows both as
  AeccDbFace (the example's decode comment; packet G L3: built 224 = the meet
  writer's 223 parcel records + 1 site record — the app never added anything).
  Oracle = **1 site record + 56 parcel records**.
- The 56 parcel records each carry: name "" (all 56), site "Site 1", the
  **label point**, and the **drawn ring** (the record's graphic ring, closed,
  all 56 are 4-corner rectangles — the extents rectangle as the app sketched
  it, walked in stored order).
- The 102 AECC_PARCEL_SEGMENT records: edge ids **1..102 sequential**, all
  layer C-PROP-LINE, each its extents rectangle + label point.
- Ring→record incidence: exactly **3 of 56** rings equal a segment's extents
  rectangle exactly (parcel#10→record#10, #13→#16, #52→#11, 1-based) — the
  E-1 `ring_is_the_extents` rule fires for exactly those. The other 53 rings
  have NO matching record: the oracle's true boundaries are unions of lot
  lines whose true geometry lives in the container's node/edge tables — and
  the container is NOT decoded (graceful None), so the union incidence is
  structurally undecodable from the records. **The E-1 rule (adopt when the
  extents match) is the only structural record-reuse rule available.**
- The 56 drawn rings genuinely overlap as drawn: **233 of 1540** rectangle
  pairs overlap — yet the app stores 57 parcels / 102 records WITHOUT
  re-arranging into cells (the app census of the oracle proves the form).
- The container itself (AECC_FEATURE_STYLE, node/edge/face tables) is not
  part of any gate: not decoded, not compared. What must hold: the app opens
  the built file, audits clean, and censuses the records.

### The writer — `add_parcel_drawn_rings` (batch; named extension)

- **Batch, not per-ring**: `members_of` re-derives a container's face/parcel
  identity through `arrangement_of` → `build()` (site.rs:818), which
  cell-splits the drawn overlaps (56 rings → 224 cells ≠ our 57 faces) and
  would refuse the site on the second call. The drawn-rings form is therefore
  a SET form: one call places the whole drawn set on a fresh site's container.
  Signature: `add_parcel_drawn_rings(doc, site, rings: &[DrawnRing], layer)`,
  `DrawnRing { corners: Vec<Vector2>, label: Vector2 }` — **typed inputs =
  the decoded ring + its decoded label point** (D015: no raw passthrough; the
  create-form constants are `write_parcel`'s own — the WC64 default parcel
  style, the default parcel area label style — the same constants the other
  parcel writers carry).
- Validation: corners finite, ≥3, nonzero area; the ring's own `build()`
  refuses a self-crossing ring (the same refusal class as `add_lot_line_on`'s
  self-crossing gate).
- **Record adoption (E-1 generalized to the drawn set)**: a ring whose
  extents rectangle a decoded `AECC_PARCEL_SEGMENT` of THIS site's container
  carries (`ring_is_the_extents`, either direction, any start) joins **under
  that record** (member_record = the record's handle); every other ring takes
  the reserved recordless slot (E-1's shape). Each record adopted at most
  once. NO new segment record is ever written by this writer — the 102
  decoded records are REUSED, written once by `add_parcel_segment_record`
  (E-1, already bit-exact) BEFORE the parcels (the E-1 composition order).
- **Per-parcel face carry WITHOUT the split machinery**: the container's
  arrangement is NOT `build(all members)` (that cell-splits every crossing).
  Each ring is arranged ALONE (`build` on the single member → the outside
  face + its one inside face) and the per-ring arrangements are MERGED:
  nodes/edges/half-edges/outgoing concatenate in ring order (node ids
  offset), ring r's inside face is renumbered to face number r+2 (the
  outside face stays 1, ids 1..n+1, next n+2), vertex face components
  remapped (outside 1 stays, ring 2 → r+2), and the outside face keeps every
  ring's outer entries concatenated. **No crossing nodes, no split pieces:
  each drawn ring = exactly one face; neighbours overlap as drawn.**
- **The parcel record**: `write_parcel` — the same record form the plain
  writer uses (number, one face id, label, the graphic sketching the ring):
  number = next after the site's parcels (1..56 here), face = the ring's face
  id (2..57), label = the DECODED label point (typed input — not re-derived),
  graphic = the ring closed (corners + first repeated), rebuilt through
  `graphic_image` from the decoded corners (the #665 pattern — not copied
  bytes). Site record count: add_site's own 1 + 56 = **57 = oracle census**.

### Composition order & wiring (manifest-shape keyed, the eb6326e1/a1badb76 precedent)

- Segments first (E-1 order), then ONE `add_parcel_drawn_rings` call with all
  56 decoded rings in manifest order (face ids/numbers stable).
- Routing change in `examples/corpus_roundtrip.rs`: the composed multi-parcel
  shape (`parcel_segment` family present AND >1 parcel) — routed to
  `add_parcel_meeting` by packet G — now routes to the drawn-rings writer.
  **This branch matches Assembly-1a ONLY** (repo manifests: align_2/3/4 are
  1-parcel → E-1 `add_parcel_without_segment` unchanged; labels_parcels 54 +
  parcel_2c 11 carry NO parcel_segment family → solo `add_parcel` unchanged).
  `add_parcel_meeting` itself stays verbatim (#725) — a new entry point, not
  a replacement; its unit tests keep it alive.

### KNOWN RISK (named before the legs; the L2/L3 leg decides)

- The built container's edge table carries the 56 ring members (slot ids
  1..56) while the 102 standalone records carry edge ids 1..102 as decoded:
  ids 57..102 name no slot of ours (the oracle's container, not decoded, has
  ≥102 slots). Also the 3 adopted records' edge ids ≠ their slot positions
  (10,16,11 vs member positions 10,13,52). If the app repairs on that
  (audit ≠ 0 / census ≠), fallback design: also adopt the unmatched records
  as container members (their decoded extents rectangles as their edges,
  slot ids 1..102 matching the records' edge ids) with the 53 unmatched rings
  appended (155 slots) — the ring faces still loop their own edges. NOT
  built unless the primary form fails the app leg.
- Related known limitation: a drawn-rings site does not read back
  member-wise (`members_of` refuses — its `build()` re-derivation cell-splits
  the overlaps). Same for the app? Unknown — the app may or may not re-derive
  on open; packet G's app leg (fully planar container) showed no repair.

## [L1 Assembly-1a] 2026-11-29 ~10:1x UTC — THE GATE PASSES

- analyze: 13 families, census gate EXACT (13/13 incl. AeccDbFace 57,
  AECC_PARCEL_SEGMENT 102); the manifest REPRODUCES the committed
  corpus/manifests/assembly_1a.manifest.json byte-for-byte (only the source
  path differs). NOTE of record: analyze WRITES the manifest to its second
  argument — the first attempt overwrote the committed manifest; restored
  from git, re-run against a copy (no content change).
- build: **ZERO NOTEs** (packet G's meet build: 6 label-refusal NOTEs).
  Built 2287255 bytes.
- verify/ownership guard: leaked_members=0 leaked_into_layout=0 inserts 0/0.
- compare (built analysis vs oracle manifest):
  - **parcel 56/56 BIT-EXACT** (labels + drawn rings — packet G: 223≠56)
  - **parcel_segment 102/102 BIT-EXACT** (packet G: 152≠102)
  - **census AeccDbFace 57 == 57** (packet G: 224≠57)
  - 9 other families BIT-EXACT (arc 1, polyline3d 3, lwpolyline 136, line 1,
    block_record 40, site 1, profile 4, profile_view 2, alignment_label_group 4)
  - pre-existing only: alignment 2 last-ulp vertex pairs + curves[1..2]
    None≠arc (the recorded curve-fit gap); tin #11 retriangulation. Exactly
    packet E/G's recorded numbers.

## [L1 twins regression] — the E-1 single-parcel path BYTE-IDENTICAL

- Align-2 / Align-3 (E-1 `add_parcel_without_segment`): 0 build NOTEs;
  record-level IDENTICAL to a base build from origin/parity/packetG
  (compare method: analyze the built file on both branches, normalize the
  source path, full JSON equality — raw DWG bytes carry timestamps, so the
  file-level cmp is not the identity; packet precedent compares records).
  The only oracle-manifest diffs are the RECORDED pre-existing notes
  (parcel name "Parent_Tract"/label — the recorded parcel-name note — and
  tin #11).
- Labels-Parcels (solo path): 11 built / 43 refused — the recorded plain
  behavior, record-level IDENTICAL to base. Parcel-2C: 1 built / 10 refused
  — identical to base. `add_parcel_meeting` (#725) untouched; no corpus
  shape routes to it any more, the function and its tests stand.

## [SUITE] 2026-11-29 ~10:5x UTC

- packetfix5 (the verification lineage): **3455 passed / 0 failed** (82
  ignored, 342 test binaries, exit 0) — ≥ packet G's 3453 (+2 drawn-rings
  tests). Log: /tmp/opencode/e2_drawnrings/suite_full.log.
- PR branch parity/e2-drawn-rings (main + #728 + #725 + E-2): **3451 passed
  / 0 failed** (82 ignored, exit 0). Log: suite_prbranch3.log.
- clippy clean on the new code (one `unnecessary_option_map_or_else` fixed
  in `add_parcel_drawn_rings`; the crate's pre-existing notes untouched).
- NOTE of record: the #725 cherry-pick's first conflict resolution dropped
  `ring_is_the_extents`' closing braces — caught by the suite build
  (unclosed delimiter), repaired, and the repaired file verified
  BYTE-IDENTICAL to packetfix5's site.rs. The repair rides the PR as its
  own commit (81675c7e).

## [SHIP] — the atomic PR form (2026-11-29 ~11:1x UTC)

- House convention checked (#728/#725/#750/#754): fix PRs are src+docs-only
  branches off upstream/main; the packet lineages (parity/*) are fork-only
  verification. E-2 cannot go atomic off main alone (it sits on E-1 + #725,
  both OPEN) → **stacked PR**: branch `parity/e2-drawn-rings` =
  upstream/main + cherry-picked 56b499ac (E-1, #728) + 92356ec4 (#725,
  conflicts resolved exactly per the recorded d2d2ef0e recipe — union
  re-export lists; site.rs both writers, add_parcel_meeting adapted to
  E-1's add_lot_line_on signature) + the E-2 commit (src+docs only; the
  example hunk excluded — examples/corpus_roundtrip.rs is fork-only).
- Verification of the reconstructed stack: the PR branch's site.rs and
  arrangement.rs and docs/civil-write.md are **byte-identical** to the
  fully-verified packetfix5 versions; the two re-export lists add vs
  upstream/main exactly {DrawnRing, add_parcel_drawn_rings} +
  {add_parcel_meeting, add_parcel_segment_record, add_parcel_without_segment},
  nothing missing. NOTE of record: my first conflict resolution ate
  ring_is_the_extents' closing braces (caught by the suite build — unclosed
  delimiter); repaired and re-verified byte-identical against packetfix5.
- PR-branch suite: see below. Then push origin + gh pr create → hakanaktt/
  acadrust main, body = /tmp/opencode/e2_drawnrings/pr_body.md.


## [L2/L3] — PENDING-BLOCKED at first attempt; retried before ship

- Built file staged C:\Temp\corpus_built\packetfix5\Assembly-1a.dwg,
  attrib -r verified (only 'A') before the open.
- FIRST attempt 10:40 UTC: open_drawing → HOST_BUSY — the host queue is
  wedged by ANOTHER worker's job (job-36772-1, save_drawing, started
  10:19:52 UTC, blockedByDialog: true, an 'AutoCAD Message' only the user
  can dismiss). Per the brief's wedge rule: no retry-spam, no programmatic
  dismissal; get_job_status polled at 10:43, 10:52, 11:2x, 11:4x, 12:0x —
  still blocked. Codec-side work completed and the PR shipped with the leg
  disclosed pending; re-attempt before round end.

## [PR] — https://github.com/hakanaktt/acadrust/pull/757

- parity/e2-drawn-rings pushed (tip 81675c7e: E-2 + the brace fix);
  parity/packetfix5 pushed (the verification lineage: E-2 + wiring + data).
- One atomic PR vs upstream/main, stacked on #728 + #725 (declared in the
  body; carries their commits until they merge). Cross-references
  #725/#728/#751-#753/#665 + the packet G artifact.


