//! With `printOrder="Horizontal"`, detail bands keep their designed height, as JasperReports
//! 6.20.6 and 7.1.1 fill them (`JRHorizontalFiller.fillDetail` uses `fillFixedBand`:
//! `JRFillBand.fill()`, overflow not allowed, and the next band goes below the designed height):
//! a stretching text is cut at the band's bottom, what stretches with the band stays as
//! designed, what is pushed below the bottom is not printed, and a band whose blank lines were
//! removed still takes its designed height. The texts and positions below are what both print.

use ferroreport::print::PrintItem;
use ferroreport::Renderer;
use std::path::PathBuf;

fn texts(items: &[PrintItem], out: &mut Vec<String>) {
    for item in items {
        match item {
            PrintItem::Text(t) => out.extend(t.lines.iter().map(|l| l.text.clone())),
            PrintItem::Cell(_, inner) => texts(std::slice::from_ref(inner), out),
            PrintItem::Group(inner) => texts(inner, out),
            _ => {}
        }
    }
}

/// The tops of a page's rectangles `h` points tall, top to bottom, one per row of columns.
fn rows_of(items: &[PrintItem], h: f32) -> Vec<f32> {
    let mut out: Vec<f32> = items
        .iter()
        .filter_map(|i| if let PrintItem::Rect { y, h: rh, .. } = i { Some((*y, *rh)) } else { None })
        .filter(|r| (r.1 - h).abs() < 1e-3)
        .map(|r| r.0)
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out.dedup();
    out
}

/// How many rectangles of a page are `h` points tall.
fn count_of(items: &[PrintItem], h: f32) -> usize {
    items.iter().filter(|i| matches!(i, PrintItem::Rect { h: rh, .. } if (rh - h).abs() < 1e-3)).count()
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/75-horizontal-detail-no-stretch")
}

#[test]
fn horizontal_detail_bands_of_the_fixture_keep_their_designed_height() {
    let dir = fixture();
    let template = std::fs::read_to_string(dir.join("report.jrxml")).unwrap();
    let data: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("data.json")).unwrap()).unwrap();
    let mut renderer = Renderer::new().resource_dir(&dir);
    let report = renderer.parse(&template).unwrap();
    let records = ferroreport::data::records_from_json(&report, &data).unwrap();
    let doc = renderer.fill(&report, &records, Default::default()).unwrap();
    assert_eq!(doc.pages.len(), 2);

    // The rectangles that stretch with their band (28 and 11 pt) keep their designed height,
    // and rows of columns follow each other by the bands' designed heights: 30 + 12, and 10
    // more for a row with the third band, whose blank line was removed in some of its cells.
    assert_eq!(rows_of(&doc.pages[0].items, 28.0), [59.0, 101.0, 153.0, 205.0]);
    assert_eq!(rows_of(&doc.pages[0].items, 11.0), [88.0, 130.0, 182.0, 234.0]);
    assert_eq!(rows_of(&doc.pages[1].items, 28.0), [35.0, 77.0, 129.0, 181.0]);
    assert_eq!((count_of(&doc.pages[0].items, 28.0), count_of(&doc.pages[1].items, 28.0)), (12, 10));
    // The column footers, cut to the one line of their texts that fits, at the bottom.
    for page in &doc.pages {
        assert_eq!(rows_of(&page.items, 12.0), [271.0]);
        assert_eq!(count_of(&page.items, 12.0), 3);
    }

    let mut all = Vec::new();
    for page in &doc.pages {
        texts(&page.items, &mut all);
    }
    let count = |s: &str| all.iter().filter(|t| t.as_str() == s).count();
    // Each note keeps the one line that fits above its band's bottom.
    assert_eq!(count("A longer note that wraps"), 5);
    assert_eq!(count("A note long enough to"), 5);
    assert_eq!(count("Two lines: this one wraps"), 4);
    assert!(!all.iter().any(|t| t.starts_with("over") || t.starts_with("wrap over") || t == "once."), "{all:?}");
    // Every code floats below its note and fits: the 7 of the 22 entries without one are
    // those numbered by a multiple of 3.
    assert_eq!(all.iter().filter(|t| t.starts_with("code ")).count(), 15);
    assert_eq!(count("every fourth entry"), 5);
    assert_eq!(count("every eighth entry"), 2);
    // The second band's text keeps its first line.
    assert!(all.contains(&"Entry 03 / Two lines: this one wraps".to_string()), "{all:?}");
    for page in 1..=2 {
        for column in 1..=3 {
            let first = format!("Footer of column {column} on page {page}, a text");
            assert!(all.contains(&first), "{all:?}");
        }
    }
    assert!(!all.iter().any(|t| t.contains("two lines long")), "{all:?}");
}
