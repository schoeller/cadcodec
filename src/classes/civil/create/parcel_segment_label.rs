//! The parcel segment label (`AECC_PARCEL_SEGMENT_LABEL`,
//! `AeccDbParcelSegmentLabel`), written in the attached auto-label form the
//! application's "Add Labels" command stores (Assembly-1b/1c and
//! Project Management-1.dwg: 546 records over their lot lines; 2026-12-01
//! census + field-map round, artifacts `2026-12-01T03-1x_pslmcp` and
//! `2026-12-01T21-0x_gslcap_fieldmap`).
//!
//! # The body field map (the general segment label's shape, shifted)
//!
//! The record is the [`general segment label`](super::super::segment_labels)'s
//! family: the same head (`BL 80, 0, 80, 80, 0` + schema `0x10025F04`, all in
//! the bit-coded forms) and the same one-byte state word, then — with every
//! field from the ratio on displaced by exactly **81 bits** against the
//! general label's map (an 81-bit run the general label does not carry; both
//! maps' field spacings are identical: ratio → 254 bits → BD 0.025 → 66 →
//! BD 0.05 → 66 → next field) —
//!
//! ```text
//! [0..68)     head (shared)          [416..736)  constant 320 bits
//! [68..78)    state word BS 0x64     [736..802)  anchor point X (raw BD)
//! [78..205)   anchor run: ZERO on    [802..868)  anchor point Y (raw BD)
//!             129 of the 546 caps    [868..1046) constant 178 bits
//! [205..350)  constant 145 bits
//! [350..416)  RATIO BD = 0-based lot-line segment index + fraction
//! ```
//!
//! Evidence: all 546 attached records of the three auto-label drawings carry
//! the RATIO as a raw-form BD whose fraction is **exactly 0.5** (the auto
//! labels anchor lot-line midpoints) and whose integer part runs 0..14 — the
//! 0-based index into the labeled lot line's segments; the two constant BDs
//! read 0.025 and 0.05 at the shifted positions in all 546; the three
//! constant windows are bit-identical across all 546 records of all three
//! drawings. Rebuilding a record as head + state + zero anchor + constants +
//! the three decoded BDs reproduces **129 of 129** zero-anchor records
//! bit-exactly — that zero-anchor form is the create form written here.
//!
//! # The honest boundary
//!
//! * The 127-bit anchor run ([78..205)) is unnamed: 103 distinct values over
//!   Assembly-1b's 182 records, correlating with the labeled lot line but
//!   not derivable from it. The application itself stores zeros there on 129
//!   of the 546 records — this writer emits the zeroed form, an observed
//!   application output, and the application renders those labels.
//! * The state word's low bit (0x64 vs 0x65 — 26 of Assembly-1b's records)
//!   is unnamed; the create form written here is 0x64 (156 of 182).
//! * Survey-5B's 35 placed/moved parcel labels (states 0x20-0x2F, bodies
//!   1043..1253 bits with variable-length inserted runs, no 0.025/0.05
//!   constants anywhere in them) do not fit the map and are not written.
//!   The application's parcel AREA label is its own family:
//!   [`add_parcel_area_label`] writes the parcel face label the command
//!   stores (`AECC_PARCEL_FACE_LABEL` — 2026-12-13 user-click capture; the
//!   test reads it under `PARCELEDIT_CAP_DIR`). The segment family's own
//!   placed forms (state 0x20, Survey-5B) are not written.

use super::super::bits::Bits;
use super::super::parcel_segments::SCHEMA;
use super::sample_lines::arch;
use super::support::*;
use crate::entities::EntityCommon;
use crate::error::DxfError;
use crate::io::dwg::dwg_stream_writers::DwgMergedWriter;
use crate::types::Handle;
use crate::CadDocument;

/// The create path's state word: 0x64 on 156 of Assembly-1b's 182 attached
/// labels (the low bit set — 0x65 — on the other 26 is the unnamed "flipped"
/// form, not written here).
const STATE: u8 = 0x64;

/// The constant run between the zeroed anchor and the ratio ([205..350) of
/// the body; bit-identical in all 546 attached records of the three
/// auto-label drawings).
const CONST_ANCHOR_TAIL: &str = "0101010000010101000000000000000000000010111110000001000011111111111111111111111100000000010010000000101000000010000100110000100000000000000000010";

/// The constant run between the ratio and the anchor point ([416..736);
/// contains the two constant BDs 0.025 and 0.05 the family map predicts at
/// its shifted positions).
const CONST_STYLES: &str = "00000000001001000000010000100110000100000000000000000010100100000001010000000110100000010000000110001100000000001100001000000000010110110000000000110000100000101001010001110100000001101010001001101010011001100110011001100110011001100110011001100100111111001001101010011001100110011001100110011001100110011010100100111111";

/// The constant tail after the anchor point ([868..1046)).
const CONST_TAIL: &str = "1000100000010000011001110110100000000000000111100001101111011010000000000000011110100000010000011010010110100000000000000111100001110001011010000000000000011110001011111000000100";

/// Writes the class body: the shared head, the state word `state`, the
/// zeroed `anchor_zeros`-bit anchor run, the constants, and the three
/// raw-form BDs (ratio, anchor X, anchor Y). 1046 bits on the caps'
/// attached form (`state` 0x64, 127 anchor zeros); 1043 bits on the
/// application's placed area-label form (0x20, 124).
fn body(w: &mut DwgMergedWriter, state: u8, anchor_zeros: usize, ratio: f64, x: f64, y: f64) {
    for v in [80, 0, 80, 80, 0] {
        w.write_bit_long(v);
    }
    w.write_bit_long(SCHEMA as i32);
    bl_byte(w, state);
    bits(w, &"0".repeat(anchor_zeros)); // the anchor run: the zeroed create form
    bits(w, CONST_ANCHOR_TAIL);
    w.write_2bits(0);
    w.write_raw_double(ratio);
    bits(w, CONST_STYLES);
    w.write_2bits(0);
    w.write_raw_double(x);
    w.write_2bits(0);
    w.write_raw_double(y);
    bits(w, CONST_TAIL);
}

/// Adds a parcel segment label on the lot line `labeled`: it anchors the
/// lot line's segment `segment_index` (0-based) at `fraction` (in `[0, 1)`
/// of that segment's length), carries the label collector styles `style` and
/// `alt` (the application stores the drawing's two collector styles in every
/// label), and its text anchor sits at `position` (drawing units; the
/// application's auto labels put it at the segment's midpoint). `layer`
/// (layer "0" when `None`) must exist.
///
/// The record is the attached auto-label create form: the zeroed anchor run
/// and state word 0x64, as in 129 of the caps' 546 attached records. The
/// moved/flipped forms (non-zero anchor runs, state 0x65, Survey-5B's
/// placed labels) are not written.
#[expect(clippy::too_many_arguments, reason = "public API: grouping the arguments into a struct would break callers")]
pub fn add_parcel_segment_label(
    doc: &mut CadDocument,
    labeled: Handle,
    style: Handle,
    alt: Handle,
    segment_index: usize,
    fraction: f64,
    position: (f64, f64),
    layer: Option<&str>,
) -> Result<Handle, DxfError> {
    if !fraction.is_finite() || !(0.0..1.0).contains(&fraction) {
        return Err(invalid(
            "the fraction along the lot line's segment must be finite and in [0, 1)",
        ));
    }
    if segment_index > i32::MAX as usize {
        return Err(invalid("the segment index overflows the ratio's integer part"));
    }
    if !position.0.is_finite() || !position.1.is_finite() {
        return Err(invalid("the label position must be finite"));
    }
    arch(doc, labeled)
        .filter(|a| a.dxf_name == "AECC_PARCEL_SEGMENT")
        .ok_or_else(|| invalid("the labeled entity is not a parcel segment (lot line)"))?;
    for (handle, what) in [(style, "label style"), (alt, "alternate label style")] {
        object(doc, handle)
            .filter(|o| o.dxf_name == "AECC_LABEL_COLLECTOR_STYLE")
            .ok_or_else(|| invalid(format!("the {what} is not a label collector style").as_str()))?;
    }
    let handle = doc.allocate_handle();
    let layer = layer.unwrap_or("0");
    let layer_handle = doc
        .layers
        .get(layer)
        .map(|l| l.handle)
        .ok_or_else(|| invalid("layer does not exist"))?;
    let common = EntityCommon {
        handle,
        owner_handle: doc.header.model_space_block_handle,
        layer: layer.into(),
        layer_handle: Some(layer_handle),
        ..EntityCommon::default()
    };
    put_entity(
        doc,
        "AECC_PARCEL_SEGMENT_LABEL",
        common,
        |w| body(w, STATE, 127, segment_index as f64 + fraction, position.0, position.1),
        Body {
            // The caps' nine slots: the labeled lot line (soft pointer), the
            // label itself (hard pointer, slot 4 — every observed label
            // stores itself there), the two collector styles (hard
            // pointers, slots 7/8), the rest null in the caps' kinds.
            refs: vec![
                soft_pointer(0),
                soft_pointer(0),
                soft_pointer(labeled.value()),
                hard_pointer(0),
                hard_pointer(handle.value()),
                soft_pointer(0),
                hard_pointer(0),
                hard_pointer(style.value()),
                hard_pointer(alt.value()),
            ],
            strings: vec![
                "AeccImpParcelSegmentLabel".into(),
                String::new(),
                String::new(),
                String::new(),
            ],
        },
    )
}

/// The parcel area label's create form's state word: `0x20` on the
/// application's `AECC_PARCEL_FACE_LABEL` birth record (the 2026-12-13
/// user-click parcel stages; the same state word the segment family's
/// placed form carries).
const FACE_STATE: u8 = 0x20;

/// The create form's zeroed anchor run: 125 bits on the application's
/// birth record (the moved form inserts its 200-bit run ahead of the
/// first constant window, it does not widen this run).
const FACE_ANCHOR_ZEROS: usize = 125;

/// The birth form's 148-bit carried window between the zeroed anchor
/// and the second form word (bit-identical across the capture's three
/// layouts: the move inserts its run after it, the wide form widens the
/// other window).
const FACE_C1: &str = "1010100000101010000000000000000000000101111100000010000111111111111111111111111000000000100100000001100000000001000000000011100000000000000000000010";

/// The birth form's 72-bit carried window ahead of the text metrics.
const FACE_C2: &str = "100100000001000011001010110100000000000000111101010001010100000001101010";

/// The birth form's carried 22-bit tail (after the text metrics and the
/// anchor point).
const FACE_TAIL: &str = "1000001011111000000100";

/// The face label's text metrics in the create form: the same constant
/// BD pair the segment family carries (0.025 text height, 0.05 text
/// gap) — identical on both birth records of the capture.
const FACE_TEXT_HEIGHT: f64 = 0.025;
const FACE_TEXT_GAP: f64 = 0.05;

/// Writes the parcel area label's class body: the family head (the
/// segment family's head, BL 80, 0, 80, 80, 0 + schema), the form word
/// and state `0x20`, the 125-bit zeroed anchor run, the carried
/// windows, and the four raw-form BDs (text height, text gap, anchor X,
/// anchor Y). 711 bits, the application's birth record.
fn face_body(w: &mut DwgMergedWriter, x: f64, y: f64) {
    for v in [80, 0, 80, 80, 0] {
        w.write_bit_long(v);
    }
    w.write_bit_long(SCHEMA as i32);
    w.write_2bits(1);
    w.write_byte(FACE_STATE);
    bits(w, &"0".repeat(FACE_ANCHOR_ZEROS)); // the anchor run: the zeroed create form
    bits(w, FACE_C1);
    w.write_2bits(2);
    bits(w, FACE_C2);
    for value in [FACE_TEXT_HEIGHT, FACE_TEXT_GAP, x, y] {
        w.write_2bits(0);
        w.write_raw_double(value);
    }
    bits(w, FACE_TAIL);
}

/// The face label's birth-form class body, read back out of the class
/// stream `start..end` (the create form's map; the moved form's 200-bit
/// run and the wide form's widened window are not read here — they are
/// the edit writers' forms, not the create form this module writes).
#[derive(Debug)]
struct FaceBirth {
    anchor: (f64, f64),
}

impl FaceBirth {
    fn read(data: &[u8], start: usize, end: usize) -> Option<Self> {
        let mut r = Bits::new(data, start, end);
        r.skip(68)?; // the family head (BL 80, 0, 80, 80, 0 + schema, structured)
        if r.bits_value(2)? != 1 || r.raw_short_byte()? != FACE_STATE {
            return None;
        }
        for _ in 0..FACE_ANCHOR_ZEROS {
            if r.bit()? {
                return None; // the zeroed create form only
            }
        }
        r.skip(148)?; // FACE_C1, checked by the re-encode below
        if r.bits_value(2)? != 2 {
            return None;
        }
        r.skip(72)?; // FACE_C2
        let bd = |r: &mut Bits| -> Option<f64> {
            (r.bits_value(2)? == 0).then_some(())?;
            r.raw_double()
        };
        let text_height = bd(&mut r)?;
        let text_gap = bd(&mut r)?;
        let anchor = (bd(&mut r)?, bd(&mut r)?);
        r.skip(22)?; // FACE_TAIL
        (r.remaining() == 0
            && text_height.to_bits() == FACE_TEXT_HEIGHT.to_bits()
            && text_gap.to_bits() == FACE_TEXT_GAP.to_bits())
            .then_some(Self { anchor })
    }
}

/// Reads the parcel area label `label` (the `AECC_PARCEL_FACE_LABEL`
/// family) in the create form this module writes and qualifies it: the
/// record must decode to the birth layout (five references, state
/// `0x20`, the zeroed anchor run, the carried windows, the constant
/// text metrics) and its class body must re-encode bit for bit from the
/// decoded values — a refusal leaves the drawing untouched.
///
/// Refused, by name: a `label` that is not found or not a face label
/// (including the sibling `AECC_PARCEL_SEGMENT_LABEL` records — not
/// this family); a body that is not the birth form (the moved form's
/// 200-bit run and the wide form's eight references are the edit
/// writers' forms); a non-zero anchor run or another state word; a body
/// that does not re-encode bit for bit.
fn qualified_face_label(doc: &CadDocument, label: Handle) -> Result<FaceBirth, DxfError> {
    let Some(crate::entities::EntityType::Extended(x)) = doc.get_entity(label) else {
        return Err(invalid("the parcel area label was not found"));
    };
    let crate::entities::extended_entity::ExtendedEntityData::Arch(a) = &x.data else {
        return Err(invalid("the record is not a parcel area label"));
    };
    if a.dxf_name != "AECC_PARCEL_FACE_LABEL" {
        return Err(invalid(
            "the record is not a parcel area label (this family is the AECC_PARCEL_FACE_LABEL the application's PARCEL AREA command stores; the AECC_PARCEL_SEGMENT_LABEL records are not this family)",
        ));
    }
    if a.typed_handles().len() != 5 {
        return Err(invalid(
            "the parcel area label's body is not the birth form this crate writes (five references; the moved form's seven and the wide form's eight are not the create form)",
        ));
    }
    let (data, start, end) = a
        .main_stream()
        .ok_or_else(|| invalid("the parcel area label's class body is not readable"))?;
    let birth = FaceBirth::read(data, start, end)
        .ok_or_else(|| invalid("the parcel area label's body is not the birth form this crate writes (a non-zero anchor run, another state word or a foreign window is refused)"))?;
    let mut w = DwgMergedWriter::new(crate::io::dwg::DwgVersion::AC24, crate::types::DxfVersion::AC1032);
    face_body(&mut w, birth.anchor.0, birth.anchor.1);
    w.main_mut().flush();
    let bits = usize::try_from(w.main().position_in_bits()).unwrap_or(usize::MAX);
    let out = w.main().buffer();
    let nbits = end - start;
    let same = bits >= nbits
        && (0..nbits)
            .all(|i| (out[i / 8] >> (7 - i % 8)) & 1 == (data[(start + i) / 8] >> (7 - (start + i) % 8)) & 1);
    if !same {
        return Err(invalid(
            "the parcel area label's record does not re-encode bit for bit from its decoded values",
        ));
    }
    Ok(birth)
}

/// Adds a parcel AREA label on the parcel `parcel` — the application's
/// PARCEL AREA command's record (`AECC_PARCEL_FACE_LABEL`,
/// `AeccDbParcelFaceLabel`): the label names the parcel's area, carries
/// the label collector style `style` (the record's one style slot; this
/// family stores no alternate style and no segment ratio), and its text
/// anchor sits at `position` (drawing units). `layer` (layer "0" when
/// `None`) must exist. The written form is the application's birth
/// record: state word `0x20`, the 125-bit zeroed anchor run, the
/// carried windows, the constant text metrics (0.025/0.05), five
/// references (two nulls, the parcel soft and hard, the style hard).
///
/// Proof: the written record's class body equals the application's
/// birth record bit for bit (the captured 2026-12-13 user-click parcel
/// stages; the test reads the captured drawing under `PARCELEDIT_CAP_DIR`
/// — no captured bytes in the repository), and every written value reads
/// back through [`qualified_face_label`].
///
/// The named boundary: only this birth form is written. The moved form's
/// 200-bit run (the drag), the wide form's eight references and the
/// segment label family's records are not written here.
pub fn add_parcel_area_label(
    doc: &mut CadDocument,
    parcel: Handle,
    style: Handle,
    position: (f64, f64),
    layer: Option<&str>,
) -> Result<Handle, DxfError> {
    if !position.0.is_finite() || !position.1.is_finite() {
        return Err(invalid("the label position must be finite"));
    }
    arch(doc, parcel)
        .filter(|a| a.dxf_name == "AECC_PARCEL")
        .ok_or_else(|| invalid("the labeled entity is not a parcel (AECC_PARCEL)"))?;
    object(doc, style)
        .filter(|o| o.dxf_name == "AECC_LABEL_COLLECTOR_STYLE")
        .ok_or_else(|| invalid("the style is not a label collector style"))?;
    let layer = layer.unwrap_or("0");
    let layer_handle = doc
        .layers
        .get(layer)
        .map(|l| l.handle)
        .ok_or_else(|| invalid("layer does not exist"))?;
    let handle = doc.allocate_handle();
    let common = EntityCommon {
        handle,
        owner_handle: doc.header.model_space_block_handle,
        layer: layer.into(),
        layer_handle: Some(layer_handle),
        ..EntityCommon::default()
    };
    let made = put_entity(
        doc,
        "AECC_PARCEL_FACE_LABEL",
        common,
        |w| face_body(w, position.0, position.1),
        Body {
            refs: vec![
                soft_pointer(0),
                soft_pointer(0),
                soft_pointer(parcel.value()),
                hard_pointer(style.value()),
                hard_pointer(parcel.value()),
            ],
            strings: vec![
                "AeccImpParcelFaceLabel".into(),
                String::new(),
                String::new(),
                String::new(),
            ],
        },
    )?;
    // The read-back gate: the record must qualify through this crate's
    // own reader (the birth form, the anchor at the given position) —
    // anything else is removed again, all-or-nothing.
    let read_back = qualified_face_label(doc, made);
    match read_back {
        Ok(birth) if birth.anchor == position => Ok(made),
        Ok(_) => {
            doc.remove_entity(made);
            Err(invalid(
                "the written area label's anchor does not read back at the given position",
            ))
        }
        Err(e) => {
            doc.remove_entity(made);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classes::civil::SegmentLabelKind;
    use crate::io::dwg::{dwg_stream_readers::object_reader::DwgObjectReader, DwgReader, DwgWriter};
    use crate::types::{DxfVersion, Vector2};
    use std::fmt::Write as _;

    /// The class body's opening: the family head's six bit-coded words.
    fn head_bits() -> String {
        let bl = |v: u32, s: &mut String| match v {
            0 => s.push_str("10"),
            _ if v < 256 => {
                s.push_str("01");
                write!(s, "{v:08b}").unwrap();
            }
            _ => {
                s.push_str("00");
                for b in v.to_le_bytes() {
                    write!(s, "{b:08b}").unwrap();
                }
            }
        };
        let mut s = String::new();
        for v in [80u32, 0, 80, 80, 0, SCHEMA] {
            bl(v, &mut s);
        }
        s
    }

    /// One raw bit of `raw` at absolute bit position `p`.
    fn at(raw: &[u8], p: usize) -> u8 {
        (raw[p / 8] >> (7 - p % 8)) & 1
    }

    /// The body's expected bit string (the write order of [`body`], as bits).
    fn expected_body(ratio: f64, x: f64, y: f64) -> String {
        let mut s = head_bits();
        write!(s, "01{STATE:08b}").unwrap();
        s.push_str(&"0".repeat(127));
        s.push_str(CONST_ANCHOR_TAIL);
        for (i, value) in [ratio, x, y].into_iter().enumerate() {
            if i == 1 {
                s.push_str(CONST_STYLES);
            }
            s.push_str("00");
            for b in value.to_le_bytes() {
                write!(s, "{b:08b}").unwrap();
            }
        }
        s.push_str(CONST_TAIL);
        s
    }

    /// A drawing with a site holding one lot line and two stand-in
    /// collector styles.
    fn setup() -> (CadDocument, Handle, Handle, Handle) {
        let mut doc = CadDocument::new();
        doc.version = DxfVersion::AC1032;
        let site = crate::classes::civil::add_site(&mut doc, "Site 1", "").unwrap();
        let (lot, _) = crate::classes::civil::add_lot_line(
            &mut doc,
            site,
            &[
                (Vector2::new(0.0, 0.0), 0.0),
                (Vector2::new(100.0, 0.0), 0.0),
                (Vector2::new(100.0, 80.0), 0.0),
                (Vector2::new(0.0, 80.0), 0.0),
            ],
            true,
            None,
        )
        .unwrap();
        let style = stub_style(&mut doc);
        let alt = stub_style(&mut doc);
        (doc, lot, style, alt)
    }

    /// A stub label collector style: a test only needs an object of the
    /// class to reference.
    fn stub_style(doc: &mut CadDocument) -> Handle {
        let handle = doc.allocate_handle();
        put_object(
            doc,
            "AECC_LABEL_COLLECTOR_STYLE",
            handle,
            Handle::new(0),
            vec![],
            |w| w.write_bit_long(0),
            Body {
                refs: vec![],
                strings: vec![],
            },
        )
        .unwrap();
        handle
    }

    /// The class-body bits of the label at `handle`, via the shipped
    /// framing (read_raw_record → read_common_entity_data).
    fn body_bits(doc: &CadDocument, handle: Handle) -> (String, usize) {
        let a = arch(doc, handle).unwrap();
        let raw = a.raw_dwg_data.as_ref().unwrap();
        let objects =
            DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, Default::default()).unwrap();
        let (_tc, mut reader) = objects
            .read_raw_record(raw, a.dwg_handle_bits)
            .expect("record opens");
        let common = objects.read_common_entity_data(&mut reader, _tc);
        reader.set_ref_handle(common.common.handle);
        let start = reader.position_in_bits() as usize;
        let end = start + reader.main_remaining_bits() as usize;
        (
            (start..end)
                .map(|p| char::from(b'0' + ((raw[p / 8] >> (7 - p % 8)) & 1)))
                .collect(),
            end - start,
        )
    }

    /// Asserts bit-string equality with a first-diff diagnostic.
    fn assert_bits_eq(actual: &str, expected: &str) {
        if actual == expected {
            return;
        }
        let d = actual
            .bytes()
            .zip(expected.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(actual.len().min(expected.len()));
        let stop_a = usize::min(d + 40, actual.len());
        let stop_e = usize::min(d + 40, expected.len());
        panic!(
            "bodies differ: actual {} bits, expected {} bits, first diff at bit {d}\nactual  [{d}..{stop_a}]: {}\nexpected[{d}..{stop_e}]: {}",
            actual.len(),
            expected.len(),
            &actual[d..stop_a],
            &expected[d..stop_e],
        );
    }

    #[test]
    fn writes_the_create_form_and_reads_it_back() {
        let (mut doc, lot, style, alt) = setup();
        let h = add_parcel_segment_label(
            &mut doc, lot, style, alt, 0, 0.5, (50.0, -2.0), None,
        )
        .unwrap();
        let (bits, size) = body_bits(&doc, h);
        assert_eq!(size, 1046, "the create form is the caps' attached size");
        assert_bits_eq(&bits, &expected_body(0.5, 50.0, -2.0));
        // The shipped reader decodes it, in memory and after a save/reopen.
        let label = |doc: &CadDocument| {
            arch(doc, h)
                .unwrap()
                .segment_label()
                .map(|l| (l.kind, l.state, l.labeled, l.self_reference, l.label_style, l.alt_label_style))
        };
        assert_eq!(
            label(&doc),
            Some((
                SegmentLabelKind::ParcelSegment,
                0x64,
                lot.value(),
                h.value(),
                style.value(),
                alt.value()
            ))
        );
        let path = std::env::temp_dir().join(format!("civil-psl-{}.dwg", std::process::id()));
        DwgWriter::write_to_file(&path, &doc).unwrap();
        let back = DwgReader::from_file(&path).unwrap().read().unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(label(&back), label(&doc));
        let (bits_back, _) = body_bits(&back, h);
        assert_eq!(bits_back, bits, "the body survives the save/reopen bit-exactly");
    }

    #[test]
    fn refusals() {
        let (mut doc, lot, style, alt) = setup();
        // a fraction outside [0, 1)
        add_parcel_segment_label(&mut doc, lot, style, alt, 0, 1.0, (0.0, 0.0), None).unwrap_err();
        add_parcel_segment_label(&mut doc, lot, style, alt, 0, -0.25, (0.0, 0.0), None).unwrap_err();
        // a non-lot-line labeled entity (the style is not one)
        add_parcel_segment_label(&mut doc, style, style, alt, 0, 0.5, (0.0, 0.0), None).unwrap_err();
        // a labeled entity that does not exist
        add_parcel_segment_label(&mut doc, Handle::new(0xDEAD), style, alt, 0, 0.5, (0.0, 0.0), None).unwrap_err();
        // styles that are not collector styles (the lot line is an entity)
        add_parcel_segment_label(&mut doc, lot, lot, alt, 0, 0.5, (0.0, 0.0), None).unwrap_err();
        add_parcel_segment_label(&mut doc, lot, style, lot, 0, 0.5, (0.0, 0.0), None).unwrap_err();
        // a non-finite position
        add_parcel_segment_label(&mut doc, lot, style, alt, 0, 0.5, (f64::NAN, 0.0), None).unwrap_err();
        // a layer that does not exist
        add_parcel_segment_label(&mut doc, lot, style, alt, 0, 0.5, (0.0, 0.0), Some("nope")).unwrap_err();
    }

    #[test]
    fn a_second_segment_index_lands_in_the_ratio() {
        let (mut doc, lot, style, alt) = setup();
        let h = add_parcel_segment_label(&mut doc, lot, style, alt, 2, 0.25, (1.0, 2.0), None).unwrap();
        let (bits, _) = body_bits(&doc, h);
        assert_bits_eq(&bits, &expected_body(2.25, 1.0, 2.0));
        // the reader gives the segment, the fraction and the anchor back
        let place = arch(&doc, h).unwrap().parcel_segment_label_place().unwrap();
        assert_eq!((place.segment, place.fraction, place.anchor.x, place.anchor.y), (2, 0.25, 1.0, 2.0));
    }

    /// The corpus pin: every attached auto-label record of the three
    /// auto-label drawings decodes at the shifted map (state word, ratio =
    /// index + exactly 0.5, the 0.025/0.05 constants), and every zeroed
    /// anchor run rebuilds bit-exactly from the create form's fields —
    /// the same bytes this writer emits for the decoded values.
    #[test]
    fn the_attached_create_form_rebuilds_the_caps_zero_anchor_records() {
        let dir = match std::env::var_os("ACADRUST_CIVIL_TUTORIALS_DIR") {
            Some(dir) => std::path::PathBuf::from(dir),
            None => return,
        };
        let raw_bd = |value: f64| {
            let mut s = String::from("00");
            for b in value.to_le_bytes() {
                write!(s, "{b:08b}").unwrap();
            }
            s
        };
        let objects =
            DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, Default::default()).unwrap();
        for name in ["Assembly-1b.dwg", "Assembly-1c.dwg", "Project Management-1.dwg"] {
            let path = dir.join(name);
            if !path.exists() {
                continue;
            }
            let doc = DwgReader::from_file(&path).unwrap().read().unwrap();
            let mut records = 0;
            let mut ratio_fits = 0;
            let mut constants_fit = 0;
            let mut rebuilt = 0;
            let mut zero_anchor = 0;
            for e in doc.entities() {
                let a = match e {
                    crate::entities::EntityType::Extended(x) => match &x.data {
                        crate::entities::extended_entity::ExtendedEntityData::Arch(a)
                            if a.dxf_name == "AECC_PARCEL_SEGMENT_LABEL" => a,
                        _ => continue,
                    },
                    _ => continue,
                };
                records += 1;
                let raw = a.raw_dwg_data.as_ref().unwrap();
                let (_tc, mut reader) = objects
                    .read_raw_record(raw, a.dwg_handle_bits)
                    .expect("record opens");
                let common = objects.read_common_entity_data(&mut reader, _tc);
                reader.set_ref_handle(common.common.handle);
                let start = reader.position_in_bits() as usize;
                let run = |off: usize, len: usize| -> String {
                    (start + off..start + off + len)
                        .map(|p| char::from(b'0' + ((raw[p / 8] >> (7 - p % 8)) & 1)))
                        .collect()
                };
                // the family head and the state word's form
                if run(0, 68) != head_bits() || run(68, 2) != "01" {
                    continue;
                }
                let mut state = 0u8;
                for i in 0..8 {
                    state = (state << 1) | at(raw, start + 70 + i);
                }
                // the shifted map's three BDs: ratio at 350, anchor at 736/802
                let double = |off: usize| -> Option<f64> {
                    (run(off, 2) == "00").then(|| {
                        let mut b = [0u8; 8];
                        for (i, byte) in b.iter_mut().enumerate() {
                            *byte = at(raw, start + off + 2 + i * 8);
                            for k in 1..8 {
                                *byte = (*byte << 1) | at(raw, start + off + 2 + i * 8 + k);
                            }
                        }
                        f64::from_le_bytes(b)
                    })
                };
                let (Some(ratio), Some(x), Some(y)) = (double(350), double(736), double(802))
                else {
                    continue;
                };
                // the fraction is the lot-line midpoint: 0.5 to within f64
                // rounding (bit-exact 0.5 on the low indexes; a few ULP once
                // index + fraction rounds)
                if ratio >= 0.0 && (ratio - ratio.floor() - 0.5).abs() < 1e-9 {
                    ratio_fits += 1;
                } else {
                }
                if run(604, 66) == raw_bd(0.025) && run(670, 66) == raw_bd(0.05) {
                    constants_fit += 1;
                }
                if run(78, 127).chars().all(|c| c == '0') {
                    zero_anchor += 1;
                    if run(0, 1046) == expected_body(ratio, x, y) && state == STATE {
                        rebuilt += 1;
                    }
                }
            }
            assert_eq!(records, 182, "{name}: the census's record count");
            assert_eq!(ratio_fits, 182, "{name}: every record's ratio is index + 0.5");
            assert_eq!(constants_fit, 182, "{name}: the 0.025/0.05 constants");
            assert_eq!(rebuilt, zero_anchor, "{name}: every zero-anchor record rebuilds");
            assert!(rebuilt >= 40, "{name}: the zeroed create form is attested");
        }
    }

    /// The face label's birth-form body's expected bit string (the write
    /// order of [`face_body`], as bits).
    fn expected_face_body(x: f64, y: f64) -> String {
        let mut s = head_bits();
        s.push_str("0100100000"); // the form word (2 bits = 1) + the state byte 0x20
        s.push_str(&"0".repeat(FACE_ANCHOR_ZEROS));
        s.push_str(FACE_C1);
        s.push_str("10");
        s.push_str(FACE_C2);
        for value in [FACE_TEXT_HEIGHT, FACE_TEXT_GAP, x, y] {
            s.push_str("00");
            for b in value.to_le_bytes() {
                write!(s, "{b:08b}").unwrap();
            }
        }
        s.push_str(FACE_TAIL);
        s
    }

    /// A drawing with a site holding one parcel and one stand-in collector
    /// style: the area label's typed inputs.
    fn setup_parcel() -> (CadDocument, Handle, Handle) {
        let mut doc = CadDocument::new();
        doc.version = DxfVersion::AC1032;
        let site = crate::classes::civil::add_site(&mut doc, "Site 1", "").unwrap();
        let parcel = crate::classes::civil::add_parcel(
            &mut doc,
            site,
            &[
                Vector2::new(0.0, 0.0),
                Vector2::new(100.0, 0.0),
                Vector2::new(100.0, 80.0),
                Vector2::new(0.0, 80.0),
            ],
            None,
        )
        .unwrap();
        let style = stub_style(&mut doc);
        (doc, parcel, style)
    }

    /// The written area label equals the application's parcel face label
    /// record bit for bit: the captured PARCEL AREA birth record's class
    /// body (the state word, the zeroed anchor run, the carried windows,
    /// the constant text metrics, the anchor point) and its reference
    /// slots and texts, rebuilt from the shipped reader's own typed
    /// values. The captured drawing is read under `PARCELEDIT_CAP_DIR` —
    /// no captured bytes in the repository.
    #[test]
    fn the_area_labels_create_form_equals_the_application_s_record() {
        let Some(dir) = std::env::var_os("PARCELEDIT_CAP_DIR").map(std::path::PathBuf::from) else {
            return;
        };
        let doc = DwgReader::from_file(dir.join("P0_parcelarea_0.dwg")).unwrap().read().unwrap();
        let app = doc
            .entities()
            .filter_map(|e| match e {
                crate::entities::EntityType::Extended(x) => match &x.data {
                    crate::entities::extended_entity::ExtendedEntityData::Arch(a)
                        if a.dxf_name == "AECC_PARCEL_FACE_LABEL" && a.typed_handles().len() == 5 =>
                    {
                        Some((x.common.handle, a.clone()))
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(app.len(), 1, "the capture holds exactly one birth-form area label");
        let (app_handle, a) = &app[0];
        // The shipped reader qualifies the application's record: the birth
        // form, and its class body re-encodes bit for bit from the decoded
        // values (the carried windows against the record's own bits).
        let birth = qualified_face_label(&doc, *app_handle).unwrap();
        // Rebuild from the typed inputs the shipped reader gives.
        let (mut doc, parcel, style) = setup_parcel();
        let made = add_parcel_area_label(&mut doc, parcel, style, birth.anchor, None).unwrap();
        let (bits, size) = body_bits(&doc, made);
        assert_eq!(size, 711, "the birth form is the application's size");
        // The application's class body, bit for bit.
        let app_raw = a.raw_dwg_data.as_ref().unwrap();
        let objects =
            DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, Default::default()).unwrap();
        let (_tc, mut reader) = objects
            .read_raw_record(app_raw, a.dwg_handle_bits)
            .expect("record opens");
        let common = objects.read_common_entity_data(&mut reader, _tc);
        reader.set_ref_handle(common.common.handle);
        let start = reader.position_in_bits() as usize;
        let end = start + reader.main_remaining_bits() as usize;
        let app_bits: String = (start..end)
            .map(|p| char::from(b'0' + ((app_raw[p / 8] >> (7 - p % 8)) & 1)))
            .collect();
        assert_bits_eq(&bits, &app_bits);
        assert_bits_eq(&bits, &expected_face_body(birth.anchor.0, birth.anchor.1));
        // The reference slots: same five slots, same types; the parcel
        // slots (soft 2, hard 4) and the style slot (hard 3) carry each
        // record's own values, the other two slots null in both.
        let app_refs: Vec<(u64, u8)> =
            a.typed_handles().iter().map(|r| (r.0, r.1)).collect();
        let our_refs: Vec<(u64, u8)> = arch(&doc, made)
            .unwrap()
            .typed_handles()
            .iter()
            .map(|r| (r.0, r.1))
            .collect();
        let subst = |mut refs: Vec<(u64, u8)>| {
            refs[2].0 = 100;
            refs[3].0 = 300;
            refs[4].0 = 100;
            refs
        };
        assert_eq!(subst(our_refs), subst(app_refs), "same slots and types");
        assert_eq!(
            arch(&doc, made).unwrap().decode().strings,
            a.decode().strings,
            "same texts"
        );
    }

    /// The area label reads back what it writes — in memory and after a
    /// file round trip — and refuses, by name, what it does not derive:
    /// non-parcel targets, non-collector styles, a non-finite position, a
    /// missing layer; the segment family's records are not this family.
    #[test]
    fn the_area_label_reads_back_and_refuses() {
        let (mut doc, parcel, style) = setup_parcel();
        let position = (10.25, -4.5);
        let h = add_parcel_area_label(&mut doc, parcel, style, position, None).unwrap();
        let birth = qualified_face_label(&doc, h).unwrap();
        assert_eq!(birth.anchor, position, "the anchor reads back at the position");
        let refs: Vec<(u64, u8)> = arch(&doc, h)
            .unwrap()
            .typed_handles()
            .iter()
            .map(|r| (r.0, r.1))
            .collect();
        assert_eq!(
            refs,
            vec![
                (0, 4),
                (0, 4),
                (parcel.value(), 4),
                (style.value(), 5),
                (parcel.value(), 5),
            ],
            "the birth form's five reference slots"
        );
        let path = std::env::temp_dir().join(format!("civil-pal-{}.dwg", std::process::id()));
        DwgWriter::write_to_file(&path, &doc).unwrap();
        let back = DwgReader::from_file(&path).unwrap().read().unwrap();
        std::fs::remove_file(&path).unwrap();
        let (bits, size) = body_bits(&back, h);
        assert_eq!(size, 711);
        assert_bits_eq(&bits, &expected_face_body(position.0, position.1));
        assert!(matches!(qualified_face_label(&back, h), Ok(b) if b.anchor == position));
        // The segment family's records are not this family: the shipped
        // reader refuses the attached form's label by name.
        let (mut seg_doc, lot, seg_style, seg_alt) = setup();
        let seg = add_parcel_segment_label(
            &mut seg_doc, lot, seg_style, seg_alt, 0, 0.5, (0.0, 0.0), None,
        )
        .unwrap();
        assert!(qualified_face_label(&seg_doc, seg)
            .unwrap_err()
            .to_string()
            .contains("not a parcel area label"));
        // The refusals, each naming what it refused.
        let err = |r: Result<Handle, DxfError>| r.unwrap_err().to_string();
        assert!(err(add_parcel_area_label(&mut doc, style, style, position, None)).contains("not a parcel"));
        assert!(err(add_parcel_area_label(&mut doc, parcel, parcel, position, None)).contains("label collector style"));
        assert!(err(add_parcel_area_label(&mut doc, parcel, style, (f64::NAN, 0.0), None)).contains("finite"));
        assert!(err(add_parcel_area_label(&mut doc, parcel, style, (f64::INFINITY, 0.0), None)).contains("finite"));
        assert!(err(add_parcel_area_label(&mut doc, parcel, style, position, Some("no-such-layer"))).contains("layer"));
    }
}
