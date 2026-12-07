use ferroreport::model::{FieldKind, FormField};
use ferroreport::print::{CellInfo, PrintDocument, PrintItem};
use ferroreport::Renderer;

fn cells(doc: &PrintDocument) -> Vec<&CellInfo> {
    fn visit<'a>(items: &'a [PrintItem], out: &mut Vec<&'a CellInfo>) {
        for item in items {
            match item {
                PrintItem::Cell(cell, _) => out.push(cell),
                PrintItem::Group(items) | PrintItem::Transform(_, items) | PrintItem::Paragraphs(_, items) => visit(items, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for page in &doc.pages {
        visit(&page.items, &mut out);
    }
    out
}

fn fields(doc: &PrintDocument) -> Vec<&FormField> {
    cells(doc).into_iter().filter_map(|c| c.field.as_deref()).collect()
}

fn template(properties: &str, evaluation: &str) -> String {
    format!(
        r#"<jasperReport name="fields" pageWidth="300" pageHeight="400" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <field name="value" class="java.lang.String"/>
    <field name="kind" class="java.lang.String"/>
    <field name="n" class="java.lang.Integer"/>
    <variable name="total" class="java.lang.Integer" calculation="Sum"><variableExpression>$F{{n}}</variableExpression></variable>
    <detail><band height="20"><textField evaluationTime="{evaluation}">
        <reportElement x="0" y="0" width="240" height="20">{properties}</reportElement>
        <textFieldExpression>"displayed"</textFieldExpression>
    </textField></band></detail>
</jasperReport>"#
    )
}

fn fill(template: &str, data: serde_json::Value) -> PrintDocument {
    let report = ferroreport::parse(template).unwrap();
    let records = ferroreport::data::records_from_json(&report, &data).unwrap();
    Renderer::new().fill(&report, &records, Default::default()).unwrap()
}

#[test]
fn field_values_override_fixed_values_without_changing_displayed_text() {
    let src = template(
        r#"<property name="net.sf.jasperreports.export.pdf.field.type" value="Text"/>
        <property name="net.sf.jasperreports.export.pdf.field.value" value="fixed"/>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">$F{value}</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.name">"row-" + $V{REPORT_COUNT}</propertyExpression>"#,
        "Now",
    );
    let report = ferroreport::parse(&src).unwrap();
    let mut renderer = Renderer::new();
    for values in
        [serde_json::json!([{"value": "first"}, {"value": null}, {"value": ""}]), serde_json::json!([{"value": "again"}])]
    {
        let records = ferroreport::data::records_from_json(&report, &values).unwrap();
        let doc = renderer.fill(&report, &records, Default::default()).unwrap();
        let actual = fields(&doc);
        assert_eq!(actual.len(), values.as_array().unwrap().len());
        for (i, field) in actual.iter().enumerate() {
            assert_eq!(field.value.as_deref(), Some(values[i]["value"].as_str().unwrap_or("")));
            assert_eq!(field.name.as_deref(), Some(format!("row-{}", i + 1).as_str()));
        }
        assert!(cells(&doc).iter().all(|c| c.text == "displayed"));
        assert!(!renderer.to_csv(&doc, &Default::default()).contains("first"));
        let pdf = renderer.to_pdf(&doc).unwrap();
        let pdf = String::from_utf8_lossy(&pdf);
        assert!(pdf.contains(&format!("/V ({})", values[0]["value"].as_str().unwrap())));
        if values.as_array().unwrap().len() > 1 {
            assert!(pdf.contains("/V ()"));
        }
    }
}

#[test]
fn dynamic_types_create_fields_and_null_types_remove_them() {
    let src = template(
        r#"<property name="net.sf.jasperreports.export.pdf.field.read.only" value="true"/>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.type">$F{kind}</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.choices">"one, two;three"</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.choice.separators">",;"</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">$F{value}</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.checked">$F{n} > 0 ? "true" : "false"</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.check.type">"Cross"</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.border.style">"Dashed"</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.text.multiline">"true"</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.combo.edit">"true"</propertyExpression>"#,
        "Now",
    );
    let doc = fill(
        &src,
        serde_json::json!([
            {"kind": "Combo", "value": "two", "n": 1}, {"kind": null, "n": 0},
            {"kind": "Check", "n": 0}, {"kind": "List"}, {"kind": "Radio"}, {"kind": "Text"}
        ]),
    );
    let f = fields(&doc);
    assert_eq!(
        f.iter().map(|f| f.kind).collect::<Vec<_>>(),
        vec![FieldKind::Combo, FieldKind::Check, FieldKind::List, FieldKind::Radio, FieldKind::Text]
    );
    assert_eq!(f[0].choices, ["one", "two", "three"]);
    assert_eq!(f[0].value.as_deref(), Some("two"));
    assert!(f[0].read_only && f[0].editable && f[0].multiline && f[0].checked);
    assert_eq!((f[0].check_char, f[0].border), ('8', 'D'));
    assert!(!f[1].checked);
    assert!(cells(&doc)[1].field.is_none());
}

#[test]
fn delayed_field_properties_use_their_evaluation_time() {
    for time in ["Report", "Auto", "Page", "Column"] {
        let src = template(
            r#"<propertyExpression name="net.sf.jasperreports.export.pdf.field.type">"Text"</propertyExpression>
            <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">"total=" + $V{total}</propertyExpression>"#,
            time,
        );
        let doc = fill(&src, serde_json::json!([{"n": 5}, {"n": 7}]));
        assert_eq!(fields(&doc).len(), 2, "{time}");
        assert!(fields(&doc).iter().all(|f| f.value.as_deref() == Some("total=12")), "{time}");
        let first_only = src.replace("</reportElement>", "<printWhenExpression>$F{n} == 5</printWhenExpression></reportElement>");
        let doc = fill(&first_only, serde_json::json!([{"n": 5}, {"n": 7}]));
        assert_eq!(fields(&doc).len(), 1, "{time}: printWhen is decided when the element is laid out");
        assert_eq!(fields(&doc)[0].value.as_deref(), Some("total=12"), "{time}");
    }
}

#[test]
fn absent_values_keep_the_text_fallback_and_null_flags_override_fixed_flags() {
    let src = template(
        r#"<property name="net.sf.jasperreports.export.pdf.field.type" value="Text"/>
        <property name="net.sf.jasperreports.export.pdf.field.read.only" value="true"/>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.read.only">null</propertyExpression>"#,
        "Now",
    );
    let doc = fill(&src, serde_json::json!([{}]));
    let f = fields(&doc);
    assert_eq!(f[0].value, None);
    assert!(!f[0].read_only);
    let pdf = Renderer::new().to_pdf(&doc).unwrap();
    assert!(String::from_utf8_lossy(&pdf).contains("/V (displayed)"));
}

#[test]
fn static_text_keeps_report_defaults_and_null_can_disable_a_fixed_field() {
    let src = template(
        r#"<propertyExpression name="net.sf.jasperreports.export.pdf.field.value">$F{value}</propertyExpression>"#,
        "Now",
    )
    .replace(
        "<field name=\"value\"",
        r#"<property name="net.sf.jasperreports.export.pdf.field.type" value="Text"/>
        <property name="net.sf.jasperreports.export.pdf.field.read.only" value="true"/><field name="value""#,
    )
    .replace("<textField evaluationTime=\"Now\">", "<staticText>")
    .replace("<textFieldExpression>\"displayed\"</textFieldExpression>", "<text>displayed</text>")
    .replace("</textField>", "</staticText>");
    let doc = fill(&src, serde_json::json!([{"value": "form"}]));
    assert_eq!(fields(&doc)[0].value.as_deref(), Some("form"));
    assert!(fields(&doc)[0].read_only);
    let disabled = src.replace(
        "</reportElement>",
        r#"<propertyExpression name="net.sf.jasperreports.export.pdf.field.type">null</propertyExpression></reportElement>"#,
    );
    assert!(fields(&fill(&disabled, serde_json::json!([{}]))).is_empty());
}

#[test]
fn ferro_and_jrxml_7_keep_field_expressions() {
    let src = r#"report "fields"
  field value String
  detail 20
    textField 0,0 100x20 : "displayed"
      propertyExpression net.sf.jasperreports.export.pdf.field.type : "Text"
      propertyExpression net.sf.jasperreports.export.pdf.field.value : $F{value}
"#;
    let xml = ferroreport::template::to_jrxml(src).unwrap();
    let v7 = r#"<jasperReport name="fields" pageWidth="300" pageHeight="400" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
        <field name="value" class="java.lang.String"/>
        <detail><band height="20"><element kind="textField" x="0" y="0" width="100" height="20">
            <propertyExpression name="net.sf.jasperreports.export.pdf.field.type">"Text"</propertyExpression>
            <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">$F{value}</propertyExpression>
            <expression>"displayed"</expression>
        </element></band></detail></jasperReport>"#;
    for src in [xml.as_str(), v7] {
        let doc = fill(src, serde_json::json!([{"value": "form"}]));
        assert_eq!(fields(&doc).len(), 1);
        assert_eq!(fields(&doc)[0].value.as_deref(), Some("form"));
    }
}

#[test]
fn field_expressions_report_errors_but_do_not_run_on_hidden_elements() {
    let src = template(
        r#"<property name="net.sf.jasperreports.export.pdf.field.type" value="Text"/>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">Integer.parseInt($F{value})</propertyExpression>"#,
        "Now",
    );
    let report = ferroreport::parse(&src).unwrap();
    let data = serde_json::json!([{"value": "not a number"}]);
    let records = ferroreport::data::records_from_json(&report, &data).unwrap();
    assert!(Renderer::new().fill(&report, &records, Default::default()).is_err());
    let hidden = src.replace("</reportElement>", "<printWhenExpression>false</printWhenExpression></reportElement>");
    assert!(fields(&fill(&hidden, data)).is_empty());

    let invalid = src.replace("Integer.parseInt($F{value})", "\"value\" +");
    let report = ferroreport::parse(&invalid).unwrap();
    assert!(report.warnings.iter().any(|w| w.contains("`net.sf.jasperreports.export.pdf.field.value` is left out")));
}

#[test]
fn fields_and_style_expressions_share_the_selected_conditional_variant() {
    let src = template(
        r##"<property name="net.sf.jasperreports.export.pdf.field.type" value="Text"/>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">$F{value}</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.style.forecolor">$F{n} == 2 ? "#FF0000" : null</propertyExpression>"##,
        "Now",
    )
    .replace(
        "<field name=\"value\"",
        r##"<style name="conditional" isDefault="true"><conditionalStyle>
        <conditionExpression>$F{n} > 0</conditionExpression><style forecolor="#0000FF"/>
        </conditionalStyle></style><field name="value""##,
    );
    let doc = fill(&src, serde_json::json!([{"n": 0, "value": "zero"}, {"n": 1, "value": "one"}, {"n": 2, "value": "two"}]));
    let c = cells(&doc);
    assert_eq!(
        c.iter().map(|c| c.field.as_ref().unwrap().value.as_deref()).collect::<Vec<_>>(),
        [Some("zero"), Some("one"), Some("two")]
    );
    assert_eq!(
        c.iter().map(|c| c.color).collect::<Vec<_>>(),
        [
            ferroreport::model::Color::BLACK,
            ferroreport::model::Color { r: 0, g: 0, b: 255 },
            ferroreport::model::Color { r: 255, g: 0, b: 0 }
        ]
    );
}

#[test]
fn page_and_group_resets_do_not_leak_into_other_fields() {
    let properties = r#"<propertyExpression name="net.sf.jasperreports.export.pdf.field.type">"Text"</propertyExpression>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">"total=" + $V{total}</propertyExpression>"#;
    for time in ["Page", "Group"] {
        let mut src =
            template(properties, time).replace("calculation=\"Sum\"", &format!("calculation=\"Sum\" resetType=\"{time}\""));
        if time == "Page" {
            src = src.replace("pageHeight=\"400\"", "pageHeight=\"80\"");
        } else {
            src = src
                .replace("resetType=\"Group\"", "resetType=\"Group\" resetGroup=\"G\"")
                .replace("evaluationTime=\"Group\"", "evaluationTime=\"Group\" evaluationGroup=\"G\"")
                .replace("<detail>", "<group name=\"G\"><groupExpression>$F{n} &lt; 3</groupExpression></group><detail>");
        }
        let doc = fill(&src, serde_json::json!([{"n": 1}, {"n": 2}, {"n": 3}, {"n": 4}]));
        assert_eq!(
            fields(&doc).iter().map(|f| f.value.as_deref()).collect::<Vec<_>>(),
            [Some("total=3"), Some("total=3"), Some("total=7"), Some("total=7")],
            "{time}"
        );
    }
}

#[test]
fn a_print_condition_is_decided_once_for_each_field() {
    let src = template(
        r#"<property name="net.sf.jasperreports.export.pdf.field.type" value="Text"/>
        <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">"evaluated"</propertyExpression>
        <printWhenExpression>RAND() &lt; 0.5</printWhenExpression>"#,
        "Now",
    );
    let doc = fill(&src, serde_json::Value::Array(vec![serde_json::json!({}); 100]));
    // Whichever rows print, their property expressions must have been evaluated.
    assert!(fields(&doc).iter().all(|f| f.value.as_deref() == Some("evaluated")));
}

#[test]
fn deferred_properties_survive_a_band_continuing_on_the_next_page() {
    let src = r##"<jasperReport name="continuation" pageWidth="300" pageHeight="100" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
        <field name="long" class="java.lang.String"/>
        <detail><band height="40">
            <textField textAdjust="StretchHeight">
                <reportElement x="0" y="0" width="200" height="20"/>
                <textFieldExpression>$F{long}</textFieldExpression>
            </textField>
            <textField evaluationTime="Report">
                <reportElement positionType="Float" x="0" y="20" width="200" height="20">
                    <propertyExpression name="net.sf.jasperreports.export.pdf.field.type">"Text"</propertyExpression>
                    <propertyExpression name="net.sf.jasperreports.export.pdf.field.value">"evaluated"</propertyExpression>
                    <propertyExpression name="net.sf.jasperreports.style.forecolor">"#FF0000"</propertyExpression>
                </reportElement>
                <textFieldExpression>"deferred"</textFieldExpression>
            </textField>
        </band></detail>
    </jasperReport>"##;
    for field in [true, false] {
        let src = if field {
            src.to_string()
        } else {
            src.lines().filter(|line| !line.contains("export.pdf.field")).collect::<Vec<_>>().join("\n")
        };
        let doc = fill(&src, serde_json::json!([{"long": "line\n".repeat(10)}]));
        assert!(doc.pages.len() > 1);
        let c = cells(&doc).into_iter().find(|c| c.text == "deferred").unwrap();
        assert_eq!(c.color, ferroreport::model::Color { r: 255, g: 0, b: 0 });
        if field {
            assert_eq!(c.field.as_ref().unwrap().value.as_deref(), Some("evaluated"));
        }
    }
}
