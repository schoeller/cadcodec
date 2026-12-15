//! The pressure pipe label's writers — the application's creation,
//! restyle, drag and deletion of an `AECC_PRESSURE_PIPE_LABEL` (the
//! `pnlctrl` stages of the userclicks5 corpus,
//! `FIELD_MAP_PNLCTRL.md` in the anchpnl lane; the deletion also
//! proven on the `mcpthree` corpus, whose forms the reader reads
//! beside the `pnlctrl` ones).
//!
//! What the writers derive is only what the records state: the
//! self-handle word ([`super::super::pressure_pipe_labels::
//! self_handle_word`]), the anchor, the leader rectangle and the
//! reference stream — including the style reference whose encoding is
//! the record's own (bytes 552 to the tail: `(code<<4|count)` + the
//! handle's big-endian bytes, absolute form). The label-private
//! caches follow nothing on record — the x/y leader caches (bytes
//! 464–480), the per-label tail byte (551) — so:
//!
//! * the create writer carries a caller-supplied creation-form
//!   template body (the family-A `run` pattern scaled to a body) and
//!   derives only the stated regions; the record's framing head (the
//!   string-stream flag and size MCs before the references) is the
//!   template's, carried verbatim;
//! * the restyle writer takes the new placement and style and
//!   re-encodes the style reference at its bit window (provable bit
//!   for bit: P4's record with P8's inputs is P8's body, and back);
//! * the position writer refuses by name: the drag-cache field
//!   (bytes 414–424, variable length) and the leader y-cache change
//!   with the drag through encodings the captures do not state, and
//!   the exhaustive searches (bit shifts, scaled integers, both byte
//!   orders) found none.
//!
//! All-or-nothing: every writer qualifies its inputs through the
//! reader (read + bit-for-bit re-encode) before it writes, and a
//! late failure leaves the drawing untouched. Refused, by name: a
//! `label` that is not a civil record; a record of another class; a
//! body that is not one this crate reads or does not re-encode bit
//! for bit; a template that is not the creation form.

use super::support::{hard_pointer, invalid, object, put_raw_record, soft_pointer, Ref};
use crate::entities::{EntityCommon, EntityType, ExtendedEntityData};
use crate::error::DxfError;
use crate::io::dwg::dwg_stream_writers::bit_writer::DwgBitWriter;
use crate::io::dwg::dwg_version::DwgVersion;
use crate::io::dwg::DwgReferenceType;
use crate::types::{DxfVersion, Handle};
use crate::CadDocument;

use super::super::pressure_pipe_labels::{label, re_encodes};

/// The class's DXF name.
const DXF: &str = "AECC_PRESSURE_PIPE_LABEL";

/// Reads and qualifies the label (all-or-nothing): present, a civil
/// record of the pressure pipe label's class, one whose body the
/// reader reads and re-encodes bit for bit. Returns its common
/// entity data, raw body and reference stream.
fn read_label(doc: &CadDocument, label_handle: Handle) -> Result<(EntityCommon, Vec<u8>, Vec<Ref>), DxfError> {
    let Some(EntityType::Extended(x)) = doc.get_entity(label_handle) else {
        return Err(invalid("the pressure pipe label was not found"));
    };
    let ExtendedEntityData::Arch(a) = &x.data else {
        return Err(invalid("the record is not a civil record"));
    };
    if a.dxf_name != DXF {
        return Err(invalid("the record is not a pressure pipe label"));
    }
    let data = a.raw_dwg_data.clone().unwrap_or_default();
    let Some(parsed) = label(&data) else {
        return Err(invalid(&format!("the label's body is not one this crate reads (its {} bytes are not the 565-, 592-, 562-, 563- or 554-byte form)", data.len())));
    };
    if !re_encodes(&data, &parsed) {
        return Err(invalid("the label's body does not re-encode bit for bit"));
    }
    let refs = a
        .typed_handles()
        .into_iter()
        .map(|(handle, code)| {
            let kind = match code {
                4 => DwgReferenceType::SoftPointer,
                5 => DwgReferenceType::HardPointer,
                other => return Err(invalid(&format!("the label's reference stream holds a code this writer does not write ({other})"))),
            };
            Ok(Ref(kind, handle))
        })
        .collect::<Result<Vec<Ref>, DxfError>>()?;
    Ok((x.common.clone(), data, refs))
}

/// Qualifies the label (all-or-nothing) without taking its parts.
fn qualify(doc: &CadDocument, label: Handle) -> Result<(), DxfError> {
    read_label(doc, label).map(|_| ())
}

/// Removes an existing pressure pipe label (`label`) from the drawing
/// — the application's deletion of such a label (the label's own
/// `Erase`). Qualified first (see [`qualify`]); the removal is plain:
/// the capture leaves no dangling reference and no derived record.
pub fn remove_pressure_pipe_label(doc: &mut CadDocument, label: Handle) -> Result<(), DxfError> {
    qualify(doc, label)?;
    if doc.remove_entity(label).is_none() {
        return Err(invalid("the pressure pipe label was not found"));
    }
    Ok(())
}

/// The creation form's body length (the reader's plan-A form; the
/// style-B form is a restyled body, the dragged form a drag).
const CREATION_FORM: usize = 562;
/// The anchor's first byte (three little-endian doubles).
const ANCHOR_AT: usize = 26;
/// The leader rectangle's first byte (five closed vertices, 24
/// bytes each: three doubles per vertex).
const LEADER_AT: usize = 230;
/// The drag-cache field's payload (bytes 415–419): zero on every
/// creation-form body, the drag's bytes on a dragged one — the
/// structural gate that tells a template a create may carry.
const DRAG_PAYLOAD: std::ops::Range<usize> = 415..419;
/// The reference stream's five slots: soft 0, soft 0, the pipe
/// (soft), the style (hard), the pipe (hard).
const REFS: usize = 5;

/// Writes one little-endian double into the body.
fn put_f64(body: &mut [u8], at: usize, value: f64) -> Option<()> {
    body.get_mut(at..at + 8)?.copy_from_slice(&value.to_le_bytes());
    Some(())
}

/// Writes the self-handle word (body bytes 3–8, big-endian:
/// `(handle32 << 6) | 0b101010`; its low 16 bits are the reader's
/// "discriminator", bytes 6–7).
fn put_self_handle(body: &mut [u8], handle: u64) -> Option<()> {
    let word = ((handle & 0xFFFF_FFFF) << 6) | 0b10_1010;
    body.get_mut(3..8)?.copy_from_slice(&word.to_be_bytes()[3..8]);
    Some(())
}

/// Writes the anchor (bytes 26–50).
fn put_anchor(body: &mut [u8], anchor: [f64; 3]) -> Option<()> {
    for (j, value) in anchor.iter().enumerate() {
        put_f64(body, ANCHOR_AT + 8 * j, *value)?;
    }
    Some(())
}

/// Writes the leader rectangle (bytes 230–350): the four corners
/// plus the closure (the fifth vertex, the first again).
fn put_leader(body: &mut [u8], corners: &[[f64; 3]; 4]) -> Option<()> {
    for (k, vertex) in corners.iter().copied().chain(std::iter::once(corners[0])).enumerate() {
        for (j, value) in vertex.iter().enumerate() {
            put_f64(body, LEADER_AT + 24 * k + 8 * j, *value)?;
        }
    }
    Some(())
}

fn arch_of(doc: &CadDocument, handle: Handle) -> Option<String> {
    match doc.get_entity(handle) {
        Some(crate::entities::EntityType::Extended(e)) => match &e.data {
            crate::entities::ExtendedEntityData::Arch(a) => Some(a.dxf_name.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Locates a record's declared framing. The handle stream's bit
/// length rides in the file's framing (an MC count in front of the
/// record), not in the record's own bytes, so the bytes alone admit
/// longer framings that over-read the bytes before the references
/// (the framing head and the string stream) as leading references.
/// The declared length is the smallest framing whose split decodes
/// exactly `refs` — verified by reading every captured record back
/// at its framing. Refuses by name when none fits.
fn derive_handle_bits(record: &[u8], refs: &[Ref]) -> Result<i64, DxfError> {
    use crate::io::dwg::dwg_stream_readers::object_reader::{entities as reader_entities, DwgObjectReader};
    let want: Vec<(u64, crate::objects::ProxyReferenceKind)> = refs
        .iter()
        .map(|r| {
            let kind = match r.0 {
                DwgReferenceType::SoftPointer => crate::objects::ProxyReferenceKind::SoftPointer,
                DwgReferenceType::HardPointer => crate::objects::ProxyReferenceKind::HardPointer,
                other => return Err(invalid(&format!("the pressure pipe label's reference form holds a kind this writer does not write ({other:?})"))),
            };
            Ok((r.1, kind))
        })
        .collect::<Result<Vec<_>, DxfError>>()?;
    let objects = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, Default::default())?;
    let total = record.len() as i64 * 8;
    // A five-reference stream's framing fits well inside 4096 bits.
    for candidate in 8..=(total - 8).min(4096) {
        let Ok((type_code, mut reader)) = objects.read_raw_record(record, candidate) else { continue };
        let common = objects.read_common_entity_data(&mut reader, type_code);
        if reader.check_error().is_err() {
            continue;
        }
        let (_, _, decoded) = reader_entities::read_proxy_payload(&mut reader, common.common.handle);
        let fits = decoded.len() == want.len()
            && decoded.iter().zip(&want).all(|(d, w)| d.handle.value() == w.0 && d.kind == w.1);
        if fits {
            return Ok(candidate);
        }
    }
    Err(invalid("the pressure pipe label's template's record framing is not stated by its bytes (no framing decodes its references)"))
}

/// A body split into its mapped windows: the anchor's, the leader
/// rectangle's, and each reference's bit window.
type Windows = (i64, i64, Vec<(i64, i64, Ref)>);

/// Splits a record at its declared framing: the reference stream's
/// start (the record's declared length counted from its end), where
/// the references begin after the framing head (the string-stream
/// flag and the stream-size MCs, carried verbatim by the writers),
/// and each reference's bit window.
fn split_windows(body: &[u8], handle_bits: i64) -> Result<Windows, DxfError> {
    use crate::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
    let objects = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, Default::default())?;
    let (type_code, mut reader) = objects.read_raw_record(body, handle_bits)?;
    let common = objects.read_common_entity_data(&mut reader, type_code);
    reader.check_error()?;
    let total = body.len() as i64 * 8;
    let stream_start = total - handle_bits;
    let refs_start = total - reader.handle_remaining_bits();
    let mut windows = Vec::new();
    let mut left = reader.handle_remaining_bits();
    while left >= 8 {
        let before = reader.handle_remaining_bits();
        let (handle, kind) = reader.read_handle_reference(common.common.handle);
        let consumed = before.saturating_sub(reader.handle_remaining_bits());
        if consumed <= 0 || consumed > left {
            break;
        }
        left -= consumed;
        windows.push((total - before, total - reader.handle_remaining_bits(), Ref(kind, handle)));
    }
    Ok((stream_start, refs_start, windows))
}

/// The record's declared handle-stream length: it rides in the file's
/// framing, not in the record's bytes, and this crate kept it when it
/// read the record.
fn stored_handle_bits(doc: &CadDocument, handle: Handle) -> Result<i64, DxfError> {
    match doc.get_entity(handle) {
        Some(EntityType::Extended(x)) => match &x.data {
            ExtendedEntityData::Arch(a) => Ok(a.dwg_handle_bits),
            _ => Err(invalid("the record is not a civil record")),
        },
        _ => Err(invalid("the pressure pipe label was not found")),
    }
}

/// Copies the source's bits `[from, to)` into the writer (the
/// reference stream is bit-packed; the writers copy the bytes they
/// carry at bit granularity).
fn copy_bits(writer: &mut DwgBitWriter, source: &[u8], from: i64, to: i64) {
    for position in from..to {
        let byte = source[(position / 8) as usize];
        writer.write_bit((byte >> (7 - position % 8)) & 1 == 1);
    }
}

/// Pads the reference stream to the record's byte end with one bits —
/// the application's padding (every capture's stream ends in `ff`).
fn pad_to_byte(writer: &mut DwgBitWriter) {
    while writer.position_in_bits() % 8 != 0 {
        writer.write_bit(true);
    }
}

/// Which label an [`add_pressure_pipe_label`] call writes. The body
/// the writer derives is only the stated part (the self-handle word,
/// the anchor, the leader rectangle); the label-private caches are
/// carried from `template` — a creation-form body this crate reads
/// (see the module header and `FIELD_MAP_PNLCTRL.md`, named gap 4).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PressurePipeLabelCreate {
    /// The creation-form template body: 562 bytes, reader-valid,
    /// re-encoding bit for bit, its drag-cache payload
    /// ([`DRAG_PAYLOAD`]) zero.
    pub template: Vec<u8>,
    /// The labeled pressure pipe (the record's soft and hard
    /// references).
    pub pipe: Handle,
    /// The label's collector style (the record's hard reference).
    pub style: Handle,
    /// The label's plan anchor (x, y, z).
    pub anchor: [f64; 3],
    /// The leader rectangle's four corners (the record closes the
    /// loop).
    pub leader: [[f64; 3]; 4],
}

/// Creates a pressure pipe label (`AECC_PRESSURE_PIPE_LABEL`) — the
/// application's placement of a pressure pipe plan label (the
/// `pnlctrl` P1/P2/P4 forms). The template carries the label-private
/// caches; the writer derives the stated regions from the inputs:
/// the self-handle word (from the new record's own handle), the
/// anchor, the leader rectangle and the five-reference stream.
/// Qualified first (all-or-nothing): the template must be a
/// creation-form body this crate reads and re-encodes bit for bit,
/// its drag-cache payload zero; the pipe a pressure pipe record; the
/// style a civil record; the anchor and rectangle finite; the layer
/// present.
pub fn add_pressure_pipe_label(doc: &mut CadDocument, layer: Option<&str>, create: &PressurePipeLabelCreate) -> Result<Handle, DxfError> {
    if !create.anchor.iter().all(|v| v.is_finite()) || create.leader.iter().flatten().any(|v| !v.is_finite()) {
        return Err(invalid("the pressure pipe label's anchor and rectangle must be finite"));
    }
    let Some(parsed) = label(&create.template) else {
        return Err(invalid("the pressure pipe label's template is not a body this crate reads"));
    };
    if parsed.bytes != CREATION_FORM {
        return Err(invalid("the pressure pipe label's template is not the creation form (not the 562-byte plan form)"));
    }
    if !re_encodes(&create.template, &parsed) {
        return Err(invalid("the pressure pipe label's template does not re-encode bit for bit"));
    }
    if create.template[DRAG_PAYLOAD].iter().any(|b| *b != 0) {
        return Err(invalid("the pressure pipe label's template carries a drag's cache, not the creation form (its drag-cache payload is not zero)"));
    }
    if arch_of(doc, create.pipe).as_deref() != Some("AECC_PRESSUREPIPE") {
        return Err(invalid("the pressure pipe label's pipe is not an AECC_PRESSUREPIPE"));
    }
    if !(arch_of(doc, create.style).is_some() || object(doc, create.style).is_some()) {
        return Err(invalid("the pressure pipe label's style must be a civil record"));
    }
    let layer = layer.unwrap_or("0");
    let layer_handle = doc.layers.get(layer).map(|l| l.handle).ok_or_else(|| invalid("layer does not exist"))?;
    let owner = doc.header.model_space_block_handle;
    let handle = doc.allocate_handle();
    let common = EntityCommon {
        handle,
        owner_handle: owner,
        layer: layer.into(),
        layer_handle: Some(layer_handle),
        ..EntityCommon::default()
    };
    let refs = vec![
        soft_pointer(0),
        soft_pointer(0),
        soft_pointer(create.pipe.value()),
        hard_pointer(create.style.value()),
        hard_pointer(create.pipe.value()),
    ];
    // The template's framing: the smallest split that decodes these
    // references (the framing MC rides in the file, not the body).
    let (stream_start, refs_start) = {
        let declared = derive_handle_bits(&create.template, &refs)?;
        let (start, refs_start, _) = split_windows(&create.template, declared)?;
        (start, refs_start)
    };
    // The record's head: the template's bytes with the stated regions
    // derived (all before the reference stream).
    let head_end = (stream_start / 8) as usize;
    let mut body = create.template[..head_end].to_vec();
    put_self_handle(&mut body, handle.value()).ok_or_else(|| invalid("the template is too short for its self-handle word"))?;
    put_anchor(&mut body, create.anchor).ok_or_else(|| invalid("the template is too short for its anchor"))?;
    put_leader(&mut body, &create.leader).ok_or_else(|| invalid("the template is too short for its leader rectangle"))?;
    // The tail: the framing head carried at bit granularity, the
    // references derived, the stream padded to the byte with one
    // bits.
    let mut tail = DwgBitWriter::new(DwgVersion::AC15, DxfVersion::AC1032);
    copy_bits(&mut tail, &create.template, head_end as i64 * 8, refs_start);
    for r in &refs {
        tail.write_handle(r.0, r.1);
    }
    pad_to_byte(&mut tail);
    body.extend(tail.into_bytes());
    let handle_bits = (body.len() as i64 * 8 - stream_start).max(0);
    // The writer refuses what its reader cannot read back: the
    // record splits at the derived framing, its references read back
    // as written, its body reads and re-encodes bit for bit.
    let (_, _, read_back) = split_windows(&body, handle_bits)?;
    if read_back.len() != refs.len()
        || read_back.iter().zip(&refs).any(|((_, _, r), w)| r.1 != w.1 || r.0 != w.0)
    {
        return Err(invalid("the created record's references do not read back"));
    }
    let parsed = label(&body).ok_or_else(|| invalid("the created body is not one this crate reads"))?;
    if !re_encodes(&body, &parsed) {
        return Err(invalid("the created body does not re-encode bit for bit"));
    }
    put_raw_record(doc, DXF, common, body, handle_bits)?;
    Ok(handle)
}

/// Restyles an existing pressure pipe label (`label`) — the
/// application's style change (the `pnlctrl` P3, P8 and P9 forms; a
/// restyle re-anchors the label and takes the style's leader shape).
/// The style reference is the record's own: the writer re-encodes it
/// at its bit window (bytes 552 to the tail — its byte count sets
/// the body's form) and carries the bytes before the window and the
/// bits after it (the pipe reference and the padding) verbatim.
/// Qualified first (all-or-nothing): the label must read and
/// re-encode bit for bit, the restyled record must split at the
/// adjusted framing and read back with the new style reference — a
/// writer here refuses what its reader cannot read back.
pub fn set_pressure_pipe_label_style(doc: &mut CadDocument, label_handle: Handle, style: Handle, anchor: [f64; 3], leader: [[f64; 3]; 4]) -> Result<(), DxfError> {
    if !anchor.iter().all(|v| v.is_finite()) || leader.iter().flatten().any(|v| !v.is_finite()) {
        return Err(invalid("the pressure pipe label's anchor and rectangle must be finite"));
    }
    let (common, body, refs) = read_label(doc, label_handle)?;
    if refs.len() != REFS {
        return Err(invalid("the pressure pipe label's reference stream is not the five-reference form"));
    }
    if !(arch_of(doc, style).is_some() || object(doc, style).is_some()) {
        return Err(invalid("the pressure pipe label's style must be a civil record"));
    }
    let declared = stored_handle_bits(doc, label_handle)?;
    let (stream_start, _, windows) = split_windows(&body, declared)?;
    if windows.len() != REFS {
        return Err(invalid("the pressure pipe label's reference stream does not split into its five references"));
    }
    let (window_start, window_end, _) = windows[3];
    // The tail: the bytes before the style's window (including the
    // window's leading partial byte), the new style reference, the
    // bits after the window (the pipe reference and the padding)
    // carried. An encoding whose width differs from the old one's by
    // whole bytes shifts the carried tail byte-exactly — the
    // application's own behavior (P4 → P8).
    let head_end = (window_start / 8) as usize;
    let mut tail = DwgBitWriter::new(DwgVersion::AC15, DxfVersion::AC1032);
    copy_bits(&mut tail, &body, head_end as i64 * 8, window_start);
    tail.write_handle(DwgReferenceType::HardPointer, style.value());
    copy_bits(&mut tail, &body, window_end, body.len() as i64 * 8);
    if tail.position_in_bits() % 8 != 0 {
        return Err(invalid("the restyled record's reference stream does not end byte-aligned"));
    }
    let mut body = body[..head_end].to_vec();
    body.extend(tail.into_bytes());
    let handle_bits = (body.len() as i64 * 8 - stream_start).max(0);
    put_anchor(&mut body, anchor).ok_or_else(|| invalid("the restyled body is too short for its anchor"))?;
    put_leader(&mut body, &leader).ok_or_else(|| invalid("the restyled body is too short for its leader rectangle"))?;
    // The writer refuses what its reader cannot read back: the
    // restyled record splits at the adjusted framing, its references
    // read back with only the style's swapped, its body reads and
    // re-encodes bit for bit.
    let (_, _, read_back) = split_windows(&body, handle_bits)?;
    let swapped = read_back.len() == REFS
        && read_back[3].2.0 == DwgReferenceType::HardPointer
        && read_back[3].2.1 == style.value()
        && read_back
            .iter()
            .enumerate()
            .all(|(i, (_, _, r))| i == 3 || (r.0 == refs[i].0 && r.1 == refs[i].1));
    if !swapped {
        return Err(invalid("the restyled record's references do not read back"));
    }
    let parsed = label(&body).ok_or_else(|| invalid("the restyled body is not one this crate reads"))?;
    if !re_encodes(&body, &parsed) {
        return Err(invalid("the restyled body does not re-encode bit for bit"));
    }
    put_raw_record(doc, DXF, common, body, handle_bits)?;
    Ok(())
}

/// Moves an existing pressure pipe label (`label`) — the
/// application's drag. NOT WRITTEN, by name: a drag rewrites the
/// label's drag-cache field (bytes 414–424, variable length — the
/// P6 form shrinks it 8 bytes) and the leader y-cache (bytes
/// 472–480) through encodings the captures do not state; the
/// exhaustive searches (bit shifts, scaled integers, both byte
/// orders) found none (`FIELD_MAP_PNLCTRL.md`, named gap 1). The
/// anchor, rectangle and x-cache translation rules ARE stated and
/// bit-exact — the refusal is only about the two cache windows.
/// Qualified first (all-or-nothing: the drawing is untouched).
pub fn set_pressure_pipe_label_position(doc: &mut CadDocument, label_handle: Handle, anchor: [f64; 3], leader: [[f64; 3]; 4]) -> Result<(), DxfError> {
    qualify(doc, label_handle)?;
    if !anchor.iter().all(|v| v.is_finite()) || leader.iter().flatten().any(|v| !v.is_finite()) {
        return Err(invalid("the pressure pipe label's anchor and rectangle must be finite"));
    }
    Err(invalid(
        "the drag is not written: the label's drag-cache field (bytes 414-424, variable length) and leader y-cache (bytes 472-480) change under the drag through encodings the captures do not state (FIELD_MAP_PNLCTRL.md, named gap 1)",
    ))
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::dwg::DwgReader;

    /// The pnlabel captures (the `userclicks5` stages, gated by
    /// `PNLABEL_CAP_DIR`): the removals reproduce the application's
    /// after-entity-sets — the dragged label's removal (P2 → P3)
    /// leaves the 14 survivors' bodies byte-identical, the restyled
    /// label's removal (P3 → P4) leaves the 13; a pipe (another
    /// class) and a missing handle are refused.
    #[test]
    fn the_pnlabel_stages_remove_like_the_application() {
        let Some(dir) = std::env::var_os("PNLABEL_CAP_DIR").map(std::path::PathBuf::from) else { return };
        let open = |name: &str| DwgReader::from_file(dir.join(name)).unwrap().read().unwrap();
        let labels = |doc: &CadDocument| -> Vec<u64> {
            let mut v: Vec<_> = doc
                .entities()
                .filter_map(|e| match e {
                    EntityType::Extended(x) => match &x.data {
                        ExtendedEntityData::Arch(a) if a.dxf_name == DXF => Some(x.common.handle.value()),
                        _ => None,
                    },
                    _ => None,
                })
                .collect();
            v.sort_unstable();
            v
        };
        let body = |doc: &CadDocument, h: u64| -> Vec<u8> {
            doc.entities()
                .find_map(|e| match e {
                    EntityType::Extended(x) if x.common.handle.value() == h => match &x.data {
                        ExtendedEntityData::Arch(a) => Some(a.raw_dwg_data.clone().unwrap()),
                        _ => None,
                    },
                    _ => None,
                })
                .unwrap()
        };
        let mut doc = open("P2_pnlabel_2.dwg");
        // Refusals first (all-or-nothing: the doc is untouched).
        remove_pressure_pipe_label(&mut doc, Handle::new(0x202D077)).expect_err("a pipe is not a label");
        remove_pressure_pipe_label(&mut doc, Handle::new(0x1)).expect_err("a missing handle");
        assert_eq!(labels(&doc).len(), 15, "the refusals removed nothing");
        // The dragged label's removal (P2 → P3).
        remove_pressure_pipe_label(&mut doc, Handle::new(0x202D320)).unwrap();
        let p3 = open("P3_pnlabel_3.dwg");
        assert_eq!(labels(&doc), labels(&p3), "P3: the removal's entity set");
        for h in labels(&doc) {
            assert_eq!(body(&doc, h), body(&p3, h), "P3 0x{h:X}: the surviving body");
        }
        // The restyled label's removal (P3 → P4).
        remove_pressure_pipe_label(&mut doc, Handle::new(0x202D321)).unwrap();
        let p4 = open("P4_pnlabel_4.dwg");
        assert_eq!(labels(&doc), labels(&p4), "P4: the removal's entity set");
    }

    use crate::classes::civil::{add_point_label_style, add_pressure_network, add_pressure_pipe, ensure_civil};
    use crate::io::dwg::dwg_reference_type::DwgReferenceType;
    use crate::types::{DxfVersion, Vector3};

    fn drawing() -> CadDocument {
        let mut doc = CadDocument::new();
        doc.version = DxfVersion::AC1032;
        ensure_civil(&mut doc).unwrap();
        doc
    }

    fn raw_of(doc: &CadDocument, h: Handle) -> Vec<u8> {
        match doc.get_entity(h) {
            Some(EntityType::Extended(x)) => match &x.data {
                ExtendedEntityData::Arch(a) => a.raw_dwg_data.clone().unwrap(),
                _ => panic!("not arch"),
            },
            _ => panic!("missing"),
        }
    }

    /// A synthetic creation-form template: the reader-valid plan form
    /// (the class's type code, the self-handle word, the anchor and
    /// leader rectangle in place, the carried caches zero, the
    /// reference stream written at the end the way the writers
    /// rebuild it — no captured bytes). The head carries the flags
    /// the common data reads before the mapped fields: the word's
    /// fixed low bits state a zero-sized extended block and a blank
    /// preview of 64 bytes, the preview's end states a mode that
    /// skips the owner reference, no reactors and no dictionary, and
    /// the following bytes close the preamble in zeros; the stream's
    /// first slot is the record's layer reference, which the common
    /// data consumes before the five read back.
    fn synthetic_template(tc: i16, pipe: Handle, style: Handle) -> Vec<u8> {
        let mut tail = DwgBitWriter::new(DwgVersion::AC15, DxfVersion::AC1032);
        tail.write_handle(DwgReferenceType::HardPointer, 0x42);
        for (kind, handle) in [
            (DwgReferenceType::SoftPointer, 0u64),
            (DwgReferenceType::SoftPointer, 0),
            (DwgReferenceType::SoftPointer, pipe.value()),
            (DwgReferenceType::HardPointer, style.value()),
            (DwgReferenceType::HardPointer, pipe.value()),
        ] {
            tail.write_handle(kind, handle);
        }
        pad_to_byte(&mut tail);
        let tail = tail.into_bytes();
        let mut head = DwgBitWriter::new(DwgVersion::AC15, DxfVersion::AC1032);
        head.write_2bits(2);
        head.write_raw_short(tc);
        head.write_byte(0x04);
        let head = head.into_bytes();
        let mut b = vec![0u8; CREATION_FORM - tail.len()];
        b[..head.len()].copy_from_slice(&head);
        put_self_handle(&mut b, 0xAB).unwrap();
        // The preview's end: a mode that skips the owner reference
        // (byte 72 bit 6), no reactors, no dictionary (byte 76 bit 8).
        b[72] = 0x02;
        b[76] = 0x01;
        put_anchor(&mut b, [100.0, 200.0, 5.0]).unwrap();
        put_leader(&mut b, &test_corners()).unwrap();
        b.extend(tail);
        b
    }

    fn test_corners() -> [[f64; 3]; 4] {
        [[100.0, 200.0, 5.0], [110.0, 200.0, 5.0], [110.0, 210.0, 5.0], [100.0, 210.0, 5.0]]
    }

    /// The first four corners of a parsed rectangle (the fifth is the
    /// closure, the first again).
    fn four(p: &crate::classes::civil::pressure_pipe_labels::PressurePipeLabelGeometry) -> [[f64; 3]; 4] {
        [p.leader[0], p.leader[1], p.leader[2], p.leader[3]]
    }

    #[test]
    fn create_writes_the_stated_regions_and_refuses_by_name() {
        let mut doc = drawing();
        let tc = super::super::support::register(&mut doc, DXF).unwrap();
        let network = add_pressure_network(&mut doc, "PN", None).unwrap();
        let pipe = add_pressure_pipe(&mut doc, network, Vector3::new(0.0, 0.0, 0.0), Vector3::new(100.0, 0.0, 0.0)).unwrap();
        let style = add_point_label_style(&mut doc, "PNLABEL STYLE A", |_| {}).unwrap();
        let style_b = add_point_label_style(&mut doc, "PNLABEL STYLE B", |_| {}).unwrap();
        // Refusals first (all-or-nothing: the doc holds no label).
        let anchor = [300.0, 400.0, 7.0];
        let bad = |doc: &mut CadDocument, template: Vec<u8>, pipe: Handle, style: Handle, anchor: [f64; 3]| {
            add_pressure_pipe_label(
                doc,
                None,
                &PressurePipeLabelCreate { template, pipe, style, anchor, leader: test_corners() },
            )
            .is_err()
        };
        let n_labels = |doc: &CadDocument| -> usize {
            doc.entities()
                .filter_map(|e| match e {
                    EntityType::Extended(x) => match &x.data {
                        ExtendedEntityData::Arch(a) if a.dxf_name == DXF => Some(()),
                        _ => None,
                    },
                    _ => None,
                })
                .count()
        };
        assert!(bad(&mut doc, Vec::new(), pipe, style, anchor), "an empty template");
        let mut long = synthetic_template(tc, pipe, style);
        long.push(0);
        assert!(bad(&mut doc, long, pipe, style, anchor), "not the creation form");
        let mut dragged = synthetic_template(tc, pipe, style);
        dragged[415] = 1;
        assert!(bad(&mut doc, dragged, pipe, style, anchor), "a dragged body is not a creation form");
        assert!(bad(&mut doc, synthetic_template(tc, pipe, style), pipe, Handle::new(0x99_9999), anchor), "no such style record");
        assert!(bad(&mut doc, synthetic_template(tc, pipe, style), pipe, style, [f64::NAN, 0.0, 0.0]), "a non-finite anchor");
        assert_eq!(n_labels(&doc), 0, "the refusals added nothing");
        // The create: the derived regions hold the inputs, the rest
        // is the template, the references name pipe and style.
        let h = add_pressure_pipe_label(
            &mut doc,
            None,
            &PressurePipeLabelCreate { template: synthetic_template(tc, pipe, style), pipe, style, anchor, leader: test_corners() },
        )
        .unwrap();
        let mut want = synthetic_template(tc, pipe, style);
        put_self_handle(&mut want, h.value()).unwrap();
        put_anchor(&mut want, anchor).unwrap();
        put_leader(&mut want, &test_corners()).unwrap();
        assert_eq!(raw_of(&doc, h), want, "the created body");
        let (_, _, refs) = read_label(&doc, h).unwrap();
        let want_handles = [0, 0, pipe.value(), style.value(), pipe.value()];
        let want_hard = [false, false, false, true, true];
        for ((r, handle), hard) in refs.iter().zip(want_handles).zip(want_hard) {
            assert_eq!(r.1, handle, "the reference stream's handle");
            assert_eq!(matches!(r.0, DwgReferenceType::HardPointer), hard, "the reference stream's code");
        }
        // The restyle: the style reference re-encodes at its window,
        // the placement holds the inputs, the reader reads the
        // restyled form back, and the restyle back restores the exact
        // prior bytes.
        let created = raw_of(&doc, h);
        set_pressure_pipe_label_style(&mut doc, h, style_b, anchor, test_corners()).unwrap();
        let restyled = raw_of(&doc, h);
        let refs_b = read_label(&doc, h).unwrap().2;
        assert!(matches!(refs_b[3].0, DwgReferenceType::HardPointer), "the style reference's code");
        assert_eq!(refs_b[3].1, style_b.value(), "the style reference's handle");
        for (i, r) in refs_b.iter().enumerate() {
            if i != 3 {
                assert_eq!((r.0, r.1), (refs[i].0, refs[i].1), "the reference stream's {i} carries");
            }
        }
        let parsed_b = label(&restyled).unwrap_or_else(|| panic!("the restyled body reads"));
        assert_eq!(parsed_b.position, anchor, "the restyled anchor");
        assert_eq!(four(&parsed_b), test_corners(), "the restyled rectangle");
        assert_eq!(&restyled[..ANCHOR_AT], &created[..ANCHOR_AT], "the head before the anchor carries");
        set_pressure_pipe_label_style(&mut doc, h, style, anchor, test_corners()).unwrap();
        assert_eq!(raw_of(&doc, h), created, "the restyle back restores the body");
        // Refusals leave the drawing untouched.
        set_pressure_pipe_label_style(&mut doc, h, Handle::new(0x99_9999), anchor, test_corners()).expect_err("no such style record");
        set_pressure_pipe_label_style(&mut doc, Handle::new(0x1), style_b, anchor, test_corners()).expect_err("no such label");
        assert_eq!(raw_of(&doc, h), created, "the refusals wrote nothing");
        // The position writer refuses by name and leaves the label.
        set_pressure_pipe_label_position(&mut doc, h, anchor, test_corners()).expect_err("the drag is refused");
        assert_eq!(raw_of(&doc, h), created, "the refusal wrote nothing");
    }

    /// The `pnlctrl` captures (the owner's controlled stage
    /// captures, gated by `PNCTRL_CAP_DIR`): every stage's records
    /// decode and re-encode bit for bit at the captured counts; the
    /// create reproduces P1's body byte for byte from P1's own
    /// creation-form template (the template carries what the records
    /// do not state); the restyle reproduces P8's body from P4's and
    /// P4's from P8's; the P2 → P3 stage (an erase and a restyle)
    /// reproduces P3's entity set and bodies; the drag refuses by
    /// name and leaves the drawing untouched.
    #[test]
    fn captured_pnlctrl_stages_reproduce() {
        let Some(dir) = std::env::var_os("PNCTRL_CAP_DIR").map(std::path::PathBuf::from) else { return };
        let stage = |n: &str| format!("P{n}_pnlctrl_{n}.dwg");
        let open = |name: &str| DwgReader::from_file(dir.join(name)).unwrap().read().unwrap();
        let labels = |doc: &CadDocument| -> Vec<u64> {
            let mut v: Vec<_> = doc
                .entities()
                .filter_map(|e| match e {
                    EntityType::Extended(x) => match &x.data {
                        ExtendedEntityData::Arch(a) if a.dxf_name == DXF => Some(x.common.handle.value()),
                        _ => None,
                    },
                    _ => None,
                })
                .collect();
            v.sort_unstable();
            v
        };
        // (1) the series' ten stages at the captured counts, every
        // label reading and re-encoding bit for bit.
        for (n, want) in [("0", 0usize), ("1", 1), ("2", 2), ("3", 1), ("4", 1), ("5", 1), ("6", 1), ("7", 1), ("8", 1), ("9", 1)] {
            let doc = open(&stage(n));
            assert_eq!(labels(&doc).len(), want, "{}: the stage's label count", stage(n));
            for h in labels(&doc) {
                let (_, body, _) = read_label(&doc, Handle::new(h)).unwrap_or_else(|e| panic!("{} 0x{h:X}: {e}", stage(n)));
                let parsed = label(&body).unwrap_or_else(|| panic!("{} 0x{h:X}: the body reads", stage(n)));
                assert!(re_encodes(&body, &parsed), "{} 0x{h:X}: the body re-encodes", stage(n));
            }
        }
        let body_of = |doc: &CadDocument, h: u64| read_label(doc, Handle::new(h)).unwrap_or_else(|e| panic!("0x{h:X}: {e}")).1;
        let p1 = open(&stage("1"));
        let p4 = open(&stage("4"));
        let p9 = open(&stage("9"));
        // The body is a pure function of (pipe, style, placement,
        // label cache): P9's restyle back equals P4 byte for byte.
        assert_eq!(body_of(&p4, labels(&p4)[0]), body_of(&p9, labels(&p9)[0]), "P9 == P4");
        // (2) the create: P1's own creation-form template, P1's pipe,
        // style and placement, the captured handle — the record
        // equals the application's byte for byte.
        let l1 = labels(&p1)[0];
        let (template, refs1) = { let r = read_label(&p1, Handle::new(l1)).unwrap(); (r.1, r.2) };
        let parsed1 = label(&template).unwrap();
        let mut doc = open(&stage("0"));
        doc.header.handle_seed = l1;
        let h = add_pressure_pipe_label(
            &mut doc,
            None,
            &PressurePipeLabelCreate {
                template: template.clone(),
                pipe: Handle::new(refs1[2].1),
                style: Handle::new(refs1[3].1),
                anchor: parsed1.position,
                leader: four(&parsed1),
            },
        )
        .unwrap();
        assert_eq!(h.value(), l1, "the create lands on the captured handle");
        assert_eq!(labels(&doc), labels(&p1), "P1: the create's entity set");
        assert_eq!(body_of(&doc, h.value()), template, "P1: the created body");
        assert_eq!(stored_handle_bits(&doc, h).unwrap(), stored_handle_bits(&p1, Handle::new(l1)).unwrap(), "P1: the created record's framing");
        // (3) the restyle, both ways: P4's record with P8's carried
        // inputs is P8's body; back with P4's, it is P4's again.
        let p8 = open(&stage("8"));
        let l4 = labels(&p4)[0];
        let l8 = labels(&p8)[0];
        let (body4, refs4, parsed4) = { let r = read_label(&p4, Handle::new(l4)).unwrap(); let p = label(&r.1).unwrap(); (r.1, r.2, p) };
        let (body8, refs8, parsed8) = { let r = read_label(&p8, Handle::new(l8)).unwrap(); let p = label(&r.1).unwrap(); (r.1, r.2, p) };
        let mut doc = p4;
        set_pressure_pipe_label_style(&mut doc, Handle::new(l4), Handle::new(refs8[3].1), parsed8.position, four(&parsed8)).unwrap();
        assert_eq!(body_of(&doc, l4), body8, "P8: the restyled body");
        assert_eq!(stored_handle_bits(&doc, Handle::new(l4)).unwrap(), stored_handle_bits(&p8, Handle::new(l8)).unwrap(), "P8: the restyled record's framing");
        set_pressure_pipe_label_style(&mut doc, Handle::new(l4), Handle::new(refs4[3].1), parsed4.position, four(&parsed4)).unwrap();
        assert_eq!(body_of(&doc, l4), body4, "P4: the restyled-back body");
        // (4) the P2 → P3 stage: the erase of L2 and the restyle of
        // L1 reproduce P3's entity set and bodies.
        let p2 = open(&stage("2"));
        let p3 = open(&stage("3"));
        let l1_3 = labels(&p3)[0];
        let l1_2 = *labels(&p2).iter().find(|h| **h == l1_3).unwrap_or_else(|| panic!("P3's label is P2's"));
        let l2 = *labels(&p2).iter().find(|h| **h != l1_3).unwrap_or_else(|| panic!("P2 holds the second label"));
        let (_, refs3, parsed3) = { let r = read_label(&p3, Handle::new(l1_3)).unwrap(); let p = label(&r.1).unwrap(); (r.1, r.2, p) };
        let mut doc = p2;
        // P2's file predates the style the stage's restyle takes (the
        // application held it in memory between the saves): the
        // stage's style record comes from P3's.
        let style3 = Handle::new(refs3[3].1);
        match p3.objects.get(&style3) {
            Some(style) => { doc.objects.insert(style3, style.clone()); }
            None => panic!("P3 holds the stage's style record"),
        }
        remove_pressure_pipe_label(&mut doc, Handle::new(l2)).unwrap();
        set_pressure_pipe_label_style(&mut doc, Handle::new(l1_2), Handle::new(refs3[3].1), parsed3.position, four(&parsed3)).unwrap();
        assert_eq!(labels(&doc), labels(&p3), "P3: the stage's entity set");
        for h in labels(&doc) {
            assert_eq!(body_of(&doc, h), body_of(&p3, h), "P3 0x{h:X}: the body");
        }
        // (5) the drag refuses by name, all-or-nothing.
        let p5 = open(&stage("5"));
        let l5 = labels(&p5)[0];
        let parsed5 = label(&read_label(&p5, Handle::new(l5)).unwrap().1).unwrap();
        let mut doc = open(&stage("4"));
        set_pressure_pipe_label_position(&mut doc, Handle::new(l4), parsed5.position, four(&parsed5))
            .expect_err("the drag is refused");
        assert_eq!(labels(&doc).len(), 1, "the refusal removed nothing");
        assert_eq!(body_of(&doc, l4), body4, "the refusal wrote nothing");
    }
}
