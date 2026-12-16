//! JSON mínimo (só stdlib): parser recursivo + serialização determinística.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn objeto(&self) -> Option<&BTreeMap<String, Valor>> {
        match self {
            Valor::Objeto(m) => Some(m),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn serializar(v: &Valor) -> String {
    match v {
        Valor::Nulo => "null".to_string(),
        Valor::Bool(b) => b.to_string(),
        Valor::Numero(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                format!("{:.2}", n).trim_end_matches('0').trim_end_matches('.').to_string()
            }
        }
        Valor::Texto(s) => format!("\"{}\"", escapar(s)),
        Valor::Lista(l) => {
            let itens: Vec<String> = l.iter().map(serializar).collect();
            format!("[{}]", itens.join(","))
        }
        Valor::Objeto(m) => {
            let itens: Vec<String> = m
                .iter()
                .map(|(k, v)| format!("\"{}\":{}", escapar(k), serializar(v)))
                .collect();
            format!("{{{}}}", itens.join(","))
        }
    }
}

struct Parser {
    chars: Vec<char>,
    i: usize,
}

impl Parser {
    fn pular(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn espiar(&mut self) -> Result<char, String> {
        self.pular();
        self.chars.get(self.i).copied().ok_or_else(|| "fim inesperado do JSON".to_string())
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        if self.espiar()? == c {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("esperado '{}' na posição {}", c, self.i))
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut s = String::new();
        loop {
            let c = *self.chars.get(self.i).ok_or("texto sem fechamento")?;
            self.i += 1;
            match c {
                '"' => return Ok(s),
                '\\' => {
                    let e = *self.chars.get(self.i).ok_or("escape incompleto")?;
                    self.i += 1;
                    match e {
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        '/' => s.push('/'),
                        'n' => s.push('\n'),
                        'r' => s.push('\r'),
                        't' => s.push('\t'),
                        'b' => s.push('\u{0008}'),
                        'f' => s.push('\u{000c}'),
                        'u' => {
                            let hex: String = self.chars[self.i..self.i + 4].iter().collect();
                            let codigo = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido")?;
                            self.i += 4;
                            if (0xD800..0xDC00).contains(&codigo)
                                && self.chars.get(self.i) == Some(&'\\')
                                && self.chars.get(self.i + 1) == Some(&'u')
                            {
                                let hex2: String =
                                    self.chars[self.i + 2..self.i + 6].iter().collect();
                                if let Ok(baixo) = u32::from_str_radix(&hex2, 16) {
                                    let combinado =
                                        0x10000 + ((codigo - 0xD800) << 10) + (baixo - 0xDC00);
                                    if let Some(ch) = char::from_u32(combinado) {
                                        s.push(ch);
                                        self.i += 6;
                                        continue;
                                    }
                                }
                            }
                            s.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err(format!("escape inválido: \\{}", e)),
                    }
                }
                c => s.push(c),
            }
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            '{' => {
                self.i += 1;
                let mut mapa = BTreeMap::new();
                if self.espiar()? == '}' {
                    self.i += 1;
                    return Ok(Valor::Objeto(mapa));
                }
                loop {
                    let chave = self.texto()?;
                    self.esperar(':')?;
                    let v = self.valor()?;
                    mapa.insert(chave, v);
                    match self.espiar()? {
                        ',' => self.i += 1,
                        '}' => {
                            self.i += 1;
                            return Ok(Valor::Objeto(mapa));
                        }
                        c => return Err(format!("esperado ',' ou '}}', achei '{}'", c)),
                    }
                }
            }
            '[' => {
                self.i += 1;
                let mut lista = Vec::new();
                if self.espiar()? == ']' {
                    self.i += 1;
                    return Ok(Valor::Lista(lista));
                }
                loop {
                    lista.push(self.valor()?);
                    match self.espiar()? {
                        ',' => self.i += 1,
                        ']' => {
                            self.i += 1;
                            return Ok(Valor::Lista(lista));
                        }
                        c => return Err(format!("esperado ',' ou ']', achei '{}'", c)),
                    }
                }
            }
            '"' => Ok(Valor::Texto(self.texto()?)),
            't' => self.literal("true", Valor::Bool(true)),
            'f' => self.literal("false", Valor::Bool(false)),
            'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        for esperado in palavra.chars() {
            if self.chars.get(self.i) != Some(&esperado) {
                return Err(format!("literal inválido, esperado '{}'", palavra));
            }
            self.i += 1;
        }
        Ok(valor)
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.i;
        while self.i < self.chars.len()
            && matches!(self.chars[self.i], '-' | '+' | '.' | 'e' | 'E' | '0'..='9')
        {
            self.i += 1;
        }
        let trecho: String = self.chars[inicio..self.i].iter().collect();
        trecho
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| format!("número inválido: '{}'", trecho))
    }
}

pub fn analisar_json(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser { chars: entrada.chars().collect(), i: 0 };
    let v = p.valor()?;
    p.pular();
    if p.i != p.chars.len() {
        return Err("conteúdo extra depois do JSON".to_string());
    }
    Ok(v)
}
