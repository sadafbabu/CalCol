use std::f64::consts::PI;

use crate::engine::parser::{format_number, MAX_EXPRESSION_CHARS};

#[derive(Clone, Debug, PartialEq)]
enum LTok {
    Num(String),
    Ident(String),
    Plus,
    Minus,
    Mul,
    Div,
    Pow,
    Percent,
    Bang,
    LParen,
    RParen,
}

/// Converts any calculator expression (including partially typed expressions)
/// into clean LaTeX suitable for Natural Textbook rendering via KaTeX.
pub fn expression_to_latex(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return "0".into();
    }
    if trimmed.chars().count() > MAX_EXPRESSION_CHARS {
        return r"\text{Expression is too long}".into();
    }
    let tokens = lex(trimmed);
    if tokens.is_empty() {
        return "0".into();
    }
    let mut p = LatexParser { tokens, pos: 0 };
    let mut out = p.parse_expr();
    // Append any stray trailing tokens safely so user never loses sight of typed input
    while let Some(tok) = p.next() {
        out.push_str(&fallback_token(&tok));
    }
    out
}

fn lex(input: &str) -> Vec<LTok> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        match ch {
            '+' => {
                tokens.push(LTok::Plus);
                i += 1;
            }
            '-' | '−' | '–' => {
                tokens.push(LTok::Minus);
                i += 1;
            }
            '*' | '×' | '·' => {
                tokens.push(LTok::Mul);
                i += 1;
            }
            '/' | '÷' => {
                tokens.push(LTok::Div);
                i += 1;
            }
            '^' => {
                tokens.push(LTok::Pow);
                i += 1;
            }
            '%' => {
                tokens.push(LTok::Percent);
                i += 1;
            }
            '!' => {
                tokens.push(LTok::Bang);
                i += 1;
            }
            '(' => {
                tokens.push(LTok::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(LTok::RParen);
                i += 1;
            }
            'π' => {
                tokens.push(LTok::Ident("pi".into()));
                i += 1;
            }
            'τ' => {
                tokens.push(LTok::Ident("tau".into()));
                i += 1;
            }
            '√' => {
                tokens.push(LTok::Ident("sqrt".into()));
                i += 1;
            }
            '∛' => {
                tokens.push(LTok::Ident("cbrt".into()));
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                i += 1;
                while i < chars.len() {
                    let cur = chars[i];
                    if cur.is_ascii_digit() || cur == '.' {
                        i += 1;
                    } else if (cur == 'e' || cur == 'E')
                        && i + 1 < chars.len()
                        && (chars[i + 1].is_ascii_digit()
                            || ((chars[i + 1] == '+' || chars[i + 1] == '-')
                                && i + 2 < chars.len()
                                && chars[i + 2].is_ascii_digit()))
                    {
                        i += 1;
                        if chars[i] == '+' || chars[i] == '-' {
                            i += 1;
                        }
                        while i < chars.len() && chars[i].is_ascii_digit() {
                            i += 1;
                        }
                        break;
                    } else {
                        break;
                    }
                }
                let raw: String = chars[start..i].iter().collect();
                tokens.push(LTok::Num(raw));
            }
            c if c.is_ascii_alphabetic() => {
                let start = i;
                i += 1;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect::<String>().to_lowercase();
                tokens.push(LTok::Ident(ident));
            }
            _ => {
                i += 1;
            }
        }
    }
    tokens
}

fn fallback_token(tok: &LTok) -> String {
    match tok {
        LTok::Num(s) => format_num_latex(s),
        LTok::Ident(s) => format_ident_const(s),
        LTok::Plus => " + ".into(),
        LTok::Minus => " - ".into(),
        LTok::Mul => r" \times ".into(),
        LTok::Div => r" \div ".into(),
        LTok::Pow => "^{\\square}".into(),
        LTok::Percent => r"\%".into(),
        LTok::Bang => "!".into(),
        LTok::LParen => "(".into(),
        LTok::RParen => ")".into(),
    }
}

fn format_num_latex(s: &str) -> String {
    if let Some((m, e)) = s.split_once('e').or_else(|| s.split_once('E')) {
        let exp = e.trim_start_matches('+');
        return format!(r"{m} \times 10^{{{exp}}}");
    }
    s.to_string()
}

fn format_ident_const(name: &str) -> String {
    match name {
        "pi" => r"\pi".into(),
        "tau" => r"\tau".into(),
        "e" => "e".into(),
        "ans" => r"\text{Ans}".into(),
        other => format!(r"\text{{{other}}}"),
    }
}

fn is_const(name: &str) -> bool {
    matches!(name, "pi" | "tau" | "e" | "ans")
}

fn is_known_func(name: &str) -> bool {
    matches!(
        name,
        "sqrt"
            | "cbrt"
            | "abs"
            | "exp"
            | "sin"
            | "cos"
            | "tan"
            | "asin"
            | "acos"
            | "atan"
            | "sinh"
            | "cosh"
            | "tanh"
            | "ln"
            | "log"
            | "log10"
            | "log2"
            | "floor"
            | "ceil"
            | "round"
    )
}

struct LatexParser {
    tokens: Vec<LTok>,
    pos: usize,
}

impl LatexParser {
    fn peek(&self) -> Option<&LTok> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<LTok> {
        if self.pos < self.tokens.len() {
            let t = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(t)
        } else {
            None
        }
    }

    fn parse_expr(&mut self) -> String {
        let mut left = self.parse_term();
        while let Some(tok) = self.peek() {
            match tok {
                LTok::Plus => {
                    self.next();
                    let right = self.parse_term_or_placeholder();
                    left = format!("{left} + {right}");
                }
                LTok::Minus => {
                    self.next();
                    let right = self.parse_term_or_placeholder();
                    left = format!("{left} - {right}");
                }
                _ => break,
            }
        }
        left
    }

    fn parse_term_or_placeholder(&mut self) -> String {
        if matches!(self.peek(), None | Some(LTok::RParen)) {
            r"\square".into()
        } else {
            self.parse_term()
        }
    }

    fn parse_term(&mut self) -> String {
        let mut left = self.parse_unary();
        loop {
            match self.peek() {
                Some(LTok::Mul) => {
                    self.next();
                    let right = if matches!(self.peek(), None | Some(LTok::RParen)) {
                        r"\square".into()
                    } else {
                        self.parse_unary()
                    };
                    left = format!(r"{left} \times {right}");
                }
                Some(LTok::Div) => {
                    self.next();
                    let num = strip_outer_parens(&left);
                    let den = if matches!(self.peek(), None | Some(LTok::RParen)) {
                        r"\square".into()
                    } else {
                        let raw = self.parse_unary();
                        strip_outer_parens(&raw)
                    };
                    left = format!(r"\frac{{{num}}}{{{den}}}");
                }
                // Implicit multiplication (e.g. 2pi, 3(x+1), 2sin(30))
                Some(LTok::LParen | LTok::Ident(_) | LTok::Num(_)) => {
                    let right = self.parse_unary();
                    left = format!("{left}{right}");
                }
                _ => break,
            }
        }
        left
    }

    fn parse_unary(&mut self) -> String {
        match self.peek() {
            Some(LTok::Plus) => {
                self.next();
                format!("+{}", self.parse_unary_or_placeholder())
            }
            Some(LTok::Minus) => {
                self.next();
                format!("-{}", self.parse_unary_or_placeholder())
            }
            _ => self.parse_power(),
        }
    }

    fn parse_unary_or_placeholder(&mut self) -> String {
        if matches!(self.peek(), None | Some(LTok::RParen)) {
            r"\square".into()
        } else {
            self.parse_unary()
        }
    }

    fn parse_power(&mut self) -> String {
        let base = self.parse_postfix();
        if matches!(self.peek(), Some(LTok::Pow)) {
            self.next();
            let exp = if matches!(self.peek(), None | Some(LTok::RParen)) {
                r"\square".into()
            } else {
                let raw = self.parse_unary();
                strip_outer_parens(&raw)
            };
            format!("{{{base}}}^{{{exp}}}")
        } else {
            base
        }
    }

    fn parse_postfix(&mut self) -> String {
        let mut val = self.parse_primary();
        loop {
            match self.peek() {
                Some(LTok::Percent) => {
                    self.next();
                    val.push_str(r"\%");
                }
                Some(LTok::Bang) => {
                    self.next();
                    val.push('!');
                }
                _ => break,
            }
        }
        val
    }

    fn parse_primary(&mut self) -> String {
        match self.next() {
            Some(LTok::Num(n)) => format_num_latex(&n),
            Some(LTok::LParen) => {
                if self.peek().is_none() {
                    return r"\left(\square\right)".into();
                }
                if matches!(self.peek(), Some(LTok::RParen)) {
                    self.next();
                    return r"\left(\square\right)".into();
                }
                let inner = self.parse_expr();
                if matches!(self.peek(), Some(LTok::RParen)) {
                    self.next();
                    format!(r"\left({inner}\right)")
                } else {
                    format!(r"\left({inner}\right.")
                }
            }
            Some(LTok::Ident(name)) => {
                if is_const(&name) {
                    return format_ident_const(&name);
                }
                if !is_known_func(&name) {
                    return name;
                }
                let has_paren = matches!(self.peek(), Some(LTok::LParen));
                let arg = if has_paren {
                    self.next();
                    if self.peek().is_none() {
                        r"\square".into()
                    } else if matches!(self.peek(), Some(LTok::RParen)) {
                        self.next();
                        r"\square".into()
                    } else {
                        let inner = self.parse_expr();
                        if matches!(self.peek(), Some(LTok::RParen)) {
                            self.next();
                        }
                        inner
                    }
                } else if matches!(self.peek(), None | Some(LTok::RParen)) {
                    r"\square".into()
                } else {
                    self.parse_unary()
                };

                format_func_latex(&name, &arg)
            }
            _ => r"\square".into(),
        }
    }
}

fn strip_outer_parens(s: &str) -> String {
    if let Some(inner) = s
        .strip_prefix(r"\left(")
        .and_then(|x| x.strip_suffix(r"\right)"))
    {
        // Only strip if balanced
        let mut depth = 0_i32;
        let bytes = inner.as_bytes();
        let mut i = 0;
        let mut valid = true;
        while i < bytes.len() {
            if inner[i..].starts_with(r"\left(") {
                depth += 1;
                i += 6;
            } else if inner[i..].starts_with(r"\right)") {
                depth -= 1;
                if depth < 0 {
                    valid = false;
                    break;
                }
                i += 7;
            } else {
                i += 1;
            }
        }
        if valid && depth == 0 {
            return inner.to_string();
        }
    }
    s.to_string()
}

fn format_func_latex(name: &str, arg: &str) -> String {
    match name {
        "sqrt" => format!(r"\sqrt{{{arg}}}"),
        "cbrt" => format!(r"\sqrt[3]{{{arg}}}"),
        "abs" => format!(r"\left|{arg}\right|"),
        "exp" => format!("e^{{{arg}}}"),
        "sin" => format!(r"\sin\left({arg}\right)"),
        "cos" => format!(r"\cos\left({arg}\right)"),
        "tan" => format!(r"\tan\left({arg}\right)"),
        "asin" => format!(r"\sin^{{-1}}\left({arg}\right)"),
        "acos" => format!(r"\cos^{{-1}}\left({arg}\right)"),
        "atan" => format!(r"\tan^{{-1}}\left({arg}\right)"),
        "sinh" => format!(r"\sinh\left({arg}\right)"),
        "cosh" => format!(r"\cosh\left({arg}\right)"),
        "tanh" => format!(r"\tanh\left({arg}\right)"),
        "ln" => format!(r"\ln\left({arg}\right)"),
        "log" | "log10" => format!(r"\log_{{10}}\left({arg}\right)"),
        "log2" => format!(r"\log_{{2}}\left({arg}\right)"),
        "floor" => format!(r"\lfloor {arg} \rfloor"),
        "ceil" => format!(r"\lceil {arg} \rceil"),
        other => format!(r"\operatorname{{{other}}}\left({arg}\right)"),
    }
}

/// Attempts to represent a floating-point result in Casio ClassWiz exact textbook LaTeX form:
/// - Clean rational fraction `p/q` (`q <= 1000`)
/// - Clean multiple of `π` (`pπ/q`, `q <= 24`)
/// - Clean quadratic surd `p√n/q` (`n ∈ {2,3,5,6,7,10}`, `q <= 12`)
///
/// Returns `None` if the value is already an exact integer or no clean exact form matches.
pub fn format_exact_latex(val: f64) -> Option<String> {
    if !val.is_finite() || val.abs() < 1e-13 || val.abs() > 1e9 {
        return None;
    }
    // Already an exact integer — decimal form is already exact
    if val.fract() == 0.0 {
        return None;
    }

    let neg = val < 0.0;
    let abs = val.abs();
    let sign = if neg { "-" } else { "" };

    // 1. Clean rational fraction via continued fraction expansion
    if let Some((num, den)) = approximate_fraction(abs, 1000, 8.0 * f64::EPSILON) {
        if den > 1 {
            return Some(format!(r"{sign}\frac{{{num}}}{{{den}}}"));
        }
    }

    // 2. Clean rational multiple of π (e.g. π/4, 3π/2, 2π)
    if let Some((num, den)) = approximate_fraction(abs / PI, 24, 8.0 * f64::EPSILON) {
        if num > 0 && num <= 96 {
            let num_part = if num == 1 {
                r"\pi".to_string()
            } else {
                format!(r"{num}\pi")
            };
            return Some(if den == 1 {
                format!("{sign}{num_part}")
            } else {
                format!(r"{sign}\frac{{{num_part}}}{{{den}}}")
            });
        }
    }

    // 3. Clean radical / surd forms: (num * sqrt(radicand)) / den
    for &rad in &[2_u64, 3, 5, 6, 7, 10] {
        let root = (rad as f64).sqrt();
        if let Some((num, den)) = approximate_fraction(abs / root, 12, 8.0 * f64::EPSILON) {
            if num > 0 && num <= 48 {
                let num_part = if num == 1 {
                    format!(r"\sqrt{{{rad}}}")
                } else {
                    format!(r"{num}\sqrt{{{rad}}}")
                };
                return Some(if den == 1 {
                    format!("{sign}{num_part}")
                } else {
                    format!(r"{sign}\frac{{{num_part}}}{{{den}}}")
                });
            }
        }
    }

    None
}

/// Formats a decimal number into clean LaTeX (converting scientific `1.5e-8` to `1.5 \times 10^{-8}`).
pub fn format_decimal_latex(val: f64) -> String {
    let s = format_number(val);
    format_num_latex(&s)
}

fn approximate_fraction(x: f64, max_den: u64, tol: f64) -> Option<(u64, u64)> {
    if !x.is_finite() || x <= 0.0 || x > 1e8 {
        return None;
    }
    let mut h0: u64 = 0;
    let mut k0: u64 = 1;
    let mut h1: u64 = 1;
    let mut k1: u64 = 0;
    let mut rem = x;

    for _ in 0..24 {
        let a = rem.floor() as u64;
        let h2 = a.checked_mul(h1)?.checked_add(h0)?;
        let k2 = a.checked_mul(k1)?.checked_add(k0)?;
        if k2 > max_den {
            break;
        }
        let approx = (h2 as f64) / (k2 as f64);
        if h2 > 0 && (approx - x).abs() <= tol * x {
            return Some((h2, k2));
        }
        h0 = h1;
        k0 = k1;
        h1 = h2;
        k1 = k2;
        let frac = rem - (a as f64);
        if frac < 1e-12 {
            break;
        }
        rem = 1.0 / frac;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::parser::{evaluate, AngleMode};

    #[test]
    fn converts_fractions_powers_roots_and_trig_to_latex() {
        assert_eq!(expression_to_latex("1÷2"), r"\frac{1}{2}");
        assert_eq!(expression_to_latex("(x+1)/(x-1)"), r"\frac{x + 1}{x - 1}");
        assert_eq!(
            expression_to_latex("√(3^2+4^2)"),
            r"\sqrt{{3}^{2} + {4}^{2}}"
        );
        assert_eq!(expression_to_latex("sin(45)"), r"\sin\left(45\right)");
        assert_eq!(expression_to_latex("5×10^3"), r"5 \times {10}^{3}");
    }

    #[test]
    fn handles_incomplete_expressions_with_cursor_box() {
        assert_eq!(expression_to_latex("1÷"), r"\frac{1}{\square}");
        assert_eq!(expression_to_latex("√("), r"\sqrt{\square}");
        assert_eq!(expression_to_latex("2^"), r"{2}^{\square}");
    }

    #[test]
    fn detects_exact_classwiz_fractions_pi_and_surds() {
        assert_eq!(format_exact_latex(1.0 / 3.0), Some(r"\frac{1}{3}".into()));
        assert_eq!(format_exact_latex(-0.75), Some(r"-\frac{3}{4}".into()));

        let sin45 = evaluate("sin(45)", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(
            format_exact_latex(sin45),
            Some(r"\frac{\sqrt{2}}{2}".into())
        );

        let cos30 = evaluate("cos(30)", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(
            format_exact_latex(cos30),
            Some(r"\frac{\sqrt{3}}{2}".into())
        );

        let tan60 = evaluate("tan(60)", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_exact_latex(tan60), Some(r"\sqrt{3}".into()));

        let pi_over_4 = evaluate("pi/4", AngleMode::Rad, 0.0).unwrap();
        assert_eq!(format_exact_latex(pi_over_4), Some(r"\frac{\pi}{4}".into()));
    }
    #[test]
    fn does_not_present_nearby_approximate_decimal_as_exact_fraction() {
        assert_eq!(format_exact_latex(0.3333333333), None);
        assert_eq!(format_exact_latex(PI - 1e-10), None);
        assert_eq!(
            format_decimal_latex(1.602176634e-19),
            r"1.602176634 \times 10^{-19}"
        );
        assert!(expression_to_latex(&"(".repeat(MAX_EXPRESSION_CHARS + 1)).contains("too long"));
    }
}
