//! The pressure pipe labels (`AECC_PRESSURE_PIPE_LABEL`, the
//! application's `AeccDbPressurePipeLabel`): one record per label a
//! pressure network's plan pipe carries.
//!
//! The records predate the application's shared keyed-label grammar
//! (they answer [`ArchEntityData::label_group_record_at`] with
//! `None`): the body is the class's own plain bit stream, carried in
//! [`ArchEntityData::raw_dwg_data`] from its first bit. Its mapped
//! layout, absolute in the body:
//!
//! ```text
//! bytes 6–7            the discriminator (two raw bytes; two labels
//!                      of one pipe and style differ there alone)
//! bit 208/272/336      the plan anchor (x, y, z) — three raw doubles
//!                      (each an MSB-first 64-bit window carrying the
//!                      little-endian bytes)
//! bit 1840 + 192·k     the leader rectangle, five vertices (the first
//!                      equal to the last), each (x, y, z) at +0/+64/+128
//! everything else      carried verbatim (head bytes 0–5, the trailing
//!                      27-byte chunk unit, the regions between)
//! ```
//!
//! The corpus's forms are 565 bytes (created, un-dragged) and 592
//! (the dragged form: the anchor and the rectangle move, a 27-byte
//! window of the chunk region is rewritten and a chunk unit is
//! re-appended). The reader refuses any other length.
//!
//! Two regions the record does not name, carried verbatim (unknown
//! wins): the discriminator's meaning, and the trailing chunk unit —
//! the application's drag rewrites one 27-byte window inside it and
//! re-appends a chunk unit at a half-byte shift, and its restyle
//! re-anchors the placement slightly (x and y shift, the pipe's
//! elevation carries) and rewrites the style-derived caches; neither
//! derivation is on record, so no writer rebuilds a body here (the
//! delete writer in [`super::create::pressure_pipe_label_edit`]
//! qualifies through this reader and needs no rebuild).

use super::bits::Bits;

/// The un-dragged body's length.
const BASE_FORM: usize = 565;
/// The dragged body's length (the drag appends one 27-byte chunk unit).
const DRAGGED_FORM: usize = 592;
/// The discriminator's bit offset (bytes 6–7).
const DISCRIMINATOR: usize = 48;
/// The anchor's bit offset (x; y at +64, z at +128).
const POSITION: usize = 208;
/// The leader rectangle's first vertex' bit offset (192 bits per
/// vertex, each coordinate +64 bits from the previous).
const LEADER: usize = 1840;
/// The leader's vertex count.
const VERTICES: usize = 5;

/// What a pressure pipe label's body maps, by its fields.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PressurePipeLabelGeometry {
    /// The label's plan anchor (x, y, z) — z is the pipe's elevation
    /// at the anchor (per-pipe constant; the corpus's three pipes
    /// carry three distinct z values, the bridge readback's `loc.z`).
    pub position: [f64; 3],
    /// The leader rectangle: five vertices, the first equal to the
    /// last (the label text's plan box; the drag moves it to the
    /// dragged point).
    pub leader: [[f64; 3]; VERTICES],
    /// Bytes 6–7. Two labels of one pipe and style differ in these
    /// two bytes alone; what they discriminate (the label's index on
    /// the pipe, its sub-part, its creation order) the record does not
    /// name.
    pub discriminator: [u8; 2],
    /// The body's length: 565 (created, un-dragged) or 592 (dragged).
    pub bytes: usize,
}

impl PressurePipeLabelGeometry {
    /// Writes the mapped fields back into a copy of `data` — the
    /// reader's inverse. The proof of losslessness: parsing a body and
    /// writing it back reproduces the body byte for byte.
    pub(crate) fn write_into(&self, data: &[u8]) -> Option<Vec<u8>> {
        if data.len() != self.bytes {
            return None;
        }
        let mut out = data.to_vec();
        for (k, vertex) in self.leader.iter().enumerate() {
            for (j, value) in vertex.iter().enumerate() {
                put_double(&mut out, LEADER + 192 * k + 64 * j, *value)?;
            }
        }
        for (j, value) in self.position.iter().enumerate() {
            put_double(&mut out, POSITION + 64 * j, *value)?;
        }
        put_byte(&mut out, DISCRIMINATOR, self.discriminator[0])?;
        put_byte(&mut out, DISCRIMINATOR + 8, self.discriminator[1])?;
        Some(out)
    }
}

/// Reads a pressure pipe label's body, by its fields; `None` for a
/// body of another length (the corpus's forms are 565 and 592 bytes)
/// or one whose mapped windows do not hold raw doubles.
pub(crate) fn label(data: &[u8]) -> Option<PressurePipeLabelGeometry> {
    if data.len() != BASE_FORM && data.len() != DRAGGED_FORM {
        return None;
    }
    let end = data.len() * 8;
    let mut position = [0.0; 3];
    for (j, slot) in position.iter_mut().enumerate() {
        let mut cursor = Bits::new(data, POSITION + 64 * j, end);
        *slot = cursor.raw_double()?;
    }
    let mut leader = [[0.0; 3]; VERTICES];
    for (k, vertex) in leader.iter_mut().enumerate() {
        for (j, slot) in vertex.iter_mut().enumerate() {
            let mut cursor = Bits::new(data, LEADER + 192 * k + 64 * j, end);
            *slot = cursor.raw_double()?;
        }
    }
    let mut cursor = Bits::new(data, DISCRIMINATOR, end);
    let discriminator = [cursor.raw_short_byte()?, cursor.raw_short_byte()?];
    Some(PressurePipeLabelGeometry { position, leader, discriminator, bytes: data.len() })
}

/// Whether a parsed body re-encodes bit for bit: writing its mapped
/// fields back into a copy of `data` reproduces `data` exactly.
pub(crate) fn re_encodes(data: &[u8], parsed: &PressurePipeLabelGeometry) -> bool {
    parsed.write_into(data).is_some_and(|out| out == data)
}

/// Writes one byte's bits MSB-first at bit offset `at` (the inverse of
/// [`Bits::raw_short_byte`] at a byte-aligned offset).
fn put_byte(data: &mut [u8], at: usize, byte: u8) -> Option<()> {
    for i in 0..8 {
        let pos = at + i;
        if pos / 8 >= data.len() {
            return None;
        }
        let mask = 1 << (7 - pos % 8);
        if (byte >> (7 - i)) & 1 == 1 {
            data[pos / 8] |= mask;
        } else {
            data[pos / 8] &= !mask;
        }
    }
    Some(())
}

/// Writes one raw little-endian double at bit offset `at` (the inverse
/// of [`Bits::raw_double`]).
fn put_double(data: &mut [u8], at: usize, value: f64) -> Option<()> {
    for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
        put_byte(data, at + i * 8, byte)?;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body of the reader's base form (generic values — no capture
    /// bytes): the head's constants, a discriminator, an anchor and a
    /// closed five-vertex rectangle, everything else zeros.
    fn body(position: [f64; 3], rectangle: [[f64; 3]; 4], discriminator: [u8; 2]) -> Vec<u8> {
        let mut data = vec![0u8; BASE_FORM];
        data[6] = discriminator[0];
        data[7] = discriminator[1];
        let closed: Vec<[f64; 3]> = rectangle.iter().copied().chain(std::iter::once(rectangle[0])).collect();
        let parsed = PressurePipeLabelGeometry {
            position,
            leader: closed.try_into().unwrap(),
            discriminator,
            bytes: BASE_FORM,
        };
        parsed.write_into(&data).unwrap()
    }

    /// A synthetic rectangle (generic coordinates).
    fn rectangle() -> [[f64; 3]; 4] {
        [
            [100.0, 200.0, 5.0],
            [110.0, 200.0, 5.0],
            [110.0, 210.0, 5.0],
            [100.0, 210.0, 5.0],
        ]
    }

    #[test]
    fn reads_the_mapped_fields_and_carries_the_rest() {
        let data = body([100.0, 200.0, 5.0], rectangle(), [0x12, 0x34]);
        let parsed = label(&data).unwrap();
        assert_eq!(parsed.position, [100.0, 200.0, 5.0]);
        assert_eq!(parsed.discriminator, [0x12, 0x34]);
        assert_eq!(parsed.bytes, BASE_FORM);
        // The rectangle: five vertices, the first equal to the last.
        assert_eq!(parsed.leader[0], parsed.leader[4]);
        assert_eq!(parsed.leader[0], [100.0, 200.0, 5.0]);
        assert_eq!(parsed.leader[2], [110.0, 210.0, 5.0]);
        // Lossless: the parse writes back over the body unchanged.
        assert!(re_encodes(&data, &parsed));
        // The windows are where the fields say: flipping one anchor bit
        // changes the read and breaks the identity.
        let mut other = data.clone();
        other[26] ^= 0x40;
        assert_ne!(label(&other).unwrap().position, parsed.position);
    }

    #[test]
    fn reads_the_dragged_form() {
        let mut data = body([100.0, 200.0, 5.0], rectangle(), [0x12, 0x34]);
        data.resize(DRAGGED_FORM, 0xAB);
        let parsed = label(&data).unwrap();
        assert_eq!(parsed.bytes, DRAGGED_FORM);
        assert!(re_encodes(&data, &parsed));
    }

    #[test]
    fn refuses_a_body_of_another_length() {
        let data = body([100.0, 200.0, 5.0], rectangle(), [0x12, 0x34]);
        assert!(label(&data[..BASE_FORM - 1]).is_none());
        let mut longer = data.clone();
        longer.push(0);
        assert!(label(&longer).is_none());
        // A written-back geometry refuses a body of another length too.
        let parsed = label(&data).unwrap();
        assert!(parsed.write_into(&longer).is_none());
    }

    /// The pnlabel captures (the `userclicks5` stages, gated by
    /// `PNLABEL_CAP_DIR`): every stage's records parse, re-encode bit
    /// for bit, and read back the captured typed values — the
    /// per-pipe anchor z, the created pair's shared anchor, the
    /// dragged form's moved anchor and rectangle (the .bak's first
    /// save carries the drag without the restyle), the restyle moving
    /// nothing positional.
    #[test]
    fn the_pnlabel_stages_read_like_the_application() {
        let Some(dir) = std::env::var_os("PNLABEL_CAP_DIR").map(std::path::PathBuf::from) else { return };
        let open = |name: &str| crate::io::dwg::DwgReader::from_file(dir.join(name)).unwrap().read().unwrap();
        let labels = |doc: &crate::CadDocument| -> Vec<(u64, PressurePipeLabelGeometry)> {
            let mut v: Vec<_> = doc
                .entities()
                .filter_map(|e| match e {
                    crate::entities::EntityType::Extended(x) => match &x.data {
                        crate::entities::ExtendedEntityData::Arch(a)
                            if a.dxf_name == "AECC_PRESSURE_PIPE_LABEL" =>
                        {
                            Some((x.common.handle.value(), a.pressure_pipe_label()))
                        }
                        _ => None,
                    },
                    _ => None,
                })
                .map(|(h, g)| (h, g.expect("every record reads")))
                .collect();
            v.sort_unstable_by_key(|(h, _)| *h);
            v
        };
        let mut reencoded = 0;
        let mut at = |doc: &crate::CadDocument, name: &str| {
            let labels = labels(doc);
            for (h, parsed) in &labels {
                let raw = doc
                    .entities()
                    .find_map(|e| match e {
                        crate::entities::EntityType::Extended(x) if x.common.handle.value() == *h => {
                            match &x.data {
                                crate::entities::ExtendedEntityData::Arch(a) => {
                                    Some(a.raw_dwg_data.clone().unwrap())
                                }
                                _ => None,
                            }
                        }
                        _ => None,
                    })
                    .unwrap();
                assert!(re_encodes(&raw, parsed), "{name} 0x{h:X}: re-encodes");
                reencoded += 1;
            }
            labels
        };
        let d0 = open("P0_pnlabel_0.dwg");
        let d1 = open("P1_pnlabel_1.dwg");
        let d2 = open("P2_pnlabel_2.dwg");
        let dbak = open("P2_pnlabel_2.bak");
        let d3 = open("P3_pnlabel_3.dwg");
        let d4 = open("P4_pnlabel_4.dwg");
        let p0 = at(&d0, "P0");
        let p1 = at(&d1, "P1");
        let p2 = at(&d2, "P2");
        let bak = at(&dbak, "P2 .bak");
        let p3 = at(&d3, "P3");
        let p4 = at(&d4, "P4");
        assert_eq!((p0.len(), p1.len(), p2.len(), bak.len(), p3.len(), p4.len()), (12, 15, 15, 15, 14, 13));
        assert_eq!(reencoded, 84, "every record of the six files");
        let of = |labels: &[(u64, PressurePipeLabelGeometry)], h: u64| {
            labels.iter().find(|(x, _)| *x == h).map(|(_, g)| g.clone()).unwrap()
        };
        // The created pair sits on one pipe at one anchor (same x, y,
        // z — the labels differ in their discriminator alone); the
        // third label sits on another pipe at another anchor.
        let created = [495388.9955302654, 574931.3618456669, 477.05072868956074];
        assert_eq!(of(&p1, 0x202D31F).position, created);
        assert_eq!(of(&p1, 0x202D320).position, created);
        assert_ne!(of(&p1, 0x202D31F).discriminator, of(&p1, 0x202D320).discriminator);
        assert_eq!(of(&p1, 0x202D321).position, [495414.9408103885, 574914.5244599576, 476.5808219751127]);
        // Three pipes, three anchor z values, in every stage.
        for (name, labels) in [("P0", &p0), ("P1", &p1), ("P2", &p2), ("P3", &p3), ("P4", &p4)] {
            let mut z: Vec<_> = labels.iter().map(|(_, g)| g.position[2]).collect();
            z.sort_by(|a, b| a.total_cmp(b));
            z.dedup();
            assert_eq!(z.len(), 3, "{name}: three pipes");
        }
        assert_eq!(of(&p1, 0x202D31F).leader[0], [495388.98988402676, 574931.3561994282, 477.05072868956074]);
        // The drag: the anchor moves in x and y, z carries; the
        // rectangle moves to the dragged point; the body takes the
        // dragged form (+27 bytes).
        let dragged = [495387.3454568904, 574931.5761807109, 477.05072868956074];
        assert_eq!(of(&p2, 0x202D320).position, dragged);
        assert_eq!(of(&p2, 0x202D320).position[2], of(&p1, 0x202D320).position[2]);
        assert_eq!(of(&p2, 0x202D320).bytes, DRAGGED_FORM);
        assert_eq!(of(&p2, 0x202D320).leader[0], [495387.3248611073, 574931.5555849278, 477.05072868956074]);
        assert_eq!(of(&p2, 0x202D320).leader[4], of(&p2, 0x202D320).leader[0]);
        assert_eq!(of(&p2, 0x202D320).discriminator, of(&p1, 0x202D320).discriminator);
        // The restyle: the collector style reference moves (the
        // entity's references, not the body); the body re-anchors the
        // placement slightly (the style's text geometry — x and y
        // shift, z, the pipe's elevation, carries) and its
        // discriminator carries.
        assert_eq!(of(&p2, 0x202D321).position, [495415.0019354393, 574914.5207299365, 476.5808219751127]);
        assert_eq!(of(&p2, 0x202D321).position[2], of(&p1, 0x202D321).position[2]);
        assert_ne!(of(&p2, 0x202D321).position, of(&p1, 0x202D321).position);
        assert_eq!(of(&p2, 0x202D321).discriminator, of(&p1, 0x202D321).discriminator);
        assert_eq!(of(&p2, 0x202D321).bytes, BASE_FORM);
        // The .bak (the first P2 save): the drag is in and the restyle
        // is mid-flight — the label's style reference is the first
        // pick 0x202D22E (P1 carries the created 0x20280C8, the dwg
        // the final 0x2028081) and the body carries that style's
        // placement. The chain takes the dwg: only it carries the
        // row's captured end state.
        assert_eq!(of(&bak, 0x202D320).position, dragged);
        assert_eq!(of(&bak, 0x202D320).bytes, DRAGGED_FORM);
        assert_eq!(of(&bak, 0x202D321).position, [495414.560899512, 574931.9111084673, 476.5808219751127]);
        assert_eq!(of(&bak, 0x202D321).bytes, BASE_FORM);
        let style_ref = |doc: &crate::CadDocument, h: u64| {
            doc.entities()
                .find_map(|e| match e {
                    crate::entities::EntityType::Extended(x) if x.common.handle.value() == h => {
                        match &x.data {
                            crate::entities::ExtendedEntityData::Arch(a) => Some(a.typed_handles()[3].0),
                            _ => None,
                        }
                    }
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(style_ref(&d1, 0x202D321), 0x20280C8);
        assert_eq!(style_ref(&dbak, 0x202D321), 0x202D22E);
        assert_eq!(style_ref(&d2, 0x202D321), 0x2028081);
    }
}
