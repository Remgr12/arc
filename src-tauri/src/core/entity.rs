use serde::{Deserialize, Serialize};

use crate::core::{Color, EntityId, Transform};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: EntityId,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub color: Color,
}

impl Layer {
    pub fn new(name: String, color: Option<Color>) -> Self {
        Self {
            id: EntityId::new(),
            name,
            visible: true,
            locked: false,
            color: color.unwrap_or(Color::GRAY),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Geometry {
    Box {
        width: f64,
        depth: f64,
        height: f64,
        #[serde(default)]
        corner_radius: f64,
    },
    Sphere { radius: f64, segments: u32 },
    Cylinder {
        radius: f64,
        height: f64,
        segments: u32,
    },
    Cone {
        radius: f64,
        height: f64,
        segments: u32,
    },
    Torus {
        radius: f64,
        tube: f64,
        segments: u32,
        tubular_segments: u32,
    },
    Plane { width: f64, depth: f64 },

    LineCurve { end: [f64; 3] },
    PolylineCurve { points: Vec<[f64; 3]> },
    CircleCurve { radius: f64, segments: u32 },
    ArcCurve {
        radius: f64,
        start_angle_deg: f64,
        end_angle_deg: f64,
        segments: u32,
    },
    RectangleCurve { width: f64, depth: f64 },
    PolygonCurve { radius: f64, sides: u32 },

    Extrude { polygon: Vec<[f64; 2]>, height: f64 },
    Revolve {
        profile: Vec<[f64; 2]>,
        steps: u32,
        #[serde(default = "default_revolve_angle")]
        angle_deg: f64,
    },
    Sweep {
        path: Vec<[f64; 3]>,
        radius: f64,
        sides: u32,
    },
    Loft { sections: Vec<Vec<[f64; 3]>> },

    Wall {
        path: Vec<[f64; 2]>,
        width: f64,
        height: f64,
    },
    Stair {
        width: f64,
        rise: f64,
        run: f64,
        count: u32,
    },
    Slab { polygon: Vec<[f64; 2]>, height: f64 },
    Roof {
        width: f64,
        depth: f64,
        pitch_deg: f64,
        overhang: f64,
    },
    Column {
        radius: f64,
        height: f64,
        sides: u32,
    },
    Beam {
        length: f64,
        width: f64,
        height: f64,
    },
    Door {
        width: f64,
        height: f64,
        depth: f64,
        swing_deg: f64,
    },
    Window {
        width: f64,
        height: f64,
        depth: f64,
        panes_x: u32,
        panes_y: u32,
    },
    Component {
        component_type: String,
        width: f64,
        depth: f64,
        height: f64,
    },
    Room {
        name: String,
        number: String,
        polygon: Vec<[f64; 2]>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<String>,
    },
    Railing {
        path: Vec<[f64; 3]>,
        height: f64,
    },
    GridLine {
        name: String,
        start: [f64; 2],
        end: [f64; 2],
    },
    LevelDatum {
        name: String,
        elevation: f64,
    },

    Dimension { start: [f64; 3], end: [f64; 3] },

    ImportedMesh {
        positions: Vec<[f64; 3]>,
        indices: Vec<u32>,
    },

    NurbsSurface {
        control_points: Vec<Vec<[f64; 4]>>,
        u_degree: u32,
        v_degree: u32,
        u_knots: Vec<f64>,
        v_knots: Vec<f64>,
    },
    NurbsLoft {
        sections: Vec<Vec<[f64; 4]>>,
        degree: u32,
        samples_u: u32,
        samples_v: u32,
    },
    NurbsSweep {
        path: Vec<[f64; 4]>,
        profile: Vec<[f64; 4]>,
        path_degree: u32,
        profile_degree: u32,
        samples_u: u32,
        samples_v: u32,
    },
    Csg {
        operation: CsgOperation,
        first: Box<Geometry>,
        second: Box<Geometry>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        first_transform: Option<crate::core::Transform>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        second_transform: Option<crate::core::Transform>,
    },
    SolidFillet {
        source: Box<Geometry>,
        edge: [[f64; 3]; 2],
        radius: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CsgOperation {
    Union,
    Difference,
    Intersection,
}

fn default_revolve_angle() -> f64 {
    360.0
}

impl Geometry {
    pub fn type_name(&self) -> &'static str {
        match self {
            Geometry::Box { .. } => "box",
            Geometry::Sphere { .. } => "sphere",
            Geometry::Cylinder { .. } => "cylinder",
            Geometry::Cone { .. } => "cone",
            Geometry::Torus { .. } => "torus",
            Geometry::Plane { .. } => "plane",
            Geometry::LineCurve { .. } => "line",
            Geometry::PolylineCurve { .. } => "polyline",
            Geometry::CircleCurve { .. } => "circle",
            Geometry::ArcCurve { .. } => "arc",
            Geometry::RectangleCurve { .. } => "rectangle",
            Geometry::PolygonCurve { .. } => "polygon",
            Geometry::Extrude { .. } => "extrude",
            Geometry::Revolve { .. } => "revolve",
            Geometry::Sweep { .. } => "sweep",
            Geometry::Loft { .. } => "loft",
            Geometry::NurbsSurface { .. } => "nurbs_surface",
            Geometry::NurbsLoft { .. } => "nurbs_loft",
            Geometry::NurbsSweep { .. } => "nurbs_sweep",
            Geometry::Csg { .. } => "csg",
            Geometry::SolidFillet { .. } => "solid_fillet",
            Geometry::ImportedMesh { .. } => "imported_mesh",
            Geometry::Wall { .. } => "wall",
            Geometry::Stair { .. } => "stair",
            Geometry::Slab { .. } => "slab",
            Geometry::Roof { .. } => "roof",
            Geometry::Column { .. } => "column",
            Geometry::Beam { .. } => "beam",
            Geometry::Door { .. } => "door",
            Geometry::Window { .. } => "window",
            Geometry::Component { .. } => "component",
            Geometry::Room { .. } => "room",
            Geometry::Railing { .. } => "railing",
            Geometry::GridLine { .. } => "grid_line",
            Geometry::LevelDatum { .. } => "level_datum",
            Geometry::Dimension { .. } => "dimension",
        }
    }

    pub fn category(&self) -> GeometryCategory {
        match self {
            Geometry::Box { .. }
            | Geometry::Sphere { .. }
            | Geometry::Cylinder { .. }
            | Geometry::Cone { .. }
            | Geometry::Torus { .. }
            | Geometry::Plane { .. } => GeometryCategory::Primitive,
            Geometry::LineCurve { .. }
            | Geometry::PolylineCurve { .. }
            | Geometry::CircleCurve { .. }
            | Geometry::ArcCurve { .. }
            | Geometry::RectangleCurve { .. }
            | Geometry::PolygonCurve { .. } => GeometryCategory::Sketch,
            Geometry::Extrude { .. }
            | Geometry::Revolve { .. }
            | Geometry::Sweep { .. }
            | Geometry::Loft { .. }
            | Geometry::NurbsSurface { .. }
            | Geometry::NurbsLoft { .. }
            | Geometry::NurbsSweep { .. }
            | Geometry::Csg { .. }
            | Geometry::SolidFillet { .. } => GeometryCategory::Solid,
            Geometry::Wall { .. }
            | Geometry::Stair { .. }
            | Geometry::Slab { .. }
            | Geometry::Roof { .. }
            | Geometry::Column { .. }
            | Geometry::Beam { .. }
            | Geometry::Door { .. }
            | Geometry::Window { .. }
            | Geometry::Component { .. }
            | Geometry::Room { .. }
            | Geometry::Railing { .. }
            | Geometry::GridLine { .. }
            | Geometry::LevelDatum { .. } => GeometryCategory::Architecture,
            Geometry::Dimension { .. } => GeometryCategory::Annotation,
            Geometry::ImportedMesh { .. } => GeometryCategory::Solid,
        }
    }

    pub fn has_triangles(&self) -> bool {
        !matches!(
            self,
            Geometry::LineCurve { .. }
                | Geometry::PolylineCurve { .. }
                | Geometry::CircleCurve { .. }
                | Geometry::ArcCurve { .. }
                | Geometry::RectangleCurve { .. }
                | Geometry::PolygonCurve { .. }
                | Geometry::Dimension { .. }
                | Geometry::GridLine { .. }
                | Geometry::LevelDatum { .. }
        )
    }

    pub fn has_lines(&self) -> bool {
        matches!(
            self,
            Geometry::LineCurve { .. }
                | Geometry::PolylineCurve { .. }
                | Geometry::CircleCurve { .. }
                | Geometry::ArcCurve { .. }
                | Geometry::RectangleCurve { .. }
                | Geometry::PolygonCurve { .. }
                | Geometry::Dimension { .. }
                | Geometry::GridLine { .. }
                | Geometry::LevelDatum { .. }
                | Geometry::Door { .. }
                | Geometry::Window { .. }
                | Geometry::Room { .. }
                | Geometry::Railing { .. }
        )
    }

    pub fn validate(&self) -> Result<(), String> {
        let check_poly = |poly: &[[f64; 2]], name: &str| {
            if poly.len() < 3 {
                return Err(format!("{name} needs at least 3 points"));
            }
            Ok(())
        };
        match self {
            Geometry::Box {
                width,
                depth,
                height,
                ..
            } => {
                if *width <= 0.0 || *depth <= 0.0 || *height <= 0.0 {
                    return Err("box dimensions must be positive".into());
                }
            }
            Geometry::Sphere { radius, .. }
            | Geometry::Cylinder { radius, .. }
            | Geometry::Cone { radius, .. }
            | Geometry::CircleCurve { radius, .. }
            | Geometry::ArcCurve { radius, .. }
            | Geometry::PolygonCurve { radius, .. }
            | Geometry::Sweep { radius, .. }
            | Geometry::Column { radius, .. }
            | Geometry::Torus { radius, .. } => {
                if *radius <= 0.0 {
                    return Err("radius must be positive".into());
                }
            }
            Geometry::Extrude { polygon, height } => {
                check_poly(polygon, "extrude profile")?;
                if *height <= 0.0 {
                    return Err("extrude height must be positive".into());
                }
            }
            Geometry::Revolve { profile, steps, .. } => {
                if profile.len() < 2 {
                    return Err("revolve profile needs at least 2 points".into());
                }
                if *steps < 3 {
                    return Err("revolve steps must be >= 3".into());
                }
            }
            Geometry::Wall {
                path,
                width,
                height,
            } => {
                if path.len() < 2 {
                    return Err("wall path needs at least 2 points".into());
                }
                if *width <= 0.0 || *height <= 0.0 {
                    return Err("wall width/height must be positive".into());
                }
            }
            Geometry::Stair {
                rise, run, count, ..
            } => {
                if *rise <= 0.0 || *run <= 0.0 || *count == 0 {
                    return Err("stair rise/run/count must be positive".into());
                }
            }
            Geometry::Slab { polygon, height } => {
                check_poly(polygon, "slab polygon")?;
                if *height <= 0.0 {
                    return Err("slab height must be positive".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryCategory {
    Primitive,
    Sketch,
    Solid,
    Architecture,
    Annotation,
    Csg,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    pub id: EntityId,
    pub name: String,
    pub layer: EntityId,
    pub visible: bool,
    pub locked: bool,
    pub color: Option<Color>,
    pub transform: Transform,
    pub kind: Geometry,
    pub material: Option<String>,
}

impl Entity {
    pub fn new(id: EntityId, name: String, layer: EntityId, kind: Geometry) -> Self {
        Self {
            id,
            name,
            layer,
            visible: true,
            locked: false,
            color: None,
            transform: Transform::default(),
            kind,
            material: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityData {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub category: GeometryCategory,
    pub layer: String,
    pub visible: bool,
    pub locked: bool,
    pub color: Option<[f32; 4]>,
    pub transform: Transform,
    pub geometry: Geometry,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
}
