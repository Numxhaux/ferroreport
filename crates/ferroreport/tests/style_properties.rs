//! Style properties (`net.sf.jasperreports.style.*`): fixed `<property>`s and
//! `<propertyExpression>`s on an element style it over everything else, as JasperReports' own
//! `PropertyStyleProvider` does in 6.20.6 and 7.1.1 (fixture 77 compares a whole report with
//! both).

use ferroreport::model::Color;
use ferroreport::print::PrintItem;
use ferroreport::Renderer;

const RED: Color = Color { r: 255, g: 0, b: 0 };
const BLUE: Color = Color { r: 0, g: 0, b: 255 };
const GREEN: Color = Color { r: 0, g: 128, b: 0 };
const BLACK: Color = Color::BLACK;

fn pages(template: &str, data: serde_json::Value) -> Vec<Vec<PrintItem>> {
    let report = ferroreport::parse(template).unwrap();
    let records = ferroreport::data::records_from_json(&report, &data).unwrap();
    let doc = Renderer::new().fill(&report, &records, Default::default()).unwrap();
    doc.pages.into_iter().map(|p| p.items).collect()
}

/// Everything drawn, groups and cells opened.
fn flat(items: &[PrintItem]) -> Vec<&PrintItem> {
    let mut out = Vec::new();
    for item in items {
        match item {
            PrintItem::Group(inner) | PrintItem::Transform(_, inner) | PrintItem::Paragraphs(_, inner) => out.extend(flat(inner)),
            PrintItem::Cell(_, inner) => out.extend(flat(std::slice::from_ref(inner))),
            other => out.push(other),
        }
    }
    out
}

/// The texts drawn: (text, color, baseline of its first line).
fn texts(items: &[PrintItem]) -> Vec<(String, Color, f32)> {
    flat(items)
        .into_iter()
        .filter_map(|i| match i {
            PrintItem::Text(t) => {
                Some((t.lines.iter().map(|l| l.text.as_str()).collect::<String>(), t.color, t.lines.first()?.baseline))
            }
            _ => None,
        })
        .collect()
}

/// The filled rectangles: (y, fill).
fn fills(items: &[PrintItem]) -> Vec<(f32, Color)> {
    flat(items)
        .into_iter()
        .filter_map(|i| match i {
            PrintItem::Rect { y, fill: Some(c), .. } => Some((*y, *c)),
            _ => None,
        })
        .collect()
}

/// The colors of the lines drawn (borders).
fn line_colors(items: &[PrintItem]) -> Vec<Color> {
    flat(items)
        .into_iter()
        .filter_map(|i| match i {
            PrintItem::Line { pen, .. } if pen.width > 0.0 => Some(pen.color),
            _ => None,
        })
        .collect()
}

fn color_of(items: &[PrintItem], text: &str) -> Color {
    texts(items).into_iter().find(|t| t.0 == text).unwrap_or_else(|| panic!("no text `{text}` in {:?}", texts(items))).1
}

const HEAD: &str = r#"<jasperReport name="t" pageWidth="300" pageHeight="400" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="9"/>
    <field name="n" class="java.lang.Integer"/>"#;

#[test]
fn fixed_style_properties_go_over_the_elements_own_colors() {
    let t = format!(
        r##"{HEAD}
    <title><band height="20">
        <staticText>
            <reportElement mode="Opaque" x="0" y="0" width="100" height="20" forecolor="#0000FF" backcolor="#0000FF">
                <property name="net.sf.jasperreports.style.backcolor" value="#FF0000"/>
                <property name="net.sf.jasperreports.style.forecolor" value="green"/>
            </reportElement>
            <text><![CDATA[Fixed]]></text>
        </staticText>
    </band></title>
</jasperReport>"##
    );
    let p = pages(&t, serde_json::json!([{}]));
    assert_eq!(fills(&p[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![RED]);
    assert_eq!(color_of(&p[0], "Fixed"), Color { r: 0, g: 255, b: 0 });
}

#[test]
fn property_expressions_color_each_row_from_its_data() {
    let t = format!(
        r##"{HEAD}
    <detail><band height="20">
        <textField>
            <reportElement mode="Opaque" x="0" y="0" width="100" height="20" backcolor="#FFFFFF">
                <propertyExpression name="net.sf.jasperreports.style.backcolor"><![CDATA[$F{{n}} < 0 ? "#FF0000" : "#0000FF"]]></propertyExpression>
                <propertyExpression name="net.sf.jasperreports.style.forecolor"><![CDATA[$F{{n}} < 0 ? "#008000" : null]]></propertyExpression>
            </reportElement>
            <textFieldExpression><![CDATA[$F{{n}}]]></textFieldExpression>
        </textField>
    </band></detail>
</jasperReport>"##
    );
    let p = pages(&t, serde_json::json!([{"n": 5}, {"n": -3}, {"n": 7}]));
    assert_eq!(fills(&p[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![BLUE, RED, BLUE]);
    // A null value sets nothing: the element keeps its own forecolor.
    assert_eq!(color_of(&p[0], "5"), BLACK);
    assert_eq!(color_of(&p[0], "-3"), GREEN);
}

#[test]
fn an_expression_wins_over_a_fixed_property_and_conditional_styles() {
    let t = r##"<jasperReport name="t" pageWidth="300" pageHeight="400" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="9"/>
    <style name="Big">
        <conditionalStyle>
            <conditionExpression><![CDATA[$F{n} > 10]]></conditionExpression>
            <style forecolor="#0000FF"/>
        </conditionalStyle>
    </style>
    <field name="n" class="java.lang.Integer"/>
    <detail><band height="20">
        <textField>
            <reportElement style="Big" x="0" y="0" width="100" height="20">
                <property name="net.sf.jasperreports.style.forecolor" value="#00FF00"/>
                <propertyExpression name="net.sf.jasperreports.style.forecolor"><![CDATA[$F{n} == 20 ? "#FF0000" : null]]></propertyExpression>
            </reportElement>
            <textFieldExpression><![CDATA[$F{n}]]></textFieldExpression>
        </textField>
    </band></detail>
</jasperReport>"##;
    let p = pages(t, serde_json::json!([{"n": 1}, {"n": 15}, {"n": 20}]));
    // The fixed property is replaced by the expression; a null leaves the style's color.
    assert_eq!(color_of(&p[0], "1"), BLACK);
    assert_eq!(color_of(&p[0], "15"), BLUE);
    assert_eq!(color_of(&p[0], "20"), RED);
}

#[test]
fn borders_without_a_color_of_their_own_take_the_new_forecolor() {
    let t = format!(
        r##"{HEAD}
    <title><band height="20">
        <textField>
            <reportElement x="0" y="0" width="100" height="20">
                <propertyExpression name="net.sf.jasperreports.style.forecolor"><![CDATA["#FF0000"]]></propertyExpression>
            </reportElement>
            <box><topPen lineWidth="1.0"/><bottomPen lineWidth="1.0" lineColor="#0000FF"/></box>
            <textFieldExpression><![CDATA["boxed"]]></textFieldExpression>
        </textField>
    </band></title>
</jasperReport>"##
    );
    let p = pages(&t, serde_json::json!([{}]));
    let mut lines = line_colors(&p[0]);
    lines.sort_by_key(|c| (c.r, c.b));
    assert_eq!(lines, vec![BLUE, RED]);
    assert_eq!(color_of(&p[0], "boxed"), RED);
}

#[test]
fn a_text_field_evaluated_later_is_styled_with_its_value() {
    let t = format!(
        r##"{HEAD}
    <variable name="total" class="java.lang.Integer" calculation="Sum"><variableExpression><![CDATA[$F{{n}}]]></variableExpression></variable>
    <title><band height="20">
        <textField evaluationTime="Report">
            <reportElement mode="Opaque" x="0" y="0" width="100" height="20" backcolor="#FFFFFF">
                <propertyExpression name="net.sf.jasperreports.style.backcolor"><![CDATA[$V{{total}} > 10 ? "#FF0000" : "#0000FF"]]></propertyExpression>
                <propertyExpression name="net.sf.jasperreports.style.box.pen.lineWidth"><![CDATA[$V{{total}} > 10 ? "1" : null]]></propertyExpression>
            </reportElement>
            <textFieldExpression><![CDATA[$V{{total}}]]></textFieldExpression>
        </textField>
    </band></title>
</jasperReport>"##
    );
    // When the title is laid out the total is null; the style follows the total at the end.
    let p = pages(&t, serde_json::json!([{"n": 5}, {"n": 6}]));
    assert_eq!(fills(&p[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![RED]);
    assert_eq!(line_colors(&p[0]).len(), 4);
    let p = pages(&t, serde_json::json!([{"n": 5}]));
    assert_eq!(fills(&p[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![BLUE]);
    assert!(line_colors(&p[0]).is_empty());
}

#[test]
fn colors_can_be_made_with_java_awt_color() {
    let t = format!(
        r##"{HEAD}
    <title><band height="40">
        <textField>
            <reportElement mode="Opaque" x="0" y="0" width="100" height="20">
                <propertyExpression name="net.sf.jasperreports.style.backcolor"><![CDATA["#" + net.sf.jasperreports.engine.util.JRColorUtil.getColorHexa(new java.awt.Color(255, 255 - Math.min(255, 2 * 100), 0))]]></propertyExpression>
            </reportElement>
            <textFieldExpression><![CDATA[net.sf.jasperreports.engine.util.JRColorUtil.getColorHexa(new java.awt.Color(255, 55, 0))]]></textFieldExpression>
        </textField>
        <textField>
            <reportElement x="0" y="20" width="100" height="20">
                <propertyExpression name="net.sf.jasperreports.style.forecolor"><![CDATA[net.sf.jasperreports.engine.util.JRColorUtil.getCssColor(java.awt.Color.BLUE)]]></propertyExpression>
            </reportElement>
            <textFieldExpression><![CDATA["css"]]></textFieldExpression>
        </textField>
    </band></title>
</jasperReport>"##
    );
    let p = pages(&t, serde_json::json!([{}]));
    assert_eq!(fills(&p[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![Color { r: 255, g: 55, b: 0 }]);
    assert!(texts(&p[0]).iter().any(|t| t.0 == "FF3700"));
    assert_eq!(color_of(&p[0], "css"), BLUE);
}

#[test]
fn jrxml_7_reads_property_expressions_on_the_element() {
    let t = r##"<jasperReport name="t" pageWidth="300" pageHeight="400" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <style name="Base" default="true" fontName="DejaVu Sans" fontSize="9.0"/>
    <field name="n" class="java.lang.Integer"/>
    <detail><band height="20">
        <element kind="textField" mode="Opaque" x="0" y="0" width="100" height="20">
            <expression><![CDATA[$F{n}]]></expression>
            <propertyExpression name="net.sf.jasperreports.style.backcolor"><![CDATA[$F{n} < 0 ? "#FF0000" : "#0000FF"]]></propertyExpression>
            <property name="net.sf.jasperreports.style.forecolor" value="#008000"/>
        </element>
    </band></detail>
</jasperReport>"##;
    let p = pages(t, serde_json::json!([{"n": -1}, {"n": 1}]));
    assert_eq!(fills(&p[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![RED, BLUE]);
    assert_eq!(color_of(&p[0], "-1"), GREEN);
}

#[test]
fn h_align_is_read_in_jrxml_6_only() {
    // JasperReports 7 reads hTextAlign and hImageAlign, no longer hAlign.
    let v6 = format!(
        r##"{HEAD}
    <title><band height="20">
        <staticText>
            <reportElement x="0" y="0" width="200" height="20"><property name="net.sf.jasperreports.style.hAlign" value="Right"/></reportElement>
            <text><![CDATA[right]]></text>
        </staticText>
    </band></title>
</jasperReport>"##
    );
    let v7 = r##"<jasperReport name="t" pageWidth="300" pageHeight="400" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <style name="Base" default="true" fontName="DejaVu Sans" fontSize="9.0"/>
    <title height="20">
        <element kind="staticText" x="0" y="0" width="200" height="20">
            <text><![CDATA[right]]></text>
            <property name="net.sf.jasperreports.style.hAlign" value="Right"/>
        </element>
    </title>
</jasperReport>"##;
    let x = |template: &str| {
        let p = pages(template, serde_json::json!([{}]));
        flat(&p[0])
            .into_iter()
            .find_map(|i| match i {
                PrintItem::Text(t) => Some(t.lines[0].x),
                _ => None,
            })
            .unwrap()
    };
    assert!(x(&v6) > 150.0, "JRXML 6: right aligned");
    assert!(x(v7) < 30.0, "JRXML 7: left aligned");
}

#[test]
fn a_frame_keeps_the_look_it_had_first() {
    // JasperReports keeps a frame's first look for each style (JRFillFrame.getTemplate).
    let t = format!(
        r##"{HEAD}
    <detail><band height="20">
        <frame>
            <reportElement mode="Opaque" x="0" y="0" width="100" height="20">
                <propertyExpression name="net.sf.jasperreports.style.backcolor"><![CDATA[$F{{n}} < 0 ? "#FF0000" : "#0000FF"]]></propertyExpression>
            </reportElement>
        </frame>
    </band></detail>
</jasperReport>"##
    );
    let p = pages(&t, serde_json::json!([{"n": -1}, {"n": 1}]));
    assert_eq!(fills(&p[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![RED, RED]);
}

#[test]
fn doctor_names_the_property_expressions_it_does_not_evaluate() {
    let t = format!(
        r##"{HEAD}
    <title><band height="20">
        <textField>
            <reportElement x="0" y="0" width="100" height="20">
                <propertyExpression name="net.sf.jasperreports.style.backcolor"><![CDATA["#FF0000"]]></propertyExpression>
                <propertyExpression name="net.sf.jasperreports.style.forecolor"><![CDATA["#FF0000" +]]></propertyExpression>
                <propertyExpression name="net.sf.jasperreports.export.pdf.field.type"><![CDATA["Text"]]></propertyExpression>
                <propertyExpression name="net.sf.jasperreports.export.xls.sheet.name"><![CDATA["Sheet"]]></propertyExpression>
            </reportElement>
            <textFieldExpression><![CDATA["x"]]></textFieldExpression>
        </textField>
    </band></title>
</jasperReport>"##
    );
    let report = ferroreport::parse(&t).unwrap();
    let w = &report.warnings;
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w[0].contains("`net.sf.jasperreports.style.forecolor` is left out"), "{w:?}");
    assert!(w[1].contains("`net.sf.jasperreports.export.pdf.field.type` is not evaluated"), "{w:?}");
}

#[test]
fn ferro_templates_write_style_properties_as_property_expressions() {
    let src = r##"report "t"
  style Base default fontName="DejaVu Sans" fontSize=9
  field n Integer
  detail 20
    textField 0,0 100x20 mode=Opaque : $F{n}
      propertyExpression net.sf.jasperreports.style.backcolor : $F{n} < 0 ? "#FF0000" : "#0000FF"
      property net.sf.jasperreports.style.forecolor #008000
"##;
    let jrxml = ferroreport::template::to_jrxml(src).unwrap();
    let p = pages(&jrxml, serde_json::json!([{"n": -1}, {"n": 1}]));
    assert_eq!(fills(&p[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![RED, BLUE]);
    assert_eq!(color_of(&p[0], "1"), GREEN);
}
