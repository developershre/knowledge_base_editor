use serde::{Deserialize, Serialize};

/// 2D vector for canvas coordinates, offsets, and Bézier control points.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    #[inline]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    #[inline]
    #[allow(clippy::should_implement_trait)]
    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    #[inline]
    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    #[inline]
    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }

    #[inline]
    pub fn length(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    #[inline]
    pub fn distance(self, other: Self) -> f64 {
        self.sub(other).length()
    }

    #[inline]
    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    #[inline]
    pub fn lerp(self, other: Self, t: f64) -> Self {
        Self::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len > 1e-9 {
            self.scale(1.0 / len)
        } else {
            Self::default()
        }
    }

    /// Snap the vector from `origin` to `self` to the nearest 45-degree angle.
    #[inline]
    pub fn snap_angle_45(self, origin: Self) -> Self {
        let delta = self.sub(origin);
        let len = delta.length();
        if len < 1e-6 {
            return self;
        }
        let angle = delta.y.atan2(delta.x);
        let step = std::f64::consts::FRAC_PI_4;
        let snapped = (angle / step).round() * step;
        Self::new(
            origin.x + len * snapped.cos(),
            origin.y + len * snapped.sin(),
        )
    }
}

/// Axis-aligned bounding box for viewport frustum culling and hit-testing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    #[inline]
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    #[inline]
    pub fn contains_point(self, p: Vec2) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }

    #[inline]
    pub fn intersects(self, other: Self) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }

    #[inline]
    pub fn from_points(a: Vec2, b: Vec2) -> Self {
        let x = a.x.min(b.x);
        let y = a.y.min(b.y);
        Self::new(x, y, (b.x - a.x).abs(), (b.y - a.y).abs())
    }

    #[inline]
    pub fn union(self, other: Self) -> Self {
        let x1 = self.x.min(other.x);
        let y1 = self.y.min(other.y);
        let x2 = (self.x + self.w).max(other.x + other.w);
        let y2 = (self.y + self.h).max(other.y + other.h);
        Self::new(x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0))
    }

    #[inline]
    pub fn center(self) -> Vec2 {
        Vec2::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
}

/// Semantic color palette for canvas nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CanvasColor {
    #[default]
    Default,
    Indigo,
    Emerald,
    Amber,
    Rose,
    Sky,
}

impl CanvasColor {
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::Indigo,
        Self::Emerald,
        Self::Amber,
        Self::Rose,
        Self::Sky,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Indigo => "Indigo",
            Self::Emerald => "Emerald",
            Self::Amber => "Amber",
            Self::Rose => "Rose",
            Self::Sky => "Sky",
        }
    }

    /// Stroke & fill accent hex colors for SVG rendering.
    pub const fn svg_colors(self, dark: bool) -> (&'static str, &'static str) {
        match (self, dark) {
            (Self::Default, true) => ("#3f3f46", "#18181b"),
            (Self::Default, false) => ("#d4d4d8", "#ffffff"),
            (Self::Indigo, true) => ("#6366f1", "#1e1b4b"),
            (Self::Indigo, false) => ("#4f46e5", "#eef2ff"),
            (Self::Emerald, true) => ("#10b981", "#064e3b"),
            (Self::Emerald, false) => ("#059669", "#ecfdf5"),
            (Self::Amber, true) => ("#f59e0b", "#451a03"),
            (Self::Amber, false) => ("#d97706", "#fffbeb"),
            (Self::Rose, true) => ("#f43f5e", "#4c0519"),
            (Self::Rose, false) => ("#e11d48", "#fff1f2"),
            (Self::Sky, true) => ("#0ea5e9", "#082f49"),
            (Self::Sky, false) => ("#0284c7", "#f0f9ff"),
        }
    }
}

/// Vector shape primitives supported on the infinite canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VectorShape {
    #[default]
    RoundedRect,
    Rectangle,
    Ellipse,
    Diamond,
    Hexagon,
    Pill,
}

/// Kind of node on the canvas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CanvasNodeKind {
    Text { text: String },
    Frame { title: String },
    Section { title: String },
    Code {
        code: String,
        #[serde(default = "default_code_lang")]
        language: String,
    },
    Shape { shape: VectorShape, label: String },
    Path {
        /// Normalized points relative to `(node.x, node.y)` in `[0.0, 1.0]` of `(node.width, node.height)`.
        points: Vec<Vec2>,
        #[serde(default)]
        closed: bool,
    },
    Image { src: String },
    File { file: String },
    Schema {
        title: String,
        #[serde(default = "default_schema_engine")]
        engine: String,
        #[serde(default)]
        code: String,
    },
}

fn default_code_lang() -> String {
    "rust".to_string()
}

fn default_schema_engine() -> String {
    "postgres".to_string()
}

const fn default_border_width() -> f64 {
    1.5
}

const fn default_font_size() -> f64 {
    13.0
}

const fn default_opacity() -> f64 {
    1.0
}

const fn default_stroke_width() -> f64 {
    2.0
}

const fn default_show_grid() -> bool {
    true
}

/// A positioned, resizable, and style-customizable vector node on the canvas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasNode {
    pub id: String,
    #[serde(flatten)]
    pub kind: CanvasNodeKind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub color: CanvasColor,
    #[serde(default)]
    pub fill_color: Option<String>,
    #[serde(default)]
    pub border_color: Option<String>,
    #[serde(default = "default_border_width")]
    pub border_width: f64,
    #[serde(default)]
    pub border_radius: Option<f64>,
    #[serde(default)]
    pub text_color: Option<String>,
    #[serde(default = "default_font_size")]
    pub font_size: f64,
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    #[serde(default)]
    pub locked: bool,
}

impl CanvasNode {
    pub fn new(id: String, kind: CanvasNodeKind, x: f64, y: f64, width: f64, height: f64) -> Self {
        let is_frameless = matches!(
            kind,
            CanvasNodeKind::Text { .. } | CanvasNodeKind::Image { .. }
        );
        let is_path = matches!(kind, CanvasNodeKind::Path { .. });
        let is_section = matches!(kind, CanvasNodeKind::Section { .. });
        let is_code = matches!(kind, CanvasNodeKind::Code { .. });
        Self {
            id,
            kind,
            x,
            y,
            width,
            height,
            color: CanvasColor::Default,
            fill_color: if is_frameless || is_path {
                Some("transparent".to_string())
            } else if is_section {
                Some("rgba(99, 102, 241, 0.06)".to_string())
            } else if is_code {
                Some("#0d1117".to_string())
            } else {
                None
            },
            border_color: if is_frameless {
                Some("transparent".to_string())
            } else if is_section {
                Some("#6366f1".to_string())
            } else if is_code {
                Some("#30363d".to_string())
            } else {
                None
            },
            border_width: if is_frameless {
                0.0
            } else if is_path {
                2.5
            } else {
                1.5
            },
            border_radius: if is_section {
                Some(14.0)
            } else if is_code {
                Some(10.0)
            } else {
                None
            },
            text_color: if is_code {
                Some("#e6edf3".to_string())
            } else {
                None
            },
            font_size: if is_code { 12.0 } else { 13.0 },
            opacity: 1.0,
            locked: false,
        }
    }

    /// Create a freehand vector path node from world-space points, simplifying & normalizing to its bounding box.
    pub fn from_freehand_points(id: String, world_points: &[Vec2], closed: bool) -> Option<Self> {
        if world_points.len() < 2 {
            return None;
        }
        let simplified = simplify_polyline(world_points, 1.5);
        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_y = f64::MIN;
        for p in &simplified {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }
        let w = (max_x - min_x).max(16.0);
        let h = (max_y - min_y).max(16.0);
        let norm_points = simplified
            .into_iter()
            .map(|p| Vec2::new((p.x - min_x) / w, (p.y - min_y) / h))
            .collect();
        Some(Self::new(
            id,
            CanvasNodeKind::Path {
                points: norm_points,
                closed,
            },
            min_x,
            min_y,
            w,
            h,
        ))
    }

    /// Shape-aware hit testing in world coordinates.
    pub fn contains_point(&self, p: Vec2) -> bool {
        if !self.bounds().contains_point(p) {
            return false;
        }
        match &self.kind {
            CanvasNodeKind::Shape {
                shape: VectorShape::Ellipse,
                ..
            } => {
                let rx = (self.width * 0.5).max(1.0);
                let ry = (self.height * 0.5).max(1.0);
                let dx = (p.x - (self.x + rx)) / rx;
                let dy = (p.y - (self.y + ry)) / ry;
                dx * dx + dy * dy <= 1.0
            }
            CanvasNodeKind::Shape {
                shape: VectorShape::Diamond,
                ..
            } => {
                let rx = (self.width * 0.5).max(1.0);
                let ry = (self.height * 0.5).max(1.0);
                let dx = (p.x - (self.x + rx)).abs() / rx;
                let dy = (p.y - (self.y + ry)).abs() / ry;
                dx + dy <= 1.0
            }
            _ => true,
        }
    }

    #[inline]
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    #[inline]
    pub fn center(&self) -> Vec2 {
        Vec2::new(self.x + self.width * 0.5, self.y + self.height * 0.5)
    }

    pub fn title_or_text(&self) -> &str {
        match &self.kind {
            CanvasNodeKind::Text { text } => text,
            CanvasNodeKind::Frame { title } | CanvasNodeKind::Section { title } => title,
            CanvasNodeKind::Code { code, .. } => code,
            CanvasNodeKind::Shape { label, .. } => label,
            CanvasNodeKind::Path { .. } | CanvasNodeKind::Image { .. } => "",
            CanvasNodeKind::File { file } => file,
            CanvasNodeKind::Schema { title, .. } => title,
        }
    }

    pub fn set_text(&mut self, value: String) {
        match &mut self.kind {
            CanvasNodeKind::Text { text } => *text = value,
            CanvasNodeKind::Frame { title } | CanvasNodeKind::Section { title } => *title = value,
            CanvasNodeKind::Code { code, .. } => *code = value,
            CanvasNodeKind::Shape { label, .. } => *label = value,
            CanvasNodeKind::Path { .. } | CanvasNodeKind::Image { .. } => {}
            CanvasNodeKind::File { file } => *file = value,
            CanvasNodeKind::Schema { title, .. } => *title = value,
        }
    }

    pub fn effective_fill(&self, dark: bool) -> String {
        if let Some(ref c) = self.fill_color {
            return c.clone();
        }
        self.color.svg_colors(dark).1.to_string()
    }

    pub fn effective_border(&self, dark: bool) -> String {
        if let Some(ref c) = self.border_color {
            return c.clone();
        }
        self.color.svg_colors(dark).0.to_string()
    }

    pub fn effective_text_color(&self, dark: bool) -> String {
        if let Some(ref c) = self.text_color {
            return c.clone();
        }
        if dark {
            "#e4e4e7".to_string()
        } else {
            "#18181b".to_string()
        }
    }

    pub fn anchor(&self, side: EdgeSide) -> Vec2 {
        match side {
            EdgeSide::Top => Vec2::new(self.x + self.width * 0.5, self.y),
            EdgeSide::Right => Vec2::new(self.x + self.width, self.y + self.height * 0.5),
            EdgeSide::Bottom => Vec2::new(self.x + self.width * 0.5, self.y + self.height),
            EdgeSide::Left => Vec2::new(self.x, self.y + self.height * 0.5),
        }
    }
}

/// Anchor side on a node for vector edge routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

impl EdgeSide {
    pub const fn normal(self) -> Vec2 {
        match self {
            Self::Top => Vec2::new(0.0, -1.0),
            Self::Right => Vec2::new(1.0, 0.0),
            Self::Bottom => Vec2::new(0.0, 1.0),
            Self::Left => Vec2::new(-1.0, 0.0),
        }
    }
}

/// Routing geometry for a vector line/arrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeStyle {
    #[default]
    Curved,
    Straight,
    Orthogonal,
}

/// Arrowhead configuration for a vector connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArrowKind {
    None,
    #[default]
    End,
    Both,
}

/// Directed or undirected vector line/arrow connecting nodes or arbitrary canvas points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasEdge {
    pub id: String,
    #[serde(default)]
    pub from_node: String,
    #[serde(default)]
    pub from_side: EdgeSide,
    #[serde(default)]
    pub to_node: String,
    #[serde(default = "default_to_side")]
    pub to_side: EdgeSide,
    #[serde(default)]
    pub from_pos: Option<Vec2>,
    #[serde(default)]
    pub to_pos: Option<Vec2>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub stroke_color: Option<String>,
    #[serde(default = "default_stroke_width")]
    pub stroke_width: f64,
    #[serde(default)]
    pub dashed: bool,
    #[serde(default)]
    pub edge_style: EdgeStyle,
    #[serde(default)]
    pub arrow_kind: ArrowKind,
}

impl CanvasEdge {
    pub fn new_connected(
        id: String,
        from_node: String,
        from_side: EdgeSide,
        to_node: String,
        to_side: EdgeSide,
        arrow_kind: ArrowKind,
        edge_style: EdgeStyle,
    ) -> Self {
        Self {
            id,
            from_node,
            from_side,
            to_node,
            to_side,
            from_pos: None,
            to_pos: None,
            label: String::new(),
            stroke_color: None,
            stroke_width: 2.0,
            dashed: false,
            edge_style,
            arrow_kind,
        }
    }

    pub fn new_free(id: String, from: Vec2, to: Vec2, arrow_kind: ArrowKind) -> Self {
        Self {
            id,
            from_node: String::new(),
            from_side: EdgeSide::Right,
            to_node: String::new(),
            to_side: EdgeSide::Left,
            from_pos: Some(from),
            to_pos: Some(to),
            label: String::new(),
            stroke_color: None,
            stroke_width: 2.0,
            dashed: false,
            edge_style: EdgeStyle::Straight,
            arrow_kind,
        }
    }
}

const fn default_to_side() -> EdgeSide {
    EdgeSide::Left
}

/// Serialized `.canvas` document (JSON Canvas compatible with Figma-style extensions).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasDocument {
    #[serde(default)]
    pub nodes: Vec<CanvasNode>,
    #[serde(default)]
    pub edges: Vec<CanvasEdge>,
    #[serde(default)]
    pub background_color: Option<String>,
    #[serde(default = "default_show_grid")]
    pub show_grid: bool,
}

impl Default for CanvasDocument {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            background_color: None,
            show_grid: true,
        }
    }
}

impl CanvasDocument {
    pub fn from_json(raw: &str) -> Self {
        serde_json::from_str(raw).unwrap_or_default()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Return references to nodes intersecting the given world-space viewport rect (frustum culling).
    pub fn visible_nodes(&self, viewport: Rect) -> Vec<&CanvasNode> {
        self.nodes
            .iter()
            .filter(|n| n.bounds().intersects(viewport))
            .collect()
    }

    /// Hit-test the topmost node at `world_pos` (reverse z-order) using shape-aware geometry.
    pub fn hit_test_node(&self, world_pos: Vec2) -> Option<&CanvasNode> {
        self.nodes.iter().rev().find(|n| n.contains_point(world_pos))
    }

    /// Find the closest anchor port on a given node to `world_pos`.
    pub fn nearest_anchor(&self, node_id: &str, world_pos: Vec2) -> Option<(EdgeSide, Vec2)> {
        let node = self.node_by_id(node_id)?;
        let sides = [
            EdgeSide::Top,
            EdgeSide::Right,
            EdgeSide::Bottom,
            EdgeSide::Left,
        ];
        sides
            .into_iter()
            .map(|side| {
                let pt = node.anchor(side);
                (side, pt, pt.distance(world_pos))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(side, pt, _)| (side, pt))
    }

    /// Compute the combined bounding box of a set of node IDs.
    pub fn bounds_of_nodes(&self, ids: &[String]) -> Option<Rect> {
        let mut acc: Option<Rect> = None;
        for node in &self.nodes {
            if ids.iter().any(|id| id == &node.id) {
                let b = node.bounds();
                acc = Some(match acc {
                    Some(cur) => cur.union(b),
                    None => b,
                });
            }
        }
        acc
    }

    /// Find node by ID.
    pub fn node_by_id(&self, id: &str) -> Option<&CanvasNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Find mutable node by ID.
    pub fn node_by_id_mut(&mut self, id: &str) -> Option<&mut CanvasNode> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    /// Find mutable edge by ID.
    pub fn edge_by_id_mut(&mut self, id: &str) -> Option<&mut CanvasEdge> {
        self.edges.iter_mut().find(|e| e.id == id)
    }

    /// Choose best anchor sides automatically based on relative node centers.
    pub fn auto_sides(from: &CanvasNode, to: &CanvasNode) -> (EdgeSide, EdgeSide) {
        let delta = to.center().sub(from.center());
        if delta.x.abs() >= delta.y.abs() {
            if delta.x >= 0.0 {
                (EdgeSide::Right, EdgeSide::Left)
            } else {
                (EdgeSide::Left, EdgeSide::Right)
            }
        } else if delta.y >= 0.0 {
            (EdgeSide::Bottom, EdgeSide::Top)
        } else {
            (EdgeSide::Top, EdgeSide::Bottom)
        }
    }
}

/// Compute an SVG cubic Bézier path string (`M ... C ...`) between two nodes.
pub fn cubic_bezier_edge_path(
    from: &CanvasNode,
    to: &CanvasNode,
    edge: &CanvasEdge,
) -> (String, Vec2) {
    let p0 = from.anchor(edge.from_side);
    let p3 = to.anchor(edge.to_side);
    let dist = (p0.distance(p3) * 0.45).clamp(40.0, 180.0);
    let c1 = p0.add(edge.from_side.normal().scale(dist));
    let c2 = p3.add(edge.to_side.normal().scale(dist));
    let path = format!(
        "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
        p0.x, p0.y, c1.x, c1.y, c2.x, c2.y, p3.x, p3.y
    );
    let mid = Vec2::new((p0.x + p3.x) * 0.5, (p0.y + p3.y) * 0.5);
    (path, mid)
}

/// Ramer-Douglas-Peucker polyline simplification for clean vector freehand strokes.
pub fn simplify_polyline(points: &[Vec2], epsilon: f64) -> Vec<Vec2> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let first = points[0];
    let last = points[points.len() - 1];
    let mut max_dist = 0.0;
    let mut index = 0;

    for (i, &p) in points.iter().enumerate().skip(1).take(points.len() - 2) {
        let d = perpendicular_distance(p, first, last);
        if d > max_dist {
            max_dist = d;
            index = i;
        }
    }

    if max_dist > epsilon {
        let mut left = simplify_polyline(&points[..=index], epsilon);
        let right = simplify_polyline(&points[index..], epsilon);
        left.pop();
        left.extend(right);
        left
    } else {
        vec![first, last]
    }
}

fn perpendicular_distance(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let ab = b.sub(a);
    let len_sq = ab.dot(ab);
    if len_sq < 1e-9 {
        return p.distance(a);
    }
    let t = (p.sub(a).dot(ab) / len_sq).clamp(0.0, 1.0);
    let proj = a.add(ab.scale(t));
    p.distance(proj)
}

/// Convert a polyline into a smooth SVG quadratic Bézier path (`M ... Q ...`).
pub fn smooth_svg_path(points: &[Vec2], closed: bool) -> String {
    if points.is_empty() {
        return String::new();
    }
    if points.len() == 1 {
        return format!("M {:.1} {:.1}", points[0].x, points[0].y);
    }
    if points.len() == 2 {
        let suffix = if closed { " Z" } else { "" };
        return format!(
            "M {:.1} {:.1} L {:.1} {:.1}{suffix}",
            points[0].x, points[0].y, points[1].x, points[1].y
        );
    }

    let mut d = format!("M {:.1} {:.1}", points[0].x, points[0].y);
    for i in 1..points.len() - 1 {
        let mid = points[i].lerp(points[i + 1], 0.5);
        d.push_str(&format!(
            " Q {:.1} {:.1}, {:.1} {:.1}",
            points[i].x, points[i].y, mid.x, mid.y
        ));
    }
    let last = points[points.len() - 1];
    d.push_str(&format!(" L {:.1} {:.1}", last.x, last.y));
    if closed {
        d.push_str(" Z");
    }
    d
}

/// Compute an SVG path (`M ... L ...`, `M ... C ...`, or orthogonal elbow) for any connected or freehand edge.
pub fn edge_svg_path(doc: &CanvasDocument, edge: &CanvasEdge) -> Option<(String, Vec2)> {
    let from_node = if edge.from_node.is_empty() {
        None
    } else {
        doc.node_by_id(&edge.from_node)
    };
    let to_node = if edge.to_node.is_empty() {
        None
    } else {
        doc.node_by_id(&edge.to_node)
    };

    let p0 = from_node
        .map(|n| n.anchor(edge.from_side))
        .or(edge.from_pos)?;
    let p3 = to_node.map(|n| n.anchor(edge.to_side)).or(edge.to_pos)?;
    let mid = Vec2::new((p0.x + p3.x) * 0.5, (p0.y + p3.y) * 0.5);

    match edge.edge_style {
        EdgeStyle::Straight => {
            let path = format!("M {:.1} {:.1} L {:.1} {:.1}", p0.x, p0.y, p3.x, p3.y);
            Some((path, mid))
        }
        EdgeStyle::Orthogonal => {
            let path = match (edge.from_side, edge.to_side) {
                (EdgeSide::Left | EdgeSide::Right, EdgeSide::Left | EdgeSide::Right) => {
                    let mx = (p0.x + p3.x) * 0.5;
                    format!(
                        "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}",
                        p0.x, p0.y, mx, p0.y, mx, p3.y, p3.x, p3.y
                    )
                }
                (EdgeSide::Top | EdgeSide::Bottom, EdgeSide::Top | EdgeSide::Bottom) => {
                    let my = (p0.y + p3.y) * 0.5;
                    format!(
                        "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}",
                        p0.x, p0.y, p0.x, my, p3.x, my, p3.x, p3.y
                    )
                }
                (EdgeSide::Left | EdgeSide::Right, EdgeSide::Top | EdgeSide::Bottom) => {
                    format!(
                        "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}",
                        p0.x, p0.y, p3.x, p0.y, p3.x, p3.y
                    )
                }
                (EdgeSide::Top | EdgeSide::Bottom, EdgeSide::Left | EdgeSide::Right) => {
                    format!(
                        "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}",
                        p0.x, p0.y, p0.x, p3.y, p3.x, p3.y
                    )
                }
            };
            Some((path, mid))
        }
        EdgeStyle::Curved => {
            if let (Some(fn_node), Some(tn_node)) = (from_node, to_node) {
                Some(cubic_bezier_edge_path(fn_node, tn_node, edge))
            } else {
                let dx = (p3.x - p0.x) * 0.4;
                let c1 = Vec2::new(p0.x + dx, p0.y);
                let c2 = Vec2::new(p3.x - dx, p3.y);
                let path = format!(
                    "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
                    p0.x, p0.y, c1.x, c1.y, c2.x, c2.y, p3.x, p3.y
                );
                Some((path, mid))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_culling_and_hit_testing() {
        let mut doc = CanvasDocument::default();
        let mut n1 = CanvasNode::new(
            "n1".into(),
            CanvasNodeKind::Text {
                text: "Inside".into(),
            },
            10.0,
            10.0,
            120.0,
            80.0,
        );
        n1.color = CanvasColor::Indigo;
        let mut n2 = CanvasNode::new(
            "n2".into(),
            CanvasNodeKind::Shape {
                shape: VectorShape::Diamond,
                label: "Outside".into(),
            },
            2000.0,
            2000.0,
            100.0,
            100.0,
        );
        n2.color = CanvasColor::Emerald;
        doc.nodes.push(n1);
        doc.nodes.push(n2);

        let vp = Rect::new(0.0, 0.0, 800.0, 600.0);
        let visible = doc.visible_nodes(vp);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "n1");

        assert_eq!(
            doc.hit_test_node(Vec2::new(50.0, 50.0))
                .map(|n| n.id.as_str()),
            Some("n1")
        );
        assert!(doc.hit_test_node(Vec2::new(500.0, 500.0)).is_none());
    }

    #[test]
    fn json_roundtrip_and_bezier_routing() {
        let mut doc = CanvasDocument::default();
        let a = CanvasNode::new(
            "a".into(),
            CanvasNodeKind::Text {
                text: "Start".into(),
            },
            0.0,
            0.0,
            160.0,
            80.0,
        );
        let mut b = CanvasNode::new(
            "b".into(),
            CanvasNodeKind::Shape {
                shape: VectorShape::Ellipse,
                label: "End".into(),
            },
            300.0,
            40.0,
            140.0,
            80.0,
        );
        b.fill_color = Some("#0ea5e9".to_string());
        b.border_width = 3.0;
        let (fs, ts) = CanvasDocument::auto_sides(&a, &b);
        let mut edge = CanvasEdge::new_connected(
            "e1".into(),
            "a".into(),
            fs,
            "b".into(),
            ts,
            ArrowKind::End,
            EdgeStyle::Curved,
        );
        edge.label = "flows to".into();
        let (path, _mid) = cubic_bezier_edge_path(&a, &b, &edge);
        assert!(path.starts_with("M "));
        assert!(path.contains(" C "));

        let free_line = CanvasEdge::new_free(
            "e2".into(),
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 100.0),
            ArrowKind::None,
        );

        doc.nodes.push(a);
        doc.nodes.push(b);
        doc.edges.push(edge);
        doc.edges.push(free_line);
        assert!(edge_svg_path(&doc, &doc.edges[1]).is_some());

        let json = doc.to_json();
        let parsed = CanvasDocument::from_json(&json);
        assert_eq!(parsed.nodes.len(), 2);
        assert_eq!(parsed.edges.len(), 2);
        assert_eq!(parsed.nodes[1].border_width, 3.0);
        assert_eq!(parsed.edges[1].arrow_kind, ArrowKind::None);
    }

    #[test]
    fn shape_hit_testing_and_orthogonal_routing() {
        let mut doc = CanvasDocument::default();
        let ellipse = CanvasNode::new(
            "el".into(),
            CanvasNodeKind::Shape {
                shape: VectorShape::Ellipse,
                label: "O".into(),
            },
            0.0,
            0.0,
            100.0,
            100.0,
        );
        let diamond = CanvasNode::new(
            "dm".into(),
            CanvasNodeKind::Shape {
                shape: VectorShape::Diamond,
                label: "D".into(),
            },
            200.0,
            0.0,
            100.0,
            100.0,
        );
        // Corner of ellipse (2, 2) is inside bounding box but outside ellipse
        assert!(!ellipse.contains_point(Vec2::new(2.0, 2.0)));
        assert!(ellipse.contains_point(Vec2::new(50.0, 50.0)));
        // Corner of diamond (205, 5) is outside diamond
        assert!(!diamond.contains_point(Vec2::new(205.0, 5.0)));
        assert!(diamond.contains_point(Vec2::new(250.0, 50.0)));

        doc.nodes.push(ellipse);
        doc.nodes.push(diamond);
        let edge = CanvasEdge::new_connected(
            "e_ortho".into(),
            "el".into(),
            EdgeSide::Right,
            "dm".into(),
            EdgeSide::Left,
            ArrowKind::End,
            EdgeStyle::Orthogonal,
        );
        let (path, _) = edge_svg_path(&doc, &edge).expect("orthogonal path");
        assert!(path.contains(" L "));
        assert!(!path.contains(" C "));
    }

    #[test]
    fn freehand_simplification_and_smooth_path() {
        let pts = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.2),
            Vec2::new(20.0, 0.0),
            Vec2::new(50.0, 40.0),
            Vec2::new(100.0, 80.0),
        ];
        let node = CanvasNode::from_freehand_points("p1".into(), &pts, false).expect("freehand");
        assert_eq!(node.width, 100.0);
        assert_eq!(node.height, 80.0);
        if let CanvasNodeKind::Path { points, .. } = &node.kind {
            assert!(points.len() >= 2 && points.len() <= pts.len());
            let svg = smooth_svg_path(points, false);
            assert!(svg.starts_with("M "));
        } else {
            panic!("expected Path node");
        }
    }
}
