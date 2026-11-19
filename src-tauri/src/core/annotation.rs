#![allow(dead_code)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::core::units::LengthUnit;
use crate::core::{EntityId, Transform};

pub const TOLERANCE: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimensionType {
    Linear,
    LinearAligned,
    LinearRotated,
    LinearProjected,
    Angular,
    Radial,
    Ordinate,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArrowheadStyle {
    Closed,
    Open,
    Dot,
    Slash,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextStyle {
    Regular,
    Bold,
    Italic,
    Underlined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextPlacement {
    #[default]
    AboveLine,
    Inline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeaderStyle {
    Solid,
    Dashed,
    Dotted,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineType {
    Solid,
    Dashed,
    Dotted,
    DashDot,
}

pub fn length_unit_factor(unit: LengthUnit) -> f64 {
    match unit {
        LengthUnit::Millimeter => 1.0,
        LengthUnit::Centimeter => 10.0,
        LengthUnit::Meter => 1000.0,
        LengthUnit::Inch => 25.4,
        LengthUnit::Foot => 304.8,
    }
}

pub fn length_unit_abbreviation(unit: LengthUnit) -> &'static str {
    match unit {
        LengthUnit::Millimeter => "mm",
        LengthUnit::Centimeter => "cm",
        LengthUnit::Meter => "m",
        LengthUnit::Inch => "in",
        LengthUnit::Foot => "ft",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionStyle {
    pub id: String,
    pub name: String,
    pub color: [f32; 4],
    pub line_width: f32,
    pub arrowhead: ArrowheadStyle,
    pub arrow_size: f64,
    pub text_style: TextStyle,
    pub text_size: f64,
    pub units: Option<String>,
    pub precision: u32,
    pub prefix: String,
    pub suffix: String,
    pub show_units: bool,
    pub show_units_flag: bool,
    pub scale_factor: f64,
    pub dim_scale: f64,
    pub override_dimscale: bool,
    pub leader_arrow: bool,
    pub leader_style: LeaderStyle,
    pub extension_line: bool,
    pub extension_length: f64,
    #[serde(default)]
    pub unit: LengthUnit,
    #[serde(default = "default_extension_line_offset")]
    pub extension_line_offset: f64,
    #[serde(default)]
    pub text_placement: TextPlacement,
}

fn default_extension_line_offset() -> f64 {
    1.0
}

impl Default for DimensionStyle {
    fn default() -> Self {
        Self {
            id: "style-default".to_string(),
            name: "default".to_string(),
            color: [0.62, 0.62, 0.65, 1.0],
            line_width: 1.0,
            arrowhead: ArrowheadStyle::Closed,
            arrow_size: 3.0,
            text_style: TextStyle::Regular,
            text_size: 3.5,
            units: None,
            precision: 2,
            prefix: String::new(),
            suffix: String::new(),
            show_units: true,
            show_units_flag: true,
            scale_factor: 1.0,
            dim_scale: 1.0,
            override_dimscale: false,
            leader_arrow: false,
            leader_style: LeaderStyle::Solid,
            extension_line: true,
            extension_length: 2.0,
            unit: LengthUnit::Millimeter,
            extension_line_offset: 1.0,
            text_placement: TextPlacement::AboveLine,
        }
    }
}

impl DimensionStyle {
    pub fn new(name: String) -> Self {
        Self {
            id: format!("style-{}", name.to_lowercase().replace(' ', "-")),
            name,
            ..Self::default()
        }
    }

    pub fn format_value(&self, value: f64) -> String {
        let p = self.precision.min(12) as usize;
        let display = value * self.scale_factor / length_unit_factor(self.unit);
        let mut body = format!("{:.*}", p, display);
        if self.show_units {
            body.push(' ');
            body.push_str(
                self.units
                    .as_deref()
                    .unwrap_or(length_unit_abbreviation(self.unit)),
            );
        }
        format!("{}{}{}", self.prefix, body, self.suffix)
    }

    pub fn format_angle(&self, degrees: f64) -> String {
        let p = self.precision.min(12) as usize;
        let mut body = format!("{:.*}", p, degrees);
        if self.show_units {
            body.push('°');
        }
        format!("{}{}{}", self.prefix, body, self.suffix)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionStyleRegistry {
    styles: BTreeMap<String, DimensionStyle>,
}

impl Default for DimensionStyleRegistry {
    fn default() -> Self {
        let style = DimensionStyle::default();
        Self {
            styles: BTreeMap::from([(style.name.clone(), style)]),
        }
    }
}

impl DimensionStyleRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, name: &str) -> Option<&DimensionStyle> {
        self.styles.get(name)
    }

    pub fn get_or_default(&self, name: &str) -> DimensionStyle {
        self.styles.get(name).cloned().unwrap_or_default()
    }

    pub fn insert(&mut self, style: DimensionStyle) -> Option<DimensionStyle> {
        self.styles.insert(style.name.clone(), style)
    }

    pub fn remove(&mut self, name: &str) -> Option<DimensionStyle> {
        self.styles.remove(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.styles.contains_key(name)
    }

    pub fn names(&self) -> Vec<String> {
        self.styles.keys().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.styles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.styles.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &DimensionStyle)> {
        self.styles.iter()
    }
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn normalize3(a: [f64; 3]) -> Option<[f64; 3]> {
    let len = len3(a);
    if len < TOLERANCE {
        None
    } else {
        Some(scale3(a, 1.0 / len))
    }
}

fn mid3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    scale3(add3(a, b), 0.5)
}

fn normalize_degrees(deg: f64) -> f64 {
    let d = deg.rem_euclid(360.0);
    if d < TOLERANCE || d > 360.0 - TOLERANCE {
        0.0
    } else if (d - 90.0).abs() < TOLERANCE {
        90.0
    } else if (d - 180.0).abs() < TOLERANCE {
        180.0
    } else if (d - 270.0).abs() < TOLERANCE {
        270.0
    } else {
        d
    }
}

pub fn linear_distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    len3(sub3(b, a))
}

pub fn aligned_distance(a: [f64; 3], b: [f64; 3], reference: [f64; 3]) -> Result<f64, String> {
    let dir = normalize3(reference).ok_or_else(|| "degenerate reference direction".to_string())?;
    Ok(dot3(sub3(b, a), dir).abs())
}

pub fn rotated_distance(
    a: [f64; 3],
    b: [f64; 3],
    normal: [f64; 3],
    angle_deg: f64,
) -> Result<f64, String> {
    let n = normalize3(normal).ok_or_else(|| "degenerate plane normal".to_string())?;
    let delta = sub3(b, a);
    if len3(delta) < TOLERANCE {
        return Ok(0.0);
    }
    let axis = if n[0].abs() <= n[1].abs() && n[0].abs() <= n[2].abs() {
        [1.0, 0.0, 0.0]
    } else if n[1].abs() <= n[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let e1 = normalize3(sub3(axis, scale3(n, dot3(axis, n))))
        .ok_or_else(|| "degenerate plane normal".to_string())?;
    let e2 = cross3(n, e1);
    let theta = angle_deg.to_radians();
    let u = add3(scale3(e1, theta.cos()), scale3(e2, theta.sin()));
    Ok(dot3(delta, u).abs())
}

pub fn angle_between_directions(
    u: [f64; 3],
    v: [f64; 3],
    normal: Option<[f64; 3]>,
) -> Result<f64, String> {
    let uu = normalize3(u).ok_or_else(|| "degenerate direction u".to_string())?;
    let vv = normalize3(v).ok_or_else(|| "degenerate direction v".to_string())?;
    let cos = dot3(uu, vv).clamp(-1.0, 1.0);
    match normal {
        None => {
            let deg = cos.acos().to_degrees();
            if deg > 180.0 - TOLERANCE {
                Ok(180.0)
            } else if deg < TOLERANCE {
                Ok(0.0)
            } else {
                Ok(deg)
            }
        }
        Some(n) => {
            let nn = normalize3(n).ok_or_else(|| "degenerate reference normal".to_string())?;
            let sin = dot3(nn, cross3(uu, vv));
            Ok(normalize_degrees(sin.atan2(cos).to_degrees()))
        }
    }
}

pub fn circumradius(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Result<f64, String> {
    let ab = linear_distance(a, b);
    let bc = linear_distance(b, c);
    let ca = linear_distance(c, a);
    let twice_area = len3(cross3(sub3(b, a), sub3(c, a)));
    if twice_area < TOLERANCE {
        return Err("circumradius points are collinear or coincident".to_string());
    }
    Ok(ab * bc * ca / (2.0 * twice_area))
}

pub fn ordinate_value(
    point: [f64; 3],
    origin: [f64; 3],
    direction: [f64; 3],
) -> Result<f64, String> {
    let dir = normalize3(direction).ok_or_else(|| "degenerate ordinate direction".to_string())?;
    Ok(dot3(sub3(point, origin), dir))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinearDimension {
    pub start: [f64; 3],
    pub end: [f64; 3],
    pub offset_dir: [f64; 3],
    pub offset: f64,
}

impl LinearDimension {
    pub fn build(
        start: [f64; 3],
        end: [f64; 3],
        offset_dir: [f64; 3],
        offset: f64,
        style: &DimensionStyle,
    ) -> Result<DimensionGeometry, String> {
        Self {
            start,
            end,
            offset_dir,
            offset,
        }
        .to_geometry(style)
    }

    pub fn to_geometry(&self, style: &DimensionStyle) -> Result<DimensionGeometry, String> {
        let delta = sub3(self.end, self.start);
        let dist = len3(delta);
        if dist < TOLERANCE {
            return Err("linear dimension points are coincident".to_string());
        }
        let dir = scale3(delta, 1.0 / dist);
        let n =
            normalize3(self.offset_dir).ok_or_else(|| "degenerate offset direction".to_string())?;
        if len3(cross3(n, dir)) < TOLERANCE {
            return Err("offset direction must not be parallel to the measured line".to_string());
        }
        let offset = self.offset.max(0.0);
        let gap = style.extension_line_offset.max(0.0);
        let overshoot = style.extension_length.max(0.0);
        let arrow = style.arrow_size.max(0.0);

        let line_start = add3(self.start, scale3(n, offset));
        let line_end = add3(self.end, scale3(n, offset));

        let extension_lines = vec![
            (
                add3(self.start, scale3(n, gap)),
                add3(self.start, scale3(n, (offset + overshoot).max(gap))),
            ),
            (
                add3(self.end, scale3(n, gap)),
                add3(self.end, scale3(n, (offset + overshoot).max(gap))),
            ),
        ];

        let (arrow_tips, arrow_bases) = if arrow <= 0.0 {
            (Vec::new(), Vec::new())
        } else if dist > 2.0 * arrow {
            (
                vec![line_start, line_end],
                vec![
                    add3(line_start, scale3(dir, arrow)),
                    add3(line_end, scale3(dir, -arrow)),
                ],
            )
        } else {
            (
                vec![line_start, line_end],
                vec![
                    add3(line_start, scale3(dir, -arrow)),
                    add3(line_end, scale3(dir, arrow)),
                ],
            )
        };

        let text_midpoint = match style.text_placement {
            TextPlacement::Inline => mid3(line_start, line_end),
            TextPlacement::AboveLine => add3(
                mid3(line_start, line_end),
                scale3(n, style.text_size.max(0.0) * 0.75),
            ),
        };

        Ok(DimensionGeometry {
            dimension_type: DimensionType::Linear,
            start: self.start,
            end: self.end,
            ref_point: None,
            angular_ref_points: None,
            radial_center: None,
            radial_value: None,
            ordinate_ref: None,
            ordinate_origin: None,
            style_id: Some(style.id.clone()),
            custom_data: None,
            leader_start: None,
            leader_end: None,
            value: dist,
            text: Some(style.format_value(dist)),
            extension_lines,
            dimension_line: vec![line_start, line_end],
            arrow_tips,
            arrow_bases,
            text_midpoint,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AngularDimension {
    pub vertex: [f64; 3],
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub radius: f64,
}

impl AngularDimension {
    pub fn build(
        vertex: [f64; 3],
        a: [f64; 3],
        b: [f64; 3],
        radius: f64,
        style: &DimensionStyle,
    ) -> Result<DimensionGeometry, String> {
        Self {
            vertex,
            a,
            b,
            radius,
        }
        .to_geometry(style)
    }

    pub fn to_geometry(&self, style: &DimensionStyle) -> Result<DimensionGeometry, String> {
        if self.radius < TOLERANCE {
            return Err("angular dimension radius must be positive".to_string());
        }
        let ua = normalize3(sub3(self.a, self.vertex))
            .ok_or_else(|| "degenerate angular ray a".to_string())?;
        let ub = normalize3(sub3(self.b, self.vertex))
            .ok_or_else(|| "degenerate angular ray b".to_string())?;
        let normal =
            normalize3(cross3(ua, ub)).ok_or_else(|| "angular rays are collinear".to_string())?;
        let sweep = dot3(ua, ub).clamp(-1.0, 1.0).acos();
        let sweep_deg = sweep.to_degrees();

        let radius = self.radius;
        let gap = style.extension_line_offset.max(0.0);
        let overshoot = style.extension_length.max(0.0);
        let arrow = style.arrow_size.max(0.0);

        let segments = ((sweep_deg / 5.0).ceil() as usize).clamp(8, 64);
        let mut dimension_line = Vec::with_capacity(segments + 1);
        for i in 0..=segments {
            let angle = sweep * i as f64 / segments as f64;
            let point =
                Transform::from_axis_angle(normal, angle).transform_point(scale3(ua, radius));
            dimension_line.push(add3(self.vertex, point));
        }

        let extension_lines = vec![
            (
                add3(self.vertex, scale3(ua, gap.min(radius * 0.5))),
                add3(self.vertex, scale3(ua, radius + overshoot)),
            ),
            (
                add3(self.vertex, scale3(ub, gap.min(radius * 0.5))),
                add3(self.vertex, scale3(ub, radius + overshoot)),
            ),
        ];

        let (arrow_tips, arrow_bases) = if arrow <= 0.0 {
            (Vec::new(), Vec::new())
        } else {
            let tip_start = add3(self.vertex, scale3(ua, radius));
            let tip_end = add3(self.vertex, scale3(ub, radius));
            let delta = (arrow / radius).min(sweep * 0.49);
            let base_start = add3(
                self.vertex,
                Transform::from_axis_angle(normal, delta).transform_point(scale3(ua, radius)),
            );
            let base_end = add3(
                self.vertex,
                Transform::from_axis_angle(normal, -delta).transform_point(scale3(ub, radius)),
            );
            (vec![tip_start, tip_end], vec![base_start, base_end])
        };

        let mid_dir = Transform::from_axis_angle(normal, sweep * 0.5).transform_point(ua);
        let lift = match style.text_placement {
            TextPlacement::Inline => 0.0,
            TextPlacement::AboveLine => style.text_size.max(0.0) * 0.75,
        };
        let text_midpoint = add3(self.vertex, scale3(mid_dir, radius + lift));

        Ok(DimensionGeometry {
            dimension_type: DimensionType::Angular,
            start: self.a,
            end: self.b,
            ref_point: None,
            angular_ref_points: Some((self.a, self.b)),
            radial_center: None,
            radial_value: None,
            ordinate_ref: None,
            ordinate_origin: None,
            style_id: Some(style.id.clone()),
            custom_data: None,
            leader_start: None,
            leader_end: None,
            value: sweep_deg,
            text: Some(style.format_angle(sweep_deg)),
            extension_lines,
            dimension_line,
            arrow_tips,
            arrow_bases,
            text_midpoint,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadialDimension {
    pub center: [f64; 3],
    pub rim: [f64; 3],
}

impl RadialDimension {
    pub fn build(
        center: [f64; 3],
        rim: [f64; 3],
        style: &DimensionStyle,
    ) -> Result<DimensionGeometry, String> {
        Self { center, rim }.to_geometry(style)
    }

    pub fn to_geometry(&self, style: &DimensionStyle) -> Result<DimensionGeometry, String> {
        let delta = sub3(self.rim, self.center);
        let radius = len3(delta);
        if radius < TOLERANCE {
            return Err("radial dimension rim must differ from center".to_string());
        }
        let u = scale3(delta, 1.0 / radius);
        let overshoot = style.extension_length.max(0.0);
        let arrow = style.arrow_size.max(0.0);

        let line_end = add3(self.rim, scale3(u, overshoot));
        let (arrow_tips, arrow_bases) = if arrow <= 0.0 {
            (Vec::new(), Vec::new())
        } else {
            (vec![self.rim], vec![add3(self.rim, scale3(u, -arrow))])
        };
        let text_midpoint = mid3(self.center, line_end);

        Ok(DimensionGeometry {
            dimension_type: DimensionType::Radial,
            start: self.center,
            end: self.rim,
            ref_point: None,
            angular_ref_points: None,
            radial_center: Some(self.center),
            radial_value: Some(radius),
            ordinate_ref: None,
            ordinate_origin: None,
            style_id: Some(style.id.clone()),
            custom_data: None,
            leader_start: None,
            leader_end: None,
            value: radius,
            text: Some(format!("R{}", style.format_value(radius))),
            extension_lines: Vec::new(),
            dimension_line: vec![self.center, line_end],
            arrow_tips,
            arrow_bases,
            text_midpoint,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionGeometry {
    pub dimension_type: DimensionType,
    pub start: [f64; 3],
    pub end: [f64; 3],
    pub ref_point: Option<[f64; 3]>,
    pub angular_ref_points: Option<([f64; 3], [f64; 3])>,
    pub radial_center: Option<[f64; 3]>,
    pub radial_value: Option<f64>,
    pub ordinate_ref: Option<([f64; 3], [f64; 3])>,
    pub ordinate_origin: Option<[f64; 3]>,
    pub style_id: Option<String>,
    pub custom_data: Option<serde_json::Value>,
    pub leader_start: Option<[f64; 3]>,
    pub leader_end: Option<[f64; 3]>,
    #[serde(default)]
    pub value: f64,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub extension_lines: Vec<([f64; 3], [f64; 3])>,
    #[serde(default)]
    pub dimension_line: Vec<[f64; 3]>,
    #[serde(default)]
    pub arrow_tips: Vec<[f64; 3]>,
    #[serde(default)]
    pub arrow_bases: Vec<[f64; 3]>,
    #[serde(default)]
    pub text_midpoint: [f64; 3],
}

impl Default for DimensionGeometry {
    fn default() -> Self {
        Self {
            dimension_type: DimensionType::Linear,
            start: [0.0; 3],
            end: [0.0; 3],
            ref_point: None,
            angular_ref_points: None,
            radial_center: None,
            radial_value: None,
            ordinate_ref: None,
            ordinate_origin: None,
            style_id: None,
            custom_data: None,
            leader_start: None,
            leader_end: None,
            value: 0.0,
            text: None,
            extension_lines: Vec::new(),
            dimension_line: Vec::new(),
            arrow_tips: Vec::new(),
            arrow_bases: Vec::new(),
            text_midpoint: [0.0; 3],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtensionLine {
    pub start: [f64; 3],
    pub end: [f64; 3],
    pub color: [f32; 4],
    pub line_width: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arrow {
    pub tip: [f64; 3],
    pub wing1: [f64; 3],
    pub wing2: [f64; 3],
    pub color: [f32; 4],
    pub line_width: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnnotationLayer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub color: [f32; 4],
    pub line_type: LineType,
    pub line_weight: f32,
    pub auto_number: bool,
    pub dimension_prefix: String,
    pub dimension_suffix: String,
}

impl AnnotationLayer {
    pub const DEFAULT_ID: &str = "layer-dimensions";

    pub fn new(name: String) -> Self {
        Self {
            id: format!("layer-{}", name.to_lowercase().replace(' ', "-")),
            name,
            visible: true,
            locked: false,
            color: [0.36, 0.55, 0.98, 1.0],
            line_type: LineType::Solid,
            line_weight: 1.0,
            auto_number: false,
            dimension_prefix: String::new(),
            dimension_suffix: String::new(),
        }
    }

    pub fn default_layer() -> Self {
        Self::new("Dimensions".to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AnnotationKind {
    Linear(LinearDimension),
    Angular(AngularDimension),
    Radial(RadialDimension),
}

impl AnnotationKind {
    pub fn dimension_type(&self) -> DimensionType {
        match self {
            AnnotationKind::Linear(_) => DimensionType::Linear,
            AnnotationKind::Angular(_) => DimensionType::Angular,
            AnnotationKind::Radial(_) => DimensionType::Radial,
        }
    }

    pub fn measure(&self) -> Result<f64, String> {
        match self {
            AnnotationKind::Linear(dim) => Ok(linear_distance(dim.start, dim.end)),
            AnnotationKind::Angular(dim) => {
                angle_between_directions(sub3(dim.a, dim.vertex), sub3(dim.b, dim.vertex), None)
            }
            AnnotationKind::Radial(dim) => {
                let radius = linear_distance(dim.center, dim.rim);
                if radius < TOLERANCE {
                    Err("radial dimension rim must differ from center".to_string())
                } else {
                    Ok(radius)
                }
            }
        }
    }

    pub fn to_geometry(&self, style: &DimensionStyle) -> Result<DimensionGeometry, String> {
        match self {
            AnnotationKind::Linear(dim) => dim.to_geometry(style),
            AnnotationKind::Angular(dim) => dim.to_geometry(style),
            AnnotationKind::Radial(dim) => dim.to_geometry(style),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Annotation {
    pub id: EntityId,
    pub label: String,
    pub kind: AnnotationKind,
    pub style: String,
    #[serde(default = "default_layer_id")]
    pub layer: String,
    pub visible: bool,
    pub locked: bool,
}

fn default_layer_id() -> String {
    AnnotationLayer::DEFAULT_ID.to_string()
}

impl Annotation {
    pub fn new(label: String, kind: AnnotationKind, style: String) -> Self {
        Self {
            id: EntityId::new(),
            label,
            kind,
            style,
            layer: AnnotationLayer::DEFAULT_ID.to_string(),
            visible: true,
            locked: false,
        }
    }

    pub fn measure(&self) -> Result<f64, String> {
        self.kind.measure()
    }

    pub fn to_geometry(
        &self,
        styles: &DimensionStyleRegistry,
    ) -> Result<DimensionGeometry, String> {
        let style = styles.get_or_default(&self.style);
        self.kind.to_geometry(&style)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionAnnotation {
    pub id: String,
    pub name: String,
    pub layer: String,
    pub visible: bool,
    pub locked: bool,
    pub color: Option<[f32; 4]>,
    pub geometry: DimensionGeometry,
    pub extension_line: Option<ExtensionLine>,
    pub arrow: Option<Arrow>,
    pub text: Option<String>,
    pub units: Option<String>,
    pub precision: u32,
    pub style_id: Option<String>,
    pub group_id: Option<String>,
    pub dimension_entity_id: Option<String>,
    pub ordinate_entity_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnnotationGroup {
    pub id: String,
    pub name: String,
    pub layer: String,
    pub visible: bool,
    pub locked: bool,
    pub color: Option<[f32; 4]>,
    pub group_type: GroupType,
    pub entities: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupType {
    Reference,
    Dimension,
    All,
    Selection,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnnotationRegistry {
    pub styles: DimensionStyleRegistry,
    pub layers: BTreeMap<String, AnnotationLayer>,
    pub annotations: BTreeMap<EntityId, Annotation>,
}

impl Default for AnnotationRegistry {
    fn default() -> Self {
        let layer = AnnotationLayer::default_layer();
        Self {
            styles: DimensionStyleRegistry::default(),
            layers: BTreeMap::from([(layer.id.clone(), layer)]),
            annotations: BTreeMap::new(),
        }
    }
}

impl AnnotationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_layer(&mut self, layer: AnnotationLayer) {
        self.layers.insert(layer.id.clone(), layer);
    }

    pub fn remove_layer(&mut self, id: &str) -> Option<AnnotationLayer> {
        self.layers.remove(id)
    }

    pub fn set_layer_visible(&mut self, id: &str, visible: bool) -> bool {
        self.layers
            .get_mut(id)
            .map(|layer| layer.visible = visible)
            .is_some()
    }

    pub fn add_annotation(&mut self, annotation: Annotation) -> Result<EntityId, String> {
        if !self.styles.contains(&annotation.style) {
            return Err(format!("unknown dimension style '{}'", annotation.style));
        }
        if !self.layers.contains_key(&annotation.layer) {
            return Err(format!("unknown annotation layer '{}'", annotation.layer));
        }
        let id = annotation.id;
        self.annotations.insert(id, annotation);
        Ok(id)
    }

    pub fn remove_annotation(&mut self, id: &EntityId) -> Option<Annotation> {
        self.annotations.remove(id)
    }

    pub fn set_visible(&mut self, id: &EntityId, visible: bool) {
        if let Some(annotation) = self.annotations.get_mut(id) {
            annotation.visible = visible;
        }
    }

    pub fn set_locked(&mut self, id: &EntityId, locked: bool) {
        if let Some(annotation) = self.annotations.get_mut(id) {
            annotation.locked = locked;
        }
    }

    pub fn annotation(&self, id: &EntityId) -> Option<&Annotation> {
        self.annotations.get(id)
    }

    pub fn measure(&self, id: &EntityId) -> Result<f64, String> {
        self.annotations
            .get(id)
            .ok_or_else(|| format!("unknown annotation {id}"))?
            .measure()
    }

    pub fn build_geometry(&self, id: &EntityId) -> Result<DimensionGeometry, String> {
        let annotation = self
            .annotations
            .get(id)
            .ok_or_else(|| format!("unknown annotation {id}"))?;
        annotation.to_geometry(&self.styles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f64 = 1e-9;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < TOL,
            "expected {expected}, got {actual}"
        );
    }

    fn assert_v3(actual: [f64; 3], expected: [f64; 3]) {
        for i in 0..3 {
            assert_close(actual[i], expected[i]);
        }
    }

    #[test]
    fn linear_distance_measures_345_triangle() {
        assert_close(linear_distance([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]), 5.0);
        assert_close(linear_distance([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]), 0.0);
        assert_close(linear_distance([0.0, 0.0, 0.0], [0.0, -3.0, 4.0]), 5.0);
    }

    #[test]
    fn aligned_distance_projects_onto_reference_direction() {
        let a = [0.0, 0.0, 0.0];
        let b = [3.0, 4.0, 0.0];
        assert_close(aligned_distance(a, b, [1.0, 0.0, 0.0]).unwrap(), 3.0);
        assert_close(aligned_distance(a, b, [0.0, 1.0, 0.0]).unwrap(), 4.0);
        assert_close(aligned_distance(a, b, [2.0, 0.0, 0.0]).unwrap(), 3.0);
        assert!(aligned_distance(a, b, [0.0, 0.0, 0.0]).is_err());
    }

    #[test]
    fn rotated_distance_projects_onto_in_plane_direction() {
        let a = [0.0, 0.0, 0.0];
        let b = [1.0, 1.0, 0.0];
        assert_close(rotated_distance(a, b, [0.0, 0.0, 1.0], 0.0).unwrap(), 1.0);
        assert_close(rotated_distance(a, b, [0.0, 0.0, 1.0], 90.0).unwrap(), 1.0);
        assert_close(
            rotated_distance(a, b, [0.0, 0.0, 1.0], 45.0).unwrap(),
            2.0f64.sqrt(),
        );
        assert_close(rotated_distance(a, a, [0.0, 0.0, 1.0], 30.0).unwrap(), 0.0);
        assert!(rotated_distance(a, b, [0.0, 0.0, 0.0], 45.0).is_err());
    }

    #[test]
    fn angle_between_directions_unsigned_and_oriented() {
        assert_close(
            angle_between_directions([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], None).unwrap(),
            90.0,
        );
        assert_close(
            angle_between_directions([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], Some([0.0, 0.0, 1.0]))
                .unwrap(),
            90.0,
        );
        assert_close(
            angle_between_directions([1.0, 0.0, 0.0], [2.0, 0.0, 0.0], None).unwrap(),
            0.0,
        );
        assert_close(
            angle_between_directions([1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], None).unwrap(),
            180.0,
        );
        assert_close(
            angle_between_directions([1.0, 0.0, 0.0], [0.0, -1.0, 0.0], Some([0.0, 0.0, 1.0]))
                .unwrap(),
            270.0,
        );
        assert!(
            angle_between_directions([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], None).is_err(),
            "degenerate direction must error"
        );
    }

    #[test]
    fn circumradius_of_right_triangle_is_half_hypotenuse() {
        assert_close(
            circumradius([0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 4.0, 0.0]).unwrap(),
            2.5,
        );
        assert_close(
            circumradius(
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.5, 3.0f64.sqrt() / 2.0, 0.0],
            )
            .unwrap(),
            1.0 / 3.0f64.sqrt(),
        );
        assert!(circumradius([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]).is_err());
        assert!(circumradius([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]).is_err());
    }

    #[test]
    fn ordinate_value_is_signed_projection() {
        let origin = [1.0, 2.0, 3.0];
        let point = [4.0, 2.0, 3.0];
        assert_close(ordinate_value(point, origin, [1.0, 0.0, 0.0]).unwrap(), 3.0);
        assert_close(
            ordinate_value(point, origin, [-1.0, 0.0, 0.0]).unwrap(),
            -3.0,
        );
        assert_close(ordinate_value(point, origin, [5.0, 0.0, 0.0]).unwrap(), 3.0);
        assert!(ordinate_value(point, origin, [0.0, 0.0, 0.0]).is_err());
    }

    #[test]
    fn default_style_uses_millimeters_and_above_line_text() {
        let style = DimensionStyle::default();
        assert_eq!(style.unit, LengthUnit::Millimeter);
        assert_eq!(style.precision, 2);
        assert_eq!(style.text_placement, TextPlacement::AboveLine);
        assert_eq!(style.name, "default");
        assert_close(DimensionStyle::default().arrow_size, 3.0);
    }

    #[test]
    fn format_value_converts_units_and_precision() {
        let mut style = DimensionStyle::default();
        assert_eq!(style.format_value(20.0), "20.00 mm");
        style.unit = LengthUnit::Meter;
        assert_eq!(style.format_value(2000.0), "2.00 m");
        style.unit = LengthUnit::Inch;
        assert_eq!(style.format_value(25.4), "1.00 in");
        assert_eq!(style.format_angle(90.0), "90.00°");
        style.unit = LengthUnit::Millimeter;
        style.prefix = "≈ ".to_string();
        style.suffix = " max".to_string();
        style.show_units = false;
        assert_eq!(style.format_value(12.3456), "≈ 12.35 max");
        assert_eq!(style.format_angle(90.0), "≈ 90.00 max");
    }

    #[test]
    fn linear_dimension_build_places_geometry_correctly() {
        let style = DimensionStyle::default();
        let geom = LinearDimension::build(
            [0.0, 0.0, 0.0],
            [20.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            10.0,
            &style,
        )
        .unwrap();

        assert_eq!(geom.dimension_type, DimensionType::Linear);
        assert_close(geom.value, 20.0);
        assert_eq!(geom.text.as_deref(), Some("20.00 mm"));

        assert_eq!(geom.dimension_line.len(), 2);
        assert_v3(geom.dimension_line[0], [0.0, 10.0, 0.0]);
        assert_v3(geom.dimension_line[1], [20.0, 10.0, 0.0]);

        assert_eq!(geom.arrow_tips.len(), 2);
        assert_v3(geom.arrow_tips[0], [0.0, 10.0, 0.0]);
        assert_v3(geom.arrow_tips[1], [20.0, 10.0, 0.0]);
        assert_v3(geom.arrow_bases[0], [3.0, 10.0, 0.0]);
        assert_v3(geom.arrow_bases[1], [17.0, 10.0, 0.0]);

        assert_eq!(geom.extension_lines.len(), 2);
        assert_v3(geom.extension_lines[0].0, [0.0, 1.0, 0.0]);
        assert_v3(geom.extension_lines[0].1, [0.0, 12.0, 0.0]);
        assert_v3(geom.extension_lines[1].0, [20.0, 1.0, 0.0]);
        assert_v3(geom.extension_lines[1].1, [20.0, 12.0, 0.0]);

        assert_v3(geom.text_midpoint, [10.0, 10.0 + 3.5 * 0.75, 0.0]);

        let mut inline_style = style.clone();
        inline_style.text_placement = TextPlacement::Inline;
        let inline = LinearDimension::build(
            [0.0, 0.0, 0.0],
            [20.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            10.0,
            &inline_style,
        )
        .unwrap();
        assert_v3(inline.text_midpoint, [10.0, 10.0, 0.0]);
    }

    #[test]
    fn linear_dimension_build_rejects_degenerate_inputs() {
        let style = DimensionStyle::default();
        assert!(
            LinearDimension::build(
                [1.0, 1.0, 1.0],
                [1.0, 1.0, 1.0],
                [0.0, 1.0, 0.0],
                1.0,
                &style
            )
            .is_err()
        );
        assert!(
            LinearDimension::build(
                [0.0, 0.0, 0.0],
                [20.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                1.0,
                &style
            )
            .is_err()
        );
        assert!(
            LinearDimension::build(
                [0.0, 0.0, 0.0],
                [20.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                1.0,
                &style
            )
            .is_err()
        );
        let cramped = LinearDimension::build(
            [0.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            10.0,
            &style,
        )
        .unwrap();
        assert_v3(cramped.arrow_bases[0], [-3.0, 10.0, 0.0]);
        assert_v3(cramped.arrow_bases[1], [7.0, 10.0, 0.0]);
        let mut bare = style.clone();
        bare.arrow_size = 0.0;
        let bare_geom = LinearDimension::build(
            [0.0, 0.0, 0.0],
            [20.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            10.0,
            &bare,
        )
        .unwrap();
        assert!(bare_geom.arrow_tips.is_empty() && bare_geom.arrow_bases.is_empty());
    }

    #[test]
    fn angular_dimension_build_sweeps_arc() {
        let style = DimensionStyle::default();
        let geom = AngularDimension::build(
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            1.0,
            &style,
        )
        .unwrap();

        assert_eq!(geom.dimension_type, DimensionType::Angular);
        assert_close(geom.value, 90.0);
        assert_eq!(geom.text.as_deref(), Some("90.00°"));

        assert_v3(geom.dimension_line[0], [1.0, 0.0, 0.0]);
        let last = geom.dimension_line[geom.dimension_line.len() - 1];
        assert_v3(last, [0.0, 1.0, 0.0]);

        let r_text = 1.0 + 3.5 * 0.75;
        let expected = r_text * std::f64::consts::FRAC_1_SQRT_2;
        assert_v3(geom.text_midpoint, [expected, expected, 0.0]);

        assert_eq!(geom.arrow_tips.len(), 2);
        assert_v3(geom.arrow_tips[0], [1.0, 0.0, 0.0]);
        assert_v3(geom.arrow_tips[1], [0.0, 1.0, 0.0]);
        assert_close(len3(geom.arrow_bases[0]), 1.0);
        assert_close(len3(geom.arrow_bases[1]), 1.0);
        let delta = 0.49 * std::f64::consts::FRAC_PI_2;
        let chord = 2.0 * (delta / 2.0).sin();
        assert_close(
            linear_distance(geom.arrow_tips[0], geom.arrow_bases[0]),
            chord,
        );
    }

    #[test]
    fn angular_dimension_arrow_length_follows_style() {
        let style = DimensionStyle::default();
        let geom = AngularDimension::build(
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [0.0, 10.0, 0.0],
            10.0,
            &style,
        )
        .unwrap();
        let chord = 2.0 * 10.0 * (3.0f64 / 10.0 / 2.0).sin();
        assert_close(
            linear_distance(geom.arrow_tips[0], geom.arrow_bases[0]),
            chord,
        );
        assert_close(
            linear_distance(geom.arrow_tips[1], geom.arrow_bases[1]),
            chord,
        );
    }

    #[test]
    fn angular_dimension_build_rejects_collinear_rays() {
        let style = DimensionStyle::default();
        assert!(
            AngularDimension::build(
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                1.0,
                &style
            )
            .is_err()
        );
        assert!(
            AngularDimension::build(
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [2.0, 0.0, 0.0],
                1.0,
                &style
            )
            .is_err()
        );
        assert!(
            AngularDimension::build(
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                0.0,
                &style
            )
            .is_err()
        );
    }

    #[test]
    fn radial_dimension_build_measures_radius() {
        let style = DimensionStyle::default();
        let geom = RadialDimension::build([0.0, 0.0, 0.0], [5.0, 0.0, 0.0], &style).unwrap();

        assert_eq!(geom.dimension_type, DimensionType::Radial);
        assert_close(geom.value, 5.0);
        assert_eq!(geom.radial_center, Some([0.0, 0.0, 0.0]));
        assert_eq!(geom.radial_value, Some(5.0));
        assert_eq!(geom.text.as_deref(), Some("R5.00 mm"));

        assert_eq!(geom.dimension_line.len(), 2);
        assert_v3(geom.dimension_line[0], [0.0, 0.0, 0.0]);
        assert_v3(geom.dimension_line[1], [7.0, 0.0, 0.0]);
        assert_v3(geom.arrow_tips[0], [5.0, 0.0, 0.0]);
        assert_v3(geom.arrow_bases[0], [2.0, 0.0, 0.0]);
        assert_v3(geom.text_midpoint, [3.5, 0.0, 0.0]);
        assert!(geom.extension_lines.is_empty());

        assert!(RadialDimension::build([1.0, 1.0, 1.0], [1.0, 1.0, 1.0], &style).is_err());
    }

    #[test]
    fn style_registry_round_trip() {
        let mut registry = DimensionStyleRegistry::new();
        assert!(registry.contains("default"));
        assert_eq!(registry.len(), 1);

        let mut structural = DimensionStyle::new("Structural".to_string());
        structural.unit = LengthUnit::Inch;
        structural.precision = 3;
        structural.arrow_size = 4.0;
        registry.insert(structural.clone());
        assert_eq!(registry.len(), 2);

        let fetched = registry.get("Structural").unwrap();
        assert_eq!(*fetched, structural);
        assert_eq!(fetched.unit, LengthUnit::Inch);
        assert_close(fetched.arrow_size, 4.0);

        assert!(registry.get("missing").is_none());
        assert_eq!(
            registry.get_or_default("missing"),
            DimensionStyle::default()
        );

        let removed = registry.remove("Structural");
        assert_eq!(removed, Some(structural.clone()));
        assert!(registry.get("Structural").is_none());

        registry.insert(structural.clone());
        let json = serde_json::to_string(&registry).unwrap();
        let parsed: DimensionStyleRegistry = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, registry);
    }

    #[test]
    fn annotation_registry_add_remove_and_visibility() {
        let mut registry = AnnotationRegistry::new();
        assert!(registry.layers.contains_key(AnnotationLayer::DEFAULT_ID));

        let kind = AnnotationKind::Linear(LinearDimension {
            start: [0.0, 0.0, 0.0],
            end: [20.0, 0.0, 0.0],
            offset_dir: [0.0, 1.0, 0.0],
            offset: 10.0,
        });
        let annotation = Annotation::new("width".to_string(), kind.clone(), "default".to_string());
        let id = registry.add_annotation(annotation).unwrap();

        assert_eq!(registry.measure(&id).unwrap(), 20.0);
        let geom = registry.build_geometry(&id).unwrap();
        assert_close(geom.value, 20.0);
        assert_eq!(geom.dimension_type, DimensionType::Linear);

        let bad_style = Annotation::new("x".to_string(), kind.clone(), "missing".to_string());
        assert!(registry.add_annotation(bad_style).is_err());
        let mut bad_layer = Annotation::new("y".to_string(), kind, "default".to_string());
        bad_layer.layer = "layer-missing".to_string();
        assert!(registry.add_annotation(bad_layer).is_err());

        registry.set_visible(&id, false);
        assert!(!registry.annotation(&id).unwrap().visible);
        registry.set_visible(&id, true);
        assert!(registry.annotation(&id).unwrap().visible);
        registry.set_locked(&id, true);
        assert!(registry.annotation(&id).unwrap().locked);
        assert!(registry.set_layer_visible(AnnotationLayer::DEFAULT_ID, false));
        assert!(
            !registry
                .layers
                .get(AnnotationLayer::DEFAULT_ID)
                .unwrap()
                .visible
        );
        assert!(!registry.set_layer_visible("layer-missing", true));

        let removed = registry.remove_annotation(&id).unwrap();
        assert_eq!(removed.label, "width");
        assert!(registry.build_geometry(&id).is_err());
        assert!(registry.measure(&id).is_err());
    }

    #[test]
    fn annotation_serde_round_trip() {
        let annotation = Annotation::new(
            "width".to_string(),
            AnnotationKind::Angular(AngularDimension {
                vertex: [0.0, 0.0, 0.0],
                a: [1.0, 0.0, 0.0],
                b: [0.0, 1.0, 0.0],
                radius: 5.0,
            }),
            "default".to_string(),
        );
        let json = serde_json::to_string(&annotation).unwrap();
        assert!(json.contains("\"type\":\"angular\""));
        let parsed: Annotation = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, annotation);
    }

    #[test]
    fn legacy_dimension_geometry_json_still_deserializes() {
        let json = r#"{
            "dimension_type": "linear",
            "start": [0, 0, 0],
            "end": [10, 0, 0],
            "ref_point": null,
            "angular_ref_points": null,
            "radial_center": null,
            "radial_value": null,
            "ordinate_ref": null,
            "ordinate_origin": null,
            "style_id": null,
            "custom_data": null,
            "leader_start": null,
            "leader_end": null
        }"#;
        let geom: DimensionGeometry = serde_json::from_str(json).unwrap();
        assert_eq!(geom.dimension_type, DimensionType::Linear);
        assert_eq!(geom.value, 0.0);
        assert!(geom.arrow_tips.is_empty());
        assert!(geom.extension_lines.is_empty());
        assert!(geom.text.is_none());
    }
}
