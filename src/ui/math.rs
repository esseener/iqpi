//! [INPUT]: 模型输出的 LaTeX 公式文本（行内 `$..$` 与独立 `$$..$$`）。
//! [OUTPUT]: `format_latex` 把常见命令转成可读的 Unicode 数学排版，不依赖 WebView。
//! [POS]: markdown 解析与渲染共用的纯函数。只覆盖高频语法，未知命令原样保留名称。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

const MAX_INPUT: usize = 4_000;
const MAX_DEPTH: usize = 48;

struct Parser<'a> {
    s: &'a [char],
    i: usize,
    depth: usize,
}

pub fn format_latex(raw: &str) -> String {
    let raw = raw.trim();
    if raw.len() > MAX_INPUT {
        return raw.to_string();
    }
    let chars: Vec<char> = raw.chars().collect();
    let mut parser = Parser {
        s: &chars,
        i: 0,
        depth: 0,
    };
    let mut out = String::new();
    while parser.i < chars.len() {
        if let Some(part) = parser.item() {
            out.push_str(&part);
        }
    }
    out
}

fn script_char(c: char, sup: bool) -> Option<char> {
    const SUP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
    const SUB: &str = "₀₁₂₃₄₅₆₇₈₉";
    if let Some(digit) = c.to_digit(10) {
        return (if sup { SUP } else { SUB }).chars().nth(digit as usize);
    }
    if sup {
        Some(match c {
            '+' => '⁺',
            '-' | '−' => '⁻',
            '=' => '⁼',
            '(' => '⁽',
            ')' => '⁾',
            'n' => 'ⁿ',
            'i' => 'ⁱ',
            _ => return None,
        })
    } else {
        Some(match c {
            '+' => '₊',
            '-' | '−' => '₋',
            '=' => '₌',
            '(' => '₍',
            ')' => '₎',
            'a' => 'ₐ',
            'e' => 'ₑ',
            'o' => 'ₒ',
            'x' => 'ₓ',
            'h' => 'ₕ',
            'k' => 'ₖ',
            'l' => 'ₗ',
            'm' => 'ₘ',
            'n' => 'ₙ',
            'p' => 'ₚ',
            's' => 'ₛ',
            't' => 'ₜ',
            'i' => 'ᵢ',
            'j' => 'ⱼ',
            'r' => 'ᵣ',
            'u' => 'ᵤ',
            'v' => 'ᵥ',
            _ => return None,
        })
    }
}

fn script(text: &str, sup: bool) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mapped: Option<String> = text.chars().map(|c| script_char(c, sup)).collect();
    if let Some(mapped) = mapped {
        return mapped;
    }
    let marker = if sup { '^' } else { '_' };
    if text.chars().count() == 1 {
        format!("{marker}{text}")
    } else {
        format!("{marker}({text})")
    }
}

fn wrap(text: &str) -> String {
    if text.chars().count() <= 1 || text.chars().all(char::is_alphanumeric) {
        text.to_string()
    } else {
        format!("({text})")
    }
}

fn blackboard(c: char) -> char {
    match c {
        'N' => 'ℕ',
        'Z' => 'ℤ',
        'Q' => 'ℚ',
        'R' => 'ℝ',
        'C' => 'ℂ',
        'P' => 'ℙ',
        other => other,
    }
}

fn symbol(name: &str) -> Option<&'static str> {
    Some(match name {
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" | "varepsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" => "θ",
        "vartheta" => "ϑ",
        "iota" => "ι",
        "kappa" => "κ",
        "lambda" => "λ",
        "mu" => "μ",
        "nu" => "ν",
        "xi" => "ξ",
        "pi" => "π",
        "rho" => "ρ",
        "sigma" => "σ",
        "tau" => "τ",
        "upsilon" => "υ",
        "phi" | "varphi" => "φ",
        "chi" => "χ",
        "psi" => "ψ",
        "omega" => "ω",
        "Gamma" => "Γ",
        "Delta" => "Δ",
        "Theta" => "Θ",
        "Lambda" => "Λ",
        "Xi" => "Ξ",
        "Pi" => "Π",
        "Sigma" => "Σ",
        "Upsilon" => "Υ",
        "Phi" => "Φ",
        "Psi" => "Ψ",
        "Omega" => "Ω",
        "times" => "×",
        "cdot" => "·",
        "div" => "÷",
        "pm" => "±",
        "mp" => "∓",
        "le" | "leq" => "≤",
        "ge" | "geq" => "≥",
        "ne" | "neq" => "≠",
        "approx" => "≈",
        "equiv" => "≡",
        "sim" => "∼",
        "propto" => "∝",
        "infty" => "∞",
        "partial" => "∂",
        "nabla" => "∇",
        "sum" => "∑",
        "prod" => "∏",
        "int" => "∫",
        "oint" => "∮",
        "forall" => "∀",
        "exists" => "∃",
        "in" => "∈",
        "notin" => "∉",
        "subset" => "⊂",
        "subseteq" => "⊆",
        "supset" => "⊃",
        "cup" => "∪",
        "cap" => "∩",
        "emptyset" | "varnothing" => "∅",
        "to" | "rightarrow" => "→",
        "leftarrow" => "←",
        "leftrightarrow" => "↔",
        "Rightarrow" => "⇒",
        "Leftarrow" => "⇐",
        "Leftrightarrow" => "⇔",
        "mapsto" => "↦",
        "ldots" | "dots" => "…",
        "cdots" => "⋯",
        "angle" => "∠",
        "degree" => "°",
        "neg" | "lnot" => "¬",
        "land" | "wedge" => "∧",
        "lor" | "vee" => "∨",
        "ll" => "≪",
        "gg" => "≫",
        "circ" => "∘",
        "star" => "⋆",
        "hbar" => "ℏ",
        "ell" => "ℓ",
        "prime" => "′",
        "quad" => "  ",
        "qquad" => "    ",
        "sin" | "cos" | "tan" | "log" | "ln" | "exp" | "lim" | "max" | "min" | "sup" | "inf"
        | "det" | "gcd" | "arg" | "sec" | "csc" | "cot" => return None,
        _ => return None,
    })
}

impl Parser<'_> {
    fn item(&mut self) -> Option<String> {
        let c = *self.s.get(self.i)?;
        self.i += 1;
        Some(match c {
            '\\' => self.command(),
            '{' => self.group(),
            '^' => {
                let arg = self.arg();
                script(&arg, true)
            }
            '_' => {
                let arg = self.arg();
                script(&arg, false)
            }
            '~' => " ".to_string(),
            '}' => String::new(),
            other => other.to_string(),
        })
    }

    /// 左花括号已经读过。读到配对的右花括号为止。
    fn group(&mut self) -> String {
        if self.depth >= MAX_DEPTH {
            return String::new();
        }
        self.depth += 1;
        let mut out = String::new();
        while self.i < self.s.len() {
            if self.s[self.i] == '}' {
                self.i += 1;
                break;
            }
            if let Some(part) = self.item() {
                out.push_str(&part);
            }
        }
        self.depth -= 1;
        out
    }

    fn arg(&mut self) -> String {
        while self.s.get(self.i).is_some_and(|c| c.is_whitespace()) {
            self.i += 1;
        }
        match self.s.get(self.i) {
            Some('{') => {
                self.i += 1;
                self.group()
            }
            Some(_) => self.item().unwrap_or_default(),
            None => String::new(),
        }
    }

    fn command(&mut self) -> String {
        let start = self.i;
        while self.s.get(self.i).is_some_and(char::is_ascii_alphabetic) {
            self.i += 1;
        }
        if self.i == start {
            let Some(&c) = self.s.get(self.i) else {
                return String::new();
            };
            self.i += 1;
            return match c {
                ',' | ';' | ':' => " ".to_string(),
                '!' => String::new(),
                '\\' => "\n".to_string(),
                other => other.to_string(),
            };
        }
        let name: String = self.s[start..self.i].iter().collect();
        match name.as_str() {
            "frac" | "dfrac" | "tfrac" => {
                let numerator = self.arg();
                let denominator = self.arg();
                format!("{}/{}", wrap(&numerator), wrap(&denominator))
            }
            "sqrt" => {
                let mut index = String::new();
                if self.s.get(self.i) == Some(&'[') {
                    self.i += 1;
                    while let Some(&c) = self.s.get(self.i) {
                        self.i += 1;
                        if c == ']' {
                            break;
                        }
                        index.push(c);
                    }
                }
                let radicand = self.arg();
                format!("{}√{}", script(&index, true), wrap(&radicand))
            }
            "text" | "textbf" | "textit" | "mathrm" | "mathbf" | "mathit" | "mathsf" | "mathtt"
            | "mathcal" | "operatorname" | "boldsymbol" | "bm" => self.arg(),
            "mathbb" => self.arg().chars().map(blackboard).collect(),
            "left" | "right" => {
                if self.s.get(self.i) == Some(&'.') {
                    self.i += 1;
                }
                String::new()
            }
            "begin" | "end" => {
                let _ = self.arg();
                String::new()
            }
            other => symbol(other)
                .map(str::to_string)
                .unwrap_or_else(|| other.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_latex;

    #[test]
    fn common_formulas_become_readable_unicode() {
        assert_eq!(format_latex("E = mc^2"), "E = mc²");
        assert_eq!(format_latex(r"\frac{a+b}{c}"), "(a+b)/c");
        assert_eq!(
            format_latex(r"\sum_{i=1}^{n} x_i \le \infty"),
            "∑ᵢ₌₁ⁿ xᵢ ≤ ∞"
        );
        assert_eq!(format_latex(r"\alpha \Rightarrow \beta"), "α ⇒ β");
    }

    #[test]
    fn roots_text_and_unmappable_scripts_stay_legible() {
        assert_eq!(format_latex(r"\sqrt{x^2+1}"), "√(x²+1)");
        assert_eq!(format_latex(r"\text{速度} = \mathbb{R}"), "速度 = ℝ");
        assert_eq!(format_latex(r"e^{i\pi}"), "e^(iπ)");
        assert_eq!(format_latex(r"\lim_{x \to 0}"), "lim_(x → 0)");
    }

    #[test]
    fn hostile_input_neither_loops_nor_overflows() {
        let deep = "{".repeat(500) + &"}".repeat(500);
        let _ = format_latex(&deep);
        let _ = format_latex(r"\frac{");
        let _ = format_latex(r"x^");
        assert_eq!(format_latex(&"a".repeat(5_000)).len(), 5_000);
    }
}
