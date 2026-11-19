use std::collections::HashMap;
use std::path::Path;

use serde_json::json;

use crate::core::mesh::{MeshBuffer, tri_normal};

// ---------------------------------------------------------------------------
// Format detection
// ---------------------------------------------------------------------------

/// File formats understood by this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    /// Wavefront OBJ text.
    Obj,
    /// STL, binary variant (the default guess when content cannot be sniffed).
    Stl,
    /// STL, ASCII variant.
    StlAscii,
    /// AutoCAD DXF text (group-code pairs).
    Dxf,
    /// glTF 2.0 JSON (`.gltf`).
    Gltf,
    /// STEP (ISO 10303-21) text (`.step` / `.stp`).
    Step,
}

impl Format {
    /// Canonical lower-case file extension for this format.
    #[allow(dead_code)]
    pub fn extension(&self) -> &'static str {
        match self {
            Format::Obj => "obj",
            Format::Stl | Format::StlAscii => "stl",
            Format::Dxf => "dxf",
            Format::Gltf => "gltf",
            Format::Step => "step",
        }
    }

    pub fn detect(path: &str) -> Option<Format> {
        let ext = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "obj" => Some(Format::Obj),
            "dxf" => Some(Format::Dxf),
            "gltf" => Some(Format::Gltf),
            "step" | "stp" => Some(Format::Step),
            "stl" => {
                let ascii = std::fs::read(path)
                    .map(|bytes| looks_ascii_stl(&bytes))
                    .unwrap_or(false);
                Some(if ascii { Format::StlAscii } else { Format::Stl })
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StlTriangle {
    pub normal: [f64; 3],
    pub vertices: [[f64; 3]; 3],
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StlMesh {
    pub name: Option<String>,
    pub triangles: Vec<StlTriangle>,
}

pub fn is_binary_stl(bytes: &[u8]) -> bool {
    if bytes.len() < 84 {
        return false;
    }
    let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as u64;
    bytes.len() as u64 == 84 + 50 * count
}

pub fn looks_ascii_stl(bytes: &[u8]) -> bool {
    if is_binary_stl(bytes) {
        return false;
    }
    let body = match bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]) {
        Some(rest) => rest,
        None => bytes,
    };
    let start = body
        .iter()
        .position(|&b| !b.is_ascii_whitespace())
        .unwrap_or(body.len());
    let head = &body[start..];
    head.len() >= 5
        && head[..5].eq_ignore_ascii_case(b"solid")
        && (head.len() == 5 || head[5].is_ascii_whitespace())
}

pub fn parse_stl(bytes: &[u8]) -> Result<StlMesh, String> {
    if is_binary_stl(bytes) {
        parse_stl_binary(bytes)
    } else if looks_ascii_stl(bytes) {
        parse_stl_ascii(&String::from_utf8_lossy(bytes))
    } else {
        Err(
            "not a recognizable STL: neither a valid binary layout nor an ASCII `solid` header"
                .into(),
        )
    }
}

fn parse_stl_binary(bytes: &[u8]) -> Result<StlMesh, String> {
    let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
    let mut triangles = Vec::with_capacity(count);
    for i in 0..count {
        let base = 84 + i * 50;
        let word = |k: usize| -> f64 {
            match bytes.get(base + k * 4..base + k * 4 + 4) {
                Some(b) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                None => 0.0,
            }
        };
        let read3 = |k: usize| -> [f64; 3] { [word(k * 3), word(k * 3 + 1), word(k * 3 + 2)] };
        triangles.push(StlTriangle {
            normal: read3(0),
            vertices: [read3(1), read3(2), read3(3)],
        });
    }
    Ok(StlMesh {
        name: stl_header_name(&bytes[..80.min(bytes.len())]),
        triangles,
    })
}

fn stl_header_name(header: &[u8]) -> Option<String> {
    let end = header.iter().position(|&b| b == 0).unwrap_or(header.len());
    let text = String::from_utf8_lossy(&header[..end]);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn flush_facet(
    tris: &mut Vec<StlTriangle>,
    verts: &mut Vec<[f64; 3]>,
    normal: [f64; 3],
    explicit: bool,
    line_no: usize,
) -> Result<(), String> {
    if verts.len() >= 3 {
        for k in 1..verts.len() - 1 {
            tris.push(StlTriangle {
                normal,
                vertices: [verts[0], verts[k], verts[k + 1]],
            });
        }
    } else if explicit || !verts.is_empty() {
        return Err(format!(
            "line {line_no}: facet has {} vertex values (need at least 3)",
            verts.len()
        ));
    }
    verts.clear();
    Ok(())
}

fn num(tok: &str, line_no: usize, what: &str) -> Result<f64, String> {
    tok.parse::<f64>()
        .map_err(|_| format!("line {line_no}: invalid number `{tok}` in {what}"))
}

fn parse_stl_ascii(text: &str) -> Result<StlMesh, String> {
    let mut name: Option<String> = None;
    let mut triangles: Vec<StlTriangle> = Vec::new();
    let mut normal = [0.0f64; 3];
    let mut verts: Vec<[f64; 3]> = Vec::new();

    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let mut tok = line.split_whitespace();
        let kw = tok.next().unwrap_or("").to_ascii_lowercase();
        match kw.as_str() {
            "solid" => {
                if name.is_none() {
                    let rest = tok.collect::<Vec<&str>>().join(" ");
                    if !rest.is_empty() {
                        name = Some(rest);
                    }
                }
            }
            "facet" => {
                flush_facet(&mut triangles, &mut verts, normal, false, line_no)?;
                let has_normal_kw = tok.next().map(|k| k.eq_ignore_ascii_case("normal"));
                if has_normal_kw != Some(true) {
                    return Err(format!(
                        "line {line_no}: expected `facet normal <x> <y> <z>`"
                    ));
                }
                let xs: Vec<&str> = tok.take(3).collect();
                if xs.len() != 3 {
                    return Err(format!("line {line_no}: `facet normal` needs 3 components"));
                }
                for (k, s) in xs.iter().enumerate() {
                    normal[k] = num(s, line_no, "facet normal")?;
                }
            }
            "vertex" => {
                let xs: Vec<&str> = tok.take(3).collect();
                if xs.len() != 3 {
                    return Err(format!("line {line_no}: `vertex` needs 3 components"));
                }
                let mut v = [0.0f64; 3];
                for (k, s) in xs.iter().enumerate() {
                    v[k] = num(s, line_no, "vertex")?;
                }
                verts.push(v);
            }
            "endfacet" => flush_facet(&mut triangles, &mut verts, normal, true, line_no)?,
            "endsolid" => flush_facet(&mut triangles, &mut verts, normal, false, line_no)?,
            "outer" | "loop" | "endloop" => {}
            _ => {}
        }
    }
    let last_line = text.lines().count();
    flush_facet(&mut triangles, &mut verts, normal, false, last_line)?;
    Ok(StlMesh { name, triangles })
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ObjMesh {
    pub positions: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub faces: Vec<Vec<u32>>,
}

pub fn parse_obj(text: &str) -> Result<ObjMesh, String> {
    let mut mesh = ObjMesh::default();
    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut tok = line.split_whitespace();
        match tok.next().unwrap_or("") {
            "v" => mesh.positions.push(vertex3(&mut tok, line_no, "vertex")?),
            "vn" => mesh.normals.push(vertex3(&mut tok, line_no, "normal")?),
            "f" => {
                let mut corners: Vec<u32> = Vec::with_capacity(4);
                for c in tok {
                    corners.push(obj_corner(
                        c,
                        mesh.positions.len(),
                        mesh.normals.len(),
                        line_no,
                    )?);
                }
                if corners.len() < 3 {
                    return Err(format!(
                        "line {line_no}: face has {} corners (need at least 3)",
                        corners.len()
                    ));
                }
                for k in 1..corners.len() - 1 {
                    mesh.faces
                        .push(vec![corners[0], corners[k], corners[k + 1]]);
                }
            }
            _ => {}
        }
    }
    Ok(mesh)
}

fn vertex3<'a>(
    tok: &mut impl Iterator<Item = &'a str>,
    line_no: usize,
    what: &str,
) -> Result<[f64; 3], String> {
    let xs: Vec<&str> = tok.take(3).collect();
    if xs.len() != 3 {
        return Err(format!("line {line_no}: `{what}` needs 3 components"));
    }
    Ok([
        num(xs[0], line_no, what)?,
        num(xs[1], line_no, what)?,
        num(xs[2], line_no, what)?,
    ])
}

fn obj_corner(tok: &str, pos_len: usize, normal_len: usize, line_no: usize) -> Result<u32, String> {
    let mut parts = tok.split('/');
    let vi = obj_index(parts.next().unwrap_or(""), pos_len, "vertex", line_no)?;
    let _vt = parts.next();
    if let Some(vn) = parts.next() {
        if !vn.is_empty() {
            obj_index(vn, normal_len, "normal", line_no)?;
        }
    }
    Ok(vi)
}

fn obj_index(s: &str, len: usize, what: &str, line_no: usize) -> Result<u32, String> {
    let n: i64 = s
        .parse()
        .map_err(|_| format!("line {line_no}: invalid {what} index `{s}`"))?;
    if n == 0 {
        return Err(format!("line {line_no}: {what} index 0 is invalid"));
    }
    let idx = if n > 0 { n - 1 } else { len as i64 + n };
    if idx < 0 || idx as usize >= len {
        return Err(format!(
            "line {line_no}: {what} index {n} out of range (have {len})"
        ));
    }
    Ok(idx as u32)
}

#[derive(Debug, Clone, PartialEq)]
pub struct DxfLine {
    pub start: [f64; 3],
    pub end: [f64; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct DxfCircle {
    pub center: [f64; 3],
    pub radius: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DxfArc {
    pub center: [f64; 3],
    pub radius: f64,
    pub start_angle_deg: f64,
    pub end_angle_deg: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DxfPolyline {
    pub closed: bool,
    pub vertices: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DxfDrawing {
    pub lines: Vec<DxfLine>,
    pub circles: Vec<DxfCircle>,
    pub arcs: Vec<DxfArc>,
    pub polylines: Vec<DxfPolyline>,
}

pub fn parse_dxf(text: &str) -> Result<DxfDrawing, String> {
    let pairs = group_pairs(text);
    if pairs.is_empty() {
        return Err("empty or unparseable DXF document".into());
    }
    let mut drawing = DxfDrawing::default();
    let mut in_entities = false;
    let mut scratch: Option<EntityScratch> = None;
    let mut i = 0usize;
    while i < pairs.len() {
        let (code, value) = &pairs[i];
        let value = value.trim();
        if *code == 0 {
            if let Some(s) = scratch.take() {
                s.finish(&mut drawing);
            }
            match value {
                "SECTION" => {
                    in_entities = matches!(
                        pairs.get(i + 1),
                        Some((2, name)) if name.trim().eq_ignore_ascii_case("ENTITIES")
                    );
                }
                "ENDSEC" => in_entities = false,
                "LINE" | "CIRCLE" | "ARC" | "LWPOLYLINE" if in_entities => {
                    scratch = Some(EntityScratch::new(value));
                }
                _ => {}
            }
        } else if let Some(s) = &mut scratch {
            s.ingest(*code, value);
        }
        i += 1;
    }
    if let Some(s) = scratch.take() {
        s.finish(&mut drawing);
    }
    Ok(drawing)
}

fn group_pairs(text: &str) -> Vec<(i32, String)> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut pairs = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        match lines[i].parse::<i32>() {
            Ok(code) => {
                pairs.push((code, lines.get(i + 1).copied().unwrap_or("").to_string()));
                i += 2;
            }
            Err(_) => i += 1,
        }
    }
    pairs
}

struct EntityScratch<'a> {
    kind: &'a str,
    scalars: HashMap<i32, f64>,
    pending_x: Option<f64>,
    points: Vec<[f64; 2]>,
}

impl<'a> EntityScratch<'a> {
    fn new(kind: &'a str) -> Self {
        Self {
            kind,
            scalars: HashMap::new(),
            pending_x: None,
            points: Vec::new(),
        }
    }

    fn ingest(&mut self, code: i32, value: &str) {
        let as_num = || value.parse::<f64>().ok();
        if self.kind == "LWPOLYLINE" {
            match code {
                10 => self.pending_x = as_num(),
                20 => {
                    if let (Some(x), Some(y)) = (self.pending_x.take(), as_num()) {
                        self.points.push([x, y]);
                    }
                }
                _ => {
                    if let Some(v) = as_num() {
                        self.scalars.insert(code, v);
                    }
                }
            }
        } else if let Some(v) = as_num() {
            self.scalars.insert(code, v);
        }
    }

    fn scalar(&self, code: i32) -> Option<f64> {
        self.scalars.get(&code).copied()
    }

    fn scalar_or(&self, code: i32, default: f64) -> f64 {
        self.scalar(code).unwrap_or(default)
    }

    fn finish(self, out: &mut DxfDrawing) {
        match self.kind {
            "LINE" => {
                let (Some(sx), Some(sy), Some(ex), Some(ey)) = (
                    self.scalar(10),
                    self.scalar(20),
                    self.scalar(11),
                    self.scalar(21),
                ) else {
                    return;
                };
                out.lines.push(DxfLine {
                    start: [sx, sy, self.scalar_or(30, 0.0)],
                    end: [ex, ey, self.scalar_or(31, 0.0)],
                });
            }
            "CIRCLE" => {
                let (Some(cx), Some(cy), Some(r)) =
                    (self.scalar(10), self.scalar(20), self.scalar(40))
                else {
                    return;
                };
                out.circles.push(DxfCircle {
                    center: [cx, cy, self.scalar_or(30, 0.0)],
                    radius: r,
                });
            }
            "ARC" => {
                let (Some(cx), Some(cy), Some(r)) =
                    (self.scalar(10), self.scalar(20), self.scalar(40))
                else {
                    return;
                };
                out.arcs.push(DxfArc {
                    center: [cx, cy, self.scalar_or(30, 0.0)],
                    radius: r,
                    start_angle_deg: self.scalar_or(50, 0.0),
                    end_angle_deg: self.scalar_or(51, 0.0),
                });
            }
            "LWPOLYLINE" => {
                if self.points.len() >= 2 {
                    let closed = (self.scalar_or(70, 0.0) as i64) & 1 == 1;
                    out.polylines.push(DxfPolyline {
                        closed,
                        vertices: self.points,
                    });
                }
            }
            _ => {}
        }
    }
}

fn mesh_triangles(mesh: &MeshBuffer) -> impl Iterator<Item = ([[f32; 3]; 3], [f32; 3])> + '_ {
    let has_normals = mesh.normals.len() == mesh.positions.len();
    (0..mesh.tri_count()).map(move |t| {
        let pf = &mesh.positions[t * 9..t * 9 + 9];
        let verts = [
            [pf[0], pf[1], pf[2]],
            [pf[3], pf[4], pf[5]],
            [pf[6], pf[7], pf[8]],
        ];
        let normal = if has_normals {
            let nf = &mesh.normals[t * 9..t * 9 + 9];
            [nf[0], nf[1], nf[2]]
        } else {
            let fv = verts.map(|v| v.map(|x| x as f64));
            tri_normal(fv[0], fv[1], fv[2]).map(|x| x as f32)
        };
        (verts, normal)
    })
}

fn sanitize_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c == '\n' || c == '\r' || c == '\0' {
                ' '
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .to_string()
}

#[allow(dead_code)]
pub fn export_obj(mesh: &MeshBuffer, name: &str) -> String {
    let mut out = String::with_capacity(mesh.positions.len() * 12 + 64);
    out.push_str("# ");
    out.push_str(&sanitize_name(name));
    out.push('\n');
    let has_normals = mesh.normals.len() == mesh.positions.len();
    let vert_count = mesh.positions.len() / 3;
    for i in 0..vert_count {
        let p = &mesh.positions[i * 3..i * 3 + 3];
        out.push_str(&format!("v {} {} {}\n", p[0], p[1], p[2]));
    }
    if has_normals {
        for i in 0..vert_count {
            let n = &mesh.normals[i * 3..i * 3 + 3];
            out.push_str(&format!("vn {} {} {}\n", n[0], n[1], n[2]));
        }
    }
    for t in 0..mesh.tri_count() {
        let (a, b, c) = (t * 3 + 1, t * 3 + 2, t * 3 + 3);
        if has_normals {
            out.push_str(&format!("f {a}//{a} {b}//{b} {c}//{c}\n"));
        } else {
            out.push_str(&format!("f {a} {b} {c}\n"));
        }
    }
    out
}

#[allow(dead_code)]
pub fn export_stl_binary(mesh: &MeshBuffer) -> Vec<u8> {
    let tris = mesh.tri_count();
    let count = u32::try_from(tris).unwrap_or(u32::MAX);
    let mut out = Vec::with_capacity(84 + tris.saturating_mul(50));
    let mut header = [0u8; 80];
    header[..3].copy_from_slice(b"arc");
    out.extend_from_slice(&header);
    out.extend_from_slice(&count.to_le_bytes());
    for (verts, n) in mesh_triangles(mesh) {
        for v in [n, verts[0], verts[1], verts[2]] {
            for c in v {
                out.extend_from_slice(&c.to_le_bytes());
            }
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

pub fn export_stl_ascii(mesh: &MeshBuffer, name: &str) -> String {
    let mut out = String::with_capacity(mesh.positions.len() * 16 + 64);
    let solid = sanitize_name(name);
    if solid.is_empty() {
        out.push_str("solid\n");
    } else {
        out.push_str("solid ");
        out.push_str(&solid);
        out.push('\n');
    }
    for (verts, n) in mesh_triangles(mesh) {
        out.push_str(&format!("  facet normal {} {} {}\n", n[0], n[1], n[2]));
        out.push_str("    outer loop\n");
        for v in verts {
            out.push_str(&format!("      vertex {} {} {}\n", v[0], v[1], v[2]));
        }
        out.push_str("    endloop\n");
        out.push_str("  endfacet\n");
    }
    if solid.is_empty() {
        out.push_str("endsolid\n");
    } else {
        out.push_str("endsolid ");
        out.push_str(&solid);
        out.push('\n');
    }
    out
}

pub fn export_gltf(mesh: &MeshBuffer, name: &str) -> Result<String, String> {
    if mesh.tri_count() == 0 {
        return Err("cannot export an empty mesh to glTF".into());
    }
    let has_normals = mesh.normals.len() == mesh.positions.len();
    let vert_count = mesh.positions.len() / 3;

    let mut blob: Vec<u8> = Vec::with_capacity(mesh.positions.len() * 4);
    for &v in &mesh.positions {
        blob.extend_from_slice(&v.to_le_bytes());
    }
    let pos_len = blob.len();
    if has_normals {
        for &n in &mesh.normals {
            blob.extend_from_slice(&n.to_le_bytes());
        }
    }
    let norm_len = if has_normals {
        mesh.normals.len() * 4
    } else {
        0
    };

    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for i in 0..vert_count {
        for k in 0..3 {
            let v = mesh.positions[i * 3 + k] as f64;
            min[k] = min[k].min(v);
            max[k] = max[k].max(v);
        }
    }

    let (attributes, accessors, views) = if has_normals {
        (
            json!({ "POSITION": 0, "NORMAL": 1 }),
            vec![
                json!({ "bufferView": 0, "componentType": 5126, "count": vert_count, "type": "VEC3", "min": min, "max": max }),
                json!({ "bufferView": 1, "componentType": 5126, "count": vert_count, "type": "VEC3" }),
            ],
            vec![
                json!({ "buffer": 0, "byteOffset": 0, "byteLength": pos_len, "target": 34962 }),
                json!({ "buffer": 0, "byteOffset": pos_len, "byteLength": norm_len, "target": 34962 }),
            ],
        )
    } else {
        (
            json!({ "POSITION": 0 }),
            vec![
                json!({ "bufferView": 0, "componentType": 5126, "count": vert_count, "type": "VEC3", "min": min, "max": max }),
            ],
            vec![json!({ "buffer": 0, "byteOffset": 0, "byteLength": pos_len, "target": 34962 })],
        )
    };

    let label = sanitize_name(name);
    let doc = json!({
        "asset": { "version": "2.0", "generator": "arc-core" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": label }],
        "meshes": [{ "name": label, "primitives": [{ "attributes": attributes, "mode": 4 }] }],
        "accessors": accessors,
        "bufferViews": views,
        "buffers": [{
            "byteLength": blob.len(),
            "uri": format!("data:application/octet-stream;base64,{}", base64_encode(&blob)),
        }],
    });
    serde_json::to_string(&doc).map_err(|e| format!("glTF serialization failed: {e}"))
}

fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let word = (b0 << 16) | (b1 << 8) | b2;
        let quad = [
            ALPHABET[(word >> 18) as usize & 63],
            ALPHABET[(word >> 12) as usize & 63],
            ALPHABET[(word >> 6) as usize & 63],
            ALPHABET[word as usize & 63],
        ];
        match chunk.len() {
            3 => {
                out.push(quad[0] as char);
                out.push(quad[1] as char);
                out.push(quad[2] as char);
                out.push(quad[3] as char);
            }
            2 => {
                out.push(quad[0] as char);
                out.push(quad[1] as char);
                out.push(quad[2] as char);
                out.push('=');
            }
            _ => {
                out.push(quad[0] as char);
                out.push(quad[1] as char);
                out.push_str("==");
            }
        }
    }
    out
}

#[allow(dead_code)]
fn step_real(x: f64) -> String {
    if !x.is_finite() {
        return "0.".into();
    }
    let s = format!("{x}");
    if s.contains('.') || s.contains('e') || s.contains('E') {
        s
    } else {
        format!("{s}.0")
    }
}

#[allow(dead_code)]
fn step_string(s: &str) -> String {
    s.replace('\'', "''")
}

#[allow(dead_code)]
fn iso_timestamp_at(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

#[allow(dead_code)]
fn iso_timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    iso_timestamp_at(secs)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TriangleSoup {
    pub positions: Vec<[f64; 3]>,
    pub indices: Vec<[u32; 3]>,
}

impl TriangleSoup {
    pub fn from_triangles<I: IntoIterator<Item = [[f64; 3]; 3]>>(triangles: I) -> Self {
        let mut positions: Vec<[f64; 3]> = Vec::new();
        let mut indices: Vec<[u32; 3]> = Vec::new();
        let mut lookup: HashMap<[i64; 3], u32> = HashMap::new();
        for tri in triangles {
            let mut idx = [0u32; 3];
            for (k, v) in tri.into_iter().enumerate() {
                let key = weld_key(v);
                idx[k] = *lookup.entry(key).or_insert_with(|| {
                    positions.push(v);
                    (positions.len() - 1) as u32
                });
            }
            indices.push(idx);
        }
        Self { positions, indices }
    }

    pub fn from_stl(mesh: &StlMesh) -> Self {
        Self::from_triangles(mesh.triangles.iter().map(|t| t.vertices))
    }

    #[allow(dead_code)]
    pub fn tri_count(&self) -> usize {
        self.indices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
}

#[allow(dead_code)]
pub fn merge_stl(meshes: &[StlMesh]) -> TriangleSoup {
    TriangleSoup::from_triangles(
        meshes
            .iter()
            .flat_map(|m| m.triangles.iter().map(|t| t.vertices)),
    )
}

fn weld_key(v: [f64; 3]) -> [i64; 3] {
    [
        (v[0] * 1e6).round() as i64,
        (v[1] * 1e6).round() as i64,
        (v[2] * 1e6).round() as i64,
    ]
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
