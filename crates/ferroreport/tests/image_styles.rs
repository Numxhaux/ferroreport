use ferroreport::model::{ElementKind, HAlign, ImageElement, RealImage, ScaleImage, VAlign};
use ferroreport::print::{PrintItem, Shape};
use ferroreport::Renderer;

fn template(v7: bool, styles: &str, style: &str, attrs: &str, properties: &str) -> String {
    let style = if style.is_empty() { String::new() } else { format!("style=\"{style}\"") };
    let element = if v7 {
        format!(r#"<element kind="image" x="0" y="0" width="80" height="40" {style} {attrs}>{properties}</element>"#)
    } else {
        format!(
            r#"<image {attrs}><reportElement x="0" y="0" width="80" height="40" {style}>{properties}</reportElement></image>"#
        )
    };
    format!(
        r#"<jasperReport name="image-styles" pageWidth="200" pageHeight="300" columnWidth="160" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
        {styles}
        <field name="alternate" class="java.lang.Boolean"/>
        <field name="alignment" class="java.lang.String"/>
        <field name="vertical" class="java.lang.String"/>
        <field name="scaling" class="java.lang.String"/>
        <detail><band height="40">{element}</band></detail></jasperReport>"#
    )
}

fn image(source: &str) -> ImageElement {
    let report = ferroreport::parse(source).unwrap();
    let ElementKind::Image(image) = &report.detail[0].elements[0].kind else { panic!("expected image") };
    image.clone()
}

fn settings(image: &ImageElement) -> (HAlign, VAlign, ScaleImage, Option<RealImage>) {
    (image.halign, image.valign, image.scale, image.real)
}

#[test]
fn images_inherit_each_setting_through_parent_and_default_styles() {
    let styles = r#"<style name="base" isDefault="true" hImageAlign="Right" vImageAlign="Bottom" scaleImage="Clip"/>
        <style name="parent" vImageAlign="Middle"/>
        <style name="child" style="parent" hImageAlign="Center"/>
        <style name="grandchild" style="child" scaleImage="FillFrame"/>"#;
    for v7 in [false, true] {
        for (style, expected) in [
            ("", (HAlign::Right, VAlign::Bottom, ScaleImage::Clip, None)),
            ("base", (HAlign::Right, VAlign::Bottom, ScaleImage::Clip, None)),
            ("parent", (HAlign::Right, VAlign::Middle, ScaleImage::Clip, None)),
            ("child", (HAlign::Center, VAlign::Middle, ScaleImage::Clip, None)),
            ("grandchild", (HAlign::Center, VAlign::Middle, ScaleImage::FillFrame, None)),
        ] {
            assert_eq!(settings(&image(&template(v7, styles, style, "", ""))), expected, "v7={v7}, style={style}");
        }
    }
}

#[test]
fn own_image_attributes_override_only_the_settings_they_supply() {
    let styles = r#"<style name="s" hImageAlign="Right" vImageAlign="Bottom" scaleImage="Clip"/>"#;
    for v7 in [false, true] {
        for (attrs, expected) in [
            (r#"hImageAlign="Left""#, (HAlign::Left, VAlign::Bottom, ScaleImage::Clip, None)),
            (r#"vImageAlign="Top""#, (HAlign::Right, VAlign::Top, ScaleImage::Clip, None)),
            (r#"scaleImage="RetainShape""#, (HAlign::Right, VAlign::Bottom, ScaleImage::RetainShape, None)),
            (
                r#"hImageAlign="Left" vImageAlign="Top" scaleImage="RetainShape""#,
                (HAlign::Left, VAlign::Top, ScaleImage::RetainShape, None),
            ),
        ] {
            assert_eq!(settings(&image(&template(v7, styles, "s", attrs, ""))), expected, "v7={v7}, {attrs}");
        }
        let aliases = if v7 { r#"hImageAlign="Left" vImageAlign="Top""# } else { r#"hAlign="Left" vAlign="Top""# };
        assert_eq!(
            settings(&image(&template(v7, styles, "s", aliases, ""))),
            (HAlign::Left, VAlign::Top, ScaleImage::Clip, None)
        );
    }
}

#[test]
fn inherited_scale_modes_keep_real_sizing_and_lazy_image_rules() {
    for v7 in [false, true] {
        for (scale, expected, real) in [
            ("Clip", ScaleImage::Clip, None),
            ("FillFrame", ScaleImage::FillFrame, None),
            ("RetainShape", ScaleImage::RetainShape, None),
            ("RealHeight", ScaleImage::RetainShape, Some(RealImage::Height)),
            ("RealSize", ScaleImage::RetainShape, Some(RealImage::Size)),
        ] {
            let styles = format!(r#"<style name="s" scaleImage="{scale}"/>"#);
            for lazy in [false, true] {
                let attrs = if lazy {
                    if v7 {
                        r#"lazy="true""#
                    } else {
                        r#"isLazy="true""#
                    }
                } else {
                    ""
                };
                let inherited = image(&template(v7, &styles, "s", attrs, ""));
                let explicit = image(&template(v7, "", "", &format!(r#"{attrs} scaleImage="{scale}""#), ""));
                assert_eq!(inherited.scale, expected, "v7={v7}, {scale}, lazy={lazy}");
                assert_eq!(inherited.real, if lazy { None } else { real });
                assert_eq!(settings(&inherited), settings(&explicit));
            }
        }
        assert_eq!(settings(&image(&template(v7, "", "", "", ""))), (HAlign::Left, VAlign::Top, ScaleImage::RetainShape, None));
    }
}

fn filled_settings(source: &str, rows: serde_json::Value) -> Vec<(HAlign, VAlign, ScaleImage)> {
    fn collect(items: &[PrintItem], out: &mut Vec<(HAlign, VAlign, ScaleImage)>) {
        for item in items {
            match item {
                PrintItem::Element(info) => {
                    if let Shape::Image { halign, valign, scale, .. } = info.shape {
                        out.push((halign, valign, scale));
                    }
                }
                PrintItem::Group(items) | PrintItem::Transform(_, items) | PrintItem::Paragraphs(_, items) => collect(items, out),
                _ => {}
            }
        }
    }
    let report = ferroreport::parse(source).unwrap();
    let records = ferroreport::data::records_from_json(&report, &rows).unwrap();
    let doc = Renderer::new().fill(&report, &records, Default::default()).unwrap();
    let mut out = Vec::new();
    for page in &doc.pages {
        collect(&page.items, &mut out);
    }
    out
}

#[test]
fn conditional_image_styles_are_selected_for_each_row() {
    for v7 in [false, true] {
        let attrs = r#"hImageAlign="Center" vImageAlign="Middle" scaleImage="FillFrame""#;
        let condition = "<conditionExpression>$F{alternate}</conditionExpression>";
        let conditional = if v7 {
            format!("<conditionalStyle {attrs}>{condition}</conditionalStyle>")
        } else {
            format!("<conditionalStyle>{condition}<style {attrs}/></conditionalStyle>")
        };
        let styles = format!(
            r#"<style name="base" isDefault="true" hImageAlign="Right" vImageAlign="Bottom" scaleImage="Clip">{conditional}</style>
            <style name="child" style="base">{conditional}</style>"#
        );
        let rows = serde_json::json!([{"alternate":false}, {"alternate":true}, {"alternate":false}]);
        for style in ["", "child"] {
            assert_eq!(
                filled_settings(&template(v7, &styles, style, "", ""), rows.clone()),
                vec![
                    (HAlign::Right, VAlign::Bottom, ScaleImage::Clip),
                    (HAlign::Center, VAlign::Middle, ScaleImage::FillFrame),
                    (HAlign::Right, VAlign::Bottom, ScaleImage::Clip),
                ],
                "v7={v7}, style={style}"
            );
            assert_eq!(
                filled_settings(
                    &template(v7, &styles, style, r#"hImageAlign="Left" vImageAlign="Top" scaleImage="RetainShape""#, ""),
                    rows.clone()
                ),
                vec![(HAlign::Left, VAlign::Top, ScaleImage::RetainShape); 3]
            );
            let properties = r#"<property name="net.sf.jasperreports.style.vImageAlign" value="Top"/>
                <propertyExpression name="net.sf.jasperreports.style.hImageAlign">$F{alternate} ? "Right" : null</propertyExpression>"#;
            assert_eq!(
                filled_settings(&template(v7, &styles, style, "", properties), rows.clone()),
                vec![
                    (HAlign::Right, VAlign::Top, ScaleImage::Clip),
                    (HAlign::Right, VAlign::Top, ScaleImage::FillFrame),
                    (HAlign::Right, VAlign::Top, ScaleImage::Clip),
                ]
            );
        }
    }
}

#[test]
fn image_style_properties_still_override_own_and_inherited_settings() {
    let styles = r#"<style name="s" hImageAlign="Right" vImageAlign="Bottom" scaleImage="Clip"/>"#;
    let properties = r#"<property name="net.sf.jasperreports.style.hImageAlign" value="Center"/>
        <property name="net.sf.jasperreports.style.vImageAlign" value="Middle"/>
        <property name="net.sf.jasperreports.style.scaleImage" value="FillFrame"/>"#;
    for v7 in [false, true] {
        let source = template(v7, styles, "s", r#"hImageAlign="Left" vImageAlign="Top" scaleImage="RetainShape""#, properties);
        assert_eq!(settings(&image(&source)), (HAlign::Center, VAlign::Middle, ScaleImage::FillFrame, None));
        let dynamic = format!(
            r#"{properties}<propertyExpression name="net.sf.jasperreports.style.hImageAlign">$F{{alignment}}</propertyExpression>
            <propertyExpression name="net.sf.jasperreports.style.vImageAlign">$F{{vertical}}</propertyExpression>
            <propertyExpression name="net.sf.jasperreports.style.scaleImage">$F{{scaling}}</propertyExpression>"#
        );
        let rows = serde_json::json!([
            {"alignment":"Center", "vertical":"Middle", "scaling":"FillFrame"},
            {"alignment":null, "vertical":null, "scaling":null},
            {"alignment":"invalid", "vertical":"invalid", "scaling":"invalid"},
        ]);
        for (attrs, fallback) in [
            ("", (HAlign::Right, VAlign::Bottom, ScaleImage::Clip)),
            (
                r#"hImageAlign="Left" vImageAlign="Top" scaleImage="RetainShape""#,
                (HAlign::Left, VAlign::Top, ScaleImage::RetainShape),
            ),
        ] {
            assert_eq!(
                filled_settings(&template(v7, styles, "s", attrs, &dynamic), rows.clone()),
                vec![(HAlign::Center, VAlign::Middle, ScaleImage::FillFrame), fallback, fallback]
            );
        }
    }
}

#[test]
fn images_inherit_from_external_style_templates() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/84-image-style-inheritance");
    let renderer = Renderer::new().resource_dir(&dir);
    let report = renderer.parse(&std::fs::read_to_string(dir.join("report.jrxml")).unwrap()).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let images: Vec<_> = report.detail[0]
        .elements
        .iter()
        .filter_map(|el| match &el.kind {
            ElementKind::Image(img) => Some(settings(img)),
            _ => None,
        })
        .collect();
    assert_eq!(
        images,
        vec![
            (HAlign::Right, VAlign::Bottom, ScaleImage::Clip, None),
            (HAlign::Center, VAlign::Bottom, ScaleImage::RetainShape, None),
            (HAlign::Left, VAlign::Top, ScaleImage::RetainShape, None),
            (HAlign::Right, VAlign::Bottom, ScaleImage::RetainShape, None),
            (HAlign::Center, VAlign::Middle, ScaleImage::RetainShape, None),
        ]
    );
}
