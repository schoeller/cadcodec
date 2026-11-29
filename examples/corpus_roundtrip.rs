//! Corpus roundtrip pilot (wave 0): a manifest-driven builder.
//!
//! Two modes:
//!
//! ```text
//! cargo run --example corpus_roundtrip -- analyze <oracle.dwg> <manifest.json>
//! cargo run --example corpus_roundtrip -- build <manifest.json> <out.dwg>
//! ```
//!
//! `analyze` decodes an oracle drawing codec-side and produces a JSON
//! manifest: one entry per family (a class of entities) with the parameters
//! this crate's writers can reproduce, plus a `gaps` list for everything
//! present in the oracle that no writer covers. `build` reads a manifest and
//! writes a new drawing from it through the `create` writers (unknown
//! families are skipped — they are already gaps).
//!
//! Verification happens Civil 3D-side (bridge): the built drawing must open
//! and audit clean, and its census must show the manifest's written
//! families with the same counts.

use acadrust::classes::civil::{add_alignment_with_curves, add_assembly, add_cogo_point, add_corridor_with, add_parcel, add_pipe, add_pipe_network, add_profile, add_sample_line, add_sample_line_group, add_section_view, add_sections, add_site, add_structure, add_surface_profile, add_tin_surface, cpp_class_name, VertexCurve};
use acadrust::entities::{Arc, Circle, EntityType, Line, LwPolyline, LwVertex, MText, Polyline3D, Vertex3DPolyline};
use acadrust::io::dwg::{DwgReader, DwgWriter};
use acadrust::tables::Layer;
use acadrust::types::{Handle, Vector2, Vector3};
use std::collections::BTreeMap;

type Json = serde_json::Value;

fn jf(v: f64) -> Json {
    serde_json::json!(v)
}
fn j2(v: Vector2) -> Json {
    serde_json::json!([jf(v.x), jf(v.y)])
}
fn j3(v: Vector3) -> Json {
    serde_json::json!([jf(v.x), jf(v.y), jf(v.z)])
}
fn v2(v: &Json) -> Vector2 {
    Vector2::new(v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0))
}
fn v3(v: &Json) -> Vector3 {
    Vector3::new(v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0), v[2].as_f64().unwrap_or(0.0))
}

/// The census key of a native entity (the RX class the application shows).
fn native_key(e: &EntityType) -> Option<&'static str> {
    Some(match e {
        EntityType::Line(_) => "AcDbLine",
        EntityType::Circle(_) => "AcDbCircle",
        EntityType::Arc(_) => "AcDbArc",
        EntityType::Point(_) => "AcDbPoint",
        EntityType::Ellipse(_) => "AcDbEllipse",
        EntityType::Polyline(_) => "AcDb3dPolyline",
        EntityType::Polyline2D(_) => "AcDb2dPolyline",
        EntityType::Polyline3D(_) => "AcDb3dPolyline",
        EntityType::LwPolyline(_) => "AcDbPolyline",
        EntityType::MText(_) => "AcDbMText",
        EntityType::Text(_) => "AcDbText",
        EntityType::Spline(_) => "AcDbSpline",
        EntityType::Helix(_) => "AcDbHelix",
        EntityType::Dimension(_) => "AcDbDimension",
        EntityType::Hatch(_) => "AcDbHatch",
        EntityType::Solid(_) => "AcDbSolid",
        EntityType::Face3D(_) => "AcDbFace",
        EntityType::Insert(_) => "AcDbBlockReference",
        EntityType::Ray(_) => "AcDbRay",
        EntityType::XLine(_) => "AcDbXline",
        EntityType::Viewport(_) => "AcDbViewport",
        EntityType::AttributeDefinition(_) => "AcDbAttributeDefinition",
        EntityType::AttributeEntity(_) => "AcDbAttribute",
        EntityType::Leader(_) => "AcDbLeader",
        EntityType::MultiLeader(_) => "AcDbMLeader",
        EntityType::MLine(_) => "AcDbMline",
        EntityType::Mesh(_) => "AcDbSubDMesh",
        EntityType::RasterImage(_) => "AcDbRasterImage",
        EntityType::Solid3D(_) => "AcDb3dSolid",
        EntityType::Region(_) => "AcDbRegion",
        EntityType::Body(_) => "AcDbBody",
        EntityType::Surface(_) => "AcDbSurface",
        EntityType::Table(_) => "AcDbTable",
        EntityType::Tolerance(_) => "AcDbFcf",
        EntityType::PolyfaceMesh(_) => "AcDbPolyFaceMesh",
        EntityType::Wipeout(_) => "AcDbWipeout",
        EntityType::Shape(_) => "AcDbShape",
        EntityType::Underlay(_) => "AcDbUnderlayReference",
        EntityType::Ole2Frame(_) => "AcDbOle2Frame",
        EntityType::PolygonMesh(_) => "AcDbPolygonMesh",
        EntityType::Light(_) => "AcDbLight",
        EntityType::SectionSymbol(_) => "AcDbSectionSymbol",
        EntityType::ViewBorder(_) => "AcDbViewBorder",
        EntityType::Seqend(_) | EntityType::Block(_) | EntityType::BlockEnd(_) => return None,
        EntityType::Extended(_) => return None,
        EntityType::Unknown(_) => "AcDbUnknown",
    })
}

/// DXF name → the RX class the application shows, for classes the crate's
/// `cpp_class_name` table does not carry.
fn rx_fallback(dxf: &str) -> Option<&'static str> {
    Some(match dxf {
        "AECC_GRAPH_SECTION_VIEW" => "AeccDbGraphCrossSection",
        "AECC_SECTIONDATABAND_LABELGROUP" => "AeccDbSectionDataBandLabeling",
        "AEC_MVBLOCK_REF" => "AecDbMvBlockRef",
        "AECC_SAMPLELINE_LABELING" => "AeccDbSampleLineLabeling",
        _ => return None,
    })
}

fn census(doc: &acadrust::CadDocument) -> BTreeMap<String, usize> {
    let ms = doc.header.model_space_block_handle;
    let mut c: BTreeMap<String, usize> = BTreeMap::new();
    for e in doc.entities() {
        // Model space only — the application's census counts the same.
        let owned = match e {
            EntityType::Extended(x) => x.common.owner_handle.value() == ms.value(),
            other => other.common().owner_handle.value() == ms.value(),
        };
        if !owned {
            continue;
        }
        let key = match e {
            EntityType::Extended(x) => match &x.data {
                acadrust::entities::ExtendedEntityData::Arch(a) => cpp_class_name(&a.dxf_name)
                    .or_else(|| rx_fallback(&a.dxf_name))
                    .unwrap_or(&a.dxf_name)
                    .to_string(),
                _ => continue,
            },
            other => native_key(other).unwrap_or("AcDbUnknown").to_string(),
        };
        *c.entry(key).or_default() += 1;
    }
    c
}

/// Doc-wide class histogram of the non-graphical Civil objects (part
/// definitions, parts lists, styles, survey records): what the model-space
/// census does not show. Recorded in the manifest; build writes none of it.
fn object_census(doc: &acadrust::CadDocument) -> BTreeMap<String, usize> {
    let mut c: BTreeMap<String, usize> = BTreeMap::new();
    for o in doc.objects.values() {
        if let acadrust::objects::ObjectType::Arch(a) = o {
            *c.entry(a.dxf_name.clone()).or_default() += 1;
        }
    }
    c
}

/// Doc-wide entity histogram (every owner, model space or not).
fn doc_census(doc: &acadrust::CadDocument) -> BTreeMap<String, usize> {
    let mut c: BTreeMap<String, usize> = BTreeMap::new();
    for e in doc.entities() {
        let key = match e {
            EntityType::Extended(x) => match &x.data {
                acadrust::entities::ExtendedEntityData::Arch(a) => cpp_class_name(&a.dxf_name)
                    .or_else(|| rx_fallback(&a.dxf_name))
                    .unwrap_or(&a.dxf_name)
                    .to_string(),
                _ => continue,
            },
            other => native_key(other).unwrap_or("AcDbUnknown").to_string(),
        };
        *c.entry(key).or_default() += 1;
    }
    c
}

// ---------------- alignment label groups (W1-5: the D010 writer) ----------------

/// Minimal bit cursor over a label record (the `labels.rs` grammar), for
/// the fields the public readers do not surface (the per-label keys, the
/// settings' words and doubles, the range, the residual bytes).
struct LabelBits<'a> {
    data: &'a [u8],
    pos: usize,
    end: usize,
}

impl<'a> LabelBits<'a> {
    fn new(data: &'a [u8], pos: usize, end: usize) -> Self {
        Self { data, pos, end: end.min(data.len() * 8) }
    }
    fn bit(&mut self) -> Option<bool> {
        (self.pos < self.end).then(|| {
            let b = (self.data[self.pos / 8] >> (7 - self.pos % 8)) & 1 == 1;
            self.pos += 1;
            b
        })
    }
    fn bits_value(&mut self, n: usize) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..n {
            v = (v << 1) | self.bit()? as u32;
        }
        Some(v)
    }
    fn raw_byte(&mut self) -> Option<u8> {
        Some(self.bits_value(8)? as u8)
    }
    fn bit_long(&mut self) -> Option<u32> {
        match self.bits_value(2)? {
            0 => {
                let mut by = [0u8; 4];
                for b in &mut by {
                    *b = self.raw_byte()?;
                }
                Some(u32::from_le_bytes(by))
            }
            1 => self.raw_byte().map(|v| v as u32),
            2 => Some(0),
            _ => Some(256),
        }
    }
    fn bit_short(&mut self) -> Option<u16> {
        match self.bits_value(2)? {
            0 => {
                let lo = self.raw_byte()?;
                let hi = self.raw_byte()?;
                Some(u16::from_le_bytes([lo, hi]))
            }
            1 => self.raw_byte().map(|v| v as u16),
            2 => Some(0),
            _ => Some(256),
        }
    }
    fn bit_double(&mut self) -> Option<f64> {
        match self.bits_value(2)? {
            0 => {
                let mut by = [0u8; 8];
                for b in &mut by {
                    *b = self.raw_byte()?;
                }
                Some(f64::from_le_bytes(by))
            }
            1 => Some(1.0),
            2 => Some(0.0),
            _ => Some(0.0),
        }
    }
}

/// One key's value, by the key's type (alignment.rs `read_key`); the
/// corpus groups' keys carry doubles, longs and bytes.
fn label_key_value(bits: &mut LabelBits, key: u32) -> Option<acadrust::classes::civil::LabelKeyValue> {
    use acadrust::classes::civil::LabelKeyValue;
    Some(match key >> 24 {
        0x01 | 0x0A | 0x0D => LabelKeyValue::Long(bits.bit_long()?),
        0x02 => LabelKeyValue::Double(bits.bit_double()?),
        0x03 | 0x1A => LabelKeyValue::Byte(bits.raw_byte()?),
        0x04 | 0x0F | 0x10 | 0x12 => return None,
        _ => return None,
    })
}

fn label_skip_key_value(bits: &mut LabelBits, key: u32) -> Option<()> {
    Some(match key >> 24 {
        0x01 | 0x0A | 0x0D => {
            bits.bit_long()?;
        }
        0x02 => {
            bits.bit_double()?;
        }
        0x03 | 0x1A => {
            bits.raw_byte()?;
        }
        0x04 | 0x0F | 0x10 | 0x12 => {}
        _ => return None,
    })
}

fn label_override_property(bits: &mut LabelBits) -> Option<acadrust::classes::civil::LabelOverrideProperty> {
    use acadrust::classes::civil::{LabelOverrideProperty, LabelOverrideValue};
    let id = bits.raw_byte()?;
    let set = u16::from_le_bytes([bits.raw_byte()?, bits.raw_byte()?]);
    let value = match bits.bits_value(7)? {
        2 => LabelOverrideValue::Double(bits.bit_double()?),
        3 | 26 => LabelOverrideValue::Byte(bits.raw_byte()?),
        8 | 9 => LabelOverrideValue::Point([bits.bit_double()?, bits.bit_double()?, bits.bit_double()?]),
        13 | 25 => LabelOverrideValue::Long(bits.bit_long()?),
        16 => LabelOverrideValue::None,
        _ => return None,
    };
    bits.bits_value(3)?;
    Some(LabelOverrideProperty { id, set, value })
}

fn label_of_record(bits: &mut LabelBits) -> Option<acadrust::classes::civil::AlignmentGroupLabel> {
    use acadrust::classes::civil::AlignmentGroupLabel;
    let mut keys = Vec::new();
    for _ in 0..bits.bit_long()? {
        let k = bits.bit_long()?;
        let v = label_key_value(bits, k)?;
        keys.push((k, v));
    }
    bits.bits_value(2)?;
    bits.raw_byte()?;
    bits.bit_long()?;
    let ids = (0..bits.bit_long()?).map(|_| bits.bit_long()).collect::<Option<Vec<_>>>()?;
    (bits.bit_long()? == 0).then_some(())?;
    let mut overrides = Vec::new();
    for _ in 0..bits.bit_long()? {
        (bits.bit_long()? == 1).then_some(())?;
        bits.bit_long()?;
        bits.bit_long()?;
        bits.bits_value(2)?;
        let size = bits.raw_byte()?;
        (size % 8 == 0).then_some(())?;
        let mut props = Vec::new();
        for _ in 0..size / 8 {
            props.push(label_override_property(bits)?);
        }
        overrides.push(props);
    }
    Some(AlignmentGroupLabel { keys, ids, overrides })
}

/// The full record of one alignment label group, by its fields; `None`
/// for a form the writer does not cover (graceful refusal).
fn decode_alignment_label_group(kind: acadrust::classes::civil::AlignmentLabelGroupKind, data: &[u8], start: usize, end: usize) -> Option<acadrust::classes::civil::AlignmentLabelGroup> {
    use acadrust::classes::civil::AlignmentLabelGroup;
    let mut b = LabelBits::new(data, start, end);
    for _ in 0..6 {
        b.bit_long()?;
    }
    b.bits_value(6)?;
    let mut guid = [0u8; 16];
    for g in &mut guid {
        *g = b.raw_byte()?;
    }
    for _ in 0..4 {
        b.bit_long()?;
    }
    b.bits_value(3)?;
    let mut labels = Vec::new();
    for _ in 0..b.bit_long()? {
        labels.push(label_of_record(&mut b)?);
    }
    for _ in 0..b.bit_long()? {
        let k = b.bit_long()?;
        label_skip_key_value(&mut b, k)?;
    }
    let words = (b.bit_long()?, b.bit_long()?);
    let mut doubles = [0.0; 5];
    for d in &mut doubles {
        *d = b.bit_double()?;
    }
    let range = (b.bits_value(3)?, b.bit_double()?, b.bit_double()?);
    let (increment, point_kinds) = if kind == acadrust::classes::civil::AlignmentLabelGroupKind::GeomPoint {
        let n = b.bit_long()?;
        let mut kinds = Vec::new();
        for _ in 0..n {
            let v = match b.bits_value(2)? {
                0 => {
                    let mut by = [0u8; 4];
                    for x in &mut by {
                        *x = b.raw_byte()?;
                    }
                    u32::from_le_bytes(by)
                }
                1 => b.raw_byte()? as u32,
                2 => 0,
                _ => 256,
            };
            kinds.push(v);
        }
        (None, kinds)
    } else {
        (Some(b.bit_double()?), Vec::new())
    };
    (b.bit()? == false).then_some(())?;
    (b.bit_short()? == 0x04BE && b.pos == end).then_some(())?;
    Some(AlignmentLabelGroup { kind, labels, words, doubles, range, increment, point_kinds, guid })
}

fn align_label_kind_of(dxf: &str) -> Option<acadrust::classes::civil::AlignmentLabelGroupKind> {
    use acadrust::classes::civil::AlignmentLabelGroupKind as K;
    Some(match dxf {
        "AECC_ALIGNMENT_STATION_LABEL_GROUP" => K::Station,
        "AECC_ALIGNMENT_MINOR_STATION_LABEL_GROUP" => K::MinorStation,
        "AECC_ALIGNMENT_GEOMPOINT_LABEL_GROUP" => K::GeomPoint,
        _ => return None,
    })
}

fn arch_of(doc: &acadrust::CadDocument, handle: Handle) -> Option<acadrust::classes::arch::ArchEntityData> {
    match doc.get_entity(handle) {
        Some(EntityType::Extended(x)) => match &x.data {
            acadrust::entities::ExtendedEntityData::Arch(a) => Some(a.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn all_of(doc: &acadrust::CadDocument, dxf: &str) -> Vec<Handle> {
    let ms = doc.header.model_space_block_handle;
    doc.entities()
        .filter(|e| match e {
            EntityType::Extended(x) => x.common.owner_handle.value() == ms.value(),
            _ => false,
        })
        .filter_map(|e| match e {
            EntityType::Extended(x) => match &x.data {
                acadrust::entities::ExtendedEntityData::Arch(a) if a.dxf_name == dxf => Some(x.common.handle),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

fn gap(family: &str, count: usize, missing: &str, implementable: &str) -> Json {
    serde_json::json!({ "family": family, "count": count, "missing": missing, "implementable": implementable })
}

/// A network part's name (the text the application shows in the part
/// list): the writer names parts `Structure - (n)` / `Pipe - (n)` and the
/// application may suffix a duplicate with ` (1)` (Pipe Networks-3B's
/// eleventh pipe is `Pipe - (10) (1)`).
fn part_name(strings: &[String], prefix: &str) -> Json {
    strings
        .iter()
        .find(|s| s.starts_with(prefix) && s[prefix.len().min(s.len())..].starts_with(" - ("))
        .map(|s| Json::from(s.as_str()))
        .unwrap_or(Json::Null)
}

/// The connector topology of the network's parts: connector handle →
/// (paired connector, owning part) from each `AECC_NETWORK_PART_CONNECTOR`
/// record's references (soft 0, hard owner 0, pair, part).
fn connector_map(doc: &acadrust::CadDocument) -> BTreeMap<u64, (u64, u64)> {
    all_of(doc, "AECC_NETWORK_PART_CONNECTOR")
        .iter()
        .filter_map(|h| {
            let a = arch_of(doc, *h)?;
            let refs = a.typed_handles();
            Some((h.value(), (refs.get(2)?.0, refs.get(3)?.0)))
        })
        .collect()
}

/// A pipe's own connectors (the ones whose owning part it is), in the
/// order its record lists them: start then end (the order
/// `connect_pipe` writes).
fn pipe_connectors(pipe: Handle, a: &acadrust::classes::arch::ArchEntityData, connectors: &BTreeMap<u64, (u64, u64)>) -> Vec<u64> {
    a.typed_handles()
        .iter()
        .filter(|(v, _)| connectors.get(v).map(|(_, part)| *part) == Some(pipe.value()))
        .map(|(v, _)| *v)
        .collect()
}

/// The spiral groups of an alignment, in element (station) order: a
/// consecutive `SpiralIn / arc / SpiralOut` run (the application's
/// spiraled form) or the writers' single `FreeSpiralCurveSpiral`, as
/// `{"kind": "scs", "spiral_in", "radius", "spiral_out"}`; a lone arc as
/// `{"kind": "arc"}`.
fn alignment_curve_groups(els: &[acadrust::classes::civil::AlignmentElement]) -> Vec<Json> {
    use acadrust::classes::civil::AlignmentElementKind as K;
    let mut groups: Vec<Json> = Vec::new();
    let mut spir_in: Option<(f64, f64)> = None; // (length, radius)
    let mut spir_out: Option<f64> = None;
    let flush = |groups: &mut Vec<Json>, spir_in: &mut Option<(f64, f64)>, spir_out: &mut Option<f64>| {
        if let Some((len, radius)) = *spir_in {
            groups.push(serde_json::json!({ "kind": "scs", "spiral_in": jf(len), "radius": jf(radius), "spiral_out": jf(spir_out.unwrap_or(0.0)) }));
        }
        *spir_in = None;
        *spir_out = None;
    };
    for e in els {
        match &e.kind {
            K::SpiralIn { length, radius, .. } => {
                spir_in = Some((*length, *radius));
            }
            K::SpiralOut { length, .. } => {
                spir_out = Some(*length);
            }
            K::FreeSpiralCurveSpiral { spiral_in, radius, spiral_out } => {
                flush(&mut groups, &mut spir_in, &mut spir_out);
                groups.push(serde_json::json!({ "kind": "scs", "spiral_in": jf(*spiral_in), "radius": jf(*radius), "spiral_out": jf(*spiral_out) }));
            }
            K::FixedArc { .. } | K::FreeArc { .. } => {
                // An arc inside a spiral run belongs to its SCS group; a
                // lone arc is its own group.
                if spir_in.is_none() {
                    groups.push(serde_json::json!({ "kind": "arc" }));
                }
            }
            // Lines (and any element kind the groups cannot adjoin) end a
            // run.
            _ => flush(&mut groups, &mut spir_in, &mut spir_out),
        }
    }
    flush(&mut groups, &mut spir_in, &mut spir_out);
    groups
}

/// The alignment's elements in chain (station) order, following the
/// elements' next links from the run's start.
fn chain_order(els: &[acadrust::classes::civil::AlignmentElement]) -> Option<Vec<acadrust::classes::civil::AlignmentElement>> {
    let by_id = |id: i16| els.iter().find(|e| e.id == id);
    let mut chain: Vec<acadrust::classes::civil::AlignmentElement> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut cur = els.iter().find(|e| e.previous == 0 || by_id(e.previous).is_none())?.clone();
    loop {
        if !seen.insert(cur.id) {
            break;
        }
        let next_id = cur.next;
        chain.push(cur);
        if next_id == 0 {
            break;
        }
        cur = by_id(next_id)?.clone();
    }
    (!chain.is_empty()).then_some(chain)
}

/// The element walk for a fully-spiraled alignment: its PIs are the
/// tangent intersections of the stored fixed lines (the free-curve
/// writers' own input), not chord fits of the stroked solve — the chord
/// walk puts a spiraled vertex's PI inside the true one by half the
/// spiral deflection, which the SCS solve then reproduces as a short arc.
/// Returns `(vertices, curve_radii, curves)` when every curve group in
/// the chain is an SCS and the walk covers the run; `None` otherwise (the
/// caller keeps its stroked-polyline walk).
fn element_scs_walk(els: &[acadrust::classes::civil::AlignmentElement]) -> Option<(Vec<Vector2>, Vec<f64>, Vec<Json>)> {
    use acadrust::classes::civil::AlignmentElementKind as K;
    let chain = chain_order(els)?;
    let line_of = |e: &acadrust::classes::civil::AlignmentElement| match &e.kind {
        K::FixedLine { start, end } => Some((*start, *end)),
        _ => None,
    };
    let intersect = |l1: (Vector2, Vector2), l2: (Vector2, Vector2)| -> Option<Vector2> {
        let (p1, p2) = l1;
        let (p3, p4) = l2;
        let d1 = p2 - p1;
        let d2 = p4 - p3;
        let den = d1.x * d2.y - d1.y * d2.x;
        if den.abs() < 1e-12 {
            return None;
        }
        let t = ((p3.x - p1.x) * d2.y - (p3.y - p1.y) * d2.x) / den;
        Some(p1 + d1 * t)
    };
    let is_group_member = |e: &acadrust::classes::civil::AlignmentElement| {
        matches!(e.kind, K::SpiralIn { .. } | K::SpiralOut { .. } | K::FixedArc { .. } | K::FreeSpiralCurveSpiral { .. })
    };
    let mut vertices: Vec<Vector2> = Vec::new();
    let mut radii: Vec<f64> = Vec::new();
    let mut curves: Vec<Json> = Vec::new();
    // The run starts on a stored line point.
    let first = line_of(chain.first()?)?;
    vertices.push(first.0);
    let mut prev_line: Option<(Vector2, Vector2)> = Some(first);
    let mut group: Option<(f64, f64, f64)> = None; // (spiral_in, radius, spiral_out)
    for (idx, e) in chain.iter().enumerate() {
        match &e.kind {
            K::SpiralIn { length, radius, .. } => {
                if group.replace((*length, *radius, 0.0)).is_some() {
                    return None;
                }
            }
            K::SpiralOut { length, .. } => {
                let Some(g) = group.as_mut() else { return None };
                g.2 = *length;
            }
            K::FixedArc { .. } => {
                // An arc only adjoins spirals here; a lone fixed arc is
                // not this walk's shape.
                if group.is_none() {
                    return None;
                }
            }
            K::FreeSpiralCurveSpiral { spiral_in, radius, spiral_out } => {
                if group.replace((*spiral_in, *radius, *spiral_out)).is_some() {
                    return None;
                }
            }
            K::FixedLine { .. } => {
                // A pending group's PI: the tangent intersection of the
                // line before and the line after the group (this line
                // when it follows it).
                if let Some((sin, r, sout)) = group.take() {
                    let next_line = chain[idx..].iter().find(|e| matches!(e.kind, K::FixedLine { .. })).and_then(|e| line_of(e));
                    let (l1, l2) = (prev_line?, next_line?);
                    let pi = intersect(l1, l2)?;
                    vertices.push(pi);
                    radii.push(r);
                    curves.push(serde_json::json!({ "kind": "scs", "spiral_in": jf(sin), "radius": jf(r), "spiral_out": jf(sout) }));
                }
                let (start, end) = line_of(e)?;
                let next_is_group = chain.get(idx + 1).map(|n| is_group_member(n)).unwrap_or(false);
                if !next_is_group {
                    // A line end is a vertex unless it repeats the last
                    // one (the group's PI the line starts at).
                    let repeat = vertices.last().is_some_and(|v| (v.x - end.x).abs() < 1e-12 && (v.y - end.y).abs() < 1e-12);
                    if !repeat {
                        vertices.push(end);
                        radii.push(0.0);
                        curves.push(Json::Null);
                    }
                }
                prev_line = Some((start, end));
            }
            _ => return None,
        }
    }
    (group.is_none() && vertices.len() >= 2).then_some((vertices, radii, curves))
}

// ---------------- analyze ----------------

fn analyze(doc: &acadrust::CadDocument, source: &str, mcp_census: Option<Json>) -> Json {
    let mut families: Vec<Json> = Vec::new();
    let mut gaps: Vec<Json> = Vec::new();

    // ---- native families ----
    let ms = doc.header.model_space_block_handle;
    let mut plines = Vec::new();
    let mut lwplines = Vec::new();
    let mut circles = Vec::new();
    let mut arcs = Vec::new();
    let mut lines = Vec::new();
    let mut mtexts = Vec::new();
    let mut texts = Vec::new();
    let mut inserts = Vec::new();
    let mut hatches = Vec::new();
    let mut tables = Vec::new();
    let mut native_gaps: BTreeMap<String, usize> = BTreeMap::new();
    for e in doc.entities() {
        let owned = match e {
            EntityType::Extended(_) => true, // civil families filter by class below
            other => other.common().owner_handle.value() == ms.value(),
        };
        if !owned {
            continue;
        }
        match e {
            EntityType::Polyline3D(p) => plines.push(p),
            EntityType::LwPolyline(p) => lwplines.push(p),
            EntityType::Circle(c) => circles.push(c),
            EntityType::Arc(a) => arcs.push(a),
            EntityType::Line(l) => lines.push(l),
            EntityType::MText(m) => mtexts.push(m),
            EntityType::Text(t) => texts.push(t),
            EntityType::Insert(i) => inserts.push(i.clone()),
            EntityType::Hatch(h) => hatches.push(h),
            EntityType::Table(t) => tables.push(t),
            EntityType::Extended(_) => {}
            other => {
                let key = native_key(other).unwrap_or("AcDbUnknown");
                *native_gaps.entry(key.to_string()).or_default() += 1;
            }
        }
    }
    if !arcs.is_empty() {
        families.push(serde_json::json!({ "family": "arc", "count": arcs.len(), "items": arcs.iter().map(|a| serde_json::json!({
            "layer": a.common.layer, "center": j3(a.center), "radius": jf(a.radius),
            "start_angle": jf(a.start_angle), "end_angle": jf(a.end_angle),
        })).collect::<Vec<_>>() }));
    }
    if !plines.is_empty() {
        families.push(serde_json::json!({ "family": "polyline3d", "count": plines.len(), "items": plines.iter().map(|p| serde_json::json!({
            "layer": p.common.layer,
            "closed": p.flags.closed,
            "vertices": p.vertices.iter().map(|v| j3(v.position)).collect::<Vec<_>>(),
        })).collect::<Vec<_>>() }));
    }
    if !lwplines.is_empty() {
        families.push(serde_json::json!({ "family": "lwpolyline", "count": lwplines.len(), "items": lwplines.iter().map(|p| serde_json::json!({
            "layer": p.common.layer, "closed": p.is_closed, "elevation": jf(p.elevation),
            "vertices": p.vertices.iter().map(|v| serde_json::json!([jf(v.location.x), jf(v.location.y), jf(v.bulge)])).collect::<Vec<_>>(),
        })).collect::<Vec<_>>() }));
    }
    if !circles.is_empty() {
        families.push(serde_json::json!({ "family": "circle", "count": circles.len(), "items": circles.iter().map(|c| serde_json::json!({
            "layer": c.common.layer, "center": j3(c.center), "radius": jf(c.radius),
        })).collect::<Vec<_>>() }));
    }
    if !lines.is_empty() {
        families.push(serde_json::json!({ "family": "line", "count": lines.len(), "items": lines.iter().map(|l| serde_json::json!({
            "layer": l.common.layer, "start": j3(l.start), "end": j3(l.end),
        })).collect::<Vec<_>>() }));
    }
    if !mtexts.is_empty() {
        families.push(serde_json::json!({ "family": "mtext", "count": mtexts.len(), "items": mtexts.iter().map(|m| serde_json::json!({
            "layer": m.common.layer, "text": m.value, "location": j3(m.insertion_point), "height": jf(m.height),
        })).collect::<Vec<_>>() }));
    }
    // Single-line text (packet H gap log H-1): the crate's typed AcDbText
    // writer (write_text) is wired — harvest every stored-form field the
    // writer emits so the rebuild round-trips the decode exactly. halign /
    // valign are the writer's own BS 72/73 codes (Left/Baseline = 0); the
    // alignment point is stored only when an alignment mode uses it (the
    // reader's rule — left/baseline decodes to None and the writer emits
    // the zero flag back for None).
    if !texts.is_empty() {
        families.push(serde_json::json!({ "family": "text", "count": texts.len(), "items": texts.iter().map(|t| serde_json::json!({
            "layer": t.common.layer, "text": t.value, "position": j3(t.insertion_point), "height": jf(t.height),
            "rotation": jf(t.rotation), "width_factor": jf(t.width_factor), "oblique_angle": jf(t.oblique_angle),
            "style": t.style, "halign": t.horizontal_alignment as u8, "valign": t.vertical_alignment as u8,
            "alignment_point": t.alignment_point.map(j3),
            "normal": j3(t.normal), "thickness": jf(t.thickness), "generation_flags": t.generation_flags,
        })).collect::<Vec<_>>() }));
    }

    // Native blocks (#703): definitions with their member entities and
    // the model-space inserts, serialized by fields. The identity
    // handles (entity/owner/layer/linetype/plot style/attribute chain)
    // are drawing-local: neutralized on BOTH sides so the verify compare
    // judges names, placement, geometry and appearance — the rebuilt
    // file carries its own handles. A member entity type the crate does
    // not deserialize stays a native gap (graceful None).
    //
    // Two drawing-local forms get canonical, not neutralized:
    // - an anonymous record's name (the DWG header stores it bare and a
    //   reader renumbers it on reopen — ACAD's own convention): its
    //   canonical name is *A{ordinal among the anonymous records};
    // - an associative hatch's boundary references: the boundaries are
    //   fellow members, so each boundary handle is stored as the
    //   member's ordinal within its record (null when it names a
    //   non-member).
    fn neutralize_handles(v: &mut Json) {
        match v {
            Json::Object(map) => {
                for (k, val) in map.iter_mut() {
                    match k.as_str() {
                        "handle" | "owner_handle" => *val = Json::from(0u64),
                        "layer_handle" | "linetype_handle" | "plotstyle_handle" | "xdictionary_handle"
                        | "seqend_handle" | "view_rep_handle" | "color_book_handle" | "material_handle"
                        | "full_visual_style_handle" | "face_visual_style_handle" | "edge_visual_style_handle"
                        | "r12_metadata" => *val = Json::Null,
                        "reactors" => *val = serde_json::json!([]),
                        _ => neutralize_handles(val),
                    }
                }
            }
            Json::Array(a) => for x in a { neutralize_handles(x); },
            _ => {}
        }
    }
    fn canonicalize_block_names(v: &mut Json, canon: &std::collections::HashMap<String, String>) {
        match v {
            Json::Object(map) => {
                if let Some(Json::String(bn)) = map.get_mut("block_name") {
                    if let Some(c) = canon.get(bn.as_str()) {
                        *bn = c.clone();
                    }
                }
                for (_k, val) in map.iter_mut() {
                    canonicalize_block_names(val, canon);
                }
            }
            Json::Array(a) => for x in a { canonicalize_block_names(x, canon); },
            _ => {}
        }
    }
    fn memberize_boundaries(v: &mut Json, ordinals: &std::collections::HashMap<u64, usize>) {
        match v {
            Json::Object(map) => {
                for (k, val) in map.iter_mut() {
                    if k == "boundary_handles" {
                        if let Json::Array(a) = val {
                            for x in a.iter_mut() {
                                if let Some(h) = x.as_u64() {
                                    *x = match ordinals.get(&h) {
                                        Some(i) => Json::from(*i as u64),
                                        None => Json::Null,
                                    };
                                }
                            }
                        }
                    } else {
                        memberize_boundaries(val, ordinals);
                    }
                }
            }
            Json::Array(a) => for x in a { memberize_boundaries(x, ordinals); },
            _ => {}
        }
    }
    let mut anon_ordinal = 0usize;
    let mut canon_name: std::collections::HashMap<String, String> = Default::default();
    for r in doc.block_records.iter() {
        if r.name == "*Model_Space" || r.name.starts_with("*Paper_Space") {
            continue;
        }
        let name = if r.flags.anonymous {
            let n = format!("*A{anon_ordinal}");
            anon_ordinal += 1;
            n
        } else {
            r.name.clone()
        };
        canon_name.insert(r.name.clone(), name);
    }
    let carried_records: Vec<Json> = doc
        .block_records
        .iter()
        .filter(|r| r.name != "*Model_Space" && !r.name.starts_with("*Paper_Space"))
        .map(|r| {
            let mut members: Vec<Json> = Vec::new();
            let mut member_ordinal: std::collections::HashMap<u64, usize> = Default::default();
            for h in &r.entity_handles {
                let Some(e) = doc.get_entity(*h) else { continue };
                if matches!(e, EntityType::Block(_) | EntityType::BlockEnd(_) | EntityType::Seqend(_)) {
                    continue;
                }
                let Ok(mut v) = serde_json::to_value(e) else { continue };
                neutralize_handles(&mut v);
                member_ordinal.insert(h.value(), members.len());
                members.push(v);
            }
            for m in &mut members {
                memberize_boundaries(m, &member_ordinal);
                canonicalize_block_names(m, &canon_name);
            }
            serde_json::json!({
                "name": canon_name.get(&r.name).cloned().unwrap_or_else(|| r.name.clone()),
                "base_point": j3(r.base_point),
                "flags": r.flags, "units": r.units,
                "explodable": r.explodable, "scale_uniformly": r.scale_uniformly,
                "description": r.description, "xref_path": r.xref_path,
                "members": members,
            })
        })
        .collect();
    if !carried_records.is_empty() {
        families.push(serde_json::json!({ "family": "block_record", "count": carried_records.len(), "items": carried_records }));
    }
    {
        let carried: std::collections::HashSet<String> = doc.block_records.iter().filter(|r| r.name != "*Model_Space" && !r.name.starts_with("*Paper_Space")).map(|r| r.name.clone()).collect();
        let mut built: Vec<Json> = Vec::new();
        let mut skipped = 0usize;
        for i in &inserts {
            if !carried.contains(&i.block_name) {
                skipped += 1;
                continue;
            }
            let Some(mut v) = serde_json::to_value(i).ok() else { skipped += 1; continue; };
            neutralize_handles(&mut v);
            canonicalize_block_names(&mut v, &canon_name);
            built.push(v);
        }
        if !built.is_empty() {
            families.push(serde_json::json!({ "family": "insert", "count": built.len(), "items": built }));
        }
        if skipped > 0 {
            *native_gaps.entry("AcDbBlockReference".to_string()).or_default() += skipped;
        }
    }

    // Hatches (gap I-4, Quantities-6's 43): the crate's typed write_hatch
    // round-trips the stored form; the carry is the block_record member
    // pattern (#703) applied to model space — the full typed field set
    // through serde, identity handles neutralized on BOTH sides. An
    // associative hatch's boundary references name fellow model-space
    // entities: each handle is stored as a {"family", "ordinal"} token
    // over the native families in their build order (null when the target
    // is not a carried family), and build restores the fresh handles the
    // same way (the boundary itself is carried by its family).
    let ordinals_of_native: Vec<(&str, Vec<u64>)> = vec![
        ("polyline3d", plines.iter().map(|p| p.common.handle.value()).collect()),
        ("lwpolyline", lwplines.iter().map(|p| p.common.handle.value()).collect()),
        ("circle", circles.iter().map(|c| c.common.handle.value()).collect()),
        ("arc", arcs.iter().map(|a| a.common.handle.value()).collect()),
        ("line", lines.iter().map(|l| l.common.handle.value()).collect()),
        ("mtext", mtexts.iter().map(|m| m.common.handle.value()).collect()),
        ("text", texts.iter().map(|t| t.common.handle.value()).collect()),
    ];
    let boundary_token = |h: u64| -> Json {
        ordinals_of_native
            .iter()
            .find_map(|(fam, hs)| hs.iter().position(|v| *v == h).map(|i| serde_json::json!({ "family": fam, "ordinal": i })))
            .unwrap_or(Json::Null)
    };
    if !hatches.is_empty() {
        let items: Vec<Json> = hatches
            .iter()
            .filter_map(|h| {
                let Ok(mut v) = serde_json::to_value(h) else { return None };
                neutralize_handles(&mut v);
                if let Some(paths) = v.get_mut("paths").and_then(|p| p.as_array_mut()) {
                    for p in paths {
                        if let Some(bhs) = p.get_mut("boundary_handles").and_then(|b| b.as_array_mut()) {
                            for b in bhs.iter_mut() {
                                *b = b.as_u64().map(boundary_token).unwrap_or(Json::Null);
                            }
                        }
                    }
                }
                Some(v)
            })
            .collect();
        families.push(serde_json::json!({ "family": "hatch", "count": hatches.len(), "items": items }));
    }

    // Tables (gap I-4, the sibling AcDbTable carry): the typed write_table
    // round-trips the stored form, by the same full-field serde carry. The
    // two drawing-local references the rebuilt table cannot share with the
    // oracle are neutralized on BOTH sides: the table style (a TABLESTYLE
    // table entry the pilot bin does not rebuild — the writer emits the
    // null hard pointer for None) and the content block. The content block
    // IS carried by the block_record family, so the harvest resolves its
    // handle to the record's (canonical) NAME and build restores the
    // rebuilt record's handle through the writer's own block_name lookup.
    fn neutralize_table_handles(v: &mut Json) {
        match v {
            Json::Object(map) => {
                for (k, val) in map.iter_mut() {
                    match k.as_str() {
                        "table_style_handle" | "block_record_handle" | "block_handle" | "text_style_handle"
                        | "line_type_handle" | "field_handle" | "dwg_unknown_handle" => {
                            *val = Json::Null;
                        }
                        // a Vec, not an Option — the empty list is its null
                        "field_handles" => {
                            *val = serde_json::json!([]);
                        }
                        _ => neutralize_table_handles(val),
                    }
                }
            }
            Json::Array(a) => for x in a { neutralize_table_handles(x); },
            _ => {}
        }
    }
    if !tables.is_empty() {
        let items: Vec<Json> = tables
            .iter()
            .filter_map(|t| {
                let Ok(mut v) = serde_json::to_value(t) else { return None };
                neutralize_handles(&mut v);
                neutralize_table_handles(&mut v);
                let rec_name = t
                    .block_record_handle
                    .and_then(|h| doc.block_records.iter().find(|r| r.handle == h))
                    .map(|r| canon_name.get(&r.name).cloned().unwrap_or_else(|| r.name.clone()));
                v.as_object_mut()?.insert("block_record_name".into(), rec_name.map(Json::String).unwrap_or(Json::Null));
                Some(v)
            })
            .collect();
        families.push(serde_json::json!({ "family": "table", "count": tables.len(), "items": items }));
    }
    for (key, count) in native_gaps {
        gaps.push(gap(&key, count, "no native writer wired into this bin", "uncertain — the crate writes some of these natively; the pilot bin does not"));
    }

    // ---- civil families ----
    // COGO points: number, position, raw description and name (the fields
    // the writer + decoder round-trip; styles are defaults).
    let cogo = acadrust::classes::civil::cogo_points(doc);
    if !cogo.is_empty() {
        families.push(serde_json::json!({ "family": "cogo_point", "count": cogo.len(), "items": cogo.iter().map(|p| serde_json::json!({
            "number": p.number,
            "position": j3(p.position),
            "description": p.description,
            "name": p.name,
        })).collect::<Vec<_>>() }));
    }

    // Gravity pipe networks: the parts the writers reproduce. The network
    // record itself is rebuilt by add_pipe_network under the decoded name
    // (W1-3); the parts carry their names, and the pipes their connector
    // topology (which structure each end meets, via the connector
    // records' pair references). The parts lists are app-side.
    let structures = all_of(doc, "AECC_STRUCTURE");
    if !structures.is_empty() {
        let items: Vec<Json> = structures
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let a = arch_of(doc, *h).unwrap();
                let pos = a.structure_position().map(j3).unwrap_or(Json::Null);
                let rot = a.network_part_rotation().map(jf).unwrap_or(Json::Null);
                serde_json::json!({ "key": format!("ST{i}"), "name": part_name(&a.decode().strings, "Structure"), "position": pos, "rotation": rot })
            })
            .collect();
        families.push(serde_json::json!({ "family": "structure", "count": structures.len(), "items": items }));
    }
    let pipes = all_of(doc, "AECC_PIPE");
    if !pipes.is_empty() {
        let connectors = connector_map(doc);
        let structure_keys: BTreeMap<u64, String> = structures.iter().enumerate().map(|(i, h)| (h.value(), format!("ST{i}"))).collect();
        let items: Vec<Json> = pipes
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let a = arch_of(doc, *h).unwrap();
                // The structure each end meets: the pipe's own connector
                // (start then end), through its pair to the connector's
                // owning part. An open end pairs with none.
                let peer = |c: u64| -> Json {
                    let (pair, _part) = connectors.get(&c).copied().unwrap_or((0, 0));
                    if pair == 0 {
                        return Json::Null;
                    }
                    connectors.get(&pair).map(|(_, part)| structure_keys.get(part).cloned().unwrap_or_default()).map(Json::from).unwrap_or(Json::Null)
                };
                let own = pipe_connectors(*h, &a, &connectors);
                let (start, end) = (own.first().map(|c| peer(*c)).unwrap_or(Json::Null), own.get(1).map(|c| peer(*c)).unwrap_or(Json::Null));
                match a.pipe_ends() {
                    Some((s, e)) => serde_json::json!({ "key": format!("PP{i}"), "name": part_name(&a.decode().strings, "Pipe"), "start": j3(s), "end": j3(e), "connects": [start, end] }),
                    None => serde_json::json!({ "key": format!("PP{i}"), "name": part_name(&a.decode().strings, "Pipe"), "start": null, "end": null, "connects": [start, end] }),
                }
            })
            .collect();
        families.push(serde_json::json!({ "family": "pipe", "count": pipes.len(), "items": items }));
    }
    let networks = all_of(doc, "AECC_NETWORK");
    if !networks.is_empty() {
        let items: Vec<Json> = networks
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let a = arch_of(doc, *h).unwrap();
                serde_json::json!({ "key": format!("NET{i}"), "name": a.decode().strings.get(2).cloned().unwrap_or_default() })
            })
            .collect();
        families.push(serde_json::json!({ "family": "pipe_network", "count": networks.len(), "items": items }));
    }

    // Assemblies: the baseline point, name and layer (W1-4). The writers
    // reproduce an empty assembly; the subassemblies hang on the PKT
    // catalog (open pilot gap #3 — the record keeps the catalog package's
    // MD5, so no package can be rebuilt from the drawing alone).
    let assemblies = all_of(doc, "AECC_ASSEMBLY");
    if !assemblies.is_empty() {
        let items: Vec<Json> = assemblies
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let a = arch_of(doc, *h).unwrap();
                let origin = a.assembly_layout().map(|l| j3(l.origin)).unwrap_or(Json::Null);
                let layer = doc.get_entity(*h).and_then(|e| match e {
                    EntityType::Extended(x) => Some(x.common.layer.clone()),
                    _ => None,
                }).unwrap_or_default();
                serde_json::json!({ "key": format!("ASM{i}"), "name": a.decode().strings.get(2).cloned().unwrap_or_default(), "origin": origin, "layer": layer })
            })
            .collect();
        // Family-level oracle handles (items are in the same order): the
        // corridor definitions reference these, and the builder remaps
        // them onto the rebuilt assemblies.
        // An assembly whose layout did not decode (an empty assembly —
        // "an assembly without subassemblies decodes to None", the
        // rt_infra_corridors reader boundary) cannot be rebuilt: the
        // writer needs a baseline point.
        let handles: Vec<Json> = assemblies.iter().map(|h| Json::from(h.value())).collect();
        let any_undecodable = items.iter().any(|i| i["origin"].is_null());
        let mut fam = serde_json::json!({ "family": "assembly", "count": assemblies.len(), "items": items, "handles": handles });
        if any_undecodable {
            fam["write"] = Json::from(false);
        }
        families.push(fam);
    }

    // Corridors: the definition the writers reproduce bit for bit
    // (rt_infra_corridors): settings, surfaces with codes, boundaries,
    // baselines with regions, frequencies, targets, added stations.
    // Built-station corridors decode names/references only for the
    // unbuilt part; the corpus files carry unbuilt definitions.
    let corridors = all_of(doc, "AECC_CORRIDOR");
    if !corridors.is_empty() {
        // The reader fills names and references for a corridor that holds
        // no built station only; a built corridor decodes an empty shell
        // (reader boundary, rt_infra_corridors §3i). Rebuildable iff the
        // definition is complete: named baselines over decoded
        // alignment/profile records with assembly-bearing regions.
        let items: Vec<Json> = corridors
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let a = arch_of(doc, *h).unwrap();
                match a.corridor_definition() {
                    Some(def) => {
                        let complete = !def.baselines.is_empty()
                            && def.baselines.iter().all(|b| !b.built && !b.name.is_empty() && b.alignment != 0 && b.profile != 0)
                            && def.baselines.iter().flat_map(|b| &b.regions).all(|r| !r.name.is_empty() && r.assembly != 0);
                        serde_json::json!({ "key": format!("COR{i}"), "definition": def, "complete": complete })
                    }
                    None => serde_json::json!({ "key": format!("COR{i}"), "definition": null, "complete": false }),
                }
            })
            .collect();
        let any_incomplete = items.iter().any(|i| i["complete"] != serde_json::json!(true));
        let mut fam = serde_json::json!({ "family": "corridor", "count": corridors.len(), "items": items });
        if any_incomplete {
            // decode-only: the built-corridor shells cannot be rebuilt
            // (their names/references sit behind the built-station lists)
            fam["write"] = Json::from(false);
        }
        families.push(fam);
    }

    // TIN surfaces: points and triangle list (the points writer rebuilds the
    // TIN; the stored triangulation itself is a parameter gap).
    let surfaces = all_of(doc, "AECC_TIN_SURFACE");
    if !surfaces.is_empty() {
        let mut items = Vec::new();
        let mut empties = Vec::new();
        for h in &surfaces {
            let a = arch_of(doc, *h).unwrap();
            // The name sits after the definitions' texts
            // (`ArchEntityData::surface_name`), not in the created-by slot
            // the tool used to read here — that read carried the
            // application's user name ("yed", "leightkadmin") into the
            // manifests (gap N-1).
            let name = a.surface_name().unwrap_or_default();
            if let Some(t) = a.tin_surface() {
                // The live application's collections are the DRAWN SUBSET
                // (the #543/#559 denominator, `TinSurface`'s module doc):
                // vertices referenced by at least one non-hidden triangle,
                // and the non-hidden triangles. Harvested that way the
                // stored form's bounding-corner scaffolding (bare flag 0x40,
                // hidden-only) drops out NATURALLY — no vertex-flag test —
                // while points flagged 0x40 co-resident with the point bit
                // (0xc0: the MinimizeFlatAreas edit-op's added points,
                // Assembly-1a EG: 9023 flagged, 8993 of them DRAWN) stay in:
                // they are real drawn geometry, and a 0x40 vertex filter
                // strips them plus the 29959 visible triangles that touch
                // them (the tin-drift round, 2026-11-28, root cause of the
                // 14099/15975 over-filter). Triangle visibility stays the
                // stored flag semantics (bit 0 hidden / bit 2 deleted —
                // `TinTriangle::is_visible`, unchanged). Deleted triangles
                // carry u32::MAX vertices and are never visible.
                let drawn: std::collections::HashSet<usize> = t
                    .triangles
                    .iter()
                    .filter(|tri| tri.is_visible())
                    .flat_map(|tri| tri.vertices.iter().map(|v| *v as usize))
                    .collect();
                let remap: std::collections::HashMap<usize, usize> = t
                    .vertices
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| drawn.contains(i))
                    .enumerate()
                    .map(|(n, (i, _))| (i, n))
                    .collect();
                // Every vertex of a visible triangle is in `drawn` by
                // construction, so the remap is total over the kept set.
                let tris: Vec<Json> = t
                    .triangles
                    .iter()
                    .filter(|t| t.is_visible())
                    .map(|t| {
                        serde_json::json!([
                            remap[&(t.vertices[0] as usize)],
                            remap[&(t.vertices[1] as usize)],
                            remap[&(t.vertices[2] as usize)]
                        ])
                    })
                    .collect();
                items.push(serde_json::json!({
                    "name": name,
                    "points": t.vertices.iter().enumerate().filter(|(i, _)| drawn.contains(i)).map(|(_, v)| j3(v.position)).collect::<Vec<_>>(),
                    "triangles": tris,
                }));
            } else {
                // D017 verification adaptation (recorded): keep the name of
                // an undecodable surface so the build can emit an empty
                // shell (#656 add_empty_tin_surface) with a faithful name.
                empties.push(name);
            }
        }
        let handles: Vec<Json> = surfaces.iter().map(|h| Json::from(h.value())).collect();
        families.push(serde_json::json!({ "family": "tin_surface", "count": surfaces.len(), "items": items, "empty": empties, "handles": handles }));
        // Triangulation note: the points writer retriangulates; triangle
        // identity is compared in verify and expected to differ.
        gaps.push(gap("tin_surface.triangulation", surfaces.len(), "parameter: the stored triangle list (the points writer retriangulates)", "uncertain — check whether TinOperation has a faces op"));
    }

    // AECC_PARCEL holds sites and parcels in one record form: the
    // application shows both as AeccDbFace and casts the record to Site or
    // Parcel by its site reference — a parcel carries its site as the
    // record's second reference ([`ArchEntityData::parcel_site`]), a site
    // carries none. Survey-3 was the lesson (W1-6): its 163 AECC_PARCEL
    // records are 163 sites and no parcels — the application's site names
    // match the record names exactly (captured through the bridge,
    // 2026-11-25) — and the outlines the proxy graphics of site records
    // sketch are not parcel boundaries. So the parcel outline is only read
    // for records that carry a site, and site records are reported as their
    // own family (name + description; a site has no outline).
    let faces: Vec<(Handle, acadrust::classes::arch::ArchEntityData)> = all_of(doc, "AECC_PARCEL")
        .into_iter()
        .filter_map(|h| arch_of(doc, h).map(|a| (h, a)))
        .collect();
    if !faces.is_empty() {
        let sites: Vec<&(Handle, _)> = faces.iter().filter(|(_, a)| a.parcel_site().is_none()).collect();
        if !sites.is_empty() {
            let items: Vec<Json> = sites.iter().map(|(_, a)| {
                let (name, desc) = a.face_name().unwrap_or_default();
                serde_json::json!({ "name": name, "desc": desc })
            }).collect();
            families.push(serde_json::json!({ "family": "site", "count": sites.len(), "items": items }));
        }
        let parcels: Vec<&(Handle, _)> = faces.iter().filter(|(_, a)| a.parcel_site().is_some()).collect();
        if !parcels.is_empty() {
            let site_names: BTreeMap<u64, String> = sites.iter().filter_map(|(h, a)| {
                Some((h.value(), a.face_name()?.0))
            }).collect();
            let items: Vec<Json> = parcels.iter().map(|(_, a)| {
                let (name, _alt) = a.face_name().unwrap_or_default();
                let site = a.parcel_site().and_then(|s| site_names.get(&s).cloned()).unwrap_or_default();
                // W3-3: whether the outline re-decodes as a CLOSED ring
                // (first vertex repeated at the end) — the writer #665
                // embeds the face boundary ring; the manifest carries the
                // flag so the built file's ring is checked, not assumed.
                let mut outline = a.profiles.first().cloned().unwrap_or_default();
                let ring_closed = outline.len() > 1 && outline.first() == outline.last();
                if ring_closed {
                    outline.pop();
                }
                serde_json::json!({ "name": name, "site": site, "label": a.parcel_label().map(|p| j2(p)).unwrap_or(Json::Null), "ring_closed": ring_closed, "vertices": outline.iter().map(|p| j2(Vector2::new(p.x, p.y))).collect::<Vec<_>>() })
            }).collect();
            families.push(serde_json::json!({ "family": "parcel", "count": parcels.len(), "items": items }));
        }
    }

    // Standalone parcel segments (C-4): the application's lot lines. The
    // record's class stream gives the edge id; the graphic-image section
    // gives the label point and the extents rectangle
    // ([`ArchEntityData::parcel_segment_geometry`]); the container is the
    // site record's HardOwnership reference (#5).
    let segments: Vec<Handle> = all_of(doc, "AECC_PARCEL_SEGMENT");
    if !segments.is_empty() {
        let site_by_container: BTreeMap<u64, String> = faces.iter().filter(|(_, a)| a.parcel_site().is_none()).filter_map(|(h, a)| {
            let (name, _) = a.face_name()?;
            Some((a.typed_handles().get(5).map_or(0, |r| r.0), name))
        }).collect();
        let mut items = Vec::new();
        for h in &segments {
            let a = arch_of(doc, *h).unwrap();
            let container = a.typed_handles().get(1).map_or(0, |r| r.0);
            let site = site_by_container.get(&container).cloned().unwrap_or_default();
            let layer = doc.get_entity(*h).map(|e| match e {
                EntityType::Extended(x) => x.common.layer.clone(),
                _ => String::new(),
            }).unwrap_or_default();
            let geometry = a.parcel_segment_geometry();
            let edge = a.parcel_segment_edge();
            items.push(serde_json::json!({
                "layer": layer,
                "site": site,
                "edge": edge,
                "geometry": geometry.map(|g| serde_json::to_value(&g).unwrap_or(Json::Null)).unwrap_or(Json::Null),
            }));
        }
        let handles: Vec<Json> = segments.iter().map(|h| Json::from(h.value())).collect();
        families.push(serde_json::json!({ "family": "parcel_segment", "count": segments.len(), "items": items, "handles": handles }));
    }

    // Feature lines: name plus the vertices of the line's edge in its site
    // container's topology (reader #666; PARTIAL FILL by design — only the
    // records whose site container, topology and edge id all decode return
    // vertices; Grading-3A ships 2 of 14, its second topology section is
    // unmapped). The crate's writer (`add_feature_line_vertices`) exists
    // and carries NAMED lines bit-exact — wired this round (the I-2
    // feature-line carry). A record whose name decodes empty cannot be
    // carried: the writer requires one (the name-slot grammar is the
    // #688-class gap — Grading-6's line and 12 of Grading-3A's 14) — those
    // stay in the family with "refused": true, and the family keeps
    // "write": false only when NO item is writable.
    let flines = all_of(doc, "AECC_FEATURE_LINE");
    if !flines.is_empty() {
        let site_by_container: BTreeMap<u64, String> = faces.iter().filter(|(_, a)| a.parcel_site().is_none()).filter_map(|(h, a)| {
            let (name, _) = a.face_name()?;
            Some((a.typed_handles().get(5).map_or(0, |r| r.0), name))
        }).collect();
        let mut items = Vec::new();
        let mut undecoded = Vec::new();
        for h in &flines {
            let a = arch_of(doc, *h).unwrap();
            let (name, _desc) = a.feature_line_name().unwrap_or_default();
            let layer = doc.get_entity(*h).map(|e| match e {
                EntityType::Extended(x) => x.common.layer.clone(),
                _ => String::new(),
            }).unwrap_or_default();
            let site = a.feature_line_container().and_then(|c| site_by_container.get(&c).cloned()).unwrap_or_default();
            match acadrust::classes::civil::feature_line_vertices(doc, *h) {
                Some(vs) => {
                    let refused = name.is_empty();
                    items.push(serde_json::json!({
                        "name": name,
                        "site": site,
                        "layer": layer,
                        "vertices": vs.iter().map(|v| serde_json::json!([jf(v.point.x), jf(v.point.y), jf(v.point.z), jf(v.bulge), v.elevation_point])).collect::<Vec<_>>(),
                        "refused": refused,
                    }));
                }
                None => undecoded.push(name),
            }
        }
        let mut fam = serde_json::json!({ "family": "feature_line", "count": flines.len(), "items": items, "undecoded": undecoded });
        if items.iter().all(|i| i["refused"] == serde_json::json!(true)) {
            fam["write"] = Json::from(false);
        }
        families.push(fam);
    }

    // Survey figures: name, site, the traverse-vertex cache the class body
    // keeps and the bbox solid's elevation range (reader #664; the
    // elevations are bit for bit the live application's Min/MaxElevation,
    // the vertices within the shared solved-point tolerance). Decode-only
    // this round ("write": false).
    let sfigs = all_of(doc, "AECC_SVFIGURE");
    if !sfigs.is_empty() {
        let mut items = Vec::new();
        let mut undecoded = Vec::new();
        for h in &sfigs {
            let a = arch_of(doc, *h).unwrap();
            let Some(f) = a.survey_figure() else { undecoded.push(Json::Null); continue };
            match a.survey_figure_geometry() {
                Some(g) => items.push(serde_json::json!({
                    "name": f.name, "site": f.site,
                    "vertices": g.vertices.iter().map(|v| j3(*v)).collect::<Vec<_>>(),
                    "elevations": [jf(g.min_elevation), jf(g.max_elevation)],
                })),
                None => undecoded.push(Json::from(f.name)),
            }
        }
        families.push(serde_json::json!({ "family": "survey_figure", "count": sfigs.len(), "write": false, "items": items, "undecoded": undecoded }));
    }

    // Alignments: PIs from the solved pieces, curve radius at a vertex from
    // the piece curvature. Non line/arc elements cannot round-trip through
    // the PI writer — logged per occurrence.
    let alignments = all_of(doc, "AECC_ALIGNMENT");
    let mut align_keys: Vec<(Handle, String)> = Vec::new();
    if !alignments.is_empty() {
        let mut items = Vec::new();
        for (i, h) in alignments.iter().enumerate() {
            let a = arch_of(doc, *h).unwrap();
            let name = a.alignment_name().unwrap_or_default();
            let key = if name.is_empty() { format!("AL{i}") } else { name.clone() };
            let key = if align_keys.iter().any(|(_h, k)| *k == key) { format!("{key}#{i}") } else { key };
            align_keys.push((*h, key.clone()));
            let pieces = a.alignment_pieces_with_curvature();
            // PIs: a line piece contributes its end unless the next piece
            // is an arc (the arc's PI replaces it); an arc between two
            // lines contributes their intersection and its radius.
            let mut vertices: Vec<Vector2> = Vec::new();
            let mut radii_at: Vec<(usize, f64)> = Vec::new(); // (vertex index, radius)
            let seg_line = |pts: &[Vector2]| -> (Vector2, Vector2) { (pts[0], *pts.last().unwrap_or(&pts[0])) };
            if let Some(first) = pieces.first().map(|p| p.2[0]) {
                vertices.push(first);
            }
            for j in 0..pieces.len() {
                let (_piece, curvature, pts) = &pieces[j];
                if *curvature != 0.0 {
                    let pi = (|| {
                        let prev = pieces.get(j.checked_sub(1)?)?;
                        let next = pieces.get(j + 1)?;
                        let (p1, p2) = seg_line(&prev.2);
                        let (p3, p4) = seg_line(&next.2);
                        let d1 = p2 - p1;
                        let d2 = p4 - p3;
                        let den = d1.x * d2.y - d1.y * d2.x;
                        if den.abs() < 1e-12 {
                            return None;
                        }
                        let t = ((p3.x - p1.x) * d2.y - (p3.y - p1.y) * d2.x) / den;
                        Some(p1 + d1 * t)
                    })();
                    let Some(pi) = pi else { continue };
                    let vi = vertices.len();
                    vertices.push(pi);
                    // vi is the PI's vertex index; the inner index (what
                    // curve_radii indexes) is vi-1. Recorded verify2 fix:
                    // the walk previously subtracted 1 twice (here and in
                    // the apply loop below), dropping the first curve's
                    // radius and shifting the rest — visible once the site
                    // alignments (#662) made curves round-trip through the
                    // built file's own decode.
                    radii_at.push((vi, 1.0 / curvature.abs()));
                } else {
                    let next_is_arc = pieces.get(j + 1).map(|p| p.1 != 0.0).unwrap_or(false);
                    if next_is_arc {
                        continue; // the arc's PI takes this place
                    }
                    let end = *pts.last().unwrap_or(&pts[0]);
                    if let Some(last) = vertices.last() {
                        if (last.x - end.x).abs() < 1e-12 && (last.y - end.y).abs() < 1e-12 {
                            continue;
                        }
                    }
                    vertices.push(end);
                }
            }
            if vertices.len() < 2 {
                // Nothing walkable — fall back to the stroked polyline.
                vertices = a.alignment_polylines().first().cloned().unwrap_or_default();
            }
            let mut curve_radii = vec![0.0f64; vertices.len().saturating_sub(2)];
            for (vi, r) in &radii_at {
                // curve_radii[i] is the curve at inner vertex i+1.
                if *vi >= 1 && *vi - 1 < curve_radii.len() {
                    curve_radii[*vi - 1] = *r;
                }
            }
            // ROAD1 (this round): the record's spiral groups. The PI walk
            // above reduces every curve to a tangent free arc — the
            // representation that loses the 50 m clothoids (the recorded
            // -1.18 m residual). When every group is an SCS and the
            // element walk covers the run, the item carries the tangent
            // PIs and the group parameters so build writes the SCS form
            // (#598's rt_align pins the exact roundtrip); otherwise it
            // keeps the stroked walk with null curves.
            let groups = a.alignment_elements().map(|els| alignment_curve_groups(&els)).unwrap_or_default();
            let all_scs = !groups.is_empty() && groups.iter().all(|g| g["kind"] == "scs");
            let walked = all_scs.then(|| a.alignment_elements().and_then(|els| element_scs_walk(&els))).flatten();
            let (vertices, curve_radii, curves) = match walked {
                Some((v, r, c)) => (v, r, c),
                None => {
                    let mut curves = vec![Json::Null; curve_radii.len()];
                    let n_curved = curve_radii.iter().filter(|r| **r != 0.0).count();
                    if n_curved == groups.len() && n_curved > 0 {
                        let mut gi = 0;
                        for (i, r) in curve_radii.iter().enumerate() {
                            if *r != 0.0 {
                                curves[i] = groups[gi].clone();
                                gi += 1;
                            }
                        }
                    }
                    (vertices, curve_radii, curves)
                }
            };
            items.push(serde_json::json!({ "key": key, "name": name, "layer": "C-ROAD", "vertices": vertices.iter().map(|v| j2(*v)).collect::<Vec<_>>(), "curve_radii": curve_radii.iter().map(|r| jf(*r)).collect::<Vec<_>>(), "curves": curves }));
        }
        let handles: Vec<Json> = alignments.iter().map(|h| Json::from(h.value())).collect();
        families.push(serde_json::json!({ "family": "alignment", "count": alignments.len(), "items": items, "handles": handles }));
    }

    // Profiles: PVIs with curve lengths, linked to their alignment by the
    // alignment handle in the record's references.
    let profiles = all_of(doc, "AECC_PROFILE");
    if !profiles.is_empty() {
        let mut items = Vec::new();
        for (i, h) in profiles.iter().enumerate() {
            let a = arch_of(doc, *h).unwrap();
            let name = a.profile_name().unwrap_or_default();
            let mut align_key = a
                .typed_handles()
                .iter()
                .find_map(|(v, _k)| align_keys.iter().find(|(ah, _k)| ah.value() == *v).map(|(_ah, k)| k.clone()))
                .unwrap_or_default();
            if align_key.is_empty() {
                // The record carries no alignment handle: link by sampling
                // over each alignment (exactly one yields elevations).
                let mut hits = align_keys.iter().filter(|(ah, _k)| {
                    matches!(arch_of(doc, *ah), Some(al) if !a.profile_over(&al).is_empty())
                });
                if let Some((ah, k)) = hits.next() {
                    align_key = k.clone();
                    if hits.next().is_some() {
                        align_key = String::new(); // ambiguous — skip
                    }
                }
            }
            let pvis: Vec<Json> = a.profile_pvis().iter().map(|p| serde_json::json!({ "station": jf(p.point.x), "elevation": jf(p.point.y), "curve": jf(p.curve_length) })).collect();
            items.push(serde_json::json!({ "key": format!("PF{i}"), "name": name, "alignment": align_key, "pvis": pvis }));
        }
        let handles: Vec<Json> = profiles.iter().map(|h| Json::from(h.value())).collect();
        families.push(serde_json::json!({ "family": "profile", "count": profiles.len(), "items": items, "handles": handles }));
    }

    // Profile views: frame (origin + ranges), linked to the alignment,
    // plus the band kinds the view carries (W1-4: the band label groups
    // reference their view through their first non-null kind-4
    // reference — the #600 writers give a view its bands' label groups).
    let pviews = all_of(doc, "AECC_PROFILE_VIEW");
    if !pviews.is_empty() {
        let band_kinds: [(&str, &str); 3] = [
            ("AECC_PROFILEDATABAND_LABELGROUP", "ProfileData"),
            ("AECC_VERTICALGEOMETRYBAND_LABELGROUP", "VerticalGeometry"),
            ("AECC_HORIZONTALGEOMETRYBAND_LABELGROUP", "HorizontalGeometry"),
        ];
        let mut band_of_view: BTreeMap<u64, Vec<&str>> = BTreeMap::new();
        for (dxf, kind) in band_kinds {
            for h in all_of(doc, dxf) {
                let a = arch_of(doc, h).unwrap();
                // Refs run [0/4, 0/4, view/4, 0/5, view/5 ...]: the
                // first non-null hard pointer is the view.
                if let Some(view) = a.typed_handles().iter().find(|(v, k)| *v != 0 && *k == 4).map(|(v, _)| *v) {
                    band_of_view.entry(view).or_default().push(kind);
                }
            }
        }
        let items: Vec<Json> = pviews
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let a = arch_of(doc, *h).unwrap();
                let name = a.decode().strings.get(2).cloned().unwrap_or_default();
                let align_key = a
                    .typed_handles()
                    .iter()
                    .find_map(|(v, _k)| align_keys.iter().find(|(ah, _k)| ah.value() == *v).map(|(_ah, k)| k.clone()))
                    .unwrap_or_default();
                match a.profile_view_frame() {
                    Some(f) => {
                        let bands = band_of_view.get(&h.value()).cloned().unwrap_or_default();
                        serde_json::json!({ "key": format!("PV{i}"), "name": name, "alignment": align_key, "origin": j2(f.origin), "stations": [jf(f.station_min), jf(f.station_max)], "elevations": [jf(f.elevation_min), jf(f.elevation_max)], "bands": bands })
                    }
                    None => serde_json::json!({ "key": format!("PV{i}"), "name": name, "alignment": align_key, "origin": null }),
                }
            })
            .collect();
        families.push(serde_json::json!({ "family": "profile_view", "count": pviews.len(), "items": items }));
    }

    // Alignment label groups (W1-5): station, minor station and geometry
    // point groups, decoded by their fields and rebuilt through the D010
    // writer. A group whose record does not decode (nested labels,
    // unknown override value types) stays a gap — graceful refusal.
    let label_groups: Vec<Handle> = ["AECC_ALIGNMENT_STATION_LABEL_GROUP", "AECC_ALIGNMENT_MINOR_STATION_LABEL_GROUP", "AECC_ALIGNMENT_GEOMPOINT_LABEL_GROUP"]
        .iter()
        .flat_map(|dxf| all_of(doc, dxf))
        .collect();
    if !label_groups.is_empty() {
        let mut items = Vec::new();
        let mut refused = 0usize;
        for (i, h) in label_groups.iter().enumerate() {
            let a = arch_of(doc, *h).unwrap();
            let Some(kind) = align_label_kind_of(&a.dxf_name) else { continue };
            let align_key = a
                .typed_handles()
                .iter()
                .find_map(|(v, _k)| align_keys.iter().find(|(ah, _k)| ah.value() == *v).map(|(_ah, k)| k.clone()))
                .unwrap_or_default();
            let layer = doc.get_entity(*h).map(|e| match e {
                EntityType::Extended(x) => x.common.layer.clone(),
                _ => String::new(),
            }).unwrap_or_default();
            // main stream of the entity record
            let stream = (|| {
                let raw = a.raw_dwg_data.as_deref()?;
                let ver = a.dwg_source_version.unwrap_or(acadrust::types::DxfVersion::AC1032);
                let objects = acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader::new(Vec::new(), ver, Default::default()).ok()?;
                let (_tc, mut reader) = objects.read_raw_record(raw, a.dwg_handle_bits).ok()?;
                objects.read_common_entity_data(&mut reader, _tc);
                let start = usize::try_from(reader.position_in_bits()).ok()?;
                let len = usize::try_from(reader.main_remaining_bits()).ok()?;
                Some((raw.to_vec(), start, start + len))
            })();
            let group = stream.and_then(|(raw, s, e)| decode_alignment_label_group(kind, &raw, s, e));
            match group {
                Some(g) => items.push(serde_json::json!({
                    "key": format!("ALG{i}"),
                    "kind": format!("{kind:?}"),
                    "alignment": align_key,
                    "layer": layer,
                    "group": serde_json::to_value(&g).unwrap_or(Json::Null),
                })),
                None => {
                    refused += 1;
                    items.push(serde_json::json!({ "key": format!("ALG{i}"), "kind": format!("{kind:?}"), "alignment": align_key, "layer": layer, "refused": true }));
                }
            }
        }
        let handles: Vec<Json> = label_groups.iter().map(|h| Json::from(h.value())).collect();
        families.push(serde_json::json!({ "family": "alignment_label_group", "count": label_groups.len(), "items": items, "handles": handles }));
    }

    // Sample line groups: stations + swath widths, linked to the alignment.
    let groups = all_of(doc, "AECC_SAMPLE_LINE_GROUP");
    let mut group_keys: Vec<(Handle, String)> = Vec::new();
    if !groups.is_empty() {
        let mut items = Vec::new();
        for (i, h) in groups.iter().enumerate() {
            let a = arch_of(doc, *h).unwrap();
            let name = a.decode().strings.get(2).cloned().unwrap_or_default();
            let key = if name.is_empty() { format!("SLG{i}") } else { name.clone() };
            group_keys.push((*h, key.clone()));
            let align_key = a
                .typed_handles()
                .iter()
                .find_map(|(v, _k)| align_keys.iter().find(|(ah, _k)| ah.value() == *v).map(|(_ah, k)| k.clone()))
                .unwrap_or_default();
            let sl = a.sample_lines();
            let (stations, left, right) = match sl {
                Some(sl) => (sl.stations.iter().map(|s| jf(*s)).collect::<Vec<_>>(), sl.left, sl.right),
                None => (Vec::new(), 0.0, 0.0),
            };
            items.push(serde_json::json!({ "key": key, "name": name, "alignment": align_key, "left": jf(left), "right": jf(right), "stations": stations }));
        }
        families.push(serde_json::json!({ "family": "sample_line_group", "count": groups.len(), "items": items }));
    }

    // Sample lines: their stations come from the lines' own records (the
    // group's station list decodes empty on this drawing's groups). The
    // swath widths are a parameter gap — the manifest uses a nominal one.
    let slines = all_of(doc, "AECC_SAMPLE_LINE");
    if !slines.is_empty() {
        let mut items = Vec::new();
        for (i, h) in slines.iter().enumerate() {
            let a = arch_of(doc, *h).unwrap();
            let group_key = a
                .typed_handles()
                .iter()
                .find_map(|(v, _k)| group_keys.iter().find(|(gh, _k)| gh.value() == *v).map(|(_gh, k)| k.clone()))
                .unwrap_or_default();
            let station = a.sample_line_station().map(jf).unwrap_or(Json::Null);
            items.push(serde_json::json!({ "key": format!("SL{i}"), "group": group_key, "station": station }));
        }
        families.push(serde_json::json!({ "family": "sample_line", "count": slines.len(), "items": items }));
        gaps.push(gap("sample_line.swath", slines.len(), "parameter: the line's left/right swath widths (records not decoded; nominal 10/10 used)", "yes — read the vertex records the writer itself writes (add_sample_line_through)"));
    }

    // Sections: written per group+surface at build time (add_sections); the
    // manifest records the counts for verification.
    let sections = all_of(doc, "AECC_SECTION");
    let corridor_sections = all_of(doc, "AECC_SECTION_CORRIDOR");
    if !sections.is_empty() {
        families.push(serde_json::json!({ "family": "section", "count": sections.len(), "items": [] }));
    }
    if !corridor_sections.is_empty() {
        gaps.push(gap("AeccDbSectionCorridor", corridor_sections.len(), "writer: corridor sections need the corridor", "yes — after a corridor writer lands"));
    }

    // Section views: origin per view, matched to sample lines by order.
    // When no frame decodes, the family cannot be rebuilt — a gap.
    let sviews = all_of(doc, "AECC_GRAPH_SECTION_VIEW");
    // Section-view data band label groups (the #701 reader / #702 writer
    // record): decoded by their fields; the group's first non-null hard
    // pointer names its view (the reference shape the profile-view band
    // groups use). A group whose record refuses the decoded form stays a
    // gap — never invented.
    let mut band_of_sview: BTreeMap<u64, Vec<Json>> = BTreeMap::new();
    let mut refused_bands = 0usize;
    for h in all_of(doc, "AECC_SECTIONDATABAND_LABELGROUP") {
        let a = arch_of(doc, h).unwrap();
        let Some(group) = a.section_data_band_group() else {
            refused_bands += 1;
            continue;
        };
        let Ok(gj) = serde_json::to_value(&group) else {
            refused_bands += 1;
            continue;
        };
        let view = a.typed_handles().iter().find(|(v, k)| *v != 0 && *k == 4).map(|(v, _)| *v);
        let layer = doc.get_entity(h).map(|e| match e {
            EntityType::Extended(x) => x.common.layer.clone(),
            _ => String::new(),
        }).unwrap_or_default();
        if let Some(view) = view {
            band_of_sview.entry(view).or_default().push(serde_json::json!({ "layer": layer, "group": gj }));
        } else {
            refused_bands += 1;
        }
    }
    if !sviews.is_empty() {
        let items: Vec<Json> = sviews
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let a = arch_of(doc, *h).unwrap();
                let group_key = a
                    .typed_handles()
                    .iter()
                    .find_map(|(v, _k)| group_keys.iter().find(|(gh, _k)| gh.value() == *v).map(|(_gh, k)| k.clone()))
                    .unwrap_or_default();
                let origin = a.section_view_frame().map(|f| j2(f.origin)).unwrap_or(Json::Null);
                let bands = band_of_sview.get(&h.value()).cloned().unwrap_or_default();
                serde_json::json!({ "key": format!("SV{i}"), "group": group_key, "origin": origin, "bands": bands })
            })
            .collect();
        if items.iter().any(|i| i["origin"].is_array()) {
            families.push(serde_json::json!({ "family": "section_view", "count": sviews.len(), "items": items }));
        } else {
            gaps.push(gap("AeccDbGraphCrossSection", sviews.len(), "parameter: the view frames (section_view_frame() decodes None on these records; the writer add_section_view needs the origin)", "yes — writer exists; extend the frame grammar to this record form"));
        }
    }
    if refused_bands > 0 {
        gaps.push(gap("AeccDbSectionDataBandLabeling", refused_bands, "writer: a data band label group's record is not the decoded form (nested labels, unknown overrides)", "no — the record form the reader refuses cannot be carried by the typed fields"));
    }

    // Assemblies, corridors, subassemblies and the labeling records: gaps.
    for (dxf, why) in [
        ("AECC_ASSEMBLY", "writer exists (add_assembly) but the assembly's subassembly layout needs PKT package content — pilot skips"),
        ("AECC_CORRIDOR", "writer exists (add_corridor) but needs the assembly; pilot skips with it"),
        ("AECC_SUBASSEMBLY", "needs a PKT package from the tool palette catalog; parameters are decoded but not carried in the manifest yet"),
        ("AECC_SAMPLE_LINE_LABELING", "labeling records are written by the application inside the group's records; no standalone writer"),
        ("AECC_VALIGNMENT_SAGCURVE_LABEL_GROUP", "label group; no standalone writer in the pilot bin"),
        ("AECC_VALIGNMENT_CRESTCURVE_LABEL_GROUP", "label group; no standalone writer in the pilot bin"),
    ] {
        let n = all_of(doc, dxf).len();
        if n > 0 {
            gaps.push(gap(cpp_class_name(dxf).unwrap_or(dxf), n, missing_of(why), implementable_of(why)));
        }
    }

    // The parcel/general segment label families (gaps M-1 + I-2, recorded
    // first-class census-side): the packet-M round's harness-scope pair,
    // plus the sibling general-segment label — the #688/#724 label-grammar
    // class. No crate writer exists for any of the three; the records
    // decode at census only (the generic proxy-form read), so a manifest
    // family cannot be built for them without a label grammar — the
    // #688-lineage work this round deliberately does NOT start.
    for (dxf, missing) in [
        (
            "AECC_PARCEL_SEGMENT_LABEL",
            "writer: no parcel-segment-label grammar in the crate (the #688/#724 label-record class; the record decodes at census only, so no manifest family can carry it)",
        ),
        (
            "AECC_PARCEL_SEGMENT_TABLE",
            "writer: no parcel-segment-table grammar in the crate (the #688/#724 label-record class; the record decodes at census only, so no manifest family can carry it)",
        ),
        (
            "AECC_GENERAL_SEGMENT_LABEL",
            "writer: no general-segment-label grammar in the crate (the #688/#724 label-record class; the record decodes at census only, so no manifest family can carry it)",
        ),
        (
            "AECC_GRADING",
            "writer: the crate's grading writer (add_grading_minimal) is construction-shaped — it builds a grading from a GradingSkeleton the oracle record does not carry, so the record's criteria-dependent form is not a field-carry",
        ),
    ] {
        let n = all_of(doc, dxf).len();
        if n > 0 {
            gaps.push(gap(cpp_class_name(dxf).unwrap_or(dxf), n, missing, "uncertain — needs the #688-lineage label grammar (or, for GRADING, a criteria reader) first; NOT this round's scope"));
        }
    }

    // Network part definitions (doc objects): record what the file holds
    // — the packet-1 pipe/structure wiring names a part definition per
    // pipe/structure, but a drawing's own part-def records have no
    // manifest family and no writer here.
    let part_defs: Vec<&acadrust::classes::arch::ArchObject> = doc
        .objects
        .values()
        .filter_map(|o| match o {
            acadrust::objects::ObjectType::Arch(a) if a.dxf_name == "AECC_NETWORK_PART_DEF" => Some(a),
            _ => None,
        })
        .collect();
    if !part_defs.is_empty() {
        let with_strings = part_defs.iter().filter(|a| !a.decode().strings.is_empty()).count();
        gaps.push(serde_json::json!({ "family": "AECC_NETWORK_PART_DEF", "count": part_defs.len(), "missing": format!("writer: no manifest family for a drawing's own part-definition records ({with_strings} of {} decode inline strings; the number-field reader targets the entity record form); the pipe/structure writers rebuild an implicit default catalog", part_defs.len()), "implementable": "uncertain — the object records keep their bodies; a parts-catalog writer is create/network.rs dictionary work" }));
    }

    let c = census(doc);
    serde_json::json!({
        "source": source,
        "codec_census": c,
        "mcp_census": mcp_census,
        "doc_census": doc_census(doc),
        "object_census": object_census(doc),
        "families": families,
        "gaps": gaps,
    })
}

fn missing_of(why: &str) -> &'static str {
    if why.contains("writer exists") { "writer: chained (pilot scope)" } else { "writer" }
}
fn implementable_of(why: &str) -> &'static str {
    if why.contains("PKT") { "uncertain — PKT package content must ship from the catalog" } else { "yes — writers exist, wiring is mechanical" }
}

// ---------------- build ----------------

fn build(manifest: &Json, out: &std::path::Path) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    let mut doc = acadrust::CadDocument::new();
    doc.version = acadrust::types::DxfVersion::AC1032;

    // Layers the manifest's entities sit on (a layer the table lacks would
    // normalize every entity back to "0").
    let mut ensure_layer = |doc: &mut acadrust::CadDocument, name: &str| {
        if doc.layers.get(name).is_none() && name != "0" {
            let _ = doc.layers.add(Layer::new(name));
        }
    };
    for fam in manifest["families"].as_array().cloned().unwrap_or_default() {
        for item in fam["items"].as_array().cloned().unwrap_or_default() {
            if let Some(layer) = item["layer"].as_str().or_else(|| item["common"]["layer"].as_str()) {
                ensure_layer(&mut doc, layer);
            }
        }
    }


    let fams = manifest["families"].as_array().cloned().unwrap_or_default();
    let find = |fams: &[Json], name: &str| fams.iter().find(|f| f["family"] == name).cloned();

    // Native block definitions (#703): the block/insert round-trip the
    // pin test carries — each definition rebuilt by its stored fields,
    // its members re-homed under the rebuilt record (the record's
    // entity_handles list is the ownership the writer walks), inserts
    // placed as decoded after the records below. Identity handles are
    // drawing-local (neutralized in analyze): the built file carries its
    // own. Anonymous records (*X../*U..) carry too — a member insert
    // names one — only the layout records stay the rebuilt document's.
    let mut carried_blocks: std::collections::HashSet<String> = Default::default();
    // Text styles and linetypes the members name (the writer normalizes
    // a missing one to Standard — carry the oracle's).
    let mut ensure_text_style = |doc: &mut acadrust::CadDocument, name: &str| {
        if !name.is_empty() && doc.text_styles.get(name).is_none() {
            let mut style = acadrust::tables::TextStyle::new(name);
            style.handle = doc.allocate_handle();
            let _ = doc.text_styles.add(style);
        }
    };
    // The regapps the members' extended data names (the writer drops an
    // EED whose application has no APPID in the drawing — AcDbBlockRepETag
    // among them).
    let mut ensure_app_id = |doc: &mut acadrust::CadDocument, name: &str| {
        if !name.is_empty() && !doc.app_ids.iter().any(|a| a.name == name) {
            let mut app = acadrust::tables::AppId::new(name);
            app.handle = doc.allocate_handle();
            let _ = doc.app_ids.add(app);
        }
    };
    fn ensure_xdata_apps(v: &Json, ensure: &mut dyn FnMut(&mut acadrust::CadDocument, &str), doc: &mut acadrust::CadDocument) {
        match v {
            Json::Object(map) => {
                if let Some(Json::String(app)) = map.get("application_name") {
                    ensure(doc, app);
                }
                for (_k, val) in map {
                    ensure_xdata_apps(val, ensure, doc);
                }
            }
            Json::Array(a) => for x in a { ensure_xdata_apps(x, ensure, doc); },
            _ => {}
        }
    }
    if let Some(f) = find(&fams, "block_record") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let name = item["name"].as_str().unwrap_or_default().to_string();
            if name.is_empty() || name == "*Model_Space" || name.starts_with("*Paper_Space") {
                continue;
            }
            // The layers the members sit on (a member on a layer the table
            // lacks would normalize to "0").
            let member_layers: Vec<String> = item["members"].as_array().cloned().unwrap_or_default().iter().filter_map(|m| {
                m.as_object().and_then(|o| o.values().filter_map(|v| v.get("common")).next())
                    .and_then(|c| c.get("layer")).and_then(|l| l.as_str().map(str::to_string))
            }).collect();
            for l in &member_layers {
                ensure_layer(&mut doc, l);
            }
            let mut record = acadrust::tables::BlockRecord::new(&name);
            record.base_point = v3(&item["base_point"]);
            if let Some(flags) = item.get("flags").and_then(|f| serde_json::from_value::<acadrust::tables::block_record::BlockFlags>(f.clone()).ok()) {
                record.flags = flags;
            }
            record.units = item["units"].as_i64().unwrap_or(0) as i16;
            record.explodable = item["explodable"].as_bool().unwrap_or(true);
            record.scale_uniformly = item["scale_uniformly"].as_bool().unwrap_or(false);
            record.description = item["description"].as_str().unwrap_or_default().to_string();
            record.xref_path = item["xref_path"].as_str().unwrap_or_default().to_string();
            record.handle = doc.allocate_handle();
            record.block_entity_handle = doc.allocate_handle();
            record.block_end_handle = doc.allocate_handle();
            // Register the record BEFORE the members: add_entity routes an
            // entity into the block record owning it (owner_handle ==
            // record.handle). With the record absent from the table the
            // routing fell through to the *Model_Space fallback and every
            // member ALSO landed in the model-space chain (packet C's C-1
            // leak: the codec walks the record chain and stays bit-exact
            // while the app census sees the members twice). Members must
            // live ONLY in their block-record BTR.
            if doc.block_records.contains(&name) {
                notes.push(format!("block {name}: already exists — skipped"));
                continue;
            }
            let record_handle = record.handle;
            doc.block_records.add(record).map_err(|e| format!("block {name}: {e}"))?;
            let mut members: Vec<Option<Handle>> = Vec::new();
            for m in item["members"].as_array().unwrap_or(&vec![]) {
                let Ok(mut e) = serde_json::from_value::<EntityType>(m.clone()) else {
                    notes.push(format!("block {name}: a member entity's fields not read"));
                    members.push(None);
                    continue;
                };
                match &mut e {
                    EntityType::Text(t) => ensure_text_style(&mut doc, &t.style),
                    EntityType::MText(t) => ensure_text_style(&mut doc, &t.style),
                    EntityType::AttributeDefinition(a) => ensure_text_style(&mut doc, &a.text_style),
                    _ => {}
                }
                ensure_xdata_apps(m, &mut ensure_app_id, &mut doc);
                {
                    let c = e.common_mut();
                    c.handle = Handle::NULL;
                    c.owner_handle = record_handle; // the BTR owns its members; add_entity routes on this
                }
                match doc.add_entity(e) {
                    Ok(h) => members.push(Some(h)),
                    Err(err) => {
                        notes.push(format!("block {name}: member: {err}"));
                        members.push(None);
                    }
                }
            }
            // The routing in add_entity already pushed every successfully
            // added member into the record's entity_handles (the record was
            // registered first, above).
            let record = doc.block_records.get_mut(&name).unwrap();
            record.entity_handles = members.iter().filter_map(|m| *m).collect();
            // An associative hatch's boundaries are fellow members (analyze
            // stored them as member ordinals): restore the fresh handles.
            // The member JSON is the externally tagged entity enum — the
            // paths live one level down.
            for (i, m) in item["members"].as_array().unwrap_or(&vec![]).iter().enumerate() {
                let Some(Some(handle)) = members.get(i).copied() else { continue };
                let paths = m.as_object().and_then(|o| o.values().filter_map(|v| v.get("paths")).next().and_then(|p| p.as_array().cloned()));
                let Some(paths) = paths.filter(|p| !p.is_empty()) else { continue };
                let ordinals: Vec<Vec<Json>> = paths.iter().map(|path| {
                    path["boundary_handles"].as_array().cloned().unwrap_or_default()
                }).collect();
                if ordinals.iter().all(|o| o.is_empty()) {
                    continue;
                }
                let Some(EntityType::Hatch(hatch)) = doc.get_entity_mut(handle) else { continue };
                for (path, ords) in hatch.paths.iter_mut().zip(&ordinals) {
                    path.boundary_handles = ords.iter().map(|o| o.as_u64().and_then(|v| members.get(v as usize).copied().flatten()).unwrap_or(Handle::NULL)).collect();
                }
            }
            carried_blocks.insert(name);
        }
    }
    // Inserts: one per manifest item, into model space, referencing its
    // block by name. An insert whose block was not carried is skipped
    // with a note (analyze only carries inserts whose block it carries).
    if let Some(f) = find(&fams, "insert") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let Ok(mut ins) = serde_json::from_value::<acadrust::entities::Insert>(item.clone()) else {
                notes.push(format!("insert: fields not read for {}", item.get("block_name").and_then(|b| b.as_str()).unwrap_or("?")));
                continue;
            };
            let bname = ins.block_name.clone();
            if !carried_blocks.contains(&bname) {
                notes.push(format!("insert: block {bname} not carried — skipped"));
                continue;
            }
            ensure_layer(&mut doc, &ins.common.layer);
            for a in &ins.attributes {
                ensure_text_style(&mut doc, &a.text_style);
            }
            {
                let v = item.clone();
                ensure_xdata_apps(&v, &mut ensure_app_id, &mut doc);
            }
            {
                let c = acadrust::entities::Entity::common_mut(&mut ins);
                c.handle = Handle::NULL;
                c.owner_handle = Handle::NULL; // add_entity defaults the owner to model space
            }
            if let Err(err) = doc.add_entity(EntityType::Insert(ins)) {
                notes.push(format!("insert {bname}: {err}"));
            }
        }
    }

    // Native entities first. Each arm records the fresh handle in build
    // order: the hatch family's boundary tokens restore their references
    // over these lists (the same order the analyze-side tokens were cut
    // on).
    let mut built_native: BTreeMap<String, Vec<Handle>> = BTreeMap::new();
    for name in ["polyline3d", "lwpolyline", "circle", "arc", "line", "mtext", "text"] {
        if let Some(f) = find(&fams, name) {
            for item in f["items"].as_array().unwrap_or(&vec![]) {
                match name {
                    "lwpolyline" => {
                        let mut p = LwPolyline::new();
                        p.common.layer = item["layer"].as_str().unwrap_or("0").to_string();
                        p.is_closed = item["closed"].as_bool().unwrap_or(false);
                        p.elevation = item["elevation"].as_f64().unwrap_or(0.0);
                        p.vertices = item["vertices"].as_array().unwrap().iter().map(|v| LwVertex {
                            location: Vector2::new(v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0)),
                            bulge: v.get(2).and_then(|b| b.as_f64()).unwrap_or(0.0),
                            start_width: 0.0,
                            end_width: 0.0,
                            vertex_id: 0,
                        }).collect();
                        let h = doc.add_entity(EntityType::LwPolyline(p)).map_err(|e| e.to_string())?;
                        built_native.entry("lwpolyline".into()).or_default().push(h);
                    }
                    "arc" => {
                        let mut a = Arc::new();
                        a.common.layer = item["layer"].as_str().unwrap_or("0").to_string();
                        a.center = v3(&item["center"]);
                        a.radius = item["radius"].as_f64().unwrap_or(1.0);
                        a.start_angle = item["start_angle"].as_f64().unwrap_or(0.0);
                        a.end_angle = item["end_angle"].as_f64().unwrap_or(0.0);
                        let h = doc.add_entity(EntityType::Arc(a)).map_err(|e| e.to_string())?;
                        built_native.entry("arc".into()).or_default().push(h);
                    }
                    "polyline3d" => {
                        let mut p = Polyline3D::new();
                        p.common.layer = item["layer"].as_str().unwrap_or("0").to_string();
                        // W4-2 build-side fix (recorded): carry the decoded
                        // closed flag into the typed field — the writer
                        // round-trips it (pinned upstream in #657).
                        p.flags.closed = item["closed"].as_bool().unwrap_or(false);
                        p.vertices = item["vertices"].as_array().unwrap().iter().map(|v| Vertex3DPolyline { handle: Handle::NULL, layer: String::new(), position: v3(v), flags: 0 }).collect();
                        let h = doc.add_entity(EntityType::Polyline3D(p)).map_err(|e| e.to_string())?;
                        built_native.entry("polyline3d".into()).or_default().push(h);
                    }
                    "circle" => {
                        let mut c = Circle::new();
                        c.common.layer = item["layer"].as_str().unwrap_or("0").to_string();
                        c.center = v3(&item["center"]);
                        c.radius = item["radius"].as_f64().unwrap_or(1.0);
                        let h = doc.add_entity(EntityType::Circle(c)).map_err(|e| e.to_string())?;
                        built_native.entry("circle".into()).or_default().push(h);
                    }
                    "line" => {
                        let mut l = Line { common: Default::default(), start: v3(&item["start"]), end: v3(&item["end"]), thickness: 0.0, normal: Vector3::UNIT_Z };
                        l.common.layer = item["layer"].as_str().unwrap_or("0").to_string();
                        let h = doc.add_entity(EntityType::Line(l)).map_err(|e| e.to_string())?;
                        built_native.entry("line".into()).or_default().push(h);
                    }
                    "mtext" => {
                        let mut m = MText::new();
                        m.common.layer = item["layer"].as_str().unwrap_or("0").to_string();
                        m.value = item["text"].as_str().unwrap_or_default().to_string();
                        m.insertion_point = v3(&item["location"]);
                        m.height = item["height"].as_f64().unwrap_or(1.0);
                        let h = doc.add_entity(EntityType::MText(Box::new(m))).map_err(|e| e.to_string())?;
                        built_native.entry("mtext".into()).or_default().push(h);
                    }
                    "text" => {
                        let mut t = acadrust::entities::Text::new();
                        t.common.layer = item["layer"].as_str().unwrap_or("0").to_string();
                        t.value = item["text"].as_str().unwrap_or_default().to_string();
                        t.insertion_point = v3(&item["position"]);
                        t.height = item["height"].as_f64().unwrap_or(1.0);
                        t.rotation = item["rotation"].as_f64().unwrap_or(0.0);
                        t.width_factor = item["width_factor"].as_f64().unwrap_or(1.0);
                        t.oblique_angle = item["oblique_angle"].as_f64().unwrap_or(0.0);
                        t.style = item["style"].as_str().unwrap_or("Standard").to_string();
                        t.horizontal_alignment = match item["halign"].as_u64().unwrap_or(0) {
                            1 => acadrust::entities::text::TextHorizontalAlignment::Center,
                            2 => acadrust::entities::text::TextHorizontalAlignment::Right,
                            3 => acadrust::entities::text::TextHorizontalAlignment::Aligned,
                            4 => acadrust::entities::text::TextHorizontalAlignment::Middle,
                            5 => acadrust::entities::text::TextHorizontalAlignment::Fit,
                            _ => acadrust::entities::text::TextHorizontalAlignment::Left,
                        };
                        t.vertical_alignment = match item["valign"].as_u64().unwrap_or(0) {
                            1 => acadrust::entities::text::TextVerticalAlignment::Bottom,
                            2 => acadrust::entities::text::TextVerticalAlignment::Middle,
                            3 => acadrust::entities::text::TextVerticalAlignment::Top,
                            _ => acadrust::entities::text::TextVerticalAlignment::Baseline,
                        };
                        t.alignment_point = item.get("alignment_point").filter(|p| p.is_array()).map(v3);
                        t.normal = item.get("normal").and_then(|n| n.as_array()).map(|_| v3(&item["normal"])).unwrap_or(Vector3::UNIT_Z);
                        t.thickness = item["thickness"].as_f64().unwrap_or(0.0);
                        t.generation_flags = item["generation_flags"].as_i64().unwrap_or(0) as i16;
                        // The style the text names must exist in the table —
                        // the writer resolves the handle there (NULL when
                        // absent, which the reader reads back as Standard).
                        ensure_text_style(&mut doc, &t.style);
                        let h = doc.add_entity(EntityType::Text(t)).map_err(|e| e.to_string())?;
                        built_native.entry("text".into()).or_default().push(h);
                    }
                    _ => {}
                }
            }
        }
    }

    // Hatches (gap I-4): the typed writer round-trips the stored form; the
    // boundary tokens ({"family", "ordinal"} over the native families in
    // build order) restore the FRESH handles of the rebuilt boundaries —
    // a null token stays the null handle (the oracle-side unresolved
    // form), never invented.
    if let Some(f) = find(&fams, "hatch") {
        let token_handle = |built: &BTreeMap<String, Vec<Handle>>, tok: &Json| -> Handle {
            let (Some(fam), Some(ord)) = (tok["family"].as_str(), tok["ordinal"].as_u64()) else { return Handle::NULL };
            built.get(fam).and_then(|hs| hs.get(ord as usize)).copied().unwrap_or(Handle::NULL)
        };
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let mut item = item.clone();
            let tokens: Vec<Vec<Json>> = item["paths"].as_array().map(|ps| ps.iter().map(|p| p["boundary_handles"].as_array().cloned().unwrap_or_default()).collect()).unwrap_or_default();
            if let Some(paths) = item.get_mut("paths").and_then(|p| p.as_array_mut()) {
                for p in paths {
                    if let Some(o) = p.as_object_mut() {
                        o.insert("boundary_handles".into(), serde_json::json!([]));
                    }
                }
            }
            // The extended data's applications must exist in the APPID
            // table — the writer drops an EED whose application has no
            // entry (the block-member path's rule, applied to model
            // space; Quantities-6's hatches carry a 2-record EED set
            // whose second application is not otherwise in the drawing).
            ensure_xdata_apps(&item, &mut ensure_app_id, &mut doc);
            let Ok(mut h) = serde_json::from_value::<acadrust::entities::Hatch>(item) else {
                notes.push("hatch: fields not read".into());
                continue;
            };
            for (p, toks) in h.paths.iter_mut().zip(&tokens) {
                p.boundary_handles = toks.iter().map(|t| token_handle(&built_native, t)).collect();
            }
            {
                h.common.handle = Handle::NULL;
                h.common.owner_handle = Handle::NULL; // add_entity defaults the owner to model space
            }
            if let Err(err) = doc.add_entity(EntityType::Hatch(Box::new(h))) {
                notes.push(format!("hatch: {err}"));
            }
        }
    }

    // Tables (the I-4 sibling): the typed writer by its stored fields; the
    // neutralized style/content-block references restore through the
    // writer's own lookups — the content block by NAME against the
    // rebuilt block_record family (written first, above), the style as the
    // null hard pointer the writer emits for None.
    if let Some(f) = find(&fams, "table") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let mut item = item.clone();
            let rec_name = item["block_record_name"].as_str().map(str::to_string);
            ensure_xdata_apps(&item, &mut ensure_app_id, &mut doc);
            let Ok(mut t) = serde_json::from_value::<acadrust::entities::Table>(item) else {
                notes.push("table: fields not read".into());
                continue;
            };
            if let Some(n) = rec_name {
                if doc.block_records.contains(&n) {
                    t.block_name = n;
                } else {
                    notes.push(format!("table: block record {n:?} not carried — the content block reference stays null"));
                }
            }
            {
                t.common.handle = Handle::NULL;
                t.common.owner_handle = Handle::NULL;
            }
            if let Err(err) = doc.add_entity(EntityType::Table(Box::new(t))) {
                notes.push(format!("table: {err}"));
            }
        }
    }

    // COGO points (before parcels; the number is explicit so a failed name
    // set below does not shift later points).
    if let Some(f) = find(&fams, "cogo_point") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let number = item["number"].as_u64().map(|n| n as u32);
            let position = v3(&item["position"]);
            let description = item["description"].as_str().map(|s| s.to_string());
            let name = item["name"].as_str().map(|s| s.to_string());
            match add_cogo_point(&mut doc, number, position, description.as_deref(), None, None) {
                Ok(h) => {
                    if let Some(n) = &name {
                        if let Err(e) = acadrust::classes::civil::set_cogo_point_name(&mut doc, h, Some(n)) {
                            notes.push(format!("cogo_point {number:?} name {n:?}: {e}"));
                        }
                    }
                }
                Err(e) => notes.push(format!("cogo_point {number:?}: {e}")),
            }
        }
    }

    // Gravity pipe network: one network per file under its decoded name
    // (W1-3), parts in manifest order with their names, pipes connected to
    // the structures their manifest entry names.
    if find(&fams, "structure").is_some() || find(&fams, "pipe").is_some() {
        let net_name = find(&fams, "pipe_network")
            .and_then(|f| f["items"].as_array().cloned())
            .and_then(|a| a.first().cloned())
            .and_then(|i| i["name"].as_str().map(str::to_string))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "NETWORK".to_string());
        match add_pipe_network(&mut doc, &net_name, None) {
            Ok(network) => {
                let mut structure_map: std::collections::HashMap<String, Handle> = Default::default();
                if let Some(f) = find(&fams, "structure") {
                    for item in f["items"].as_array().unwrap_or(&vec![]) {
                        let Some(position) = item.get("position").and_then(|v| v.is_array().then(|| v3(v))) else {
                            notes.push(format!("structure {}: no position decoded", item["key"]));
                            continue;
                        };
                        let rotation = item["rotation"].as_f64().unwrap_or(0.0);
                        match add_structure(&mut doc, network, position, rotation) {
                            Ok(h) => {
                                if let Some(name) = item["name"].as_str() {
                                    if let Err(e) = acadrust::classes::civil::set_network_part_name(&mut doc, h, name) {
                                        notes.push(format!("structure {}: name {name:?}: {e}", item["key"]));
                                    }
                                }
                                structure_map.insert(item["key"].as_str().unwrap_or_default().to_string(), h);
                            }
                            Err(e) => notes.push(format!("structure {}: {e}", item["key"])),
                        }
                    }
                }
                if let Some(f) = find(&fams, "pipe") {
                    for item in f["items"].as_array().unwrap_or(&vec![]) {
                        let (Some(start), Some(end)) = (
                            item.get("start").and_then(|v| v.is_array().then(|| v3(v))),
                            item.get("end").and_then(|v| v.is_array().then(|| v3(v))),
                        ) else {
                            notes.push(format!("pipe {}: no ends decoded", item["key"]));
                            continue;
                        };
                        match add_pipe(&mut doc, network, start, end) {
                            Ok(h) => {
                                if let Some(name) = item["name"].as_str() {
                                    if let Err(e) = acadrust::classes::civil::set_network_part_name(&mut doc, h, name) {
                                        notes.push(format!("pipe {}: name {name:?}: {e}", item["key"]));
                                    }
                                }
                                // The ends' structures, when the manifest
                                // names both (the oracle's pipes meet a
                                // structure at each end).
                                let st = |k: &Json| k.as_str().and_then(|s| structure_map.get(s).copied());
                                let connects = item["connects"].as_array().cloned().unwrap_or_default();
                                if !connects.is_empty() {
                                    let (s, e) = (connects.first().and_then(st), connects.get(1).and_then(st));
                                    if s.is_none() && e.is_none() {
                                        notes.push(format!("pipe {}: connectors {} not built", item["key"], item["connects"]));
                                    } else if let Err(e) = acadrust::classes::civil::connect_pipe(&mut doc, h, s, e) {
                                        notes.push(format!("pipe {}: connect: {e}", item["key"]));
                                    }
                                }
                            }
                            Err(e) => notes.push(format!("pipe {}: {e}", item["key"])),
                        }
                    }
                }
            }
            Err(e) => notes.push(format!("pipe_network: {e}")),
        }
    }

    // Sites + parcels. Sites first (the application holds both in the
    // AECC_PARCEL record form; see analyze), then each parcel joins the
    // site its manifest names — the record the parcel's site reference
    // points at in the oracle.
    let mut site: Option<Handle> = None;
    let mut site_handles: BTreeMap<String, Handle> = BTreeMap::new();
    if let Some(f) = find(&fams, "site") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let name = item["name"].as_str().unwrap_or_default();
            let desc = item["desc"].as_str().unwrap_or_default();
            match add_site(&mut doc, name, desc) {
                Ok(h) => { site_handles.insert(name.to_string(), h); }
                Err(e) => notes.push(format!("site {name}: {e}")),
            }
        }
    }
    // Standalone parcel segments (C-4; the E-1 fix's composed order): the
    // decoded lot-line records on their sites' containers, edge id and
    // graphic-image geometry as decoded (the site's own container members
    // are not rebuilt). Written BEFORE the parcels when the manifest
    // carries both families — the file's lot-line records are the set the
    // parcels' boundaries adopt (56b499ac).
    let has_parcel_segments = find(&fams, "parcel_segment").is_some();
    if let Some(f) = find(&fams, "parcel_segment") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let Some(site_name) = item["site"].as_str() else { continue };
            let Some(site) = site_handles.get(site_name).copied() else {
                notes.push(format!("parcel_segment: site {site_name} missing"));
                continue;
            };
            let edge = item["edge"].as_u64().unwrap_or(0) as i32;
            let geometry = serde_json::from_value::<acadrust::classes::civil::ParcelSegmentGeometry>(item["geometry"].clone()).ok();
            if item["geometry"].is_null() {
                notes.push(format!("parcel_segment {site_name}: stored without a base curve (no graphic-image section) — rebuilt as stored"));
            }
            let layer = item["layer"].as_str().filter(|s| !s.is_empty());
            match acadrust::classes::civil::add_parcel_segment_record(&mut doc, site, edge, geometry.as_ref(), layer) {
                Ok(_) => {}
                Err(e) => notes.push(format!("parcel_segment {site_name}: {e}")),
            }
        }
    }
    if let Some(f) = find(&fams, "parcel") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let s = item["site"].as_str()
                .and_then(|n| site_handles.get(n).copied())
                .or_else(|| { let s = site.get_or_insert_with(|| add_site(&mut doc, "SITE", "").unwrap()); Some(*s) });
            let Some(s) = s else { continue };
            let vertices: Vec<Vector2> = item["vertices"].as_array().map(|a| a.iter().map(|v| v2(v)).collect()).unwrap_or_default();
            // Composed build (the manifest carries the file's lot-line
            // records): the parcel joins its site WITHOUT a second record
            // for a boundary the set already carries — the edge slot adopts
            // the matching record when the set carries the ring (56b499ac).
            // Solo shape (no parcel_segment family): add_parcel keeps the
            // created-from-object record.
            let res = if has_parcel_segments {
                acadrust::classes::civil::add_parcel_without_segment(&mut doc, s, &vertices, None)
            } else {
                add_parcel(&mut doc, s, &vertices, None)
            };
            match res {
                Ok(_) => {}
                Err(e) => notes.push(format!("parcel {}: {}", item["name"].as_str().unwrap_or("?"), e)),
            }
        }
    }


    // Feature lines (the I-2 carry): named records rebuild through the
    // crate's writer onto their site (the join re-derives the container
    // topology from the rebuilt lines). A record whose name decoded empty
    // is refused — the writer requires one (the recorded name-slot gap),
    // never synthesized.
    if let Some(f) = find(&fams, "feature_line") {
        if f.get("write") != Some(&Json::from(false)) {
            for item in f["items"].as_array().unwrap_or(&vec![]) {
                let name = item["name"].as_str().unwrap_or_default().to_string();
                if name.is_empty() || item["refused"] == serde_json::json!(true) {
                    notes.push("feature_line: refused (no name decoded — the writer requires one)".into());
                    continue;
                }
                let Some(site_name) = item["site"].as_str().map(str::to_string) else {
                    notes.push(format!("feature_line {name}: no site decoded"));
                    continue;
                };
                let Some(site) = site_handles.get(&site_name).copied() else {
                    notes.push(format!("feature_line {name}: site {site_name} missing"));
                    continue;
                };
                let verts: Vec<acadrust::classes::civil::FeatureLineVertex> = item["vertices"].as_array().cloned().unwrap_or_default().iter().map(|v| acadrust::classes::civil::FeatureLineVertex {
                    point: Vector3::new(v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0), v[2].as_f64().unwrap_or(0.0)),
                    bulge: v.get(3).and_then(|b| b.as_f64()).unwrap_or(0.0),
                    elevation_point: v.get(4).and_then(|e| e.as_bool()).unwrap_or(false),
                }).collect();
                if verts.len() < 2 {
                    notes.push(format!("feature_line {name}: vertices not read"));
                    continue;
                }
                let layer = item["layer"].as_str().filter(|s| !s.is_empty());
                match acadrust::classes::civil::add_feature_line_vertices(&mut doc, site, &name, &verts, layer) {
                    Ok(_) => {}
                    Err(e) => notes.push(format!("feature_line {name}: {e}")),
                }
            }
        }
    }

    let mut surface_handles: Vec<Handle> = Vec::new();
    // D017 verification adaptation (recorded): on the fixed tree the
    // empty-shell reader (#656) decodes an unbuilt surface as the four
    // bounding corners at ±f64::MAX with no triangles. Route that item to
    // the empty-shell writer so the built record stays the empty shell the
    // application stores (app reads vertices=0 triangles=0, as the oracle).
    fn is_empty_shell(points: &[Vector3], n_tris: usize) -> bool {
        n_tris == 0
            && points.len() == 4
            && points.iter().all(|p| p.x.abs() == f64::MAX && p.y.abs() == f64::MAX && p.z.abs() == f64::MAX)
    }
    if let Some(f) = find(&fams, "tin_surface") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let points: Vec<Vector3> = item["points"].as_array().map(|a| a.iter().map(|v| v3(v)).collect()).unwrap_or_default();
            let n_tris = item["triangles"].as_array().map(|a| a.len()).unwrap_or(0);
            let name = item["name"].as_str().unwrap_or("SURF");
            let res = if is_empty_shell(&points, n_tris) {
                acadrust::classes::civil::add_empty_tin_surface(&mut doc, name, None)
            } else {
                add_tin_surface(&mut doc, name, &points, None)
            };
            match res {
                Ok(h) => surface_handles.push(h),
                Err(e) => notes.push(format!("tin_surface: {e}")),
            }
        }
        // D017 verification adaptation (recorded): surfaces whose stored
        // triangulation is undecodable (items < count, e.g. W4-3 'EG') now
        // longer drifts. Names come from analyze's "empty" list.
        let count = f["count"].as_u64().unwrap_or(0) as usize;
        let written = f["items"].as_array().map(|a| a.len()).unwrap_or(0);
        let empties: Vec<String> = f["empty"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()).unwrap_or_default();
        for i in written..count {
            let name = empties.get(i - written).map(|s| s.as_str()).unwrap_or("SURF");
            match acadrust::classes::civil::add_empty_tin_surface(&mut doc, name, None) {
                Ok(h) => surface_handles.push(h),
                Err(e) => notes.push(format!("tin_surface empty {name:?}: {e}")),
            }
        }
    }

    // Alignments, keyed (build order = manifest order; the corridor
    // remap walks the same order).
    let mut align_map: std::collections::HashMap<String, Handle> = Default::default();
    let mut align_order: Vec<Handle> = Vec::new();
    if let Some(f) = find(&fams, "alignment") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let vertices: Vec<Vector2> = item["vertices"].as_array().map(|a| a.iter().map(|v| v2(v)).collect()).unwrap_or_default();
            let radii: Vec<f64> = item["curve_radii"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64()).collect()).unwrap_or_default();
            let curves_spec = item["curves"].as_array().cloned();
            let curves: Vec<VertexCurve> = (0..vertices.len().saturating_sub(2)).map(|i| {
                // An SCS group at this vertex (ROAD1): the free
                // spiral-curve-spiral the upstream writer round-trips
                // exactly, instead of the tangent free arc that lost the
                // clothoids.
                if let Some(true) = curves_spec.as_ref().and_then(|c| c.get(i)).map(|c| c["kind"] == "scs") {
                    let c = &curves_spec.as_ref().unwrap()[i];
                    let (sin, r, sout) = (c["spiral_in"].as_f64().unwrap_or(0.0), c["radius"].as_f64().unwrap_or(0.0), c["spiral_out"].as_f64().unwrap_or(0.0));
                    if sin > 0.0 && r > 0.0 && sout > 0.0 {
                        return VertexCurve::SpiralCurveSpiral { spiral_in: sin, radius: r, spiral_out: sout };
                    }
                }
                if radii.get(i).copied().unwrap_or(0.0) > 0.0 { VertexCurve::Arc(radii[i]) } else { VertexCurve::None }
            }).collect();
            let key = item["key"].as_str().unwrap_or("AL").to_string();
            let name = item["name"].as_str().unwrap_or(&key).to_string();
            match add_alignment_with_curves(&mut doc, &name, &vertices, &curves, None) {
                Ok(h) => {
                    align_map.insert(key, h);
                    align_order.push(h);
                }
                Err(e) => notes.push(format!("alignment {key}: {e}")),
            }
        }
    }

    // Profiles.
    let mut profile_handles: Vec<Handle> = Vec::new();
    if let Some(f) = find(&fams, "profile") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let Some(align_key) = item["alignment"].as_str().map(|s| s.to_string()) else { continue };
            let Some(alignment) = align_map.get(&align_key).copied() else {
                notes.push(format!("profile {}: alignment {align_key} missing", item["key"]));
                continue;
            };
            let pvis: Vec<Vector2> = item["pvis"].as_array().map(|a| a.iter().map(|p| Vector2::new(p["station"].as_f64().unwrap_or(0.0), p["elevation"].as_f64().unwrap_or(0.0))).collect()).unwrap_or_default();
            let name = item["name"].as_str().unwrap_or("PF").to_string();
            let curves: Vec<f64> = if pvis.len() >= 3 {
                item["pvis"].as_array().unwrap()[1..pvis.len() - 1].iter().map(|p| p["curve"].as_f64().unwrap_or(0.0)).collect()
            } else {
                Vec::new()
            };
            let built = if pvis.len() >= 2 {
                add_profile(&mut doc, alignment, &name, &pvis, &curves, None)
            } else if let Some(surface) = surface_handles.first().copied() {
                // A profile with no PVIs is a surface profile (EG).
                add_surface_profile(&mut doc, alignment, surface, &name, 0.0, None, None)
            } else {
                Err(acadrust::error::DxfError::Parse("no PVIs and no surface for a surface profile".into()))
            };
            match built {
                Ok(h) => profile_handles.push(h),
                Err(e) => notes.push(format!("profile {}: {e}", item["key"])),
            }
        }
    }

    // Profile views.
    if let Some(f) = find(&fams, "profile_view") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let Some(align_key) = item["alignment"].as_str().map(|s| s.to_string()) else { continue };
            let Some(alignment) = align_map.get(&align_key).copied() else { continue };
            let Some(origin) = item.get("origin").and_then(|v| v.is_array().then(|| v2(v))) else {
                notes.push(format!("profile_view {}: no frame decoded", item["key"]));
                continue;
            };
            let stations = item["stations"].as_array().map(|a| (a[0].as_f64(), a[1].as_f64()));
            let elevations = item["elevations"].as_array().map(|a| (a[0].as_f64(), a[1].as_f64()));
            let name = item["name"].as_str().unwrap_or("PV").to_string();
            let bands: Vec<acadrust::classes::civil::ProfileViewBand> = item["bands"].as_array().map(|a| a.iter().filter_map(|b| b.as_str()).map(|b| match b {
                "VerticalGeometry" => acadrust::classes::civil::BandKind::VerticalGeometry,
                "HorizontalGeometry" => acadrust::classes::civil::BandKind::HorizontalGeometry,
                _ => acadrust::classes::civil::BandKind::ProfileData,
            }).map(acadrust::classes::civil::ProfileViewBand::new).collect()).unwrap_or_default();
            let built = if bands.is_empty() {
                acadrust::classes::civil::add_profile_view_without_profile_label_groups(&mut doc, alignment, &name, origin, None, stations.and_then(|(a, b)| Some((a?, b?))), elevations.and_then(|(a, b)| Some((a?, b?))), &[], None)
            } else {
                // The oracle view carries band label groups: the #600
                // writer gives the rebuilt view the same bands (their
                // label groups come from the default label set). The
                // manifest's decoded station/elevation ranges ride
                // along on the bands path too: the automatic frame the
                // writer would otherwise derive comes from the REBUILT
                // alignment, and where the curve-fit rebuild is
                // shortened (Profile-4A keeps 4 of 6 curves) that
                // derived window can empty out the profiles and fail
                // the build (D-1). (None, None) stays the fallback for
                // a manifest item that carries no range. The range
                // word then records the oracle's own range.
                // C-3: the default VAlignment profile label groups are
                // NOT stamped — the manifest carries no VAlignment
                // label-group family, i.e. the oracle has none; the
                // default-stamping was the packet C drift. (A future
                // oracle that carries them needs a decode+rebuild round
                // for those groups first.)
                acadrust::classes::civil::add_profile_view_without_profile_label_groups(&mut doc, alignment, &name, origin, None, stations.and_then(|(a, b)| Some((a?, b?))), elevations.and_then(|(a, b)| Some((a?, b?))), &bands, None)
            };
            match built {
                Ok(_) => {}
                Err(e) => notes.push(format!("profile_view {}: {e}", item["key"])),
            }
        }
    }

    // Alignment label groups (W1-5): rebuilt through the D010 writer with
    // the group's decoded fields. The label style is a fresh copy of the
    // drawing's default point label style (the oracle's own collector
    // styles are not rebuilt — the record carries no style bits, only the
    // entity's hard pointer); the alignment is the rebuilt one.
    if let Some(f) = find(&fams, "alignment_label_group") {
        let mut style: Option<Handle> = None;
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            if item.get("refused").and_then(|r| r.as_bool()).unwrap_or(false) {
                notes.push(format!("alignment_label_group {}: refused (record form not decoded)", item["key"]));
                continue;
            }
            let Some(align_key) = item["alignment"].as_str().map(|s| s.to_string()) else { continue };
            let Some(alignment) = align_map.get(&align_key).copied() else {
                notes.push(format!("alignment_label_group {}: alignment {align_key} missing", item["key"]));
                continue;
            };
            let Ok(group) = serde_json::from_value::<acadrust::classes::civil::AlignmentLabelGroup>(item["group"].clone()) else {
                notes.push(format!("alignment_label_group {}: group fields not read", item["key"]));
                continue;
            };
            let layer = item["layer"].as_str().filter(|s| !s.is_empty());
            if style.is_none() {
                match acadrust::classes::civil::add_point_label_style(&mut doc, "ALG", |_| {}) {
                    Ok(h) => style = Some(h),
                    Err(e) => notes.push(format!("alignment_label_group style: {e}")),
                }
            }
            let Some(st) = style else { continue };
            match acadrust::classes::civil::add_alignment_label_group(&mut doc, alignment, st, layer, &group) {
                Ok(_) => {}
                Err(e) => notes.push(format!("alignment_label_group {}: {e}", item["key"])),
            }
        }
    }

    // Sample line groups.
    let mut group_handles: Vec<(String, Handle, Vec<Handle>, usize)> = Vec::new();
    if let Some(f) = find(&fams, "sample_line_group") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let Some(align_key) = item["alignment"].as_str().map(|s| s.to_string()) else { continue };
            let Some(alignment) = align_map.get(&align_key).copied() else { continue };
            let name = item["name"].as_str().unwrap_or("SLG").to_string();
            let Ok(group) = add_sample_line_group(&mut doc, alignment, &name, None) else {
                notes.push(format!("sample_line_group {name}: failed"));
                continue;
            };
            group_handles.push((name.clone(), group, Vec::new(), 0usize));
            let _ = item;
        }
    }
    // Sample lines: station per line, nominal swath (a logged gap).
    if let Some(f) = find(&fams, "sample_line") {
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let gkey = item["group"].as_str().unwrap_or_default().to_string();
            let Some(gi) = group_handles.iter().position(|(n, _g, _l, _c)| *n == gkey) else { continue };
            let Some(station) = item["station"].as_f64() else { continue };
            // The name counter counts attempts, not successes (a failed
            // line must not shift the later names).
            let sname = format!("SL{}", group_handles[gi].3 + 1);
            group_handles[gi].3 += 1;
            match add_sample_line(&mut doc, group_handles[gi].1, &sname, station, 10.0, 10.0, None) {
                Ok(h) => group_handles[gi].2.push(h),
                Err(e) => notes.push(format!("sample line {sname} at {station}: {e}")),
            }
        }
    }
    // Sections sample the first surface.
    if !surface_handles.is_empty() {
        for (_name, group, _lines, _c) in &group_handles {
            if let Err(e) = add_sections(&mut doc, *group, surface_handles[0]) {
                notes.push(format!("sections: {e}"));
            }
        }
    }
    if let Some(f) = find(&fams, "section_view") {
        let items = f["items"].as_array().cloned().unwrap_or_default();
        // Views are matched to sample lines by order within the group.
        let mut per_group: std::collections::HashMap<String, Vec<(usize, &Json)>> = Default::default();
        for (i, item) in items.iter().enumerate() {
            let g = item["group"].as_str().unwrap_or_default().to_string();
            per_group.entry(g).or_default().push((i, item));
        }
        for (gname, views) in per_group {
            let Some((_n, _g, lines, _c)) = group_handles.iter().find(|(n, _g, _l, _c)| *n == gname) else { continue };
            for (j, (_i, item)) in views.iter().enumerate() {
                let Some(line) = lines.get(j).copied() else { continue };
                let Some(origin) = item.get("origin").and_then(|v| v.is_array().then(|| v2(v))) else { continue };
                let sname = format!("SV{}", j + 1);
                match add_section_view(&mut doc, line, &sname, origin, None) {
                    Ok(view) => {
                        // The view's data band label groups (the #702
                        // writer): the decoded group carries its labels
                        // by fields; the band lands on the rebuilt view.
                        for band in item["bands"].as_array().cloned().unwrap_or_default() {
                            let Ok(group) = serde_json::from_value::<acadrust::classes::civil::SectionDataBandGroup>(band["group"].clone()) else {
                                notes.push(format!("section_view {sname}: band group fields not read"));
                                continue;
                            };
                            let layer = band["layer"].as_str().filter(|s| !s.is_empty());
                            if let Err(e) = acadrust::classes::civil::add_section_data_band_label_group(&mut doc, view, layer, &group) {
                                notes.push(format!("section_view {sname}: band: {e}"));
                            }
                        }
                    }
                    Err(e) => notes.push(format!("section_view {sname}: {e}")),
                }
            }
        }
    }

    // Assemblies (W1-4): empty assemblies at the oracle's baseline point,
    // named and layered as decoded (the subassemblies are the PKT catalog
    // gap #3 and stay unwired).
    let mut assembly_handles: Vec<Handle> = Vec::new();
    if let Some(f) = find(&fams, "assembly") {
        if f.get("write") == Some(&Json::from(false)) {
            notes.push("assembly: decode-only (an oracle assembly's layout did not decode — reader boundary)".into());
        }
        for item in f["items"].as_array().unwrap_or(&vec![]) {
            let name = item["name"].as_str().unwrap_or("ASM").to_string();
            let Some(origin) = item.get("origin").and_then(|v| v.is_array().then(|| v3(v))) else {
                notes.push(format!("assembly {name}: no origin decoded"));
                continue;
            };
            let layer = item["layer"].as_str().filter(|s| !s.is_empty());
            match add_assembly(&mut doc, &name, origin, layer) {
                Ok(h) => assembly_handles.push(h),
                Err(e) => notes.push(format!("assembly {name}: {e}")),
            }
        }
    }

    // Corridors (W1-4): the decoded definition through the upstream
    // writer. The definition references the ORACLE's handles (regions'
    // assemblies, baselines' alignment/profile, targets' objects); each
    // remaps onto the rebuilt record at the same family ordinal (analyze
    // and build walk `all_of` in the same order, and the builder creates
    // the families in manifest order, so ordinal k on both sides is the
    // same drawing object).
    if let Some(f) = find(&fams, "corridor") {
        if f.get("write") != Some(&Json::from(false)) {
            // handle maps: oracle handle -> rebuilt handle, over the
            // families a corridor definition can reference.
            let fam_map = |name: &str, built: &[Handle]| -> std::collections::HashMap<u64, u64> {
                let mut m = std::collections::HashMap::new();
                if let Some(f) = find(&fams, name) {
                    if let Some(hs) = f["handles"].as_array() {
                        for (i, v) in hs.iter().enumerate() {
                            if let (Some(hv), Some(bh)) = (v.as_u64(), built.get(i)) {
                                m.insert(hv, bh.value());
                            }
                        }
                    }
                }
                m
            };
            let mut all_map = fam_map("alignment", &align_order);
            for (k, v) in fam_map("profile", &profile_handles) {
                all_map.insert(k, v);
            }
            for (k, v) in fam_map("assembly", &assembly_handles) {
                all_map.insert(k, v);
            }
            // Surfaces remap only when every oracle surface decoded (the
            // items/empties split shifts the ordinals otherwise).
            let surfaces_complete = find(&fams, "tin_surface").map(|f| f["empty"].as_array().map_or(true, |e| e.is_empty())).unwrap_or(false);
            if surfaces_complete {
                for (k, v) in fam_map("tin_surface", &surface_handles) {
                    all_map.insert(k, v);
                }
            }
            for item in f["items"].as_array().unwrap_or(&vec![]) {
                let key = item["key"].as_str().unwrap_or("COR").to_string();
                let Some(def_json) = item.get("definition").cloned() else { continue };
                if def_json.is_null() || item["complete"] != serde_json::json!(true) {
                    notes.push(format!("corridor {key}: definition not rebuildable (built-corridor shell or incomplete decode)"));
                    continue;
                }
                let mut def: acadrust::classes::civil::CorridorDefinition = match serde_json::from_value(def_json) {
                    Ok(d) => d,
                    Err(e) => {
                        notes.push(format!("corridor {key}: definition decode {e}"));
                        continue;
                    }
                };
                let mut dangling = false;
                let remap = |v: u64, dangling: &mut bool| -> u64 {
                    if v == 0 {
                        return 0;
                    }
                    match all_map.get(&v) {
                        Some(h) => *h,
                        None => {
                            *dangling = true;
                            0
                        }
                    }
                };
                for b in &mut def.baselines {
                    b.alignment = remap(b.alignment, &mut dangling);
                    b.profile = remap(b.profile, &mut dangling);
                    for r in &mut b.regions {
                        r.assembly = remap(r.assembly, &mut dangling);
                        for t in &mut r.targets {
                            t.objects = t.objects.iter().map(|o| remap(*o, &mut dangling)).collect();
                        }
                    }
                }
                if dangling {
                    notes.push(format!("corridor {key}: a reference did not resolve to a rebuilt record — skipped"));
                    continue;
                }
                match add_corridor_with(&mut doc, &def, None) {
                    Ok(_) => {}
                    Err(e) => notes.push(format!("corridor {key}: {e}")),
                }
            }
        }
    }

    DwgWriter::write_to_file(out, &doc).map_err(|e| e.to_string())?;
    Ok(notes)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("analyze") => {
            let oracle = &args[2];
            let manifest_path = &args[3];
            let doc = DwgReader::from_file(oracle).unwrap().read_with_stats().unwrap().document;
            let mcp = args.get(4).and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok());
            let manifest = analyze(&doc, oracle, mcp);
            std::fs::write(manifest_path, serde_json::to_string_pretty(&manifest).unwrap()).unwrap();
            println!("gaps: {}", manifest["gaps"].as_array().map(|a| a.len()).unwrap_or(0));
            println!("families: {}", manifest["families"].as_array().map(|a| a.len()).unwrap_or(0));
        }
        Some("build") => {
            let manifest: Json = serde_json::from_str(&std::fs::read_to_string(&args[2]).unwrap()).unwrap();
            let out = std::path::Path::new(&args[3]);
            match build(&manifest, out) {
                Ok(notes) => {
                    for n in notes {
                        println!("NOTE: {n}");
                    }
                    println!("wrote {} ({} bytes)", out.display(), std::fs::metadata(out).map(|m| m.len()).unwrap_or(0));
                }
                Err(e) => {
                    eprintln!("build failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("detect") => {
            // Wave-1 classification probe: model-space census (all classes,
            // app-style keys) + per-alignment element-kind histogram + the
            // piece counts the manifest builder can/cannot reproduce. Read
            // only; no manifest is produced.
            let oracle = &args[2];
            let doc = DwgReader::from_file(oracle).unwrap().read_with_stats().unwrap().document;
            let c = census(&doc);
            let mut arc_kinds: BTreeMap<String, usize> = BTreeMap::new();
            let mut raw_elements: Vec<Json> = Vec::new();
            for h in all_of(&doc, "AECC_ALIGNMENT") {
                if let Some(a) = arch_of(&doc, h) {
                    let els = a.alignment_elements().unwrap_or_default();
                    raw_elements.push(serde_json::json!({ "handle": h.value(), "elements": els.len() }));
                    for e in els {
                        let k = match e.kind {
                            acadrust::classes::civil::AlignmentElementKind::FixedArc { .. } => "FixedArc",
                            acadrust::classes::civil::AlignmentElementKind::FreeArc { .. } => "FreeArc",
                            acadrust::classes::civil::AlignmentElementKind::FixedLine { .. } => "FixedLine",
                            acadrust::classes::civil::AlignmentElementKind::FreeLine => "FreeLine",
                            acadrust::classes::civil::AlignmentElementKind::FloatingArc { .. }
                            | acadrust::classes::civil::AlignmentElementKind::FloatingArcToPoint { .. }
                            | acadrust::classes::civil::AlignmentElementKind::FloatingArcFromPoint { .. } => "FloatingArc*",
                            acadrust::classes::civil::AlignmentElementKind::FloatingLine { .. }
                            | acadrust::classes::civil::AlignmentElementKind::FloatingLineFrom { .. } => "FloatingLine*",
                            acadrust::classes::civil::AlignmentElementKind::Circle { .. } => "Circle",
                            acadrust::classes::civil::AlignmentElementKind::Other { .. } => continue,
                            _ => "other",
                        };
                        *arc_kinds.entry(k.to_string()).or_default() += 1;
                    }
                    // Undecoded element types, per alignment (read gap
                    // diagnosis).
                    if let Some(els) = a.alignment_elements() {
                        let mut others: BTreeMap<String, usize> = BTreeMap::new();
                        for e in &els {
                            if let acadrust::classes::civil::AlignmentElementKind::Other { element_type, constraint } = &e.kind {
                                *others.entry(format!("{element_type}/{constraint:?}")).or_default() += 1;
                            }
                        }
                        if !others.is_empty() {
                            raw_elements.last_mut().unwrap().as_object_mut().unwrap().insert("undecoded".into(), serde_json::json!(others));
                        }
                    }
                }
            }
            let out = serde_json::json!({ "source": oracle, "census": c, "alignment_element_kinds": arc_kinds, "alignments": raw_elements });
            println!("{}", serde_json::to_string(&out).unwrap());
        }
        Some("verify") => {
            // Layer (a): decode the BUILT file with the codec and dump the
            // same analysis schema; the comparison against the manifest is
            // done by scripts/compare_verify.py (exact f64 ==).
            let built = &args[2];
            let out_path = &args[3];
            let doc = DwgReader::from_file(built).unwrap().read_with_stats().unwrap().document;
            let mut analysis = analyze(&doc, built, None);
            // Ownership guard (packet C's C-1): every entity must be
            // listed by exactly ONE BLOCK_HEADER. A member listed by its
            // home record AND by *Model_Space is invisible to the family
            // compare (the reader reconciles double-listed handles to a
            // single owner, so the record chain stays bit-exact) but every
            // application that walks the headers sees it twice. Also: the
            // number of inserts reachable from model space must equal the
            // analysis insert family (one insert per reference — leaked
            // member inserts inflate the count).
            let ms_handle = doc.header.model_space_block_handle;
            let mut chains: std::collections::HashMap<u64, Vec<&str>> = Default::default();
            for r in doc.block_records.iter() {
                let Some(raw) = doc.raw_block_header_handles(r.handle) else { continue };
                for h in raw {
                    chains.entry(h.value()).or_default().push(r.name.as_str());
                }
            }
            let leaked: Vec<(u64, Vec<String>)> = chains.iter()
                .filter(|(_, names)| names.len() > 1)
                .map(|(h, names)| (*h, names.iter().map(|s| s.to_string()).collect()))
                .collect();
            let ms_inserts = doc.block_records.iter()
                .find(|r| r.handle == ms_handle)
                .map(|r| r.entity_handles.iter()
                    .filter_map(|h| doc.get_entity(*h))
                    .filter(|e| matches!(e, EntityType::Insert(_)))
                    .count())
                .unwrap_or(0);
            let analysis_inserts = analysis["families"].as_array().map(|fams| fams.iter()
                .find(|f| f["family"] == "insert")
                .and_then(|f| f["count"].as_u64()).unwrap_or(0)).unwrap_or(0) as usize;
            let leaked_ms: Vec<&(u64, Vec<String>)> = leaked.iter()
                .filter(|(_, names)| names.iter().any(|n| n == "*Model_Space" || n.starts_with("*Paper_Space")))
                .collect();
            analysis["ownership"] = serde_json::json!({
                "leaked_members": leaked.len(),
                "leaked_into_layout": leaked_ms.len(),
                "model_space_inserts": ms_inserts,
                "analysis_inserts": analysis_inserts,
            });
            std::fs::write(out_path, serde_json::to_string_pretty(&analysis).unwrap()).unwrap();
            println!("built analysis -> {out_path}");
            println!("ownership: leaked_members={} leaked_into_layout={} model_space_inserts={ms_inserts} analysis_inserts={analysis_inserts}",
                leaked.len(), leaked_ms.len());
            if !leaked.is_empty() || ms_inserts != analysis_inserts {
                eprintln!("OWNERSHIP LEAK in built file (C-1 class): {} entity handle(s) reachable from more than one block-record chain; model-space inserts {ms_inserts} != analysis inserts {analysis_inserts}", leaked.len());
                std::process::exit(1);
            }
        }
        Some("probe3b") => {
            // W1-3 / ROAD1 probe: alignment elements (full kinds), the
            // network's name, the parts' names and the connector topology.
            let oracle = &args[2];
            let doc = DwgReader::from_file(oracle).unwrap().read_with_stats().unwrap().document;
            let mut out = serde_json::json!({});
            // Alignments: full element kind dump.
            let mut aligns = Vec::new();
            for h in all_of(&doc, "AECC_ALIGNMENT") {
                let Some(a) = arch_of(&doc, h) else { continue };
                let els = a.alignment_elements().unwrap_or_default();
                let kinds: Vec<String> = els
                    .iter()
                    .map(|e| match &e.kind {
                        acadrust::classes::civil::AlignmentElementKind::FixedLine { .. } => "FixedLine".into(),
                        acadrust::classes::civil::AlignmentElementKind::FixedArc { .. } => "FixedArc".into(),
                        acadrust::classes::civil::AlignmentElementKind::FreeArc { radius } => format!("FreeArc({radius})"),
                        acadrust::classes::civil::AlignmentElementKind::SpiralIn { length, radius, shape, .. } => format!("SpiralIn(len={length},r={radius},{shape:?})"),
                        acadrust::classes::civil::AlignmentElementKind::SpiralOut { radius, length, shape, .. } => format!("SpiralOut(len={length},r={radius},{shape:?})"),
                        acadrust::classes::civil::AlignmentElementKind::FreeSpiralCurveSpiral { spiral_in, radius, spiral_out } => format!("FreeSCS(in={spiral_in},r={radius},out={spiral_out})"),
                        other => format!("{other:?}"),
                    })
                    .collect();
                let pieces = a.alignment_pieces_with_curvature();
                let curvs: Vec<(String, f64, usize)> = pieces
                    .iter()
                    .map(|(k, c, pts)| (format!("{k:?}"), *c, pts.len()))
                    .collect();
                let length: f64 = pieces.iter().map(|(_k, _c, pts)| pts.windows(2).map(|w| w[0].distance(&w[1])).sum::<f64>()).sum();
                let links: Vec<String> = a.alignment_elements().unwrap_or_default().iter().map(|e| format!("{}:prev{}:next{}", e.id, e.previous, e.next)).collect();
                aligns.push(serde_json::json!({ "handle": h.value(), "name": a.alignment_name(), "elements": kinds, "links": links, "pieces": curvs, "stroked_length": length }));
            }
            out["alignments"] = serde_json::json!(aligns);
            // Network name.
            let networks: Vec<Json> = all_of(&doc, "AECC_NETWORK")
                .iter()
                .filter_map(|h| arch_of(&doc, *h).map(|a| serde_json::json!({ "handle": h.value(), "strings": a.decode().strings, "refs": a.typed_handles().iter().map(|(v, k)| format!("{v}/{k}")).collect::<Vec<_>>() })))
                .collect();
            out["networks"] = serde_json::json!(networks);
            // Part names.
            let parts = |dxf: &str| -> Vec<Json> {
                all_of(&doc, dxf)
                    .iter()
                    .enumerate()
                    .map(|(i, h)| {
                        let a = arch_of(&doc, *h).unwrap();
                        serde_json::json!({ "i": i, "handle": h.value(), "strings": a.decode().strings, "refs": a.typed_handles().iter().map(|(v, k)| format!("{v}/{k}")).collect::<Vec<_>>() })
                    })
                    .collect()
            };
            out["structures"] = serde_json::json!(parts("AECC_STRUCTURE"));
            out["pipes"] = serde_json::json!(parts("AECC_PIPE"));
            out["connectors"] = serde_json::json!(parts("AECC_NETWORK_PART_CONNECTOR"));
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        Some("probe_pv") => {
            // W1-4 probe: per band label group (profile/vertical/horizontal
            // geometry), its typed-handle refs and strings, plus the view
            // handles — to wire the band kinds into the profile views.
            let oracle = &args[2];
            let doc = DwgReader::from_file(oracle).unwrap().read_with_stats().unwrap().document;
            let mut out = serde_json::json!({});
            let mut groups = Vec::new();
            for dxf in ["AECC_PROFILEDATABAND_LABELGROUP", "AECC_VERTICALGEOMETRYBAND_LABELGROUP", "AECC_HORIZONTALGEOMETRYBAND_LABELGROUP"] {
                for h in all_of(&doc, dxf) {
                    let a = arch_of(&doc, h).unwrap();
                    groups.push(serde_json::json!({ "dxf": dxf, "handle": h.value(), "refs": a.typed_handles().iter().map(|(v, k)| format!("{v}/{k}")).collect::<Vec<_>>(), "strings": a.decode().strings }));
                }
            }
            out["band_groups"] = serde_json::json!(groups);
            let mut views = Vec::new();
            for h in all_of(&doc, "AECC_PROFILE_VIEW") {
                let a = arch_of(&doc, h).unwrap();
                views.push(serde_json::json!({ "handle": h.value(), "refs": a.typed_handles().iter().map(|(v, k)| format!("{v}/{k}")).collect::<Vec<_>>() }));
            }
            out["views"] = serde_json::json!(views);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        _ => {
            eprintln!("usage: corpus_roundtrip analyze <oracle.dwg> <manifest.json> [mcp_census.json] | build <manifest.json> <out.dwg> | verify <built.dwg> <analysis.json> | probe3b <oracle.dwg>");
            std::process::exit(2);
        }
    }
}
