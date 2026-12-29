use std::f64::consts::{E, FRAC_PI_2, PI, TAU};

pub const MAX_EXPRESSION_CHARS: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AngleMode {
    Deg,
    Rad,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    Bang,
    LParen,
    RParen,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvalError {
    Empty,
    Syntax(String),
    Math(String),
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvalError::Empty => write!(f, "Enter an expression"),
            EvalError::Syntax(msg) => write!(f, "{msg}"),
            EvalError::Math(msg) => write!(f, "{msg}"),
        }
    }
}

pub fn evaluate(input: &str, mode: AngleMode, ans: f64) -> Result<f64, EvalError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(EvalError::Empty);
    }

    if trimmed.chars().count() > MAX_EXPRESSION_CHARS {
        return Err(EvalError::Syntax("Expression is too long".into()));
    }
    let raw_tokens = tokenize(trimmed)?;
    if raw_tokens.is_empty() {
        return Err(EvalError::Empty);
    }

    let tokens = insert_implicit_mul(raw_tokens);
    let mut parser = Parser {
        tokens,
        pos: 0,
        mode,
        ans,
    };

    let value = parser.parse_expr()?;
    if parser.pos < parser.tokens.len() {
        return Err(EvalError::Syntax("Unexpected trailing input".into()));
    }
    if !value.is_finite() {
        return Err(EvalError::Math("Result is undefined".into()));
    }
    Ok(clean_zero(value))
}

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Formats floating point results cleanly without IEEE-754 drift artifacts.
pub fn format_number(val: f64) -> String {
    if !val.is_finite() {
        return "Error".into();
    }
    let cleaned = clean_zero(val);
    let abs = cleaned.abs();

    if abs == 0.0 {
        return "0".into();
    }

    if !(1e-7..1e12).contains(&abs) {
        let sci = format!("{cleaned:.11e}");
        if let Some((mantissa, exp)) = sci.split_once('e') {
            let trimmed_m = mantissa.trim_end_matches('0').trim_end_matches('.');
            return format!("{trimmed_m}e{exp}");
        }
        return sci;
    }

    // Round to 12 significant digits to clear 0.1 + 0.2 = 0.30000000000000004
    let digits = abs.log10().floor() as i32;
    let decimals = (11 - digits).clamp(0, 18) as usize;
    let formatted = format!("{cleaned:.decimals$}");
    if formatted.contains('.') {
        formatted
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        formatted
    }
}

fn tokenize(input: &str) -> Result<Vec<Token>, EvalError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() || ch == ',' {
            i += 1;
            continue;
        }

        match ch {
            '+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            '-' | '−' | '–' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            '*' | '×' | '·' => {
                tokens.push(Token::Star);
                i += 1;
            }
            '/' | '÷' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            '^' => {
                tokens.push(Token::Caret);
                i += 1;
            }
            '%' => {
                tokens.push(Token::Percent);
                i += 1;
            }
            '!' => {
                tokens.push(Token::Bang);
                i += 1;
            }
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            'π' => {
                tokens.push(Token::Ident("pi".into()));
                i += 1;
            }
            'τ' => {
                tokens.push(Token::Ident("tau".into()));
                i += 1;
            }
            '√' => {
                tokens.push(Token::Ident("sqrt".into()));
                i += 1;
            }
            '∛' => {
                tokens.push(Token::Ident("cbrt".into()));
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                let mut seen_dot = c == '.';
                i += 1;
                while i < chars.len() {
                    let cur = chars[i];
                    if cur.is_ascii_digit() {
                        i += 1;
                    } else if cur == '.' && !seen_dot {
                        seen_dot = true;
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
                let num = raw
                    .parse::<f64>()
                    .map_err(|_| EvalError::Syntax(format!("Invalid number '{raw}'")))?;
                if !num.is_finite() {
                    return Err(EvalError::Math("Number exceeds supported range".into()));
                }
                tokens.push(Token::Number(num));
            }
            c if c.is_ascii_alphabetic() => {
                let start = i;
                i += 1;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect::<String>().to_lowercase();
                tokens.push(Token::Ident(ident));
            }
            other => {
                return Err(EvalError::Syntax(format!("Unexpected character '{other}'")));
            }
        }
    }

    Ok(tokens)
}

fn is_constant(name: &str) -> bool {
    matches!(name, "pi" | "e" | "tau" | "ans")
}

fn insert_implicit_mul(tokens: Vec<Token>) -> Vec<Token> {
    let mut out = Vec::with_capacity(tokens.len() + 4);
    for tok in tokens {
        if let Some(prev) = out.last() {
            let prev_ends_value = matches!(
                prev,
                Token::Number(_) | Token::RParen | Token::Bang | Token::Percent
            ) || matches!(prev, Token::Ident(name) if is_constant(name));

            let next_starts_value =
                matches!(tok, Token::LParen | Token::Number(_) | Token::Ident(_));

            if prev_ends_value && next_starts_value {
                out.push(Token::Star);
            }
        }
        out.push(tok);
    }
    out
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    mode: AngleMode,
    ans: f64,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let tok = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    fn parse_expr(&mut self) -> Result<f64, EvalError> {
        let mut left = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.next();
                    let right = self.parse_term()?;
                    left += right;
                    if !left.is_finite() {
                        return Err(EvalError::Math("Result overflow".into()));
                    }
                }
                Token::Minus => {
                    self.next();
                    let right = self.parse_term()?;
                    left -= right;
                    if !left.is_finite() {
                        return Err(EvalError::Math("Result overflow".into()));
                    }
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<f64, EvalError> {
        let mut left = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.next();
                    let right = self.parse_unary()?;
                    left *= right;
                    if !left.is_finite() {
                        return Err(EvalError::Math("Result overflow".into()));
                    }
                }
                Token::Slash => {
                    self.next();
                    let right = self.parse_unary()?;
                    if right == 0.0 {
                        return Err(EvalError::Math("Cannot divide by zero".into()));
                    }
                    left /= right;
                    if !left.is_finite() {
                        return Err(EvalError::Math("Result overflow".into()));
                    }
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<f64, EvalError> {
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.next();
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<f64, EvalError> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exp = self.parse_unary()?;
            let res = base.powf(exp);
            if !res.is_finite() {
                return Err(EvalError::Math("Math domain error".into()));
            }
            Ok(res)
        } else {
            Ok(base)
        }
    }

    fn parse_postfix(&mut self) -> Result<f64, EvalError> {
        let mut val = self.parse_primary()?;
        loop {
            match self.peek() {
                Some(Token::Percent) => {
                    self.next();
                    val /= 100.0;
                }
                Some(Token::Bang) => {
                    self.next();
                    val = factorial(val)?;
                }
                _ => break,
            }
        }
        Ok(val)
    }

    fn parse_primary(&mut self) -> Result<f64, EvalError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::LParen) => {
                let inner = self.parse_expr()?;
                // Auto-close missing trailing parenthesis at end of input for smoother mobile UX
                if matches!(self.peek(), Some(Token::RParen)) {
                    self.next();
                } else if self.peek().is_some() {
                    return Err(EvalError::Syntax("Missing closing ')'".into()));
                }
                Ok(inner)
            }
            Some(Token::Ident(name)) => {
                if is_constant(&name) {
                    return Ok(match name.as_str() {
                        "pi" => PI,
                        "e" => E,
                        "tau" => TAU,
                        "ans" => self.ans,
                        _ => unreachable!(),
                    });
                }

                let arg = if matches!(self.peek(), Some(Token::LParen)) {
                    self.next();
                    let val = self.parse_expr()?;
                    if matches!(self.peek(), Some(Token::RParen)) {
                        self.next();
                    } else if self.peek().is_some() {
                        return Err(EvalError::Syntax("Missing closing ')'".into()));
                    }
                    val
                } else {
                    self.parse_unary()?
                };

                self.apply_func(&name, arg)
            }
            Some(Token::RParen) => Err(EvalError::Syntax("Unexpected ')'".into())),
            _ => Err(EvalError::Syntax("Incomplete expression".into())),
        }
    }

    fn to_radians(&self, x: f64) -> f64 {
        match self.mode {
            AngleMode::Deg => x.to_radians(),
            AngleMode::Rad => x,
        }
    }

    fn radians_to_angle(&self, x: f64) -> f64 {
        match self.mode {
            AngleMode::Deg => x.to_degrees(),
            AngleMode::Rad => x,
        }
    }

    // Only snap actual representable multiples of a quarter turn, not every
    // small trigonometric result. Tiny but nonzero quantities are meaningful.
    fn exact_quadrant(&self, arg: f64) -> Option<u8> {
        let unit = if self.mode == AngleMode::Deg {
            90.0
        } else {
            FRAC_PI_2
        };
        let turns = (arg / unit).round();
        if turns.abs() <= 1e6 && arg == turns * unit {
            Some((turns as i64).rem_euclid(4) as u8)
        } else {
            None
        }
    }

    fn apply_func(&self, name: &str, arg: f64) -> Result<f64, EvalError> {
        let out = match name {
            "sin" => self.exact_quadrant(arg).map_or_else(
                || self.to_radians(arg).sin(),
                |q| [0.0, 1.0, 0.0, -1.0][q as usize],
            ),
            "cos" => self.exact_quadrant(arg).map_or_else(
                || self.to_radians(arg).cos(),
                |q| [1.0, 0.0, -1.0, 0.0][q as usize],
            ),
            "tan" => match self.exact_quadrant(arg) {
                Some(1 | 3) => return Err(EvalError::Math("tan undefined at 90° + k·180°".into())),
                Some(_) => 0.0,
                None => self.to_radians(arg).tan(),
            },
            "asin" => {
                if !(-1.0..=1.0).contains(&arg) {
                    return Err(EvalError::Math("asin domain is [-1, 1]".into()));
                }
                self.radians_to_angle(arg.asin())
            }
            "acos" => {
                if !(-1.0..=1.0).contains(&arg) {
                    return Err(EvalError::Math("acos domain is [-1, 1]".into()));
                }
                self.radians_to_angle(arg.acos())
            }
            "atan" => self.radians_to_angle(arg.atan()),
            "sinh" => arg.sinh(),
            "cosh" => arg.cosh(),
            "tanh" => arg.tanh(),
            "sqrt" => {
                if arg < 0.0 {
                    return Err(EvalError::Math("sqrt requires non-negative value".into()));
                }
                arg.sqrt()
            }
            "cbrt" => arg.cbrt(),
            "ln" => {
                if arg <= 0.0 {
                    return Err(EvalError::Math("ln requires positive value".into()));
                }
                arg.ln()
            }
            "log" | "log10" => {
                if arg <= 0.0 {
                    return Err(EvalError::Math("log requires positive value".into()));
                }
                arg.log10()
            }
            "log2" => {
                if arg <= 0.0 {
                    return Err(EvalError::Math("log2 requires positive value".into()));
                }
                arg.log2()
            }
            "exp" => arg.exp(),
            "abs" => arg.abs(),
            "floor" => arg.floor(),
            "ceil" => arg.ceil(),
            "round" => arg.round(),
            _ => return Err(EvalError::Syntax(format!("Unknown function '{name}'"))),
        };

        if !out.is_finite() {
            return Err(EvalError::Math("Result overflow".into()));
        }
        Ok(clean_zero(out))
    }
}

fn factorial(val: f64) -> Result<f64, EvalError> {
    if !val.is_finite() || val < 0.0 || val.fract() != 0.0 {
        return Err(EvalError::Math(
            "Factorial requires non-negative integer".into(),
        ));
    }
    let n = val.round() as u64;
    if n > 170 {
        return Err(EvalError::Math("Factorial overflow (max 170!)".into()));
    }
    let mut acc = 1.0_f64;
    for k in 2..=n {
        acc *= k as f64;
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_precedence_and_parentheses() {
        let v = evaluate("2 + 3 * (4 + 5) - 6 / 2", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_number(v), "26");
    }

    #[test]
    fn eliminates_floating_point_drift() {
        let v = evaluate("0.1 + 0.2", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_number(v), "0.3");
    }

    #[test]
    fn handles_implicit_multiplication_and_constants() {
        let v = evaluate("2(3+4) + 2sin(30)", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_number(v), "15");
    }

    #[test]
    fn handles_trig_deg_and_rad() {
        let deg_sin = evaluate("sin(30)", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_number(deg_sin), "0.5");

        let deg_cos = evaluate("cos(90)", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_number(deg_cos), "0");

        let rad_cos = evaluate("cos(pi)", AngleMode::Rad, 0.0).unwrap();
        assert_eq!(format_number(rad_cos), "-1");
    }

    #[test]
    fn handles_right_associative_power_and_unary_minus() {
        let p = evaluate("2^3^2", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_number(p), "512");

        let neg = evaluate("-3^2", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_number(neg), "-9");
    }

    #[test]
    fn handles_factorial_percent_roots_and_ans() {
        let f = evaluate("5! + 50% * 20 + √81 + Ans", AngleMode::Deg, 1.0).unwrap();
        assert_eq!(format_number(f), "140");
    }

    #[test]
    fn rejects_invalid_domain_and_division_by_zero() {
        assert!(evaluate("10 / 0", AngleMode::Deg, 0.0).is_err());
        assert!(evaluate("sqrt(-4)", AngleMode::Deg, 0.0).is_err());
        assert!(evaluate("tan(90)", AngleMode::Deg, 0.0).is_err());
        assert!(evaluate("(-3)!", AngleMode::Deg, 0.0).is_err());
    }
    #[test]
    fn preserves_small_scientific_values_and_near_pole_trig() {
        let v = evaluate("1.602176634e-19", AngleMode::Deg, 0.0).unwrap();
        assert_eq!(format_number(v), "1.602176634e-19");
        assert_eq!(evaluate("sin(1e-16)", AngleMode::Rad, 0.0).unwrap(), 1e-16);
        assert_eq!(evaluate("cos(90)", AngleMode::Deg, 0.0).unwrap(), 0.0);
        assert!(evaluate("tan(89.9999999999)", AngleMode::Deg, 0.0).is_ok());
        assert!(evaluate("tan(pi/2)", AngleMode::Rad, 0.0).is_err());
        assert!(evaluate("1/(1e999)", AngleMode::Deg, 0.0).is_err());
        assert!(evaluate("1/(1e308*10)", AngleMode::Deg, 0.0).is_err());
        assert!(evaluate("(1e-15)!", AngleMode::Deg, 0.0).is_err());
    }
    #[test]
    fn rejects_oversized_expressions() {
        assert!(evaluate(&"(".repeat(MAX_EXPRESSION_CHARS + 1), AngleMode::Deg, 0.0).is_err());
    }
}
