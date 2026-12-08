//! `java.text.DecimalFormat` pattern formatting.
//!
//! Supports the subset used by report templates: digit placeholders (`#`, `0`), grouping,
//! scientific notation (`E`), literal prefixes/suffixes (quoted or plain), `%`, `‰`, `¤` and an explicit negative
//! subpattern. Rounding is HALF_EVEN on the exact value, like Java 8+.

use super::locale::Locale;
use crate::value::Value;

#[derive(Debug, Clone, PartialEq)]
struct Affix {
    text: String,
    // Symbol positions distinguish e.g. a currency sign from the same text quoted
    // literally when deciding whether the negative affixes equal the positive ones.
    symbols: Vec<(usize, char)>,
    percent: bool,
    permille: bool,
    /// It has a currency sign (`¤`): the number takes the monetary decimal separator.
    currency: bool,
}

/// A compiled `DecimalFormat` pattern.
#[derive(Debug, Clone)]
pub struct NumberPattern {
    pos_prefix: Affix,
    pos_suffix: Affix,
    neg_prefix: Option<Affix>,
    neg_suffix: Option<Affix>,
    min_int: usize,
    min_frac: usize,
    max_frac: usize,
    grouping: usize,
    decimal_always_shown: bool,
    scientific: Option<Scientific>,
}

#[derive(Debug, Clone)]
struct Scientific {
    max_int: usize,
    min_exponent: usize,
}

fn parse_affix(s: &str, locale: &Locale) -> Affix {
    let mut out = Affix { text: String::new(), symbols: Vec::new(), percent: false, permille: false, currency: false };
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if matches!(c, '-' | '%' | '\u{2030}' | '\u{00A4}') {
            out.symbols.push((out.text.len(), c));
        }
        match c {
            '\'' => {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                    out.text.push('\'');
                    continue;
                }
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    out.text.push(q);
                }
            }
            '%' => {
                out.percent = true;
                out.text.push('%');
            }
            '\u{2030}' => {
                out.permille = true;
                out.text.push('\u{2030}');
            }
            '\u{00A4}' => {
                out.currency = true;
                if chars.peek() == Some(&'\u{00A4}') {
                    // A doubled sign stands for the ISO 4217 code, not the symbol twice.
                    chars.next();
                    out.text.push_str(locale.currency_code());
                } else {
                    out.text.push_str(locale.currency_symbol);
                }
            }
            _ => out.text.push(c),
        }
    }
    out
}

/// Splits one subpattern into (prefix, number part, suffix), honouring quotes.
fn split_subpattern(p: &str, exponent: bool) -> (String, String, String) {
    let mut prefix = String::new();
    let mut number = String::new();
    let mut suffix = String::new();
    let mut state = 0; // 0 prefix, 1 number, 2 suffix
    let mut in_quote = false;
    let mut chars = p.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            in_quote = !in_quote;
        }
        let is_num = !in_quote
            && (matches!(c, '#' | '0'..='9' | ',' | '.') || (exponent && state == 1 && c == 'E' && chars.peek() == Some(&'0')));
        match state {
            0 if is_num => {
                state = 1;
                number.push(c);
            }
            0 => prefix.push(c),
            1 if is_num => number.push(c),
            1 => {
                state = 2;
                suffix.push(c);
            }
            _ => suffix.push(c),
        }
    }
    (prefix, number, suffix)
}

impl NumberPattern {
    pub fn parse(pattern: &str, locale: &Locale) -> NumberPattern {
        let mut parts = Vec::new();
        let mut in_quote = false;
        let mut start = 0;
        for (i, c) in pattern.char_indices() {
            if c == '\'' {
                in_quote = !in_quote;
            } else if c == ';' && !in_quote {
                parts.push(&pattern[start..i]);
                start = i + 1;
            }
        }
        parts.push(&pattern[start..]);

        let (prefix, number, suffix) = split_subpattern(parts[0], true);
        let (number, exponent) = match number.split_once('E') {
            Some((n, e)) => (n, Some(e)),
            None => (number.as_str(), None),
        };
        let (int_part, frac_part) = match number.split_once('.') {
            Some((a, b)) => (a.to_string(), Some(b.to_string())),
            None => (number.to_string(), None),
        };
        let mut min_int = int_part.chars().filter(|c| c.is_ascii_digit()).count();
        let max_int = int_part.chars().filter(|c| *c == '#' || c.is_ascii_digit()).count();
        let grouping = match int_part.rfind(',') {
            Some(i) => int_part[i + 1..].chars().filter(|c| *c == '#' || c.is_ascii_digit()).count(),
            None => 0,
        };
        let (mut min_frac, max_frac) = match &frac_part {
            Some(f) => {
                (f.chars().filter(|c| c.is_ascii_digit()).count(), f.chars().filter(|c| *c == '#' || c.is_ascii_digit()).count())
            }
            None => (0, 0),
        };
        let scientific = exponent.map(|e| Scientific { max_int, min_exponent: e.chars().filter(|c| *c == '0').count() });
        if scientific.is_some() && min_int == 0 && min_frac == 0 && max_frac > 0 {
            if max_int > 0 {
                min_int = 1;
            } else {
                min_frac = 1;
            }
        }
        let (neg_prefix, neg_suffix) = match parts.get(1) {
            Some(neg) => {
                let (np, _, ns) = split_subpattern(neg, scientific.is_some());
                (Some(parse_affix(&np, locale)), Some(parse_affix(&ns, locale)))
            }
            None => (None, None),
        };
        NumberPattern {
            pos_prefix: parse_affix(&prefix, locale),
            pos_suffix: parse_affix(&suffix, locale),
            neg_prefix,
            neg_suffix,
            // DecimalFormat("#.##") prints "0" for zero, i.e. at least one integer digit
            // unless there are fraction digits that can carry the value.
            min_int: if scientific.is_none() && min_int == 0 && max_frac == 0 { 1 } else { min_int },
            min_frac,
            max_frac,
            grouping,
            decimal_always_shown: frac_part.as_deref() == Some(""),
            scientific,
        }
    }

    /// Formats a numeric value. Returns `None` for non-numeric values.
    pub fn format(&self, value: &Value, locale: &Locale) -> Option<String> {
        let scale = if self.pos_prefix.percent || self.pos_suffix.percent {
            2
        } else if self.pos_prefix.permille || self.pos_suffix.permille {
            3
        } else {
            0
        };
        let floating = match value {
            Value::Double(f) if self.scientific.is_some() => Some(*f),
            Value::Float(f) if self.scientific.is_some() => Some(*f as f64),
            _ => None,
        }
        .map(|f| f * 10f64.powi(scale));
        let (negative, mut int_digits, mut frac_digits) = if let Some(f) = floating {
            if f.is_nan() {
                return Some("NaN".to_string());
            }
            if f.is_infinite() {
                return Some(self.affix("∞", f.is_sign_negative()));
            }
            exact_decimal(&Value::Double(f))?
        } else {
            exact_decimal(value)?
        };
        if floating.is_none() {
            for _ in 0..scale {
                let c = if frac_digits.is_empty() { '0' } else { frac_digits.remove(0) };
                int_digits.push(c);
            }
        }
        // Java's DecimalFormat takes the monetary separators when the pattern has a `¤` anywhere.
        let currency = [Some(&self.pos_prefix), Some(&self.pos_suffix), self.neg_prefix.as_ref(), self.neg_suffix.as_ref()]
            .into_iter()
            .any(|a| a.is_some_and(|a| a.currency));
        let decimal = if currency { locale.monetary_decimal_separator() } else { locale.decimal_separator };
        if let Some(scientific) = &self.scientific {
            let body =
                self.format_scientific(scientific, &int_digits, &frac_digits, floating, decimal, locale.exponent_separator());
            return Some(self.affix(&body, negative));
        }
        let (int_digits, frac_digits) = round_half_even(&int_digits, &frac_digits, self.max_frac);
        let int_trimmed = int_digits.trim_start_matches('0');
        let mut frac = frac_digits;
        while frac.len() > self.min_frac && frac.ends_with('0') {
            frac.pop();
        }
        let is_zero = int_trimmed.is_empty() && frac.chars().all(|c| c == '0');
        let mut int_str = int_trimmed.to_string();
        while int_str.len() < self.min_int {
            int_str.insert(0, '0');
        }
        if int_str.is_empty() && frac.is_empty() {
            int_str.push('0');
        }
        let grouping = if currency { locale.monetary_grouping_separator() } else { locale.grouping_separator };
        let mut body = String::new();
        if self.grouping > 0 && int_str.len() > self.grouping {
            let first = int_str.len() % self.grouping;
            for (i, c) in int_str.chars().enumerate() {
                if i > 0 && (i + self.grouping - first) % self.grouping == 0 {
                    body.push(grouping);
                }
                body.push(c);
            }
        } else {
            body.push_str(&int_str);
        }
        if !frac.is_empty() || self.decimal_always_shown {
            body.push(decimal);
            body.push_str(&frac);
        }
        let negative = negative && !is_zero;
        Some(self.affix(&body, negative))
    }

    fn affix(&self, body: &str, negative: bool) -> String {
        if negative {
            match (&self.neg_prefix, &self.neg_suffix) {
                (Some(p), Some(s)) if self.scientific.is_none() || p != &self.pos_prefix || s != &self.pos_suffix => {
                    format!("{}{}{}", p.text, body, s.text)
                }
                _ => format!("-{}{}{}", self.pos_prefix.text, body, self.pos_suffix.text),
            }
        } else {
            format!("{}{}{}", self.pos_prefix.text, body, self.pos_suffix.text)
        }
    }

    fn format_scientific(
        &self,
        scientific: &Scientific,
        int: &str,
        frac: &str,
        floating: Option<f64>,
        decimal: char,
        separator: &str,
    ) -> String {
        let all = format!("{int}{frac}");
        let digits = all.trim_start_matches('0');
        let zero = digits.is_empty();
        let mut decimal_at = int.len() as i64 - (all.len() - digits.len()) as i64;
        // Round significant digits before placing the decimal point: a carry can change
        // both the exponent and the number of integer digits in engineering notation.
        let mut digits = if zero {
            String::new()
        } else {
            let mut precision = (scientific.max_int + self.max_frac).max(1);
            if let Some(f) = floating {
                precision = floating_precision(f.abs(), digits, decimal_at, precision);
            }
            let (i, f) = round_half_even(&digits[..1], &digits[1..], precision - 1);
            decimal_at += i.len() as i64 - 1;
            format!("{i}{f}").trim_end_matches('0').to_string()
        };
        let engineering = scientific.max_int > 1 && scientific.max_int > self.min_int;
        let exponent = if zero {
            0
        } else if engineering {
            (decimal_at - 1).div_euclid(scientific.max_int as i64) * scientific.max_int as i64
        } else {
            decimal_at - self.min_int as i64
        };
        let integer_digits = if zero {
            if engineering {
                1
            } else {
                self.min_int
            }
        } else {
            (decimal_at - exponent) as usize
        };
        let minimum = (self.min_int + self.min_frac).max(integer_digits);
        if digits.len() < minimum {
            digits.extend(std::iter::repeat_n('0', minimum - digits.len()));
        }
        let mut body = digits[..integer_digits].to_string();
        if digits.len() > integer_digits || self.decimal_always_shown {
            body.push(decimal);
            body.push_str(&digits[integer_digits..]);
        }
        body.push_str(separator);
        if exponent < 0 {
            body.push('-');
        }
        body.push_str(&format!("{:0width$}", exponent.unsigned_abs(), width = scientific.min_exponent));
        body
    }
}

/// DecimalFormat's binary conversion stops at a rounding boundary, before applying
/// the pattern's precision. Use the exact expansion for both steps to avoid double rounding.
fn floating_precision(value: f64, digits: &str, decimal_at: i64, maximum: usize) -> usize {
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32 - 1023;
    if value.fract() == 0.0 && exponent <= 62 {
        // Java converts integers fitting in a signed long directly, dropping only
        // decimal places smaller than the binary precision permits.
        let insignificant = if exponent > 53 { (1u64 << (exponent - 54)).ilog10() as usize } else { 0 };
        return maximum.min(decimal_at as usize - insignificant);
    }
    let fraction = bits & ((1u64 << 52) - 1);
    let significand = if exponent == -1023 { fraction } else { fraction | (1u64 << 52) };
    let ulp = if exponent == -1023 { -1074 } else { exponent - 52 };
    // Java uses a symmetric interval, including at powers of two where the lower
    // neighbor is closer. Subnormal powers of two follow the same rule.
    let margin_exponent = ulp - 1 - i32::from(significand.is_power_of_two());
    let representable = margin_exponent.max(-1074);
    let margin = if representable < -1022 {
        f64::from_bits(1u64 << (representable + 1074))
    } else {
        f64::from_bits(((representable + 1023) as u64) << 52)
    };
    let mut margin = format!("{margin:.400}").replace('.', "").into_bytes();
    for _ in margin_exponent..representable {
        let mut carry = 0;
        for digit in &mut margin {
            let n = carry * 10 + *digit - b'0';
            *digit = b'0' + n / 2;
            carry = n % 2;
        }
    }
    let margin = trim_zeroes(&margin);
    let mut expanded = digits.as_bytes().to_vec();
    expanded.resize((decimal_at + 400) as usize, b'0');
    // The converter emits two digits in exponential form. A leading zero that
    // rounds into the next decade counts toward that minimum (e.g. 2 * MIN_VALUE).
    let shortest = format!("{value:e}");
    let source_at = shortest.split_once('e').unwrap().1.parse::<i64>().unwrap() + 1;
    let minimum = if source_at > decimal_at { 1 } else { 2 };
    for precision in minimum..maximum {
        let remainder = &expanded[precision..];
        let lower = trim_zeroes(remainder);
        if (lower.len(), lower) < (margin.len(), margin) {
            return precision;
        }
        let mut upper: Vec<u8> = remainder.iter().map(|d| b'9' - (*d - b'0')).collect();
        for digit in upper.iter_mut().rev() {
            if *digit == b'9' {
                *digit = b'0';
            } else {
                *digit += 1;
                break;
            }
        }
        let upper = trim_zeroes(&upper);
        if (upper.len(), upper) < (margin.len(), margin) {
            return precision;
        }
    }
    maximum
}

fn trim_zeroes(digits: &[u8]) -> &[u8] {
    &digits[digits.iter().position(|d| *d != b'0').unwrap_or(digits.len())..]
}

/// Exact decimal expansion of a numeric value as (negative, integer digits, fraction digits).
fn exact_decimal(value: &Value) -> Option<(bool, String, String)> {
    let s = match value {
        Value::Int(n) => n.to_string(),
        Value::Long(n) => n.to_string(),
        Value::Decimal(d) => d.to_string(),
        Value::Float(f) => format!("{:.200}", *f as f64),
        Value::Double(f) if f.is_finite() => format!("{:.400}", f),
        _ => return None,
    };
    let negative = s.starts_with('-');
    let s = s.trim_start_matches('-');
    let (i, f) = match s.split_once('.') {
        Some((i, f)) => (i.to_string(), f.trim_end_matches('0').to_string()),
        None => (s.to_string(), String::new()),
    };
    Some((negative, i, f))
}

/// Rounds `int.frac` to `max_frac` fraction digits with HALF_EVEN.
fn round_half_even(int: &str, frac: &str, max_frac: usize) -> (String, String) {
    if frac.len() <= max_frac {
        let mut f = frac.to_string();
        while f.len() < max_frac {
            f.push('0');
        }
        return (int.to_string(), f);
    }
    let kept = &frac[..max_frac];
    let rest = &frac[max_frac..];
    let first = rest.as_bytes()[0];
    let tail_nonzero = rest[1..].bytes().any(|b| b != b'0');
    let last_kept_digit = if max_frac > 0 { kept.as_bytes()[max_frac - 1] } else { *int.as_bytes().last().unwrap_or(&b'0') };
    let round_up = first > b'5' || (first == b'5' && (tail_nonzero || (last_kept_digit - b'0') % 2 == 1));
    let mut digits: Vec<u8> = int.bytes().chain(kept.bytes()).collect();
    if round_up {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let split = digits.len() - max_frac;
    let s = String::from_utf8(digits).unwrap_or_default();
    (s[..split].to_string(), s[split..].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::locale::{DE_DE, EN_US, ES_ES};

    fn fmt(p: &str, v: Value) -> String {
        NumberPattern::parse(p, &EN_US).format(&v, &EN_US).unwrap()
    }

    #[test]
    fn common_patterns() {
        assert_eq!(fmt("#,##0.00", Value::Double(1234567.891)), "1,234,567.89");
        assert_eq!(fmt("#,##0.00", Value::Double(0.5)), "0.50");
        assert_eq!(fmt("#,##0", Value::Int(1000)), "1,000");
        assert_eq!(fmt("0.00", Value::Double(-1.23456)), "-1.23");
        assert_eq!(fmt("$ #,##0.00", Value::Double(12.5)), "$ 12.50");
        assert_eq!(fmt("#,##0.00;(#,##0.00)", Value::Double(-12.5)), "(12.50)");
        assert_eq!(fmt("0.0%", Value::Double(0.256)), "25.6%");
        assert_eq!(fmt("#.##", Value::Double(0.0)), "0");
        assert_eq!(fmt("#,##0.###", Value::Double(2.5)), "2.5");
        assert_eq!(fmt("000", Value::Int(7)), "007");
    }

    #[test]
    fn half_even_rounding() {
        assert_eq!(fmt("0.00", Value::Double(0.125)), "0.12");
        assert_eq!(fmt("0.00", Value::Double(0.135)), "0.14");
        assert_eq!(fmt("0", Value::Double(2.5)), "2");
        assert_eq!(fmt("0", Value::Double(3.5)), "4");
        assert_eq!(fmt("0.00", Value::Double(1.005)), "1.00");
        // 999.995 is 999.99500000000000454... in binary, so it rounds up (verified against Java 21).
        assert_eq!(fmt("#,##0.00", Value::Double(999.995)), "1,000.00");
    }

    #[test]
    fn doubled_currency_sign_prints_the_iso_code() {
        // Java: a single ¤ is the locale's symbol, ¤¤ its ISO 4217 code, in the
        // positive and the negative subpattern alike.
        let p = NumberPattern::parse("\u{A4}\u{A4} #,##0.00", &EN_US);
        assert_eq!(p.format(&Value::Double(1234.5), &EN_US).unwrap(), "USD 1,234.50");
        let p = NumberPattern::parse("\u{A4}\u{A4} #,##0.00", &DE_DE);
        assert_eq!(p.format(&Value::Double(1234.5), &DE_DE).unwrap(), "EUR 1.234,50");
        let p = NumberPattern::parse("\u{A4}\u{A4} #,##0.00;-\u{A4}\u{A4} #,##0.00", &EN_US);
        assert_eq!(p.format(&Value::Double(-1234.5), &EN_US).unwrap(), "-USD 1,234.50");
        let p = NumberPattern::parse("\u{A4} #,##0.00", &DE_DE);
        assert_eq!(p.format(&Value::Double(1234.5), &DE_DE).unwrap(), "€ 1.234,50");
    }

    #[test]
    fn doubled_currency_sign_uses_the_requested_country() {
        // Java: the code is the requested tag's country's, even when the tag is written
        // with another locale's data, and a tag with no currency prints XXX.
        let cases = [
            ("en_NG", "NGN 1,234.50"),      // written with en_GB's data, Nigeria's currency
            ("en_PH", "PHP 1,234.50"),      // written with en_US's data, the Philippines'
            ("en_NZ", "NZD 1,234.50"),      // `$` as en_AU, but not AUD
            ("pt_AO", "AOA 1\u{A0}234,50"), // written with pt_PT's data, Angola's currency
            ("de_XX", "XXX 1.234,50"),      // an unknown region has no currency
            ("en_AQ", "XXX 1,234.50"),
            ("en", "XXX 1,234.50"), // no country at all
            ("de", "XXX 1.234,50"),
            ("es_IC", "XXX 1.234,50"), // a region Java has no currency for
            ("es_EA", "XXX 1.234,50"),
            ("es_419", "XXX 1,234.50"),
        ];
        for (tag, want) in cases {
            let locale = Locale::from_tag(tag);
            let p = NumberPattern::parse("\u{A4}\u{A4} #,##0.00", locale);
            assert_eq!(p.format(&Value::Double(1234.5), locale).unwrap(), want, "{tag}");
        }
    }

    #[test]
    fn locale_symbols() {
        let p = NumberPattern::parse("#,##0.00", &ES_ES);
        assert_eq!(p.format(&Value::Double(1234.5), &ES_ES).unwrap(), "1.234,50");
    }
}
