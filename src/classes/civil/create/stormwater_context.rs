//! The stormwater adoption-context writers: the records the application
//! writes *around* each control entity (see the context map in
//! [`super::stormwater`]) and that a bare-entity record needs for live
//! adoption. Every function here is one independently emittable piece, so
//! an adoption bisection can compose subsets.
//!
//! # The constant payloads (create-form-constant precedent)
//!
//! The D015 verdict recorded against the #641 writers ("the component
//! payload after the version word is app-private unnamed bits — emitting =
//! raw passthrough, forbidden") is revised by the 2026-11-29 N-variant
//! harvest (artifacts `2026-11-29T03-0x_swvar` and `2026-11-29T14-5x_channel`,
//! dumper validated 41/41 bit-identical): the payloads of the identity,
//! connection, drainage-connector, outlet-details and basic-analysis
//! components are **bit-identical across every recorded instance** — the
//! two ponds and two underground storages of `variants2027.dwg`, the three
//! channels of `channels2.dwg` + `variants2027.dwg`, and the 2026 control
//! `DE_Regenwassersteuerung-2026-copy.dwg` — while the *names* (which live
//! in the identity component's text stream) and the footprints were varied
//! freely. A fixed constant payload is emittable as a named constant with
//! that citation (the create-form-constant precedent of #690/#708/#3766);
//! it is not per-record passthrough, and nothing read from a user drawing
//! is re-emitted. The drawing-level component-versions records are likewise
//! class constants (one payload per entity class, identical across
//! instances) and the schema-root records are schema-layout constants that
//! name the table fields.
//!
//! The per-instance payloads (depth-area-volume table, stage-storage table,
//! 2.5D mesh, volume geometry) are NOT here: their contents are computed by
//! the application from the footprint through the contour model the records
//! do not name (the 2026-11-30 R-A falsification battery), so no honest
//! typed input produces them. The bisection against the live application
//! decides whether the constant subset adopts.
//!
//! Provenance of the constants: `variants2027.dwg`, the user's 2027-native
//! capture (read-only), cross-checked instance-identical as above. The
//! identity component's third text is the object's *name* — typed input,
//! not a constant.

use super::support::{add_node_child, bits, invalid, put_object, put_plain_object, soft_pointer, Body, Ref};
use super::templates::{run, write_templates, Piece::{Children, Run}, Target, Template};
use crate::io::dwg::dwg_reference_type::DwgReferenceType::{HardPointer, SoftPointer};
use crate::entities::EntityType;
use crate::error::DxfError;
use crate::objects::{Dictionary, ObjectType};
use crate::types::Handle;
use crate::CadDocument;

// -- the recorded constant payloads (bit strings, codec bit order) -------

/// `IdentityComponent` payload: 113 bits, hash `A028001CEEB14C93` in all
/// five 2027 entities and the 2026 control.
const IDENTITY_PAYLOAD: &str = "010000001100001000111001000100001010000001000010010001100100000000101000\
00010000001000011001000100001010000001000";

/// `ConnectionComponent` payload, pond/storage form (79 bits, hash
/// `B7D1E0793B6F50C2` everywhere; a channel writes its own 45-bit form,
/// not mapped here).
const CONNECTION_PAYLOAD: &str = "010000001000101000001001000100001010000011110010010001100100000000101000\
0001000";

/// `AeccDbDrainageConnector` payload (81 bits, hash `DDEADE75750834F8` in
/// all four pond/storage entities of both vintages).
const CONNECTOR_PAYLOAD: &str = "010000001000101000000001000000000000000011110010100001000100000000000000\
011001100";

/// `AnalysisComponent_OutletDetails` payload (81 bits, hash
/// `CB973FD2C1CDE0A6`; the recorded default — the outlet is unconfigured).
const OUTLET_PAYLOAD: &str = "010000001000100100111001000100001010000110011000100100011001000000001010\
000001000";

/// `AnalysisComponent_BasicAnalysisParameters` payload, pond form (583
/// bits, hash `E447A58C96206353` in both ponds).
const BASIC_POND_PAYLOAD: &str = "010000110000011010011001000100001010000011011000011001111001000100001010\
000000100100011001001001000100001010000000100100011101101001000100001010\
000011011000011101111001000100001010000000110000000000011001101001000100\
001010000000101000011100001001000100001010000011010100000001000110001110\
010001000010100000001010000111000110010001000010100000001000000000000000\
000000000000000000000000000000000000010110010100000000100100011001000000\
001010000001000001101000100100010000101000000010100001100101100100010000\
101000000010000011001100110011001100110011001100110011001100111101001100\
1111110";

/// `AnalysisComponent_BasicAnalysisParameters` payload, underground-storage
/// form (519 bits, hash `428E7ED8DC6027D3` in both storages).
const BASIC_STORAGE_PAYLOAD: &str = "010000110000011010011001000100001010000011011000011001111001000100001010\
000000100100011001001001000100001010000000100100011101101001000100001010\
000011011000011101111001000100001010000000110000000000011001101001000100\
001010000000101000011100001001000100001010000011010100000001000110001110\
010001000010100000001010000111000110010001000010100000001000000000000000\
000000000000000000000000000000000000010110010100000000100100011001000000\
001010000001000001101000100100010000101000000010100001100101100100010000\
101000000010100";

/// `AECC_ENTITY_COMPONENT_VERSIONS` class body after its `BS 0x0050` head,
/// pond class (1967 bits, hash `5C653ACF92B2B65A`).
const VERSIONS_POND_PAYLOAD: &str = "100101010000010101000000000000000101111100000010001000000100000000111000\
000000000000000000100000000000100000000000000000001100101000010100000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000001010\
10000001011111000000100";

/// `AECC_ENTITY_COMPONENT_VERSIONS` class body after its `BS 0x0050` head,
/// underground-storage and channel classes (1607 bits, hash
/// `62B31652A0219A13` in both).
const VERSIONS_STORAGE_PAYLOAD: &str = "100101010000010101000000000000000101111100000010001000000100000000111000\
000000000000000000100000000000100000000000000000001100101000010000000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000000000\
010000000000000000000011001010000010000000000110000000000000000000001000\
000000100000000000000000000000100000000010100000000000000000000010000000\
001100000000000000000000001000000000010000000000000000000011001010000010\
000000000110000000000000000000001000000000100000000000000000000000100000\
000010100000000000000000000010000000001100000000000000000000001000001010\
10000001011111000000100";

/// `AeccMeshDataSchema_1_0_0` schema-layout body after the version word
/// (99 bits, hash `8D65E1065423C60C`).
const SCHEMA_MESH_PAYLOAD: &str = "010000000110100100000001001000000100100000010010000000101000011010100000\
010010000010101000000011010";

/// `AeccStageStorageDesignRecordSchema_1_0_0` schema-layout body (135
/// bits, hash `EBD594E6F35077B7`).
const SCHEMA_RECORD_PAYLOAD: &str = "010000000110100100000001001000001010100000001010000100001000000010100001\
000010000000101000010000100000001010000100001000000010100001010";

/// `AeccTriangleIndicesSchema_1_0_0` schema-layout body (95 bits, hash
/// `EB7BA4609F00A0DC`).
const SCHEMA_TRI_PAYLOAD: &str = "010000000110100100000001001000000110100000001010000011101000000010100000\
11101000000010100000111";

/// `StageStorageDesignTableSchema_1_1_0` schema-layout body (169 bits,
/// hash `597A4DF01B0BC7EE`; the 2027 form — the 2026 control writes the
/// `_1_0_0` layout without the void-ratio fields).
const SCHEMA_TABLE_PAYLOAD: &str = "010000000110100100000001001000001100100000001010000100101000000010100001\
000010000000101000010000100000001010000101001000000100100000101010000000\
1101001000000010100001010";

// -- the recorded text streams --------------------------------------------

/// The pond class's versions-record texts: the prefix, two empties, the
/// application version, then family + three versions per component
/// (recorded order; the sixth slot is literally named "Entity").
const VERSIONS_POND_STRINGS: &[&str] = &[
    "AeccImpEntityComponentVersions",
    "",
    "",
    "2027.2.0",
    "AnalysisComponent_BasicAnalysisParameters", "1.0.0", "1.0.0", "1.0.0",
    "AnalysisComponent_DepthAreaVolumeTable", "1.1.0", "1.1.0", "1.0.0",
    "AnalysisComponent_OutletDetails", "1.0.0", "1.0.0", "1.0.0",
    "ConnectionComponent", "1.0.0", "1.0.0", "1.0.0",
    "Entity", "1.0.0", "1.0.0", "1.0.0",
    "IdentityComponent", "1.0.0", "1.0.0", "1.0.0",
    "MeshComponent_2_5D", "1.0.0", "1.0.0", "1.0.0",
    "SingleContour_Top", "1.0.0", "1.0.0", "1.0.0",
    "StageStorageDesignTable", "1.1.0", "1.1.0", "1.0.0",
    "VolumeGeometryComponent", "1.0.0", "1.0.0", "1.0.0",
];

/// The underground-storage class's versions-record texts (same shape).
const VERSIONS_STORAGE_STRINGS: &[&str] = &[
    "AeccImpEntityComponentVersions",
    "",
    "",
    "2027.2.0",
    "AnalysisComponent_BasicAnalysisParameters", "1.0.0", "1.0.0", "1.0.0",
    "AnalysisComponent_DepthAreaVolumeTable", "1.1.0", "1.1.0", "1.0.0",
    "AnalysisComponent_OutletDetails", "1.0.0", "1.0.0", "1.0.0",
    "ConnectionComponent", "1.0.0", "1.0.0", "1.0.0",
    "Entity", "1.0.0", "1.0.0", "1.0.0",
    "IdentityComponent", "1.0.0", "1.0.0", "1.0.0",
    "StageStorageDesignTable", "1.1.0", "1.1.0", "1.0.0",
    "VolumeGeometryComponent", "1.0.0", "1.0.0", "1.0.0",
];

/// The channel class's versions-record texts (same shape).
const VERSIONS_CHANNEL_STRINGS: &[&str] = &[
    "AeccImpEntityComponentVersions",
    "",
    "",
    "2027.2.0",
    "AnalysisComponent_FromBaseline", "1.1.0", "1.1.0", "1.0.0",
    "AnalysisComponent_HydraulicParameters", "1.0.0", "1.0.0", "1.0.0",
    "ConnectionComponent", "1.0.0", "1.0.0", "1.0.0",
    "DesignComponent_Baseline", "1.2.0", "1.2.0", "1.0.0",
    "DesignComponent_CrossSection", "1.1.0", "1.1.0", "1.0.0",
    "Entity", "1.0.0", "1.0.0", "1.0.0",
    "GeometryComponent_LongitudeLines", "1.0.0", "1.0.0", "1.0.0",
    "IdentityComponent", "1.0.0", "1.0.0", "1.0.0",
];

// -- the staged writers ----------------------------------------------------

/// Attaches the entity's extension dictionary — the root record of the
/// adoption context: an `AcDbDictionary` owned by the entity (hard-owner
/// flag set, duplicate-clone flag 1, recorded values) with no entries yet.
/// Call it immediately after creating the entity so the dictionary takes
/// the handle after the entity's own (the recorded placement). Returns the
/// dictionary's handle. Fails when the entity already carries one.
pub fn attach_extension_dictionary(doc: &mut CadDocument, entity: Handle) -> Result<Handle, DxfError> {
    if let Some(EntityType::Extended(x)) = doc.get_entity(entity) {
        if x.common.xdictionary_handle.is_some() {
            return Err(invalid("entity already has an extension dictionary"));
        }
    } else {
        return Err(invalid("no entity to attach a dictionary to"));
    }
    let xdict = doc.allocate_handle();
    let mut d = Dictionary::new();
    d.handle = xdict;
    d.owner = entity;
    d.hard_owner = true;
    d.duplicate_cloning = 1;
    doc.objects.insert(xdict, ObjectType::Dictionary(d));
    match doc.get_entity_mut(entity) {
        Some(EntityType::Extended(x)) => x.common.xdictionary_handle = Some(xdict),
        _ => return Err(invalid("entity missing")),
    }
    Ok(xdict)
}

/// Adds the `IdentityComponent` record — the adoption context's name
/// carrier: the recorded constant payload, the version text `1.0.0`, and
/// the object's `name` as the third text. The record is filed under the
/// family's key in the entity's extension dictionary (which must exist;
/// see [`attach_extension_dictionary`]).
pub fn add_identity_component(doc: &mut CadDocument, entity: Handle, name: &str) -> Result<Handle, DxfError> {
    let xdict = extension_dictionary(doc, entity)?;
    let handle = doc.allocate_handle();
    put_object(doc, "AECC_COMPONENT", handle, xdict, vec![], |w| {
        bits(w, IDENTITY_PAYLOAD);
    }, Body {
        refs: vec![],
        strings: vec![String::new(), "1.0.0".into(), name.to_string()],
    })?;
    add_dictionary_entry(doc, xdict, "IdentityComponent", handle)?;
    Ok(handle)
}

/// Adds the `AnalysisComponent_BasicAnalysisParameters` record (the
/// recorded pond form, or the storage form when the entity is an
/// `AECC_UNDERGROUNDSTORAGE`; a channel's hydraulic parameters are a
/// different constant, not carried here).
pub fn add_basic_analysis_parameters(doc: &mut CadDocument, entity: Handle) -> Result<Handle, DxfError> {
    let dxf = entity_dxf(doc, entity)?;
    let payload = match dxf.as_str() {
        "AECC_POND" => BASIC_POND_PAYLOAD,
        "AECC_UNDERGROUNDSTORAGE" => BASIC_STORAGE_PAYLOAD,
        _ => return Err(invalid("basic analysis parameters are recorded for ponds and storages")),
    };
    let xdict = extension_dictionary(doc, entity)?;
    let handle = doc.allocate_handle();
    put_object(doc, "AECC_COMPONENT", handle, xdict, vec![], |w| {
        bits(w, payload);
    }, Body { refs: vec![], strings: vec!["1.0.0".into()] })?;
    add_dictionary_entry(doc, xdict, "AnalysisComponent_BasicAnalysisParameters", handle)?;
    Ok(handle)
}

/// Adds the `AnalysisComponent_OutletDetails` record (the recorded default:
/// the outlet is unconfigured; a configured outlet's payload is not
/// recorded and not carried here).
pub fn add_outlet_details(doc: &mut CadDocument, entity: Handle) -> Result<Handle, DxfError> {
    let xdict = extension_dictionary(doc, entity)?;
    let handle = doc.allocate_handle();
    put_object(doc, "AECC_COMPONENT", handle, xdict, vec![], |w| {
        bits(w, OUTLET_PAYLOAD);
    }, Body { refs: vec![], strings: vec!["1.0.0".into()] })?;
    add_dictionary_entry(doc, xdict, "AnalysisComponent_OutletDetails", handle)?;
    Ok(handle)
}

/// Adds the `ConnectionComponent` record; `connector`, when the drainage
/// connector is written too, is the soft pointer the record carries at it
/// (recorded kind 4).
pub fn add_connection_component(doc: &mut CadDocument, entity: Handle, connector: Option<Handle>) -> Result<Handle, DxfError> {
    let xdict = extension_dictionary(doc, entity)?;
    let handle = doc.allocate_handle();
    put_object(doc, "AECC_COMPONENT", handle, xdict, vec![], |w| {
        bits(w, CONNECTION_PAYLOAD);
    }, Body {
        refs: connector.into_iter().map(|h| soft_pointer(h.value())).collect(),
        strings: vec!["1.0.0".into()],
    })?;
    add_dictionary_entry(doc, xdict, "ConnectionComponent", handle)?;
    Ok(handle)
}

/// Adds the `AeccDbDrainageConnector` record — the recorded constant
/// payload with its soft pointer back at the entity — and files it in the
/// dictionary under the recorded key (which sorts first, as the
/// application writes it).
pub fn add_drainage_connector(doc: &mut CadDocument, entity: Handle) -> Result<Handle, DxfError> {
    let xdict = extension_dictionary(doc, entity)?;
    let handle = doc.allocate_handle();
    put_object(doc, "AECC_DRAINAGE_CONNECTOR", handle, xdict, vec![], |w| {
        bits(w, CONNECTOR_PAYLOAD);
    }, Body {
        refs: vec![soft_pointer(entity.value())],
        strings: vec![],
    })?;
    add_dictionary_entry(doc, xdict, "AeccDbDrainageConnector", handle)?;
    Ok(handle)
}

/// Rewrites the entity's existing `ConnectionComponent` record to point at
/// (or stop pointing at) `connector` — the recorded soft pointer (kind 4)
/// the application writes at the drainage connector. Nothing else in the
/// record changes.
pub fn set_connection_connector(doc: &mut CadDocument, entity: Handle, connector: Option<Handle>) -> Result<(), DxfError> {
    let xdict = extension_dictionary(doc, entity)?;
    let connection = match doc.objects.get(&xdict) {
        Some(ObjectType::Dictionary(d)) => d.get("ConnectionComponent"),
        _ => None,
    }
    .ok_or_else(|| invalid("entity has no ConnectionComponent record"))?;
    super::support::rewrite_object(doc, connection, |w| {
        bits(w, CONNECTION_PAYLOAD);
    }, Body {
        refs: connector.into_iter().map(|h| soft_pointer(h.value())).collect(),
        strings: vec!["1.0.0".into()],
    })
}

/// Writes the drawing-level component-versions table (the named-objects
/// entry `AECC_ENTITY_COMPONENT_VERSIONS` -> a dictionary with one
/// `AECC_ENTITY_COMPONENT_VERSIONS` record per given entity class, each
/// the recorded class-constant payload and text stream). Class names are
/// the application's (`AeccDbPond`, ...). Calling it twice refreshes the
/// entry, it does not duplicate the records.
pub fn attach_component_versions(doc: &mut CadDocument, classes: &[&str]) -> Result<Handle, DxfError> {
    const ENTRY: &str = "AECC_ENTITY_COMPONENT_VERSIONS";
    let nod = doc.header.named_objects_dict_handle;
    let table = match doc.named_objects_dictionary().and_then(|d| d.get(ENTRY)) {
        Some(h) => h,
        None => {
            let h = doc.allocate_handle();
            let mut d = Dictionary::new();
            d.handle = h;
            d.owner = nod;
            doc.objects.insert(h, ObjectType::Dictionary(d));
            match doc.objects.get_mut(&nod) {
                Some(ObjectType::Dictionary(n)) => n.add_entry(ENTRY, h),
                _ => return Err(invalid("drawing has no named objects dictionary")),
            }
            h
        }
    };
    for class in classes {
        let (payload, strings) = match *class {
            "AeccDbPond" => (VERSIONS_POND_PAYLOAD, VERSIONS_POND_STRINGS),
            "AeccDbUndergroundStorage" => (VERSIONS_STORAGE_PAYLOAD, VERSIONS_STORAGE_STRINGS),
            "AeccDbChannel" => (VERSIONS_STORAGE_PAYLOAD, VERSIONS_CHANNEL_STRINGS),
            _ => return Err(invalid("no recorded component versions for this class")),
        };
        // Replace an existing record of the class (the table's entry is
        // keyed by class), else file a new one.
        let existing = match doc.objects.get(&table) {
            Some(ObjectType::Dictionary(d)) => d.get(class),
            _ => None,
        };
        let handle = match existing {
            Some(h) => h,
            None => {
                let h = doc.allocate_handle();
                match doc.objects.get_mut(&table) {
                    Some(ObjectType::Dictionary(d)) => d.add_entry(*class, h),
                    _ => return Err(invalid("versions table missing")),
                }
                h
            }
        };
        put_plain_object(doc, "AECC_ENTITY_COMPONENT_VERSIONS", handle, table, vec![], |w| {
            w.write_bit_short(80);
            bits(w, payload);
        }, Body {
            refs: vec![],
            strings: strings.iter().map(|s| s.to_string()).collect(),
        })?;
    }
    Ok(table)
}

/// Writes the drawing-level schema root (the named-objects entry
/// `AECC_SCHEMA_ROOT` -> a dictionary of the four recorded schema-layout
/// records that name the stage-storage/mesh table fields). The recorded
/// 2027-form names are used (the 2026 form's table schema is `_1_0_0`).
pub fn attach_schema_root(doc: &mut CadDocument) -> Result<Handle, DxfError> {
    const ENTRY: &str = "AECC_SCHEMA_ROOT";
    let nod = doc.header.named_objects_dict_handle;
    let root = match doc.named_objects_dictionary().and_then(|d| d.get(ENTRY)) {
        Some(h) => h,
        None => {
            let h = doc.allocate_handle();
            let mut d = Dictionary::new();
            d.handle = h;
            d.owner = nod;
            doc.objects.insert(h, ObjectType::Dictionary(d));
            match doc.objects.get_mut(&nod) {
                Some(ObjectType::Dictionary(n)) => n.add_entry(ENTRY, h),
                _ => return Err(invalid("drawing has no named objects dictionary")),
            }
            h
        }
    };
    for (name, payload, strings) in [
        (
            "AeccMeshDataSchema_1_0_0",
            SCHEMA_MESH_PAYLOAD,
            &["AeccSchemaDataLayout", "_points", "AeccTriangleIndicesSchema", "_triangles"][..],
        ),
        (
            "AeccStageStorageDesignRecordSchema_1_0_0",
            SCHEMA_RECORD_PAYLOAD,
            &["AeccSchemaDataLayout", "depth", "footprintArea", "voidRatio", "volume", "source"][..],
        ),
        (
            "AeccTriangleIndicesSchema_1_0_0",
            SCHEMA_TRI_PAYLOAD,
            &["AeccSchemaDataLayout", "_p0", "_p1", "_p2"][..],
        ),
        (
            "StageStorageDesignTableSchema_1_1_0",
            SCHEMA_TABLE_PAYLOAD,
            &[
                "AeccSchemaDataLayout",
                "useOverallVoidRatio",
                "overallVoidRatio",
                "interval",
                "source",
                "AeccStageStorageDesignRecordSchema",
                "records",
                "calculationMethod",
            ][..],
        ),
    ] {
        let existing = match doc.objects.get(&root) {
            Some(ObjectType::Dictionary(d)) => d.get(name),
            _ => None,
        };
        let handle = match existing {
            Some(h) => h,
            None => {
                let h = doc.allocate_handle();
                match doc.objects.get_mut(&root) {
                    Some(ObjectType::Dictionary(d)) => d.add_entry(name, h),
                    _ => return Err(invalid("schema root missing")),
                }
                h
            }
        };
        put_object(doc, "AECC_SCHEMA_BASED_OBJECT", handle, root, vec![], |w| {
            bits(w, payload);
        }, Body {
            refs: vec![],
            strings: strings.iter().map(|s| s.to_string()).collect(),
        })?;
    }
    Ok(root)
}

// -- the pond style family (the staged re-open of the adoption wall) ------

/// Style tree key of the pond style collection (recorded: the application
/// stores the collection under this key in its styles node; the sibling
/// storage and channel collections sit at 0xBEA0 and 0xFE80).
const POND_STYLE_KEY: i32 = 0xBE80;

/// Provenance of the pond-style templates: the C3D Sample drawing
/// `DE_Regenwassersteuerung_2027.dwg` (the "variants2027" capture), pond
/// style handles 0x70A8 (the collection root, styles-node child 0xBE80)
/// and 0x70A9 (the style a pond hard-points at), display representations
/// 0x72BB/0x72BD. Cited per D013: a sample drawing, not the reference
/// corpus — language/region-specific; used because it is the only drawing
/// the pond-style family is known from at this version. The records are
/// handle-templated: the payloads below are the captured main-data bits
/// (constant across the 2027 captures — the app-saved `v6_saved.dwg`
/// carries length-identical records), the references are rewritten to the
/// drawing being written, the text stream is carried as captured. The two
/// style bodies differ from each other only in a ~34-bit date-like field
/// region; both are carried as captured (the recorded save-state, like
/// every constant above — not per-record passthrough).
///
/// The pond style collection root's fields: the key `BL 0xBE80`, the
/// child list (`Children`), then the class body.
#[rustfmt::skip]
const POND_STYLE_PARENT_HEAD: &str = "005f40000";
/// The pond style's fields: the key `BL 0x1E`, then the child list.
#[rustfmt::skip]
const POND_STYLE_CHILD_HEAD: &str = "478";
/// The shared class body after the child list (1391 bits, identical in
/// both records except the date-like region at its start — both carried
/// as captured, see the provenance note).
#[rustfmt::skip]
const POND_STYLE_PARENT_BODY: &str = "a820102000080808000203e20002c0022075634cdb8020f08000b000881d58d336e00a40\
503950542543000000180007fffa80c00000000c80aa0a84a8600000030000ffff501800\
00000190254150950c00000060001fffea030000000032092a0a84a8600000030000ffff\
50180000000190154150950c00000060001fffea03000000003204a82a12a18000000c00\
03fffd40600000000640d50542543000000180007fffa80c00000000d554";
#[rustfmt::skip]
const POND_STYLE_CHILD_BODY: &str = "a820102000080808000203e20002d40782b3c3ad5b8020f08000b000881d58d336e00a40\
503950542543000000180007fffa80c00000000c80aa0a84a8600000030000ffff501800\
00000190254150950c00000060001fffea030000000032092a0a84a8600000030000ffff\
50180000000190154150950c00000060001fffea03000000003204a82a12a18000000c00\
03fffd40600000000640d50542543000000180007fffa80c00000000d554";

/// The display representation's class body (82 bits; both captured
/// records are bit-identical).
#[rustfmt::skip]
const DISP_REP_POND_BODY: &str = "d3454150001505422f810";

/// The styles' text stream as captured (17 texts: two attribution strings
/// then empties — the application writes no style name).
const POND_STYLE_STRINGS: &[&str] = &[
    "", "Autodesk, Inc.", "Autodesk, Inc.", "", "", "", "", "", "", "", "", "", "", "", "", "", "",
];

/// The pond style templates: the collection root (child key `0x1E`, the
/// default-style id) and the style it owns. References after the child
/// ownerships, in stream order: the parent soft-points at its style and
/// hard-points each of its seven display components at layer 0 and the
/// ByBlock linetype; the style hard-points each component at a display
/// component record the reference drawing carries outside the mapped
/// object set (an `AEC_LAYERKEY_STYLE` sibling, unmapped by the codec) —
/// written null here, the form the records themselves use for absent
/// records — and at the ByLayer linetype.
#[rustfmt::skip]
const POND_STYLE_TEMPLATES: &[Template] = &[
    Template {
        dxf: "AECC_POND_STYLE",
        owner: Target::Null,
        children: &[(0x1e, 1)],
        fields: &[Run(34, POND_STYLE_PARENT_HEAD), Children, Run(1391, POND_STYLE_PARENT_BODY)],
        refs: &[
            (SoftPointer, Target::Record(1)),
            (HardPointer, Target::Layer0), (HardPointer, Target::ByBlock), (HardPointer, Target::Null),
            (HardPointer, Target::Layer0), (HardPointer, Target::ByBlock), (HardPointer, Target::Null),
            (HardPointer, Target::Layer0), (HardPointer, Target::ByBlock), (HardPointer, Target::Null),
            (HardPointer, Target::Layer0), (HardPointer, Target::ByBlock), (HardPointer, Target::Null),
            (HardPointer, Target::Layer0), (HardPointer, Target::ByBlock), (HardPointer, Target::Null),
            (HardPointer, Target::Layer0), (HardPointer, Target::ByBlock), (HardPointer, Target::Null),
            (HardPointer, Target::Layer0), (HardPointer, Target::ByBlock), (HardPointer, Target::Null),
        ],
        strings: POND_STYLE_STRINGS,
    },
    Template {
        dxf: "AECC_POND_STYLE",
        owner: Target::Record(0),
        children: &[],
        fields: &[Run(10, POND_STYLE_CHILD_HEAD), Children, Run(1391, POND_STYLE_CHILD_BODY)],
        refs: &[
            (SoftPointer, Target::Null),
            (HardPointer, Target::Null), (HardPointer, Target::ByLayer), (HardPointer, Target::Null),
            (HardPointer, Target::Null), (HardPointer, Target::ByLayer), (HardPointer, Target::Null),
            (HardPointer, Target::Null), (HardPointer, Target::ByLayer), (HardPointer, Target::Null),
            (HardPointer, Target::Null), (HardPointer, Target::ByLayer), (HardPointer, Target::Null),
            (HardPointer, Target::Null), (HardPointer, Target::ByLayer), (HardPointer, Target::Null),
            (HardPointer, Target::Null), (HardPointer, Target::ByLayer), (HardPointer, Target::Null),
            (HardPointer, Target::Null), (HardPointer, Target::ByLayer), (HardPointer, Target::Null),
        ],
        strings: POND_STYLE_STRINGS,
    },
];

/// The entity's pond style hard pointer, `None` without one.
fn pond_style_of(doc: &CadDocument, entity: Handle) -> Option<Handle> {
    match doc.get_entity(entity) {
        Some(EntityType::Extended(x)) => match &x.data {
            crate::entities::ExtendedEntityData::Arch(a) => {
                let sw = a.stormwater()?;
                (sw.style != 0).then(|| Handle::new(sw.style))
            }
            _ => None,
        },
        _ => None,
    }
}

/// **S1** — the pond style set and the pointer: the two captured
/// `AECC_POND_STYLE` records (collection root + the style it owns), hung
/// under the minimal NOD-anchored chain (the civil root tree node, the
/// collection listed at its recorded key 0xBE80), and the pond's style
/// hard pointer set at the owned style. Returns the style's handle.
///
/// This is the first bisection stage of the pond-style re-open: the
/// records and the pointer only, no tree chain, no display family.
pub fn attach_pond_style(doc: &mut CadDocument, entity: Handle) -> Result<Handle, DxfError> {
    if pond_style_of(doc, entity).is_some() {
        return Err(invalid("entity already points at a pond style"));
    }
    let root = super::support::ensure_civil(doc)?;
    let handles = write_templates(doc, root, POND_STYLE_TEMPLATES)?;
    add_node_child(doc, root, POND_STYLE_KEY, handles[0], "")?;
    super::stormwater::set_pond_style(doc, entity, Some(handles[1]))?;
    Ok(handles[1])
}

/// **S2** — S1 plus the captured tree-node chain: the styles node (an
/// `AECC_TREE_NODE` at the root's styles key 31, the recorded key of the
/// application's node) between the root and the pond collection, the
/// collection its only child. The records, the pointer and the keys are
/// the captured ones; the node's other 76 children (the sibling style
/// collections the reference drawing carries) are deliberately not
/// emitted — dangling soft ownerships would corrupt the audit.
pub fn attach_pond_style_chain(doc: &mut CadDocument, entity: Handle) -> Result<Handle, DxfError> {
    if pond_style_of(doc, entity).is_some() {
        return Err(invalid("entity already points at a pond style"));
    }
    let root = super::support::ensure_civil(doc)?;
    let styles = doc.allocate_handle();
    super::support::put_object(doc, "AECC_TREE_NODE", styles, root, vec![], |w| {
        w.write_bit_long(super::tree::KEY_STYLES);
        w.write_bit_long(0);
        w.write_bit_long(0);
        bits(w, "010");
    }, Body { refs: vec![], strings: vec![String::new()] })?;
    super::support::set_root_entry(doc, super::tree::KEY_STYLES, styles)?;
    let handles = write_templates(doc, styles, POND_STYLE_TEMPLATES)?;
    add_node_child(doc, styles, POND_STYLE_KEY, handles[0], "")?;
    super::stormwater::set_pond_style(doc, entity, Some(handles[1]))?;
    Ok(handles[1])
}

/// **S3** — S2 plus the display-representation family: the NOD's
/// `AEC_DISP_REPS` dictionary with the two captured `AECC_DISP_REP_POND`
/// records (bit-identical in the capture), listed under the role names
/// the application's own bootstrap writes (`AeccDbDispRepPond`,
/// `AeccDbDispRepUndergroundStorage` — the storage class's representation
/// is a pond display representation).
pub fn attach_pond_style_families(doc: &mut CadDocument, entity: Handle) -> Result<Handle, DxfError> {
    let style = attach_pond_style_chain(doc, entity)?;
    const ENTRY: &str = "AEC_DISP_REPS";
    let nod = doc.header.named_objects_dict_handle;
    let dict = match doc.named_objects_dictionary().and_then(|d| d.get(ENTRY)) {
        Some(h) => h,
        None => {
            let h = doc.allocate_handle();
            let mut d = Dictionary::new();
            d.handle = h;
            d.owner = nod;
            d.duplicate_cloning = 1;
            doc.objects.insert(h, ObjectType::Dictionary(d));
            match doc.objects.get_mut(&nod) {
                Some(ObjectType::Dictionary(n)) => n.add_entry(ENTRY, h),
                _ => return Err(invalid("drawing has no named objects dictionary")),
            }
            h
        }
    };
    for name in ["AeccDbDispRepPond", "AeccDbDispRepUndergroundStorage"] {
        let existing = match doc.objects.get(&dict) {
            Some(ObjectType::Dictionary(d)) => d.get(name),
            _ => None,
        };
        if existing.is_some() {
            continue;
        }
        let handle = doc.allocate_handle();
        super::support::put_object(doc, "AECC_DISP_REP_POND", handle, dict, vec![], |w| {
            run(w, 82, DISP_REP_POND_BODY);
        }, Body {
            refs: vec![Ref(HardPointer, 0)],
            strings: vec![String::new(), String::new(), String::new()],
        })?;
        match doc.objects.get_mut(&dict) {
            Some(ObjectType::Dictionary(d)) => d.add_entry(name, handle),
            _ => return Err(invalid("display-representation dictionary missing")),
        };
    }
    Ok(style)
}

/// The entity's extension dictionary, `Err` without one.
fn extension_dictionary(doc: &CadDocument, entity: Handle) -> Result<Handle, DxfError> {    let xdict = match doc.get_entity(entity) {
        Some(EntityType::Extended(x)) => x.common.xdictionary_handle,
        _ => None,
    };
    xdict.ok_or_else(|| invalid("entity has no extension dictionary (attach_extension_dictionary first)"))
}

/// The entity's DXF name.
fn entity_dxf(doc: &CadDocument, entity: Handle) -> Result<String, DxfError> {
    match doc.get_entity(entity) {
        Some(EntityType::Extended(x)) => match &x.data {
            crate::entities::ExtendedEntityData::Arch(a) => Ok(a.dxf_name.clone()),
            _ => Err(invalid("not an arch entity")),
        },
        _ => Err(invalid("entity missing")),
    }
}

/// Files `handle` under `key` in the dictionary, keeping the entries in
/// the application's key-sorted order (the recorded dictionaries list
/// `AeccDbDrainageConnector` first, then the component families
/// alphabetically).
fn add_dictionary_entry(doc: &mut CadDocument, xdict: Handle, key: &str, handle: Handle) -> Result<(), DxfError> {
    match doc.objects.get_mut(&xdict) {
        Some(ObjectType::Dictionary(d)) => {
            if let Some(slot) = d.entries.iter_mut().find(|(k, _)| k == key) {
                slot.1 = handle;
            } else {
                d.entries.push((key.to_string(), handle));
                d.entries.sort_by(|a, b| a.0.cmp(&b.0));
            }
            Ok(())
        }
        _ => Err(invalid("extension dictionary missing")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classes::civil::create::support::{register, VERSION};
    use crate::classes::civil::{
        stormwater_component_versions, stormwater_model_context, stormwater_schema_root,
    };
    use crate::entities::ExtendedEntityData;
    use crate::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
    use crate::io::dwg::{DwgReader, DwgWriter};
    use crate::types::{DxfVersion, Vector3};

    fn drawing() -> CadDocument {
        let mut doc = CadDocument::new();
        doc.version = DxfVersion::AC1032;
        doc
    }

    fn outline(z: f64) -> Vec<Vector3> {
        vec![
            Vector3::new(495_600.0, 574_734.0, z),
            Vector3::new(495_640.0, 574_734.0, z),
            Vector3::new(495_640.0, 574_774.0, z),
            Vector3::new(495_600.0, 574_774.0, z),
        ]
    }

    fn arch_object(doc: &CadDocument, handle: Handle) -> crate::classes::arch::ArchObject {
        match doc.objects.get(&handle) {
            Some(ObjectType::Arch(a)) => a.clone(),
            _ => panic!("no arch object at {:#x}", handle.value()),
        }
    }

    /// The class-body main-data bits of a written record, after its version
    /// word, in stream order — the region the recorded payload constants
    /// were captured from.
    fn payload_bits(doc: &CadDocument, handle: Handle) -> Vec<bool> {
        let object = arch_object(doc, handle);
        let raw = object.raw_dwg_data.clone().expect("record has no DWG body");
        let version = object.raw_dwg_version.unwrap_or(DxfVersion::AC1032);
        let objects = DwgObjectReader::new(Vec::new(), version, Default::default()).unwrap();
        let (type_code, mut reader) = objects.read_raw_record(&raw, object.raw_dwg_handle_bits).unwrap();
        reader.set_ref_handle(object.handle.value());
        objects.read_common_non_entity_data(&mut reader, type_code);
        reader.check_error().unwrap();
        assert_eq!(
            reader.read_bit_short(),
            VERSION,
            "record does not open with the civil version word"
        );
        let n = reader.main_remaining_bits();
        (0..n).map(|_| reader.read_bit()).collect()
    }

    fn assert_bits(bits: &[bool], constant: &str, what: &str) {
        let want: Vec<bool> = constant.chars().map(|c| c == '1').collect();
        assert_eq!(bits.len(), want.len(), "{what}: payload length");
        assert_eq!(bits, want.as_slice(), "{what}: payload bits");
    }

    fn write_read(doc: &CadDocument, tag: &str) -> CadDocument {
        let path = std::env::temp_dir().join(format!("sw_ctx_{tag}_{}.dwg", std::process::id()));
        DwgWriter::write_to_file(&path, doc).unwrap();
        let back = DwgReader::from_file(&path).unwrap().read().unwrap();
        let _ = std::fs::remove_file(&path);
        back
    }

    #[test]
    fn stages_compose_and_the_constants_survive_the_file() {
        let mut doc = drawing();
        let origin = Vector3::new(495_600.609_566_662_8, 574_734.747_287_734_6, 476.7);
        let pond = super::super::stormwater::add_pond(&mut doc, origin, &outline(476.7), None, None).unwrap();

        // V1: the bare dictionary.
        let xdict = attach_extension_dictionary(&mut doc, pond).unwrap();
        assert_eq!(xdict.value(), pond.value() + 1, "recorded handle placement");

        // V2..V3: the constant component records; V6: the connector.
        let identity = add_identity_component(&mut doc, pond, "CODEC-POND-1").unwrap();
        let basics = add_basic_analysis_parameters(&mut doc, pond).unwrap();
        let outlet = add_outlet_details(&mut doc, pond).unwrap();
        let connector = add_drainage_connector(&mut doc, pond).unwrap();
        let connection = add_connection_component(&mut doc, pond, Some(connector)).unwrap();

        // V4 + V5: the drawing-level tables.
        let versions = attach_component_versions(&mut doc, &["AeccDbPond"]).unwrap();
        let schemas = attach_schema_root(&mut doc).unwrap();

        // In-memory bit-exactness: the payload region of every written
        // record equals its recorded constant.
        assert_bits(&payload_bits(&doc, identity), IDENTITY_PAYLOAD, "identity");
        assert_bits(&payload_bits(&doc, basics), BASIC_POND_PAYLOAD, "basics");
        assert_bits(&payload_bits(&doc, outlet), OUTLET_PAYLOAD, "outlet");
        assert_bits(&payload_bits(&doc, connection), CONNECTION_PAYLOAD, "connection");
        assert_bits(&payload_bits(&doc, connector), CONNECTOR_PAYLOAD, "connector");
        let versions_record = match doc.objects.get(&versions) {
            Some(ObjectType::Dictionary(d)) => d.entries[0].1,
            _ => panic!("versions table missing"),
        };
        {
            let object = arch_object(&doc, versions_record);
            let raw = object.raw_dwg_data.clone().unwrap();
            let objects =
                DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, Default::default()).unwrap();
            let (type_code, mut reader) =
                objects.read_raw_record(&raw, object.raw_dwg_handle_bits).unwrap();
            reader.set_ref_handle(object.handle.value());
            objects.read_common_non_entity_data(&mut reader, type_code);
            reader.check_error().unwrap();
            assert_eq!(reader.read_bit_short(), 80, "versions head word");
            let n = reader.main_remaining_bits();
            let bits: Vec<bool> = (0..n).map(|_| reader.read_bit()).collect();
            assert_bits(&bits, VERSIONS_POND_PAYLOAD, "versions");
        }
        for (name, constant) in [
            ("AeccMeshDataSchema_1_0_0", SCHEMA_MESH_PAYLOAD),
            ("AeccStageStorageDesignRecordSchema_1_0_0", SCHEMA_RECORD_PAYLOAD),
            ("AeccTriangleIndicesSchema_1_0_0", SCHEMA_TRI_PAYLOAD),
            ("StageStorageDesignTableSchema_1_1_0", SCHEMA_TABLE_PAYLOAD),
        ] {
            let handle = dict_handle_of(&doc, schemas, name).expect("schema record missing");
            assert_bits(&payload_bits(&doc, handle), constant, "schema");
        }

        // The reference kinds: connection -> connector, connector -> entity.
        assert_eq!(
            arch_object(&doc, connection).typed_handles(),
            vec![(connector.value(), 4)]
        );
        assert_eq!(
            arch_object(&doc, connector).typed_handles(),
            vec![(pond.value(), 4)]
        );

        // The dictionary lists the recorded keys in the recorded order.
        let keys: Vec<String> = match doc.objects.get(&xdict) {
            Some(ObjectType::Dictionary(d)) => d.entries.iter().map(|(k, _)| k.clone()).collect(),
            _ => panic!("xdict missing"),
        };
        assert_eq!(
            keys,
            vec![
                "AeccDbDrainageConnector",
                "AnalysisComponent_BasicAnalysisParameters",
                "AnalysisComponent_OutletDetails",
                "ConnectionComponent",
                "IdentityComponent",
            ]
        );

        // The file round-trip: every constant survives the DWG encode.
        let back = write_read(&doc, "full");
        let ctx = stormwater_model_context(&back, pond).expect("context missing after round trip");
        assert_eq!(ctx.extension_dictionary, xdict);
        assert_eq!(ctx.components.len(), 4);
        assert_eq!(ctx.connector, Some(connector));
        let identity_ctx = ctx.components.iter().find(|c| c.family == "IdentityComponent").unwrap();
        assert_eq!(identity_ctx.name.as_deref(), Some("CODEC-POND-1"));
        assert_eq!(identity_ctx.version.as_deref(), Some("1.0.0"));
        assert_bits(&payload_bits(&back, identity), IDENTITY_PAYLOAD, "identity (file)");
        assert_bits(&payload_bits(&back, basics), BASIC_POND_PAYLOAD, "basics (file)");
        assert_bits(&payload_bits(&back, outlet), OUTLET_PAYLOAD, "outlet (file)");
        assert_bits(&payload_bits(&back, connection), CONNECTION_PAYLOAD, "connection (file)");
        assert_bits(&payload_bits(&back, connector), CONNECTOR_PAYLOAD, "connector (file)");
        assert_eq!(
            arch_object(&back, connection).typed_handles(),
            vec![(connector.value(), 4)],
            "connection ref (file)"
        );
        assert_eq!(
            arch_object(&back, connector).typed_handles(),
            vec![(pond.value(), 4)],
            "connector ref (file)"
        );

        // The drawing-level tables read back through the context readers.
        let versions = stormwater_component_versions(&back);
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].class, "AeccDbPond");
        assert_eq!(versions[0].app_version.as_deref(), Some("2027.2.0"));
        assert_eq!(versions[0].components.len(), 10);
        assert_eq!(versions[0].components[0].0, "AnalysisComponent_BasicAnalysisParameters");
        assert_eq!(versions[0].components[4].0, "Entity");
        assert_eq!(versions[0].components[7].0, "SingleContour_Top");
        let schemas = stormwater_schema_root(&back);
        assert_eq!(schemas.len(), 4);
        assert!(schemas.iter().any(|(k, _)| k == "StageStorageDesignTableSchema_1_1_0"));

        // The pond entity itself still decodes.
        let data = match back.get_entity(pond) {
            Some(EntityType::Extended(x)) => match &x.data {
                ExtendedEntityData::Arch(a) => a.clone(),
                _ => panic!("not an arch entity"),
            },
            _ => panic!("pond missing"),
        };
        assert!(data.stormwater().is_some(), "pond does not decode");
    }

    fn dict_handle_of(doc: &CadDocument, dictionary: Handle, key: &str) -> Option<Handle> {
        match doc.objects.get(&dictionary) {
            Some(ObjectType::Dictionary(d)) => d.get(key),
            _ => None,
        }
    }

    #[test]
    fn every_piece_stages_alone() {
        // V1: dictionary only; V2: + identity; the readers see exactly the
        // staged subset at every step.
        let mut doc = drawing();
        let pond = super::super::stormwater::add_pond(&mut doc, Vector3::new(1.0, 2.0, 3.0), &outline(3.0), None, None).unwrap();
        let xdict = attach_extension_dictionary(&mut doc, pond).unwrap();

        let path = std::env::temp_dir().join(format!("sw_ctx_v1_{}.dwg", std::process::id()));
        DwgWriter::write_to_file(&path, &doc).unwrap();
        let back = DwgReader::from_file(&path).unwrap().read().unwrap();
        let _ = std::fs::remove_file(&path);
        let ctx = stormwater_model_context(&back, pond).expect("dictionary missing");
        assert_eq!(ctx.extension_dictionary, xdict);
        assert!(ctx.components.is_empty());
        assert_eq!(ctx.connector, None);

        let identity = add_identity_component(&mut doc, pond, "CODEC-POND-2").unwrap();
        let back = write_read(&doc, "v2");
        let ctx = stormwater_model_context(&back, pond).unwrap();
        assert_eq!(ctx.components.len(), 1);
        assert_eq!(ctx.components[0].family, "IdentityComponent");
        assert_eq!(ctx.components[0].handle, identity);
        assert_eq!(ctx.components[0].name.as_deref(), Some("CODEC-POND-2"));

        // The storage carries its own recorded basic-parameters form.
        let storage = super::super::stormwater::add_underground_storage(
            &mut doc,
            Vector3::new(1.0, 2.0, 3.0),
            &outline(3.0),
            None,
            None,
        )
        .unwrap();
        attach_extension_dictionary(&mut doc, storage).unwrap();
        let storage_basics = add_basic_analysis_parameters(&mut doc, storage).unwrap();
        assert_bits(&payload_bits(&doc, storage_basics), BASIC_STORAGE_PAYLOAD, "storage basics");
        let back = write_read(&doc, "v2b");
        assert_bits(&payload_bits(&back, storage_basics), BASIC_STORAGE_PAYLOAD, "storage basics (file)");

        // V4/V5 stage idempotently (a second call refreshes, not duplicates).
        attach_component_versions(&mut doc, &["AeccDbPond", "AeccDbUndergroundStorage"]).unwrap();
        attach_component_versions(&mut doc, &["AeccDbPond"]).unwrap();
        attach_schema_root(&mut doc).unwrap();
        attach_schema_root(&mut doc).unwrap();
        let back = write_read(&doc, "v45");
        let versions = stormwater_component_versions(&back);
        assert_eq!(versions.len(), 2, "one record per class");
        assert!(versions.iter().all(|v| v.components.len() == 10 || v.components.len() == 8));
        assert_eq!(stormwater_schema_root(&back).len(), 4);
    }

    #[test]
    fn the_connector_can_come_after_the_connection() {
        // The staged order (connection first, connector later) must leave
        // the same record the app writes: constant payload + the soft
        // pointer at the connector, and nothing else moved.
        let mut doc = drawing();
        let pond = super::super::stormwater::add_pond(&mut doc, Vector3::new(0.0, 0.0, 1.0), &outline(1.0), None, None).unwrap();
        attach_extension_dictionary(&mut doc, pond).unwrap();
        add_connection_component(&mut doc, pond, None).unwrap();
        let connector = add_drainage_connector(&mut doc, pond).unwrap();
        set_connection_connector(&mut doc, pond, Some(connector)).unwrap();
        let connection = dict_handle_of(&doc, pond_common_xdict(&doc, pond), "ConnectionComponent").unwrap();
        assert_bits(&payload_bits(&doc, connection), CONNECTION_PAYLOAD, "connection (rewritten)");
        assert_eq!(
            arch_object(&doc, connection).typed_handles(),
            vec![(connector.value(), 4)]
        );
        let back = write_read(&doc, "reconnect");
        assert_bits(&payload_bits(&back, connection), CONNECTION_PAYLOAD, "connection (rewritten, file)");
        assert_eq!(
            arch_object(&back, connection).typed_handles(),
            vec![(connector.value(), 4)]
        );
    }

    /// The entity's extension dictionary (test helper).
    fn pond_common_xdict(doc: &CadDocument, entity: Handle) -> Handle {
        match doc.get_entity(entity) {
            Some(EntityType::Extended(x)) => x.common.xdictionary_handle.unwrap(),
            _ => panic!("entity missing"),
        }
    }

    #[test]
    fn refuses_missing_dictionary_and_unknown_inputs() {
        let mut doc = drawing();
        let pond = super::super::stormwater::add_pond(&mut doc, Vector3::new(0.0, 0.0, 0.0), &outline(0.0), None, None).unwrap();
        assert!(add_identity_component(&mut doc, pond, "x").is_err());
        assert!(add_basic_analysis_parameters(&mut doc, pond).is_err());
        assert!(add_outlet_details(&mut doc, pond).is_err());
        assert!(add_connection_component(&mut doc, pond, None).is_err());
        assert!(add_drainage_connector(&mut doc, pond).is_err());
        attach_extension_dictionary(&mut doc, pond).unwrap();
        assert!(attach_extension_dictionary(&mut doc, pond).is_err(), "one dictionary only");
        let channel = super::super::stormwater::add_channel(&mut doc, Vector3::new(0.0, 0.0, 0.0), &outline(0.0), None, None).unwrap();
        attach_extension_dictionary(&mut doc, channel).unwrap();
        assert!(add_basic_analysis_parameters(&mut doc, channel).is_err(), "channel has no recorded basics form");
        assert!(attach_component_versions(&mut doc, &["AeccDbGrading"]).is_err());
        // nothing was registered for a refused class list beyond the base
        assert!(register(&mut doc, "AECC_ENTITY_COMPONENT_VERSIONS").is_ok());
    }

    /// The captured pond-style payloads (the provenance cited at the
    /// constants): full main-data bits after the version word, extracted
    /// from the reference drawing — the independent oracle the written
    /// records are checked against.
    #[rustfmt::skip]
    const CAPTURED_POND_STYLE_PARENT: &str = "000000000101111101000000000000000001000000010100011110101010000010000000\
010000001000000000000000001000000010000000100000000000000000100000001111\
100010000000000000001011000000000000100010000001110101011000110100110011\
011011100000000010000011110000100000000000000010110000000000001000100000\
011101010110001101001100110110111000000000101001000000010100000011100101\
010000010101000010010101000011000000000000000000000000000110000000000000\
000111111111111111101010000000110000000000000000000000000000000000110010\
000000101010100000101010000100101010000110000000000000000000000000001100\
000000000000001111111111111111010100000001100000000000000000000000000000\
000001100100000010010101000001010100001001010100001100000000000000000000\
000000011000000000000000011111111111111110101000000011000000000000000000\
000000000000000011001000001001001010100000101010000100101010000110000000\
000000000000000000001100000000000000001111111111111111010100000001100000\
000000000000000000000000000001100100000001010101000001010100001001010100\
001100000000000000000000000000011000000000000000011111111111111110101000\
000011000000000000000000000000000000000011001000000100101010000010101000\
010010101000011000000000000000000000000000110000000000000000111111111111\
111101010000000110000000000000000000000000000000000110010000001101010100\
000101010000100101010000110000000000000000000000000001100000000000000001\
111111111111111010100000001100000000000000000000000000000000001101010101\
01010";
    #[rustfmt::skip]
    const CAPTURED_POND_STYLE_CHILD: &str = "010001111010101010000010000000010000001000000000000000001000000010000000\
100000000000000000100000001111100010000000000000001011010100000001111000\
001010110011110000111010110101011011100000000010000011110000100000000000\
000010110000000000001000100000011101010110001101001100110110111000000000\
101001000000010100000011100101010000010101000010010101000011000000000000\
000000000000000110000000000000000111111111111111101010000000110000000000\
000000000000000000000000110010000000101010100000101010000100101010000110\
000000000000000000000000001100000000000000001111111111111111010100000001\
100000000000000000000000000000000001100100000010010101000001010100001001\
010100001100000000000000000000000000011000000000000000011111111111111110\
101000000011000000000000000000000000000000000011001000001001001010100000\
101010000100101010000110000000000000000000000000001100000000000000001111\
111111111111010100000001100000000000000000000000000000000001100100000001\
010101000001010100001001010100001100000000000000000000000000011000000000\
000000011111111111111110101000000011000000000000000000000000000000000011\
001000000100101010000010101000010010101000011000000000000000000000000000\
110000000000000000111111111111111101010000000110000000000000000000000000\
000000000110010000001101010100000101010000100101010000110000000000000000\
000000000001100000000000000001111111111111111010100000001100000000000000\
00000000000000000000110101010101010";
    #[rustfmt::skip]
    const CAPTURED_DISP_REP_POND: &str = "110100110100010101000001010100000000000000010101000001010100001000101111\
1000000100";

    /// The pond's style handle through the typed decode (test helper).
    fn pond_style(doc: &CadDocument, entity: Handle) -> Option<Handle> {
        match doc.get_entity(entity) {
            Some(EntityType::Extended(x)) => match &x.data {
                ExtendedEntityData::Arch(a) => {
                    let sw = a.stormwater()?;
                    (sw.style != 0).then(|| Handle::new(sw.style))
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn base_pond(doc: &mut CadDocument) -> Handle {
        let pond = super::super::stormwater::add_pond(doc, Vector3::new(495_600.6, 574_734.7, 476.7), &outline(476.7), None, None).unwrap();
        attach_extension_dictionary(doc, pond).unwrap();
        add_identity_component(doc, pond, "CODEC-POND-1").unwrap();
        add_basic_analysis_parameters(doc, pond).unwrap();
        add_outlet_details(doc, pond).unwrap();
        add_connection_component(doc, pond, None).unwrap();
        attach_component_versions(doc, &["AeccDbPond"]).unwrap();
        attach_schema_root(doc).unwrap();
        let connector = add_drainage_connector(doc, pond).unwrap();
        set_connection_connector(doc, pond, Some(connector)).unwrap();
        pond
    }

    fn node_children(doc: &CadDocument, node: Handle) -> Vec<(i32, Handle)> {
        let o = match doc.objects.get(&node) {
            Some(ObjectType::Arch(a)) => a.clone(),
            _ => panic!("node missing"),
        };
        let (data, start, end) = o.main_stream().unwrap();
        let mut b = crate::classes::civil::bits::Bits::new(data, start, end);
        assert_eq!(b.bit_short().unwrap(), VERSION);
        let _key = b.bit_long().unwrap();
        let n = b.bit_long().unwrap();
        let keys = (0..n).map(|_| b.bit_long().unwrap()).collect::<Vec<_>>();
        o.typed_handles().into_iter().map(|(h, _)| h).zip(keys).map(|(h, k)| (k, Handle::new(h))).collect()
    }

    #[test]
    fn the_pond_style_stages_carry_the_captured_templates() {
        // S1: the styles + the pointer, hung under the minimal chain.
        let mut doc = drawing();
        let pond = base_pond(&mut doc);
        let style = attach_pond_style(&mut doc, pond).unwrap();
        assert_eq!(pond_style(&doc, pond), Some(style), "the pond points at the owned style");
        let root = crate::classes::civil::create::support::ensure_civil(&mut doc).unwrap();
        let root_children = node_children(&doc, root);
        assert_eq!(root_children.iter().filter(|(k, _)| *k == 0xBE80).count(), 1, "the collection hangs at the recorded key");
        let (collection, style_rec) = {
            let h = root_children.iter().find(|(k, _)| *k == 0xBE80).unwrap().1;
            let kids = node_children(&doc, h);
            (h, kids.iter().find(|(k, _)| *k == 0x1E).map(|(_, h)| *h).expect("the owned style"))
        };
        assert_eq!(style_rec, style, "the collection's default style is the pond-pointed one");
        assert_bits(&payload_bits(&doc, collection), CAPTURED_POND_STYLE_PARENT, "S1 parent");
        assert_bits(&payload_bits(&doc, style), CAPTURED_POND_STYLE_CHILD, "S1 child");
        assert!(attach_pond_style(&mut doc, pond).is_err(), "one style set per entity");

        // The file round-trip: the templates survive bit-exactly and the
        // pointer with them.
        let back = write_read(&doc, "pond_s1");
        assert_eq!(pond_style(&back, pond), Some(style));
        assert_bits(&payload_bits(&back, collection), CAPTURED_POND_STYLE_PARENT, "S1 parent (file)");
        assert_bits(&payload_bits(&back, style), CAPTURED_POND_STYLE_CHILD, "S1 child (file)");
        let refs: Vec<(u64, u8)> = match back.objects.get(&style) {
            Some(ObjectType::Arch(a)) => a.typed_handles(),
            _ => panic!("style missing"),
        };
        assert_eq!(refs.len(), 22, "the style's reference stream");
        assert_eq!(refs[0], (0, 4), "the style's soft pointer is written null (the captured form)");
        assert_eq!(refs[2], (back_line_type(&back, "ByLayer"), 5), "component linetype ByLayer");

        // S2: the styles node between the root and the collection.
        let mut doc = drawing();
        let pond = base_pond(&mut doc);
        let style2 = attach_pond_style_chain(&mut doc, pond).unwrap();
        let root = crate::classes::civil::create::support::ensure_civil(&mut doc).unwrap();
        let root_children = node_children(&doc, root);
        assert!(root_children.iter().all(|(k, _)| *k != 0xBE80), "S2 hangs nothing directly under the root");
        let styles = root_children.iter().find(|(k, _)| *k == 31).map(|(_, h)| *h).expect("the styles node");
        let styles_children = node_children(&doc, styles);
        let collection2 = styles_children.iter().find(|(k, _)| *k == 0xBE80).map(|(_, h)| *h).expect("the collection under the styles node");
        assert_bits(&payload_bits(&doc, collection2), CAPTURED_POND_STYLE_PARENT, "S2 parent");
        assert_bits(&payload_bits(&doc, style2), CAPTURED_POND_STYLE_CHILD, "S2 child");
        assert_eq!(pond_style(&doc, pond), Some(style2));

        // S3: the display-representation family.
        let style3 = attach_pond_style_families(&mut doc, pond);
        assert!(style3.is_err(), "S3 after S2 on the same entity is refused (the pointer is set)");
        let mut doc = drawing();
        let pond = base_pond(&mut doc);
        let style3 = attach_pond_style_families(&mut doc, pond).unwrap();
        let nod = doc.header.named_objects_dict_handle;
        let dict = match doc.objects.get(&nod) {
            Some(ObjectType::Dictionary(d)) => d.get("AEC_DISP_REPS").expect("the display dictionary"),
            _ => panic!("nod missing"),
        };
        let entries: Vec<String> = match doc.objects.get(&dict) {
            Some(ObjectType::Dictionary(d)) => d.entries.iter().map(|(k, _)| k.clone()).collect(),
            _ => panic!("display dictionary missing"),
        };
        assert_eq!(entries, vec!["AeccDbDispRepPond", "AeccDbDispRepUndergroundStorage"]);
        for name in &entries {
            let h = match doc.objects.get(&dict) {
                Some(ObjectType::Dictionary(d)) => d.get(name).unwrap(),
                _ => unreachable!(),
            };
            assert_bits(&payload_bits(&doc, h), CAPTURED_DISP_REP_POND, "S3 display representation");
            let refs: Vec<(u64, u8)> = match doc.objects.get(&h) {
                Some(ObjectType::Arch(a)) => a.typed_handles(),
                _ => panic!("display representation missing"),
            };
            assert_eq!(refs, vec![(0, 5)], "the representation's captured null hard pointer");
        }
        assert_eq!(pond_style(&doc, pond), Some(style3));
        let back = write_read(&doc, "pond_s3");
        assert_eq!(pond_style(&back, pond), Some(style3), "the style pointer survives the file");
        let dict = match back.objects.get(&nod) {
            Some(ObjectType::Dictionary(d)) => d.get("AEC_DISP_REPS").expect("the display dictionary (file)"),
            _ => panic!("nod missing"),
        };
        for name in ["AeccDbDispRepPond", "AeccDbDispRepUndergroundStorage"] {
            let h = match back.objects.get(&dict) {
                Some(ObjectType::Dictionary(d)) => d.get(name).unwrap(),
                _ => panic!("display dictionary missing"),
            };
            assert_bits(&payload_bits(&back, h), CAPTURED_DISP_REP_POND, "S3 display representation (file)");
        }
    }

    /// The handle of a linetype by name (test helper).
    fn back_line_type(doc: &CadDocument, name: &str) -> u64 {
        doc.line_types.get(name).unwrap().handle.value()
    }
}
