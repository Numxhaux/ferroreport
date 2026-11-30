//! The box of a table or list component (its style's borders, padding and background): drawn
//! around the part of the component on each page, as JasperReports 6.20.6 and 7.1.1 draw it
//! (the templates below render to the same pixels in both; the numbers are theirs).

use ferroreport::model::{Color, ElementKind, COMPONENT_BOX};
use ferroreport::print::PrintItem;
use ferroreport::Renderer;

const RED: Color = Color { r: 255, g: 0, b: 0 };
const BLUE: Color = Color { r: 0, g: 0, b: 255 };

fn pages(template: &str) -> Vec<Vec<PrintItem>> {
    let report = ferroreport::parse(template).unwrap();
    let data = serde_json::json!([{}]);
    let records = ferroreport::data::records_from_json(&report, &data).unwrap();
    let doc = Renderer::new().fill(&report, &records, Default::default()).unwrap();
    doc.pages.into_iter().map(|p| p.items).collect()
}

/// The lines drawn in `color` on a page: (x1, y1, x2, y2, width).
fn lines(items: &[PrintItem], color: Color) -> Vec<[f32; 5]> {
    let mut out = Vec::new();
    for item in items {
        match item {
            PrintItem::Line { x1, y1, x2, y2, pen } if pen.color == color => out.push([*x1, *y1, *x2, *y2, pen.width]),
            PrintItem::Group(inner) => out.extend(lines(inner, color)),
            _ => {}
        }
    }
    out
}

/// The box drawn in `color`: (left, top, right, bottom) of its lines' centers.
fn frame(items: &[PrintItem], color: Color) -> Option<[f32; 4]> {
    let l = lines(items, color);
    let horizontal: Vec<_> = l.iter().filter(|l| l[1] == l[3]).collect();
    let vertical: Vec<_> = l.iter().filter(|l| l[0] == l[2]).collect();
    if horizontal.is_empty() || vertical.is_empty() {
        return None;
    }
    let xs = vertical.iter().map(|l| l[0]);
    let ys = horizontal.iter().map(|l| l[1]);
    Some([
        xs.clone().fold(f32::INFINITY, f32::min),
        ys.clone().fold(f32::INFINITY, f32::min),
        xs.fold(f32::NEG_INFINITY, f32::max),
        ys.fold(f32::NEG_INFINITY, f32::max),
    ])
}

fn texts(items: &[PrintItem]) -> Vec<(f32, f32, String)> {
    let mut out = Vec::new();
    for item in items {
        match item {
            PrintItem::Text(t) => out.extend(t.lines.iter().map(|l| (l.x, l.baseline, l.text.clone()))),
            PrintItem::Cell(_, inner) => out.extend(texts(std::slice::from_ref(inner))),
            PrintItem::Group(inner) => out.extend(texts(inner)),
            _ => {}
        }
    }
    out
}

const TABLE: &str = r##"<jasperReport name="t" pageWidth="400" pageHeight="300" columnWidth="360" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <style name="Base" default="true" fontName="DejaVu Sans" fontSize="9.0"/>
    <style name="Boxed"><box><pen lineWidth="1.0" lineColor="#FF0000"/></box></style>
    <dataset name="rows"/>
    <detail><band height="60">
        <element kind="component" x="20" y="5" width="300" height="50" style="Boxed">
            <component kind="table">
                <datasetRun subDataset="rows"><dataSourceExpression><![CDATA[new JREmptyDataSource(30)]]></dataSourceExpression></datasetRun>
                <column kind="single" width="150">
                    <columnHeader height="20"><element kind="staticText" x="0" y="0" width="150" height="20"><text><![CDATA[Head A]]></text></element></columnHeader>
                    <columnFooter height="15"><element kind="staticText" x="0" y="0" width="150" height="15"><text><![CDATA[Foot A]]></text></element></columnFooter>
                    <detailCell height="15"><element kind="textField" x="0" y="0" width="150" height="15"><expression><![CDATA["row " + $V{REPORT_COUNT}]]></expression></element></detailCell>
                </column>
                <column kind="single" width="150">
                    <columnHeader height="20"><element kind="staticText" x="0" y="0" width="150" height="20"><text><![CDATA[Head B]]></text></element></columnHeader>
                    <detailCell height="15"><element kind="textField" x="0" y="0" width="150" height="15"><expression><![CDATA["b" + $V{REPORT_COUNT}]]></expression></element></detailCell>
                </column>
            </component>
        </element>
    </band></detail>
</jasperReport>"##;

#[test]
fn a_table_split_across_pages_has_its_box_on_every_page() {
    let pages = pages(TABLE);
    assert_eq!(pages.len(), 3);
    // Each page's part: the column header, the rows that fit and the column footer, with the
    // box around it (14, 15 and 1 rows), as wide as the element.
    let want = [[40.0, 25.0, 340.0, 270.0], [40.0, 20.0, 340.0, 280.0], [40.0, 20.0, 340.0, 70.0]];
    for (page, want) in pages.iter().zip(want) {
        assert_eq!(frame(page, RED), Some(want));
        // All four sides, each 1 point wide.
        assert_eq!(lines(page, RED).len(), 4);
        assert!(lines(page, RED).iter().all(|l| l[4] == 1.0));
    }
    // The content is where it was without the box.
    let first = texts(&pages[0]);
    assert!(first.iter().any(|t| t.0 == 40.0 && t.2 == "Head A"), "{first:?}");
}

#[test]
fn a_table_without_a_box_is_read_and_drawn_as_before() {
    let plain = TABLE.replace(r#" style="Boxed""#, "");
    let report = ferroreport::parse(&plain).unwrap();
    let el = &report.detail[0].elements[0];
    assert!(matches!(el.kind, ElementKind::Table(_)), "{:?}", el.kind);
    assert!(pages(&plain).iter().all(|p| lines(p, RED).is_empty()));
    // With one, the table is the only child of the frame that carries the box.
    let report = ferroreport::parse(TABLE).unwrap();
    let ElementKind::Frame { children, boxed } = &report.detail[0].elements[0].kind else { panic!() };
    assert_eq!(boxed.top.width, 1.0);
    assert!(children[0].key.as_deref().is_some_and(|k| k.starts_with(COMPONENT_BOX)));
    assert!(matches!(children[0].kind, ElementKind::Table(_)));
}

#[test]
fn padding_moves_the_content_and_widens_the_box() {
    // A table's frame takes its padding around its rows and is as wide as its columns when they
    // are wider than the element; an empty table prints no frame; a list's frame is as tall as
    // its contents, which its padding moves down.
    let template = r##"<jasperReport name="p" pageWidth="400" pageHeight="300" columnWidth="360" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
        <style name="Base" default="true" fontName="DejaVu Sans" fontSize="9.0"/>
        <style name="Padded" mode="Opaque" backcolor="#FFFF99"><box topPadding="5" leftPadding="10" bottomPadding="8" rightPadding="6"><pen lineWidth="1.0" lineColor="#0000FF"/></box></style>
        <style name="Red"><box><pen lineWidth="2.0" lineColor="#FF0000"/></box></style>
        <dataset name="rows"/>
        <title height="200">
            <element kind="component" x="10" y="10" width="200" height="40" style="Padded">
                <component kind="table">
                    <datasetRun subDataset="rows"><dataSourceExpression><![CDATA[new JREmptyDataSource(3)]]></dataSourceExpression></datasetRun>
                    <column kind="single" width="100"><detailCell height="15"><element kind="textField" x="0" y="0" width="100" height="15"><expression><![CDATA["row " + $V{REPORT_COUNT}]]></expression></element></detailCell></column>
                    <column kind="single" width="100"><detailCell height="15"><element kind="textField" x="0" y="0" width="100" height="15"><expression><![CDATA["b" + $V{REPORT_COUNT}]]></expression></element></detailCell></column>
                </component>
            </element>
            <element kind="staticText" positionType="Float" x="10" y="52" width="200" height="12"><text><![CDATA[below]]></text></element>
            <element kind="component" positionType="Float" x="220" y="80" width="100" height="30" style="Red">
                <component kind="table">
                    <datasetRun subDataset="rows"><dataSourceExpression><![CDATA[new JREmptyDataSource(0)]]></dataSourceExpression></datasetRun>
                    <column kind="single" width="100"><detailCell height="15"><element kind="textField" x="0" y="0" width="100" height="15"><expression><![CDATA["never"]]></expression></element></detailCell></column>
                </component>
            </element>
            <element kind="component" positionType="Float" x="10" y="120" width="200" height="30" style="Padded">
                <component kind="list">
                    <datasetRun subDataset="rows"><dataSourceExpression><![CDATA[new JREmptyDataSource(2)]]></dataSourceExpression></datasetRun>
                    <contents height="15" width="200"><element kind="textField" x="0" y="0" width="200" height="15"><expression><![CDATA["item " + $V{REPORT_COUNT}]]></expression></element></contents>
                </component>
            </element>
            <element kind="component" x="220" y="10" width="100" height="30" style="Red">
                <component kind="table">
                    <datasetRun subDataset="rows"><dataSourceExpression><![CDATA[new JREmptyDataSource(2)]]></dataSourceExpression></datasetRun>
                    <column kind="single" width="130"><detailCell height="15"><element kind="textField" x="0" y="0" width="130" height="15"><expression><![CDATA["wide " + $V{REPORT_COUNT}]]></expression></element></detailCell></column>
                </component>
            </element>
        </title>
    </jasperReport>"##;
    let pages = pages(template);
    let page = &pages[0];
    let blue = lines(page, BLUE);
    assert_eq!(blue.len(), 8, "{blue:?}");
    // The table: 3 rows of 15 and 13 points of padding, 200 + 16 wide.
    let table: Vec<_> = blue.iter().filter(|l| l[1] < 120.0).copied().collect();
    let xs: Vec<f32> = table.iter().filter(|l| l[0] == l[2]).map(|l| l[0]).collect();
    let ys: Vec<f32> = table.iter().filter(|l| l[1] == l[3]).map(|l| l[1]).collect();
    assert_eq!((xs[0], xs[1]), (30.0, 246.0));
    assert_eq!((ys[0], ys[1]), (30.0, 88.0));
    let t = texts(page);
    let row1 = t.iter().find(|t| t.2 == "row 1").unwrap();
    assert_eq!(row1.0, 40.0);
    // What is below floats down with the padding: the text by 18 points (the table's 45 points
    // of rows and 13 of padding against its designed 40), its first line as far below the
    // table's first row as the frame is tall; the list stays 68 points below the text, its first
    // row 5 more (its top padding).
    let below = t.iter().find(|t| t.2 == "below").unwrap();
    let item1 = t.iter().find(|t| t.2 == "item 1").unwrap();
    assert!((below.1 - row1.1 - 55.0).abs() < 0.01, "{below:?} {row1:?}");
    assert!((item1.1 - below.1 - 73.0).abs() < 0.01, "{below:?} {item1:?}");
    // The list: as wide as the element, as tall as its two rows; the rows moved by the padding.
    let list: Vec<_> = blue.iter().filter(|l| l[1] >= 120.0).copied().collect();
    let ys: Vec<f32> = list.iter().filter(|l| l[1] == l[3]).map(|l| l[1]).collect();
    let xs: Vec<f32> = list.iter().filter(|l| l[0] == l[2]).map(|l| l[0]).collect();
    assert_eq!(xs[1] - xs[0], 200.0);
    assert_eq!(ys[1] - ys[0], 30.0);
    assert_eq!(item1.0, 40.0);
    // The backgrounds: the table's frame and the list's.
    let yellow = Color { r: 0xFF, g: 0xFF, b: 0x99 };
    let backs: Vec<_> = page
        .iter()
        .filter_map(|i| match i {
            PrintItem::Rect { x, y, w, h, fill: Some(c), .. } if *c == yellow => Some([*x, *y, *w, *h]),
            _ => None,
        })
        .collect();
    assert_eq!(backs.len(), 2);
    assert_eq!(backs[0], [30.0, 30.0, 216.0, 58.0]);
    // The empty table prints nothing; the wide one's box is as wide as its column.
    assert_eq!(frame(page, RED), Some([240.0, 30.0, 370.0, 60.0]));
}

#[test]
fn a_table_narrower_than_its_element_has_a_box_as_wide_as_the_element() {
    // As JasperReports 6.20.6 draws it (7.1.1 draws it as wide as the columns).
    let narrow = TABLE.replace(r#"width="150""#, r#"width="100""#);
    let pages = pages(&narrow);
    assert_eq!(frame(&pages[0], RED).map(|f| f[2] - f[0]), Some(300.0));
}
