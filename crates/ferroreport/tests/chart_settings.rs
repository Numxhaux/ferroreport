//! Chart settings that `ChartElement` has no public field for (its theme, the title's position,
//! `foregroundAlpha`, the render type) travel with the parsed report: two reports parsed in one
//! process with otherwise identical charts never see each other's (issue #246).

use ferroreport::Renderer;

/// A bar chart; `chart` and `plot` are put in its `<chart>` and `<plot>` tags, `title` in its
/// `<chartTitle>`, `when` is its `incrementWhenExpression`.
fn template(chart: &str, title: &str, plot: &str, when: Option<&str>) -> String {
    let when = when.map(|w| format!("<incrementWhenExpression><![CDATA[{w}]]></incrementWhenExpression>")).unwrap_or_default();
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="t" pageWidth="320" pageHeight="300" columnWidth="280" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
  <style name="B" isDefault="true" fontName="DejaVu Sans" fontSize="9"/>
  <field name="region" class="java.lang.String"/>
  <field name="quarter" class="java.lang.String"/>
  <field name="sales" class="java.lang.Double"/>
  <title><band height="240">
    <barChart>
      <chart evaluationTime="Report" {chart}>
        <reportElement x="0" y="0" width="280" height="240"/>
        <chartTitle {title}><titleExpression><![CDATA["Sales by quarter"]]></titleExpression></chartTitle>
      </chart>
      <categoryDataset>
        <dataset>{when}</dataset>
        <categorySeries>
          <seriesExpression><![CDATA[$F{{region}}]]></seriesExpression>
          <categoryExpression><![CDATA[$F{{quarter}}]]></categoryExpression>
          <valueExpression><![CDATA[$F{{sales}}]]></valueExpression>
        </categorySeries>
      </categoryDataset>
      <barPlot><plot {plot}/></barPlot>
    </barChart>
  </band></title>
</jasperReport>"##
    )
}

fn rows() -> serde_json::Value {
    serde_json::json!([
        {"region": "North", "quarter": "Q1", "sales": 10.0},
        {"region": "North", "quarter": "Q2", "sales": 14.0},
        {"region": "South", "quarter": "Q1", "sales": 7.0},
        {"region": "South", "quarter": "Q2", "sales": 3.0},
    ])
}

/// What a report draws, page by page.
fn render(report: &ferroreport::Report, rows: &serde_json::Value) -> String {
    let records = ferroreport::data::records_from_json(report, rows).unwrap();
    let doc = Renderer::new().fill(report, &records, Default::default()).unwrap();
    format!("{:?}", doc.pages)
}

/// Pairs of templates whose charts differ only in settings `ChartElement` has no field for, or
/// in their theme.
fn pairs() -> Vec<(String, String)> {
    vec![
        // The title's position, the plot's alpha and the render type.
        (template("", "", "", None), template(r#"renderType="svg""#, r#"position="Bottom""#, r#"foregroundAlpha="0.4""#, None)),
        // Two chart themes.
        (template(r#"theme="aegean""#, "", "", None), template(r#"theme="generic""#, "", "", None)),
        // A theme against none, with an increment condition.
        (template(r#"theme="eye.candy.sixties""#, "", "", Some("$F{sales} > 5")), template("", "", "", Some("$F{sales} > 5"))),
    ]
}

#[test]
fn reports_parsed_in_one_process_keep_their_own_chart_settings() {
    let data = rows();
    for (source_a, source_b) in pairs() {
        let a = ferroreport::parse(&source_a).unwrap();
        let want_a = render(&a, &data);
        let b = ferroreport::parse(&source_b).unwrap();
        let want_b = render(&b, &data);
        assert_ne!(want_a, want_b, "the settings change what is drawn");
        // Parsing the second report changed nothing of the first, nor parsing the first again
        // anything of the second.
        assert_eq!(render(&a, &data), want_a);
        let again = ferroreport::parse(&source_a).unwrap();
        assert_eq!(render(&b, &data), want_b);
        assert_eq!(render(&again, &data), want_a);
    }
}

#[test]
fn reports_parsed_and_drawn_on_two_threads_keep_their_own_chart_settings() {
    let data = rows();
    for (a, b) in pairs() {
        let want_a = render(&ferroreport::parse(&a).unwrap(), &data);
        let want_b = render(&ferroreport::parse(&b).unwrap(), &data);
        assert_ne!(want_a, want_b);
        std::thread::scope(|s| {
            for (source, want) in [(&a, &want_a), (&b, &want_b)] {
                let data = &data;
                s.spawn(move || {
                    for _ in 0..25 {
                        let report = ferroreport::parse(source).unwrap();
                        assert_eq!(&render(&report, data), want);
                    }
                });
            }
        });
    }
}

#[test]
fn a_chart_with_settings_keeps_its_increment_condition() {
    // Rows the condition leaves out are not in the chart: as if they were not there.
    let source =
        template(r#"renderType="svg" theme="aegean""#, r#"position="Bottom""#, r#"foregroundAlpha="0.4""#, Some("$F{sales} > 5"));
    let report = ferroreport::parse(&source).unwrap();
    let all = render(&report, &rows());
    let kept: Vec<_> = rows().as_array().unwrap().iter().filter(|r| r["sales"].as_f64().unwrap() > 5.0).cloned().collect();
    assert_eq!(all, render(&report, &serde_json::Value::Array(kept)));
    let none = template(r#"renderType="svg" theme="aegean""#, r#"position="Bottom""#, r#"foregroundAlpha="0.4""#, None);
    assert_ne!(all, render(&ferroreport::parse(&none).unwrap(), &rows()), "the condition leaves rows out");
}
