//! Crosstabs take in the rows of their dataset as JasperReports adds them while it fills the
//! report (#111): the report's variables as they are on each row, `incrementWhenExpression`,
//! `resetType="Group"` and `isDataPreSorted`. The expected texts are JasperReports 6.20.6's.

use ferroreport::print::{PrintItem, PrintText};
use ferroreport::Renderer;
use std::path::PathBuf;

/// The texts of each page, in the order they are printed.
fn page_texts(template: &str, data: &serde_json::Value, params: &serde_json::Value) -> Vec<Vec<String>> {
    let report = ferroreport::parse(template).unwrap();
    let records = ferroreport::data::records_from_json(&report, data).unwrap();
    let params = ferroreport::params_from_json(&report, params).unwrap();
    let doc = Renderer::new().fill(&report, &records, params).unwrap();
    fn walk(item: &PrintItem, out: &mut Vec<String>) {
        match item {
            PrintItem::Text(PrintText { lines, .. }) => {
                out.push(lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" "))
            }
            PrintItem::Cell(_, inner) => walk(inner, out),
            PrintItem::Group(items) | PrintItem::Paragraphs(_, items) => items.iter().for_each(|i| walk(i, out)),
            _ => {}
        }
    }
    doc.pages
        .iter()
        .map(|p| {
            let mut out = Vec::new();
            p.items.iter().for_each(|i| walk(i, &mut out));
            out
        })
        .collect()
}

/// The texts that follow `start` (the first one that is), up to the first that is `end`.
fn between(texts: &[String], start: &str, end: &str) -> Vec<String> {
    let from = texts.iter().position(|t| t == start).unwrap_or_else(|| panic!("no {start:?} in {texts:?}"));
    let to = texts[from..].iter().position(|t| t == end).map_or(texts.len(), |i| from + i);
    texts[from + 1..to].to_vec()
}

fn fixture(name: &str) -> Vec<Vec<String>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures").join(name);
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
    page_texts(
        &read("report.jrxml"),
        &serde_json::from_str(&read("data.json")).unwrap(),
        &serde_json::from_str(&read("params.json")).unwrap(),
    )
}

#[test]
fn measures_read_the_report_variables_of_each_row_taken_in() {
    // The summary's crosstab sums `$V{Late}` (null when the order was on time) over the orders
    // with `$V{Late} != null`, and keeps the first value of the running count `$V{LateCount}`.
    let pages = fixture("76-crosstab-report-variables");
    assert_eq!(pages.len(), 2);
    let summary = between(&pages[1], "Mexico", "Norway");
    assert_eq!(
        summary,
        ["1 late, 5 d", "from #9", "1 late, 1 d", "from #8", "0 late, 0 d", "from #null", "2 late, 6 d", "from #9"]
    );
    let total = between(&pages[1], "Total", "\u{0}");
    // The grand totals: nine late orders out of fifteen, 29 days in all.
    assert_eq!(
        total[total.len() - 8..],
        ["4 late, 16 d", "from #5", "3 late, 9 d", "from #4", "2 late, 4 d", "from #7", "9 late, 29 d", "from #7"]
    );
}

#[test]
fn a_crosstab_reset_by_its_group_takes_in_the_rows_of_the_group() {
    let pages = fixture("76-crosstab-report-variables");
    let all: Vec<String> = pages.concat();
    // Each region's footer shows the late orders of that region only.
    let north = between(&all, "Region North", "Region South");
    let north_total = between(&north, "Norway", "\u{0}");
    assert_eq!(
        north_total[north_total.len() - 6..],
        ["1 late, 6 d", "from #5", "1 late, 2 d", "from #6", "2 late, 8 d", "from #5"]
    );
    let east = between(&all, "Region East", "Region North");
    assert!(!east.iter().any(|t| t == "Canada" || t == "Brazil"), "{east:?}");
    assert!(east.contains(&"4 late, 12 d".to_string()), "{east:?}");
}

#[test]
fn a_crosstab_over_a_subdataset_reads_its_variables() {
    // `incrementWhenExpression` and a measure read the subdataset's variables: the amount of
    // each line and the running sum of the amounts, as they were on the line.
    let pages = fixture("76-crosstab-report-variables");
    let lines = between(&pages[0], "Lines of 20 or more", "Order");
    assert_eq!(
        lines,
        [
            "large",
            "small",
            "Total",
            "Chai",
            "52.5",
            "run 250.75",
            "0.0",
            "run null",
            "52.5",
            "run 250.75",
            "Ikura",
            "37.5",
            "run 222.0",
            "0.0",
            "run null",
            "37.5",
            "run 222.0",
            "Tofu",
            "0.0",
            "run null",
            "139.5",
            "run 184.5",
            "139.5",
            "run 184.5",
            "Total",
            "90.0",
            "run 250.75",
            "139.5",
            "run 184.5",
            "229.5",
            "run 250.75",
        ]
    );
}

#[test]
fn presorted_data_keeps_the_order_of_the_rows() {
    let template = r#"<jasperReport name="presorted" pageWidth="300" pageHeight="400" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
	<field name="c" class="java.lang.String"/>
	<field name="q" class="java.lang.String"/>
	<field name="n" class="java.lang.Integer"/>
	<summary>
		<band height="60">
			<crosstab>
				<reportElement x="0" y="0" width="260" height="60"/>
				<crosstabDataset isDataPreSorted="true"/>
				<rowGroup name="c" width="60" totalPosition="End">
					<bucket class="java.lang.String"><bucketExpression><![CDATA[$F{c}]]></bucketExpression></bucket>
					<crosstabRowHeader><cellContents><textField><reportElement x="0" y="0" width="60" height="14"/><textFieldExpression><![CDATA["row " + $V{c}]]></textFieldExpression></textField></cellContents></crosstabRowHeader>
					<crosstabTotalRowHeader><cellContents><staticText><reportElement x="0" y="0" width="60" height="14"/><text><![CDATA[total]]></text></staticText></cellContents></crosstabTotalRowHeader>
				</rowGroup>
				<columnGroup name="q" height="14">
					<bucket class="java.lang.String"><bucketExpression><![CDATA[$F{q}]]></bucketExpression></bucket>
					<crosstabColumnHeader><cellContents><textField><reportElement x="0" y="0" width="50" height="14"/><textFieldExpression><![CDATA["col " + $V{q}]]></textFieldExpression></textField></cellContents></crosstabColumnHeader>
				</columnGroup>
				<measure name="sum" class="java.lang.Integer" calculation="Sum"><measureExpression><![CDATA[$F{n}]]></measureExpression></measure>
				<crosstabCell width="50" height="14"><cellContents><textField><reportElement x="0" y="0" width="50" height="14"/><textFieldExpression><![CDATA["v" + $V{sum}]]></textFieldExpression></textField></cellContents></crosstabCell>
				<crosstabCell width="50" height="14" rowTotalGroup="c"><cellContents><textField><reportElement x="0" y="0" width="50" height="14"/><textFieldExpression><![CDATA["t" + $V{sum}]]></textFieldExpression></textField></cellContents></crosstabCell>
			</crosstab>
		</band>
	</summary>
</jasperReport>"#;
    let data = serde_json::json!([
        {"c": "Zeta", "q": "Y", "n": 1}, {"c": "Zeta", "q": "X", "n": 2}, {"c": "Alpha", "q": "Y", "n": 4},
        {"c": "Alpha", "q": "X", "n": 8}, {"c": "Mid", "q": "X", "n": 16}
    ]);
    let pages = page_texts(template, &data, &serde_json::json!({}));
    assert_eq!(
        pages[0],
        ["col Y", "col X", "row Zeta", "v1", "v2", "row Alpha", "v4", "v8", "row Mid", "v0", "v16", "total", "t5", "t26"]
    );
}

#[test]
fn the_rows_of_a_subdataset_count_once_when_its_variables_are_read() {
    // The title's crosstab reads its subdataset's variables: its 7 rows are gone through again
    // for them, and still count once toward the row limit, with the report's 15.
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/76-crosstab-report-variables");
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
    let report = ferroreport::parse(&read("report.jrxml")).unwrap();
    let records = ferroreport::data::records_from_json(&report, &serde_json::from_str(&read("data.json")).unwrap()).unwrap();
    let render = |max: usize| {
        let params = ferroreport::params_from_json(&report, &serde_json::from_str(&read("params.json")).unwrap()).unwrap();
        Renderer::new().max_rows(Some(max)).fill(&report, &records, params)
    };
    assert_eq!(render(22).unwrap().pages.len(), 2);
    let err = render(21).unwrap_err();
    assert!(err.to_string().contains("more than 21 rows"), "{err}");
}
