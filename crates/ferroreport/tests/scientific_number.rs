use ferroreport::format::{format_value, Locale};
use ferroreport::value::Value;

fn decimal(s: &str) -> Value {
    Value::Decimal(s.parse().unwrap())
}

fn check(pattern: &str, value: Value, expected: &str) {
    assert_eq!(format_value(&value, Some(pattern), Locale::from_tag("en_US")), expected, "{pattern}, {value:?}");
}

// Scientific expectations were measured with Java 21's DecimalFormat and the same
// Integer, Long, Float, Double or BigDecimal input and locale.
#[test]
fn scientific_and_engineering_patterns() {
    for (pattern, value, expected) in [
        ("0.###E0", Value::Int(1234), "1.234E3"),
        ("00.##E0", Value::Int(1234), "12.34E2"),
        ("00.##E0", Value::Int(1), "10E-1"),
        ("0.###E0", decimal("-0.0001234"), "-1.234E-4"),
        ("00.##E0", decimal("0.0001234"), "12.34E-5"),
        ("##0.#####E0", decimal("0.0001234"), "123.4E-6"),
        ("##0.#####E0", Value::Int(123456), "123.456E3"),
        ("##0.#####E0", decimal("12345678.9"), "12.345679E6"),
        ("#00.00E0", Value::Int(1), "1.000E0"),
        ("000.00E0", Value::Int(1), "100.00E-2"),
        ("0.00E00", decimal("0.0001234"), "1.23E-04"),
        ("0.E0", Value::Int(1234), "1.E3"),
        ("#.##E0", Value::Int(1234), "1.23E3"),
        (".##E0", Value::Int(1234), ".12E4"),
    ] {
        check(pattern, value, expected);
    }
}

#[test]
fn scientific_rounding_and_carry() {
    for (pattern, value, expected) in [
        ("0.###E0", decimal("9.9995"), "1E1"),
        ("0.###E0", Value::Double(9.9995), "9.999E0"),
        ("0.###E0", decimal("9.9985"), "9.998E0"),
        ("00.##E0", decimal("9.9995"), "10E0"),
        ("00.##E0", Value::Double(9.9995), "99.99E-1"),
        ("##0.#####E0", decimal("999.999995"), "1E3"),
        ("0E0", decimal("2.5"), "2E0"),
        ("0E0", decimal("3.5"), "4E0"),
        ("0.##################E0", Value::Long(i64::MAX), "9.223372036854775807E18"),
    ] {
        check(pattern, value, expected);
    }
}

#[test]
fn scientific_zero_and_affixes() {
    for (pattern, value, expected) in [
        ("0.###E0", Value::Int(0), "0E0"),
        ("00.##E0", Value::Int(0), "00E0"),
        ("0.00E00", Value::Int(0), "0.00E00"),
        ("0.###E0", Value::Double(-0.0), "-0E0"),
        ("0.###E0;[0.###E0]", Value::Int(-1234), "[1.234E3]"),
        ("0.###E0;0.###E0", Value::Int(-1234), "-1.234E3"),
        ("0.###E0;0.###E0", Value::Double(-0.0), "-0E0"),
        ("-0.###E0;'-'0.###E0", Value::Int(-1234), "-1.234E3"),
        ("¤0.###E0;'$'0.###E0", Value::Int(-1234), "$1.234E3"),
        ("0.###E0%;0.###E0'%'", Value::Int(-1234), "1.234E5%"),
        ("x0.###E0;'x'0.###E0", Value::Int(-1234), "-x1.234E3"),
        ("0.###E0 'm/s'", Value::Int(1234), "1.234E3 m/s"),
        ("0.0E0%", decimal("0.01234"), "1.2E0%"),
        ("0.0E0‰", decimal("0.01234"), "1.2E1‰"),
        ("¤ 0.###E0", Value::Int(1234), "$ 1.234E3"),
    ] {
        check(pattern, value, expected);
    }
}

#[test]
fn scientific_locale_symbols() {
    for (tag, expected) in [
        ("en_US", "1.234E-4"),
        ("en_AU", "1.234e-4"),
        ("EN-au", "1.234e-4"),
        ("en_SI", "1,234e-4"),
        ("en_SE", "1,234×10^-4"),
        ("de_DE", "1,234E-4"),
        ("fr_FR", "1,234E-4"),
    ] {
        assert_eq!(format_value(&decimal("0.0001234"), Some("0.###E0"), Locale::from_tag(tag)), expected, "{tag}");
    }
}

#[test]
fn fixed_point_and_literal_e_are_unchanged() {
    for (pattern, value, expected) in [
        ("0.00'E0'", Value::Int(1234), "1234.00E0"),
        ("'E'0.00", Value::Int(1234), "E1234.00"),
        ("0.00 'E'", Value::Int(1234), "1234.00 E"),
        ("0.00 EUR", Value::Int(1234), "1234.00 EUR"),
        ("0.00;[0.###E0]", Value::Int(-1234), "[1234.00E0]"),
        ("#,##0.00;(#,##0.00)", decimal("-1234.5"), "(1,234.50)"),
        ("¤ #,##0.00", decimal("1234.5"), "$ 1,234.50"),
        ("0.0%", decimal("0.125"), "12.5%"),
        ("0.0‰", decimal("0.125"), "125.0‰"),
        ("0.00", Value::Double(1.005), "1.00"),
        ("0.00", Value::Double(-0.0), "0.00"),
    ] {
        check(pattern, value, expected);
    }
}

#[test]
fn scientific_binary_rounding_boundaries() {
    for (pattern, value, expected) in [
        ("0.###E0", Value::Double(f64::from_bits(1)), "4.9E-324"),
        ("0.###E0", Value::Double(f64::from_bits(2)), "1E-323"),
        ("0.###E0", Value::Double(f64::from_bits(32)), "1.58E-322"),
        ("0.###E0", Value::Double(f64::from_bits(128)), "6.32E-322"),
        ("##0.#####E0", Value::Double(f64::from_bits(1)), "4.9E-324"),
        ("0.#################E0", Value::Double(1e23), "9.999999999999999E22"),
        ("0.#################E0", Value::Double(1.70920407869271e18), "1.70920407869270989E18"),
        ("0.###E0", Value::Double(f64::MIN_POSITIVE), "2.225E-308"),
        ("0.###E0", Value::Double(f64::MAX), "1.798E308"),
        ("0.###E0", Value::Float(f32::from_bits(1)), "1.401E-45"),
        ("0.###E0", Value::Float(f32::MAX), "3.403E38"),
        ("0.0E0%", Value::Double(f64::MAX), "∞%"),
        ("0.0E0‰", Value::Double(-f64::MAX), "-∞‰"),
        ("0.0E0", Value::Double(f64::NAN), "NaN"),
        ("0.0E0", Value::Double(f64::INFINITY), "∞"),
        ("0.0E0", Value::Double(f64::NEG_INFINITY), "-∞"),
    ] {
        check(pattern, value, expected);
    }
}

#[test]
fn scientific_patterns_in_reports_and_expressions() {
    let template = r##"<jasperReport name="scientific" pageWidth="595" pageHeight="842" columnWidth="555" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20" whenNoDataType="AllSectionsNoDetail">
  <title><band height="80">
    <textField pattern="0.###E0"><reportElement x="0" y="0" width="555" height="20"/><textFieldExpression><![CDATA[1234]]></textFieldExpression></textField>
    <textField><reportElement x="0" y="20" width="555" height="20"/><textFieldExpression><![CDATA[new java.text.DecimalFormat("00.##E0").format(1234)]]></textFieldExpression></textField>
    <textField><reportElement x="0" y="40" width="555" height="20"/><textFieldExpression><![CDATA[msg("{0,number,##0.#####E0}", 123456)]]></textFieldExpression></textField>
    <textField pattern="0.00"><reportElement x="0" y="60" width="555" height="20"/><textFieldExpression><![CDATA[1234]]></textFieldExpression></textField>
  </band></title>
</jasperReport>"##;
    for (tag, expected) in [
        ("en_US", ["1.234E3", "12.34E2", "123.456E3", "1234.00"]),
        ("en_AU", ["1.234e3", "12.34e2", "123.456e3", "1234.00"]),
        ("en_SE", ["1,234×10^3", "12,34×10^2", "123,456×10^3", "1234,00"]),
    ] {
        let csv = ferroreport::Renderer::new()
            .locale(tag)
            .render_json_as(template, &serde_json::json!([]), &serde_json::json!({}), ferroreport::Format::Csv)
            .unwrap();
        let csv = String::from_utf8(csv).unwrap();
        let lines: Vec<_> = csv.lines().map(|line| line.trim_matches('"')).collect();
        assert_eq!(lines, expected, "{tag}");
    }
}
