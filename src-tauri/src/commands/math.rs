use super::{Entry, Handler, Need, Result};

pub const LIST: &[Entry] = &[Entry {
    names: &["math"],
    args: Need,
    hide: false,
    confirm: None,
    run: Handler::Query(calculate),
}];

fn calculate(input: &str) -> Result<String> {
    if input.len() > 4096 {
        return Err("算式太长".into());
    }
    let input = input
        .to_ascii_lowercase()
        .replace('（', "(")
        .replace('）', ")")
        .replace('＋', "+")
        .replace(['−', '－'], "-")
        .replace(['×', '＊'], "*")
        .replace(['÷', '／'], "/")
        .replace('π', "pi");
    let mut parser = Parser(&input);
    let value = parser.expression(0, 0)?;
    if !parser.0.is_empty() {
        return Err("请检查运算符和括号".into());
    }
    Ok(display(value))
}

fn display(value: f64) -> String {
    if value == 0.0 {
        return "0".into();
    }
    if value.fract() == 0.0 && value.abs() < 1e16 {
        return value.to_string();
    }
    // Round only the final result to suppress noise such as 0.30000000000000004.
    let rounded = format!("{value:.14e}").parse::<f64>().unwrap();
    if !rounded.is_finite() {
        return format!("{value:e}");
    }
    if (1e-6..1e16).contains(&rounded.abs()) {
        rounded.to_string()
    } else {
        format!("{rounded:e}")
    }
}

struct Parser<'a>(&'a str);

impl Parser<'_> {
    fn expression(&mut self, min_prec: u8, depth: u8) -> Result<f64> {
        if depth >= 64 {
            return Err("算式嵌套太深".into());
        }
        self.0 = self.0.trim_start();
        let mut lhs = match self.0.as_bytes().first() {
            Some(sign @ (b'+' | b'-')) => {
                self.0 = &self.0[1..];
                let value = self.expression(3, depth + 1)?;
                if *sign == b'-' {
                    -value
                } else {
                    value
                }
            }
            Some(b'0'..=b'9' | b'.') => self.number()?,
            Some(b'(' | b'a'..=b'z') => self.atom(depth)?,
            _ => return Err("请输入数字、函数或括号内的算式".into()),
        };
        loop {
            if !lhs.is_finite() {
                return Err("结果超出实数计算范围".into());
            }
            self.0 = self.0.trim_start();
            let Some(&op) = self.0.as_bytes().first() else {
                break;
            };
            let prec = match op {
                b'+' | b'-' => 1,
                b'*' | b'/' | b'%' => 2,
                b'^' => 3,
                _ => break,
            };
            if prec < min_prec {
                break;
            }
            self.0 = &self.0[1..];
            // Powers associate to the right and bind more tightly than a leading sign.
            let next = if op == b'^' { prec } else { prec + 1 };
            let rhs = self.expression(next, depth + 1)?;
            lhs = match op {
                b'+' => lhs + rhs,
                b'-' => lhs - rhs,
                b'*' => lhs * rhs,
                b'/' | b'%' if rhs == 0.0 => return Err("除数不能为零".into()),
                b'/' => lhs / rhs,
                b'%' => lhs % rhs,
                b'^' => lhs.powf(rhs),
                _ => unreachable!(),
            };
        }
        Ok(lhs)
    }

    fn number(&mut self) -> Result<f64> {
        let start = self.0;
        self.0 = self
            .0
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        if let Some(rest) = self.0.strip_prefix('e') {
            self.0 = rest
                .strip_prefix(['+', '-'])
                .unwrap_or(rest)
                .trim_start_matches(|c: char| c.is_ascii_digit());
        }
        start[..start.len() - self.0.len()]
            .parse()
            .map_err(|_| "数字格式有误".into())
    }

    fn atom(&mut self, depth: u8) -> Result<f64> {
        let end = self
            .0
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(self.0.len());
        let name = &self.0[..end];
        self.0 = self.0[end..].trim_start();
        match name {
            "pi" => return Ok(std::f64::consts::PI),
            "e" => return Ok(std::f64::consts::E),
            _ => {}
        }
        self.0 = self.0.strip_prefix('(').ok_or("函数参数需要用括号括起")?;
        let value = self.expression(0, depth + 1)?;
        self.0 = self.0.strip_prefix(')').ok_or("缺少右括号")?;
        match name {
            "" => Ok(value),
            "sqrt" => Ok(value.sqrt()),
            "abs" => Ok(value.abs()),
            "sin" => Ok(value.sin()),
            "cos" => Ok(value.cos()),
            "tan" => Ok(value.tan()),
            "ln" => Ok(value.ln()),
            "log" => Ok(value.log10()),
            _ => Err("不支持此函数".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        for (input, expected) in [
            ("2 + 3 * 4", "14"),
            ("（12 − 2）× 3 ÷ 5", "6"),
            ("8/4/2", "1"),
            ("17 % 5", "2"),
            ("-2^2", "-4"),
            ("2^-3", "0.125"),
            ("2^3^2", "512"),
            ("0.1 + .2", "0.3"),
            ("1e-3 + 2E+2", "200.001"),
            ("-0", "0"),
            ("SQRT(3^2 + 4^2) + abs(-2)", "7"),
            ("sin(π/2) + cos(pi) + ln(e) + log(100)", "3"),
        ] {
            assert_eq!(calculate(input).unwrap(), expected, "{input}");
        }
    }

    #[test]
    fn rejects_invalid_input() {
        for input in [
            "",
            "1/0",
            "2%0",
            "sqrt(-1)",
            "1e999",
            "10^999",
            "1..2",
            "1e+",
            "1 2",
            "2+",
            "(3",
            "3)",
            "2(3)",
            "unknown(2)",
            "1;exit",
            "中文",
        ] {
            assert!(calculate(input).is_err(), "{input}");
        }
        assert!(calculate(&"-".repeat(100)).is_err());
        assert!(calculate(&"1+".repeat(3000)).is_err());
    }
}
