//! The pressure pipe label's delete writer — the application's
//! deletion of an EXISTING `AECC_PRESSURE_PIPE_LABEL` (the label's own
//! `Erase`).
//!
//! The captured application form (the userclicks5 lane's stages
//! P2_pnlabel_2 → P3_pnlabel_3 → P4_pnlabel_4, 2026-12-14): the
//! label's body disappears and NOTHING else changes — no dangling
//! reference (nothing names a pressure pipe label back: the pipe's
//! record and its collector style carry byte-identical) and the
//! surviving labels' bodies carry byte-identical — so no repair is
//! written and no derived record is removed.
//!
//! The label is qualified first (all-or-nothing): it must be a
//! pressure pipe label whose body decodes through the reader
//! ([`super::super::pressure_pipe_labels`]) by its fields and
//! re-encodes bit for bit.
//!
//! Refused, by name: a `label` that is not a civil record; a record of
//! another class; a body that is not one this crate reads (not the
//! 565-byte or the 592-byte form) or does not re-encode bit for bit.
//!
//! No create or update writer ships for this class: the created and
//! edited bodies embed the per-label discriminator and style-derived
//! cache and chunk regions whose derivation the captures do not name
//! (see [`super::super::pressure_pipe_labels`]).

use super::support::invalid;
use crate::entities::{EntityType, ExtendedEntityData};
use crate::error::DxfError;
use crate::types::Handle;
use crate::CadDocument;

/// The class's DXF name.
const DXF: &str = "AECC_PRESSURE_PIPE_LABEL";

/// Qualifies the label (all-or-nothing): present, a civil record of
/// the pressure pipe label's class, one whose body the reader reads
/// and re-encodes bit for bit.
fn qualify(doc: &CadDocument, label: Handle) -> Result<(), DxfError> {
    let Some(EntityType::Extended(x)) = doc.get_entity(label) else {
        return Err(invalid("the pressure pipe label was not found"));
    };
    let ExtendedEntityData::Arch(a) = &x.data else {
        return Err(invalid("the record is not a civil record"));
    };
    if a.dxf_name != DXF {
        return Err(invalid("the record is not a pressure pipe label"));
    }
    let data = a.raw_dwg_data.clone().unwrap_or_default();
    let Some(parsed) = super::super::pressure_pipe_labels::label(&data) else {
        return Err(invalid("the label's body is not one this crate reads (not the 565-byte or the 592-byte form)"));
    };
    if !super::super::pressure_pipe_labels::re_encodes(&data, &parsed) {
        return Err(invalid("the label's body does not re-encode bit for bit"));
    }
    Ok(())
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
        assert!(matches!(remove_pressure_pipe_label(&mut doc, Handle::new(0x202D077)), Err(_)), "a pipe is not a label");
        assert!(matches!(remove_pressure_pipe_label(&mut doc, Handle::new(0x1)), Err(_)), "a missing handle");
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
}
