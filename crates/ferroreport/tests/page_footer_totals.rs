//! The page footer of a table, list or subreport on the pages it continues past: filled when
//! the page ends, with the values of that moment (running totals so far), as JasperReports
//! 6.20.6 and 7.1.1 fill it. The numbers below are what both print.

use ferroreport::print::PrintItem;
use ferroreport::Renderer;
use std::path::{Path, PathBuf};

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

/// The texts of each page, in the order they were printed.
fn pages(dir: &Path, template: &str, data: &serde_json::Value) -> Vec<Vec<String>> {
    let mut renderer = Renderer::new().resource_dir(dir);
    let report = renderer.parse(template).unwrap();
    let records = ferroreport::data::records_from_json(&report, data).unwrap();
    let doc = renderer.fill(&report, &records, Default::default()).unwrap();
    doc.pages
        .iter()
        .map(|p| {
            let mut out = Vec::new();
            texts(&p.items, &mut out);
            out
        })
        .collect()
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/70-table-footer-totals")
}

/// The texts that follow `label` on a page: the cells of that row of the table.
fn row(page: &[String], label: &str) -> Vec<String> {
    let at = page.iter().position(|t| t == label).unwrap_or_else(|| panic!("no {label:?} in {page:?}"));
    page[at + 1..].iter().take_while(|t| t.len() <= 5 && !t.starts_with("Page")).cloned().collect()
}

#[test]
fn table_column_footers_show_the_running_totals_of_each_page() {
    let dir = fixture();
    let template = std::fs::read_to_string(dir.join("report.jrxml")).unwrap();
    let data: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("data.json")).unwrap()).unwrap();
    let pages = pages(&dir, &template, &data);
    assert_eq!(pages.len(), 3);
    // Sum and Count as the page ends ("Now"), evaluationTime Auto and Report (the table's
    // final values), Page (as the page ends) and Group (when the group running at the page
    // break ends).
    let footers: Vec<Vec<String>> = pages.iter().map(|p| row(p, "Column footer")).collect();
    assert_eq!(
        footers,
        [
            ["S126", "C10", "A389", "R389", "T126", "K116"],
            ["S302", "C24", "A389", "R389", "T302", "K147"],
            ["S389", "C30", "A389", "R389", "T389", "K147"],
        ]
    );
    assert_eq!(row(&pages[2], "Table footer"), ["S389", "C30", "A389", "R389"]);
    // The group footers, and the total in the table header (evaluationTime="Report").
    assert_eq!(row(&pages[0], "Subtotal Hardware"), ["G126", "S126"]);
    assert_eq!(row(&pages[1], "Subtotal Software"), ["G116", "S242"]);
    assert_eq!(row(&pages[2], "Subtotal Services"), ["G147", "S389"]);
    assert_eq!(row(&pages[0], "Grand total (Report)")[0], "389");
}

const MASTER: &str = r#"<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="master" pageWidth="420" pageHeight="320" columnWidth="380" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
	<style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="8"/>
	<field name="items" class="java.util.List"/>
	<title><band height="24"><staticText><reportElement x="0" y="0" width="380" height="20"/><text><![CDATA[Title]]></text></staticText></band></title>
	<detail><band height="80">
		<subreport><reportElement x="0" y="0" width="380" height="80"/>
			<dataSourceExpression><![CDATA[new net.sf.jasperreports.engine.data.JRMapCollectionDataSource($F{items})]]></dataSourceExpression>
			<subreportExpression><![CDATA["sub.jasper"]]></subreportExpression>
		</subreport>
	</band></detail>
	<pageFooter><band height="14"><textField><reportElement x="0" y="0" width="380" height="14"/><textFieldExpression><![CDATA["Page " + $V{PAGE_NUMBER}]]></textFieldExpression></textField></band></pageFooter>
</jasperReport>"#;

const SUB: &str = r#"<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="sub" pageWidth="380" pageHeight="800" columnWidth="380" leftMargin="0" rightMargin="0" topMargin="0" bottomMargin="0">
	<style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="8"/>
	<field name="name" class="java.lang.String"/>
	<field name="amount" class="java.lang.Integer"/>
	<variable name="total" class="java.lang.Integer" calculation="Sum"><variableExpression><![CDATA[$F{amount}]]></variableExpression></variable>
	<columnHeader><band height="14"><staticText><reportElement x="0" y="0" width="200" height="14"/><text><![CDATA[Sub header]]></text></staticText></band></columnHeader>
	<detail><band height="14">
		<textField><reportElement x="0" y="0" width="200" height="14"/><textFieldExpression><![CDATA[$F{name}]]></textFieldExpression></textField>
		<textField><reportElement x="200" y="0" width="60" height="14"/><textFieldExpression><![CDATA[$V{total}]]></textFieldExpression></textField>
	</band></detail>
	<pageFooter><band height="14"><textField><reportElement x="0" y="0" width="200" height="14"/><textFieldExpression><![CDATA["Sub footer " + $V{total} + " / " + $V{REPORT_COUNT}]]></textFieldExpression></textField></band></pageFooter>
	<summary><band height="14"><textField><reportElement x="0" y="0" width="200" height="14"/><textFieldExpression><![CDATA["Sub summary " + $V{total}]]></textFieldExpression></textField></band></summary>
</jasperReport>"#;

#[test]
fn subreport_page_footer_shows_the_running_totals_of_each_page() {
    let dir = std::env::temp_dir().join(format!("ferroreport-footer-totals-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("sub.jrxml"), SUB).unwrap();
    let data: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(fixture().join("data.json")).unwrap()).unwrap();
    let pages = pages(&dir, MASTER, &data);
    let footers: Vec<Vec<&String>> = pages
        .iter()
        .map(|p| p.iter().filter(|t| t.starts_with("Sub footer") || t.starts_with("Sub summary")).collect())
        .collect();
    assert_eq!(footers, [vec!["Sub footer 178 / 15"], vec!["Sub summary 389", "Sub footer 389 / 30"]]);
    std::fs::remove_dir_all(&dir).ok();
}
