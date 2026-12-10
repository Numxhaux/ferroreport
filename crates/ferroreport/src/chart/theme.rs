//! Chart themes: how JasperReports' chart themes (`net.sf.jasperreports.chart.theme`, a chart's
//! `theme`) change what JFreeChart draws.
//!
//! Two kinds are known:
//!
//! - the themes of the jasperreports-chart-themes jar (`eye.candy.sixties`, `aegean`,
//!   `generic`, `default.spring`), Java classes configured with Spring beans; their settings
//!   below are the ones JasperReports 6.20.6 gives JFreeChart (read back from the charts it
//!   makes);
//! - XML chart themes (`*.jrctx`, `net.sf.jasperreports.chartthemes.simple`), registered in a
//!   `jasperreports_extension.properties` with
//!   `net.sf.jasperreports.xml.chart.theme.<name>=<path>`.
//!
//! A theme only says what it changes: what it leaves unset is drawn as without a theme. What the
//! template sets on the chart itself (a title color, a font size, a legend position) wins over
//! the theme, as in JasperReports.

use super::Edge;
use crate::model::{Color, FontSpec};
use crate::xml::Node;

/// What fills an area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Paint {
    Color(Color),
    /// A vertical gradient from the first color at the top of the area to the second at 70%
    /// of its height (the second color below), as JasperReports' themes size a
    /// `GradientPaint` for the chart.
    Gradient(Color, Color),
}

/// Font settings a theme makes: only those it sets.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct FontTheme {
    pub name: Option<String>,
    pub size: Option<f32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
}

impl FontTheme {
    fn sized(size: f32, bold: bool) -> FontTheme {
        FontTheme { name: None, size: Some(size), bold: Some(bold), italic: None }
    }

    /// `base` with these settings over it.
    pub fn over(&self, base: &FontSpec) -> FontSpec {
        let mut f = base.clone();
        if let Some(n) = &self.name {
            f.name = n.clone();
        }
        if let Some(s) = self.size.filter(|s| *s > 0.0) {
            f.size = s;
        }
        if let Some(b) = self.bold {
            f.bold = b;
        }
        if let Some(i) = self.italic {
            f.italic = i;
        }
        f
    }
}

/// Horizontal alignment of a title or legend in its band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
}

/// Room around a block: top, left, bottom, right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Insets {
    pub top: f64,
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
}

/// A title or subtitle.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TitleTheme {
    pub show: Option<bool>,
    pub font: FontTheme,
    pub color: Option<Color>,
    pub background: Option<Paint>,
    pub position: Option<Edge>,
    pub align: Option<Align>,
    pub padding: Option<Insets>,
}

/// A frame around the legend.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Frame {
    None,
    Line(Color, f64),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct LegendTheme {
    pub show: Option<bool>,
    pub font: FontTheme,
    pub color: Option<Color>,
    pub background: Option<Paint>,
    pub position: Option<Edge>,
    pub align: Option<Align>,
    pub frame: Option<Frame>,
}

/// A line: color, width and dash pattern.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Line {
    pub color: Color,
    pub width: f64,
    pub dash: Option<[f32; 2]>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct AxisTheme {
    pub visible: Option<bool>,
    /// The axis line: `Some(None)` hides it.
    pub line: Option<Option<(Color, f64)>>,
    pub label_font: FontTheme,
    pub label_color: Option<Color>,
    pub label_visible: Option<bool>,
    pub tick_label_font: FontTheme,
    pub tick_label_color: Option<Color>,
    pub tick_labels: Option<bool>,
    pub tick_marks: Option<bool>,
    pub tick_mark_color: Option<Color>,
    /// About how many ticks a number axis has (`tickCount`).
    pub tick_count: Option<u32>,
}

/// How pie charts look beyond their colors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PieShadow {
    /// No shadow.
    None,
    /// A vertical gradient over the lower half of the chart, offset by (x, y).
    Gradient { from: Color, to: Color, dx: f64, dy: f64 },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Theme {
    pub name: String,
    pub background: Option<Paint>,
    /// The chart's border: `Some(None)` hides it.
    pub border: Option<Option<(Color, f64)>>,
    /// Room inside the chart's box, as shares of its height (top, bottom) and width.
    pub padding: Option<Insets>,
    /// The font size of every font the theme does not size itself.
    pub base_font_size: Option<f32>,
    pub title: TitleTheme,
    pub subtitle: TitleTheme,
    pub legend: LegendTheme,
    pub plot_background: Option<Paint>,
    /// The plot's outline: `Some(None)` hides it.
    pub plot_outline: Option<Option<(Color, f64)>>,
    pub series_colors: Vec<Color>,
    /// Bars of the first series are drawn with a gradient from the first color, on their left,
    /// to the second, on their right.
    pub series_gradients: Vec<(Color, Color)>,
    /// `Some(None)` hides them.
    pub domain_grid: Option<Option<Line>>,
    pub range_grid: Option<Option<Line>>,
    /// Degrees the category labels are turned (negative: up).
    pub label_rotation: Option<f64>,
    /// Item and section labels (pie labels).
    pub display_font: FontTheme,
    pub domain_axis: AxisTheme,
    pub range_axis: AxisTheme,
    /// Bar charts: the share of a category's width between its bars.
    pub item_margin: Option<f64>,
    /// Pie labels drawn as plain text, without the box, its outline and shadow.
    pub plain_pie_labels: bool,
    pub pie_shadow: Option<PieShadow>,
    /// An XML theme: a tick count gives a number axis the axis' length divided by the count,
    /// without rounding.
    pub xml: bool,
    /// An XML theme's source, which the charts drawn with it keep (see `super::Settings`).
    pub source: Option<std::sync::Arc<str>>,
    /// Meters are drawn on a transparent chart without a border (the theme's own round dial
    /// is not drawn: the default meter is).
    pub bare_meters: bool,
}

/// The themes of jasperreports-chart-themes, by the name a template gives them.
pub(crate) const BUILT_IN: &[&str] = &["eye.candy.sixties", "aegean", "generic", "default.spring"];

const GRAY_134: Color = Color { r: 0x86, g: 0x86, b: 0x86 };
const GRAY_217: Color = Color { r: 0xD9, g: 0xD9, b: 0xD9 };
const GRAY_128: Color = Color { r: 0x80, g: 0x80, b: 0x80 };

fn hex(n: u32) -> Color {
    Color { r: (n >> 16) as u8, g: (n >> 8) as u8, b: n as u8 }
}

/// The plot settings every theme of jasperreports-chart-themes starts from (`GenericChartTheme`
/// with `defaultChartTheme`'s properties): no plot background or outline, gray axis lines.
fn spring_base(name: &str) -> Theme {
    let axis = AxisTheme { line: Some(Some((GRAY_128, 0.5))), tick_mark_color: Some(GRAY_128), ..Default::default() };
    Theme { name: name.to_string(), plot_outline: Some(None), domain_axis: axis.clone(), range_axis: axis, ..Default::default() }
}

/// The common part of `eye.candy.sixties` and `aegean`.
fn spring_styled(name: &str, series: &[u32]) -> Theme {
    let mut t = spring_base(name);
    t.series_colors = series.iter().map(|&c| hex(c)).collect();
    t.padding = Some(Insets { top: 0.02, left: 0.02, bottom: 0.02, right: 0.02 });
    t.base_font_size = Some(9.0);
    t.title = TitleTheme {
        font: FontTheme::sized(18.0, true),
        padding: Some(Insets { top: 1.0, left: 1.0, bottom: 15.0, right: 1.0 }),
        ..Default::default()
    };
    t.subtitle = TitleTheme {
        font: FontTheme::sized(9.0, false),
        position: Some(Edge::Bottom),
        align: Some(Align::Left),
        ..Default::default()
    };
    t.legend = LegendTheme {
        font: FontTheme::sized(9.0, false),
        position: Some(Edge::Right),
        align: Some(Align::Right),
        frame: Some(Frame::None),
        ..Default::default()
    };
    for a in [&mut t.domain_axis, &mut t.range_axis] {
        a.line = Some(Some((GRAY_134, 1.0)));
        a.label_font = FontTheme::sized(9.0, true);
        a.tick_label_font = FontTheme::sized(9.0, false);
        a.tick_count = Some(5);
    }
    t.domain_grid = Some(None);
    t.label_rotation = Some(-45.0);
    t.plain_pie_labels = true;
    t.bare_meters = true;
    t
}

/// A theme of jasperreports-chart-themes.
pub(crate) fn built_in(name: &str) -> Option<Theme> {
    Some(match name {
        "eye.candy.sixties" => {
            let mut t = spring_styled(name, &[0xFA6112, 0xED262A, 0x006F3C, 0xFADF12, 0x2F89BB, 0xE78523, 0xE5018C, 0xEAAB35]);
            t.background = Some(Paint::Gradient(hex(0x2978A2), Color::WHITE));
            t.border = Some(Some((hex(0x1B506C), 3.0)));
            t.series_gradients = [
                (0xFA6112, 0xAF430C),
                (0xED262A, 0xA51A1D),
                (0x006F3C, 0x004D2A),
                (0xFADF12, 0xAF9C0C),
                (0x2F89BB, 0x205F82),
                (0xE78523, 0xA15D18),
                (0xE5018C, 0xA00062),
            ]
            .iter()
            .map(|&(a, b)| (hex(a), hex(b)))
            .collect();
            t.range_grid = Some(Some(Line { color: GRAY_134, width: 1.0, dash: None }));
            t.display_font = FontTheme::sized(10.0, true);
            t.item_margin = Some(0.0);
            t.pie_shadow = Some(PieShadow::Gradient { from: hex(0x2978A2), to: Color::WHITE, dx: 5.0, dy: 10.0 });
            t
        }
        "aegean" => {
            let mut t = spring_styled(name, &[0x2E3192, 0x3F86DA, 0xAAB933, 0x16A1C5, 0x5275A8, 0xAC4830, 0x005225, 0xC17664]);
            t.border = Some(Some((GRAY_134, 1.0)));
            t.range_grid = Some(Some(Line { color: GRAY_217, width: 0.5, dash: None }));
            t.pie_shadow = Some(PieShadow::None);
            t
        }
        "generic" => {
            let mut t = spring_base(name);
            t.background = Some(Paint::Color(hex(0xEEEEEE)));
            t.plot_outline = Some(Some((GRAY_128, 0.5)));
            t.legend.background = Some(Paint::Color(Color::WHITE));
            t
        }
        "default.spring" => spring_base(name),
        _ => return None,
    })
}

// ---------------------------------------------------------------------------------------------
// XML chart themes.

/// A color of an XML theme: `#RRGGBB` or `rgba(r, g, b, alpha)`; `None` when it is
/// transparent. A partly transparent color is taken over white.
fn theme_color(v: &str) -> Option<Color> {
    let v = v.trim();
    if let Some(inner) = v.strip_prefix("rgba(").and_then(|r| r.strip_suffix(')')) {
        let parts: Vec<f32> = inner.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        if parts.len() < 4 || parts[3] <= 0.0 {
            return None;
        }
    }
    crate::jrxml::parse_color(v)
}

/// A `<…-paint type="color" color="…"/>` or `type="gradient-paint"` with `color1` and `color2`.
fn paint(n: Option<&Node>) -> Option<Option<Paint>> {
    let n = n?;
    Some(match n.attr("type") {
        Some("gradient-paint") => match (n.attr("color1").and_then(theme_color), n.attr("color2").and_then(theme_color)) {
            (Some(a), Some(b)) => Some(Paint::Gradient(a, b)),
            (Some(a), None) | (None, Some(a)) => Some(Paint::Color(a)),
            (None, None) => None,
        },
        _ => n.attr("color").and_then(theme_color).map(Paint::Color),
    })
}

/// The color of a paint, a gradient's first.
fn paint_color(n: Option<&Node>) -> Option<Color> {
    match paint(n)? {
        Some(Paint::Color(c)) | Some(Paint::Gradient(c, _)) => Some(c),
        None => None,
    }
}

fn flag(n: &Node, name: &str) -> Option<bool> {
    n.attr(name).map(|v| v.trim().eq_ignore_ascii_case("true"))
}

fn width(n: Option<&Node>) -> Option<f64> {
    n?.attr("width")?.trim().parse().ok()
}

fn font(n: Option<&Node>) -> FontTheme {
    let Some(n) = n else { return FontTheme::default() };
    FontTheme {
        name: n.attr("font-name").map(str::to_string),
        size: n.attr("font-size").and_then(|s| s.trim().parse().ok()),
        bold: flag(n, "bold"),
        italic: flag(n, "italic"),
    }
}

fn edge(v: Option<&str>) -> Option<Edge> {
    Some(match v?.trim() {
        "Top" => Edge::Top,
        "Bottom" => Edge::Bottom,
        "Left" => Edge::Left,
        "Right" => Edge::Right,
        _ => return None,
    })
}

fn align(v: Option<&str>) -> Option<Align> {
    Some(match v?.trim().trim_start_matches("HorizontalAlignment.") {
        "LEFT" => Align::Left,
        "CENTER" => Align::Center,
        "RIGHT" => Align::Right,
        _ => return None,
    })
}

fn insets(n: Option<&Node>) -> Option<Insets> {
    let n = n?;
    let v = |k: &str| n.attr(k).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
    Some(Insets { top: v("top"), left: v("left"), bottom: v("bottom"), right: v("right") })
}

fn title(n: Option<&Node>) -> TitleTheme {
    let Some(n) = n else { return TitleTheme::default() };
    TitleTheme {
        show: flag(n, "show-title"),
        font: font(n.child("font")),
        color: paint_color(n.child("foreground-paint")),
        background: paint(n.child("background-paint")).flatten(),
        position: edge(n.attr("position")),
        align: align(n.attr("horizontal-alignment")),
        padding: insets(n.child("padding")),
    }
}

fn axis(n: Option<&Node>) -> AxisTheme {
    let Some(n) = n else { return AxisTheme::default() };
    let line = match flag(n, "line-visible") {
        Some(false) => Some(None),
        _ => paint_color(n.child("line-paint")).map(|c| Some((c, width(n.child("line-stroke")).unwrap_or(0.5)))),
    };
    AxisTheme {
        visible: flag(n, "visible"),
        line,
        label_font: font(n.child("label-font")),
        // JasperReports keeps the template's label and tick label colors (black unless the
        // template's axis format says otherwise) over an XML theme's.
        label_color: None,
        label_visible: flag(n, "label-visible"),
        tick_label_font: font(n.child("tick-label-font")),
        tick_label_color: None,
        tick_labels: flag(n, "tick-labels-visible"),
        tick_marks: flag(n, "tick-marks-visible"),
        tick_mark_color: paint_color(n.child("tick-marks-paint")),
        tick_count: n.attr("tick-count").and_then(|v| v.trim().parse().ok()),
    }
}

fn grid(n: &Node, visible: &str, paint_name: &str, stroke: &str) -> Option<Option<Line>> {
    match flag(n, visible) {
        Some(false) => Some(None),
        _ => paint_color(n.child(paint_name))
            .map(|color| Some(Line { color, width: width(n.child(stroke)).unwrap_or(0.5), dash: None })),
    }
}

/// An XML chart theme (a `.jrctx` file) named `name`.
pub(crate) fn parse_xml(name: &str, source: &str) -> Result<Theme, String> {
    let root = crate::xml::parse(source).map_err(|e| e.to_string())?;
    if root.name != "chart-theme" {
        return Err(format!("`<{}>` is not a chart theme", root.name));
    }
    let mut t = Theme { name: name.to_string(), xml: true, source: Some(source.into()), ..Default::default() };
    if let Some(c) = root.child("chart-settings") {
        t.background = paint(c.child("background-paint")).flatten();
        t.border = match flag(c, "border-visible") {
            Some(true) => Some(Some((
                paint_color(c.child("border-paint")).unwrap_or(Color::BLACK),
                width(c.child("stroke")).unwrap_or(1.0),
            ))),
            Some(false) => Some(None),
            None => None,
        };
        // The theme's padding is absolute, in points; the spring themes' relative.
        t.padding = insets(c.child("padding")).map(|p| Insets { top: -p.top, left: -p.left, bottom: -p.bottom, right: -p.right });
        let f = font(c.child("font"));
        t.base_font_size = f.size;
    }
    t.title = title(root.child("title-settings"));
    t.subtitle = title(root.child("subtitle-settings"));
    if let Some(l) = root.child("legend-settings") {
        t.legend = LegendTheme {
            show: flag(l, "show-legend"),
            font: font(l.child("font")),
            color: paint_color(l.child("foreground-paint")),
            background: paint(l.child("background-paint")).flatten(),
            position: edge(l.attr("position")),
            align: align(l.attr("horizontal-alignment")),
            frame: l.child("frame").map(|f| match f.attr("type") {
                Some("line-border") => {
                    let w = width(f.child("line-stroke")).unwrap_or(1.0);
                    match paint_color(f.child("paint")) {
                        Some(c) if w > 0.0 => Frame::Line(c, w),
                        _ => Frame::None,
                    }
                }
                _ => Frame::None,
            }),
        };
    }
    if let Some(p) = root.child("plot-settings") {
        t.plot_background = paint(p.child("background-paint")).flatten();
        t.plot_outline = match flag(p, "outline-visible") {
            Some(false) => Some(None),
            Some(true) => {
                Some(Some((paint_color(p.child("outline-paint")).unwrap_or(GRAY_128), width(p.child("stroke")).unwrap_or(0.5))))
            }
            None => None,
        };
        t.series_colors = p.children_named("series-color-sequence").filter_map(|c| paint_color(Some(c))).collect();
        t.series_gradients = p
            .children_named("series-gradient-paint-sequence")
            .filter_map(|c| match paint(Some(c)).flatten()? {
                Paint::Gradient(a, b) => Some((a, b)),
                Paint::Color(a) => Some((a, a)),
            })
            .collect();
        t.domain_grid = grid(p, "domain-gridline-visible", "domain-gridline-paint", "domain-gridline-stroke");
        t.range_grid = grid(p, "range-gridline-visible", "range-gridline-paint", "range-gridline-stroke");
        t.label_rotation = p.attr("label-rotation").and_then(|v| v.trim().parse().ok());
        t.display_font = font(p.child("display-font"));
    }
    t.domain_axis = axis(root.child("domain-axis-settings"));
    t.range_axis = axis(root.child("range-axis-settings"));
    Ok(t)
}

/// What an XML theme sets that is not drawn, in words.
pub(crate) fn unsupported_xml(source: &str) -> Vec<&'static str> {
    let Ok(root) = crate::xml::parse(source) else { return Vec::new() };
    let mut out = Vec::new();
    let has = |section: &str, child: &str| root.child(section).is_some_and(|n| n.child(child).is_some());
    if has("chart-settings", "background-image") || has("plot-settings", "background-image") {
        out.push("background images");
    }
    if ["title-settings", "subtitle-settings"].iter().any(|t| has(t, "background-paint")) {
        out.push("title backgrounds");
    }
    if ["series-stroke-sequence", "series-outline-paint-sequence", "series-outline-stroke-sequence"]
        .iter()
        .any(|c| has("plot-settings", c))
    {
        out.push("series strokes and outlines");
    }
    let axes = ["domain-axis-settings", "range-axis-settings"];
    if axes.iter().any(|a| root.child(a).is_some_and(|n| n.attr("location").is_some_and(|l| !l.ends_with("BOTTOM_OR_LEFT")))) {
        out.push("axis locations");
    }
    if axes.iter().any(|a| has(a, "label-insets") || has(a, "tick-label-insets")) {
        out.push("axis label insets");
    }
    out
}

/// The XML chart themes a `jasperreports_extension.properties` registers: (name, location).
pub(crate) fn registered(properties: &[u8]) -> Vec<(String, String)> {
    const PREFIX: &str = "net.sf.jasperreports.xml.chart.theme.";
    let mut out: Vec<(String, String)> = crate::format::message::parse_properties(properties)
        .into_iter()
        .filter_map(|(k, v)| Some((k.strip_prefix(PREFIX)?.to_string(), v.trim().trim_start_matches('/').to_string())))
        .collect();
    out.sort();
    out
}

impl Theme {
    /// The padding in points for a chart `w` by `h`: relative padding (the spring themes')
    /// is stored positive, absolute (XML themes') negative.
    pub fn padding_for(&self, w: f64, h: f64) -> Insets {
        match self.padding {
            None => Insets { top: 0.0, left: 0.0, bottom: 0.0, right: 0.0 },
            Some(p) => {
                let side = |v: f64, size: f64| if v < 0.0 { -v } else { v * size };
                Insets { top: side(p.top, h), left: side(p.left, w), bottom: side(p.bottom, h), right: side(p.right, w) }
            }
        }
    }

    /// The color of series `i`, when the theme gives one.
    #[cfg(test)]
    pub fn series_color(&self, i: usize) -> Option<Color> {
        (!self.series_colors.is_empty()).then(|| self.series_colors[i % self.series_colors.len()])
    }

    /// The axis settings for a domain (`true`) or range axis.
    pub fn axis(&self, domain: bool) -> &AxisTheme {
        if domain {
            &self.domain_axis
        } else {
            &self.range_axis
        }
    }

    /// `font` (the template's own font settings over the chart's font, `base`) with the
    /// theme's `settings` between the two, as JasperReports' themes combine them: the theme's
    /// over the chart's, the template's own over the theme's; the theme's base font size
    /// for what neither sizes.
    pub fn font(&self, settings: &FontTheme, base: &FontSpec, own: &FontTheme) -> FontSpec {
        let mut themed = settings.clone();
        if themed.size.is_none() {
            themed.size = self.base_font_size;
        }
        own.over(&themed.over(base))
    }
}

impl Theme {
    /// Gives an axis (a domain axis when `domain`) the theme's look; `base` is the chart's
    /// font.
    pub fn style_axis(&self, domain: bool, look: super::jfree::AxisLook, base: &FontSpec) {
        let a = self.axis(domain);
        *look.label_font = self.font(&a.label_font, base, &FontTheme::default());
        *look.font = self.font(&a.tick_label_font, base, &FontTheme::default());
        if let Some(c) = a.label_color {
            *look.label_color = c;
        }
        if let Some(c) = a.tick_label_color {
            *look.tick_label_color = c;
        }
        match a.line {
            Some(Some((c, w))) => {
                *look.line_color = c;
                *look.line_width = w;
            }
            Some(None) => *look.line_visible = false,
            None => {}
        }
        if let Some(c) = a.tick_mark_color {
            *look.tick_mark_color = Some(c);
        }
        if let Some(v) = a.tick_marks {
            *look.tick_marks = v;
        }
        if let Some(v) = a.tick_labels {
            *look.tick_labels = v;
        }
        if a.label_visible == Some(false) {
            *look.label = None;
        }
        if a.visible == Some(false) {
            *look.label = None;
            *look.line_visible = false;
            *look.tick_marks = false;
            *look.tick_labels = false;
        }
    }
}

impl Theme {
    /// The tick unit of a number axis from `lower` to `upper` with about `count` ticks, as
    /// the theme computes it; `None` keeps the automatic unit. A unit of 0 draws no ticks.
    pub fn tick_unit(&self, lower: f64, upper: f64, count: u32) -> Option<f64> {
        if self.xml {
            // SimpleChartTheme: the length (in whole numbers) divided by the count.
            let length = (upper - lower) as i64;
            (length > 0 && count > 0).then(|| (length / count as i64) as f64)
        } else {
            tick_unit_for_count(upper - lower, count, 1.0)
        }
    }
}

/// `TickUnit` for an axis with about `count` ticks over `length` (GenericChartTheme's
/// `calculateTickUnits`): the length divided by the count, rounded up to a half of its
/// magnitude; `None` when the axis keeps its automatic unit (`current`).
pub(crate) fn tick_unit_for_count(length: f64, count: u32, current: f64) -> Option<f64> {
    let length = length as i64;
    let count = count as i64;
    if length <= 0 || count <= 0 {
        return None;
    }
    let t = length / count;
    if (t as f64) <= current {
        return None;
    }
    let (mut v, mut mag) = (t, 1i64);
    while v > 9 {
        v /= 10;
        mag *= 10;
    }
    let mut unit = v * mag + mag / 2;
    if unit > 0 && length / unit > count {
        unit += mag / 2;
    }
    Some(unit as f64)
}

/// The color at `t` (0 to 1) from `a` to `b`.
pub(crate) fn mix(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let c = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    Color { r: c(a.r, b.r), g: c(a.g, b.g), b: c(a.b, b.b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eye_candy_settings() {
        let t = built_in("eye.candy.sixties").unwrap();
        assert_eq!(t.background, Some(Paint::Gradient(hex(0x2978A2), Color::WHITE)));
        assert_eq!(t.border, Some(Some((hex(0x1B506C), 3.0))));
        assert_eq!(t.series_color(0), Some(hex(0xFA6112)));
        assert_eq!(t.series_color(8), Some(hex(0xFA6112)));
        assert_eq!(t.subtitle.position, Some(Edge::Bottom));
        assert_eq!(t.legend.position, Some(Edge::Right));
        let p = t.padding_for(555.0, 300.0);
        assert!((p.top - 6.0).abs() < 1e-9 && (p.left - 11.1).abs() < 1e-9);
        assert!(built_in("nope").is_none());
    }

    #[test]
    fn theme_fonts_sit_between_the_chart_and_the_template() {
        let t = built_in("aegean").unwrap();
        let base = FontSpec {
            name: "DejaVu Sans".into(),
            size: 10.0,
            bold: false,
            italic: false,
            underline: false,
            strike: false,
            pdf_font: None,
        };
        let f = t.font(&t.title.font, &base, &FontTheme::default());
        assert_eq!((f.size, f.bold), (18.0, true));
        let own = FontTheme { size: Some(12.0), ..Default::default() };
        let f = t.font(&t.title.font, &base, &own);
        assert_eq!((f.size, f.bold), (12.0, true));
        // A font the theme does not size takes its base font size.
        let f = t.font(&FontTheme::default(), &base, &FontTheme::default());
        assert_eq!(f.size, 9.0);
    }

    #[test]
    fn tick_count_units() {
        // JasperReports 6.20.6 gives the eye.candy.sixties bars of 0 to 64.05 a unit of 15.
        assert_eq!(tick_unit_for_count(64.05, 5, 1.0), Some(15.0));
        // An empty chart (0 to 1.05) keeps its automatic unit.
        assert_eq!(tick_unit_for_count(1.05, 5, 1.0), None);
        assert_eq!(tick_unit_for_count(1000.0, 5, 1.0), Some(250.0));
        assert_eq!(tick_unit_for_count(470.0, 5, 1.0), Some(95.0));
    }

    #[test]
    fn xml_theme() {
        let src = r##"<chart-theme>
  <chart-settings border-visible="true">
    <padding top="5" left="5" bottom="5" right="5"/>
    <background-paint type="gradient-paint" color1="#DCE8F5" color2="#FFFFFF"/>
    <border-paint type="color" color="#1F4E79"/>
    <stroke width="2.0"/>
  </chart-settings>
  <title-settings position="Top" horizontal-alignment="HorizontalAlignment.LEFT">
    <font font-size="13.0" bold="true"/>
    <foreground-paint type="color" color="#1F4E79"/>
  </title-settings>
  <legend-settings position="Right" show-legend="true">
    <frame type="line-border"><paint type="color" color="#000000"/><line-stroke width="0.0"/></frame>
    <background-paint type="color" color="rgba(242, 39, 93, 0.0)"/>
  </legend-settings>
  <plot-settings outline-visible="false" domain-gridline-visible="false">
    <series-color-sequence type="color" color="#1F4E79"/>
    <series-color-sequence type="color" color="#2E75B6"/>
    <range-gridline-paint type="color" color="#9DC3E6"/>
  </plot-settings>
  <range-axis-settings line-visible="false" tick-marks-visible="false"/>
</chart-theme>"##;
        let t = parse_xml("blue", src).unwrap();
        assert_eq!(t.background, Some(Paint::Gradient(hex(0xDCE8F5), Color::WHITE)));
        assert_eq!(t.border, Some(Some((hex(0x1F4E79), 2.0))));
        assert_eq!(t.padding_for(300.0, 200.0).left, 5.0);
        assert_eq!(t.title.align, Some(Align::Left));
        assert_eq!(t.title.font.size, Some(13.0));
        assert_eq!(t.legend.frame, Some(Frame::None));
        assert_eq!(t.legend.background, None);
        assert_eq!(t.plot_outline, Some(None));
        assert_eq!(t.series_colors, vec![hex(0x1F4E79), hex(0x2E75B6)]);
        assert_eq!(t.domain_grid, Some(None));
        assert_eq!(t.range_grid, Some(Some(Line { color: hex(0x9DC3E6), width: 0.5, dash: None })));
        assert_eq!(t.range_axis.line, Some(None));
        assert_eq!(t.range_axis.tick_marks, Some(false));
        assert!(parse_xml("x", "<jasperReport/>").is_err());
    }

    /// The settings of the charts of `jrxml`, read with `files` as its resources.
    fn charts(jrxml: &str, files: &[(&str, &str)]) -> (Vec<super::super::Settings>, Vec<String>) {
        let load = |name: &str| files.iter().find(|(n, _)| *n == name).map(|(_, c)| c.as_bytes().to_vec());
        let report = crate::jrxml::parse_report_with(jrxml, &load).unwrap();
        let mut out = Vec::new();
        for band in report.summary.iter() {
            for e in &band.elements {
                if let crate::model::ElementKind::Chart(c) = &e.kind {
                    out.push(super::super::settings(c));
                }
            }
        }
        (out, report.warnings.clone())
    }

    fn report(property: &str, chart_attrs: &[&str]) -> String {
        let charts: String = chart_attrs
            .iter()
            .enumerate()
            .map(|(i, a)| {
                format!(
                    r#"<pieChart><chart {a}><reportElement x="0" y="{}" width="200" height="100"/><chartTitle><titleExpression><![CDATA["T{i}"]]></titleExpression></chartTitle></chart>
                    <pieDataset><keyExpression><![CDATA["a"]]></keyExpression><valueExpression><![CDATA[1]]></valueExpression></pieDataset><piePlot><plot/></piePlot></pieChart>"#,
                    i * 100
                )
            })
            .collect();
        format!(
            r#"<jasperReport name="t" pageWidth="300" pageHeight="800" columnWidth="300" leftMargin="0" rightMargin="0" topMargin="0" bottomMargin="0">{property}<summary><band height="700">{charts}</band></summary></jasperReport>"#
        )
    }

    #[test]
    fn where_a_chart_gets_its_theme() {
        let name = |s: &super::super::Settings| s.theme.as_ref().map(|t| t.name.clone());
        // The report's property, a chart's own theme over it, and "default" for none.
        let prop = r#"<property name="net.sf.jasperreports.chart.theme" value="aegean"/>"#;
        let (s, warnings) = charts(&report(prop, &["", r#"theme="eye.candy.sixties""#, r#"theme="default""#]), &[]);
        assert_eq!(s.iter().map(name).collect::<Vec<_>>(), vec![Some("aegean".into()), Some("eye.candy.sixties".into()), None]);
        assert!(warnings.iter().any(|w| w.contains("`aegean`") && w.contains("meters")));
        // A jasperreports.properties among the resources.
        let props = (
            "jasperreports.properties",
            "net.sf.jasperreports.chart.theme=generic
",
        );
        let (s, _) = charts(&report("", &[""]), &[props]);
        assert_eq!(name(&s[0]).as_deref(), Some("generic"));
        // A theme nobody has: the default look, and a warning.
        let (s, warnings) = charts(&report("", &[r#"theme="nowhere""#]), &[]);
        assert!(s[0].theme.is_none());
        assert!(warnings.iter().any(|w| w.contains("`nowhere` is not found")));
    }

    #[test]
    fn xml_themes_come_from_the_extension_properties() {
        let ext = (
            "jasperreports_extension.properties",
            "net.sf.jasperreports.xml.chart.theme.mine=themes/mine.jrctx\nnet.sf.jasperreports.xml.chart.theme.gone=themes/gone.jrctx\n",
        );
        let theme = (
            "themes/mine.jrctx",
            r##"<chart-theme><title-settings><foreground-paint type="color" color="#112233"/></title-settings><plot-settings><series-color-sequence type="color" color="#445566"/><background-image type="file" file="x.png"/></plot-settings></chart-theme>"##,
        );
        let (s, warnings) = charts(&report("", &[r#"theme="mine""#, r#"theme="gone""#]), &[ext, theme]);
        let t = s[0].theme.as_ref().unwrap();
        assert_eq!(t.name, "mine");
        assert!(s[0].theme_series);
        assert!(warnings.iter().any(|w| w.contains("`mine`") && w.contains("background images")));
        assert!(s[1].theme.is_none());
        assert!(warnings.iter().any(|w| w.contains("`gone` cannot be read")));
    }

    #[test]
    fn registered_xml_themes() {
        let props = b"net.sf.jasperreports.extension.registry.factory.xml.chart.themes=x\nnet.sf.jasperreports.xml.chart.theme.ferro.blue=/themes/blue.jrctx\n";
        assert_eq!(registered(props), vec![("ferro.blue".to_string(), "themes/blue.jrctx".to_string())]);
    }
}
