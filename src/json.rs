//! JSON mínimo (só std): parser e serializador suficientes para os dados
//! locais do agente. Sem crates externas.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, chave: &str) -> Option<&Json> {
        match self {
            Json::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> &str {
        match self {
            Json::Texto(s) => s,
            _ => "",
        }
    }
    pub fn lista(&self) -> &[Json] {
        match self {
            Json::Lista(l) => l,
            _ => &[],
        }
    }
    pub fn numero(&self) -> f64 {
        match self {
            Json::Num(n) => *n,
            _ => 0.0,
        }
    }
    pub fn booleano(&self) -> bool {
        matches!(self, Json::Bool(true))
    }
    pub fn serializar(&self) -> String {
        match self {
            Json::Nulo => "null".into(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => {
                if n.fract() == 0.0 {
                    format!("{}", *n as i64)
                } else {
                    format!("{n}")
                }
            }
            Json::Texto(s) => format!("\"{}\"", escapar(s)),
            Json::Lista(l) => format!(
                "[{}]",
                l.iter().map(|v| v.serializar()).collect::<Vec<_>>().join(",")
            ),
            Json::Objeto(m) => format!(
                "{{{}}}",
                m.iter()
                    .map(|(k, v)| format!("\"{}\":{}", escapar(k), v.serializar()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }
}

pub fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

pub fn objeto(pares: Vec<(&str, Json)>) -> Json {
    Json::Objeto(
        pares
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

pub fn analisar(entrada: &str) -> Result<Json, String> {
    let mut p = Parser { bytes: entrada.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("lixo após o JSON na posição {}", p.pos));
    }
    Ok(v)
}

impl Parser<'_> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.espacos();
        self.bytes.get(self.pos).copied().ok_or("fim inesperado".into())
    }
    fn valor(&mut self) -> Result<Json, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut mapa = BTreeMap::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Json::Objeto(mapa));
                }
                loop {
                    let chave = match self.valor()? {
                        Json::Texto(s) => s,
                        _ => return Err("chave de objeto deve ser texto".into()),
                    };
                    if self.espiar()? != b':' {
                        return Err("esperava ':'".into());
                    }
                    self.pos += 1;
                    mapa.insert(chave, self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Json::Objeto(mapa));
                        }
                        c => return Err(format!("esperava ',' ou '}}', veio '{}'", c as char)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Json::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Json::Lista(itens));
                        }
                        c => return Err(format!("esperava ',' ou ']', veio '{}'", c as char)),
                    }
                }
            }
            b'"' => Ok(Json::Texto(self.texto()?)),
            b't' => self.literal("true", Json::Bool(true)),
            b'f' => self.literal("false", Json::Bool(false)),
            b'n' => self.literal("null", Json::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, palavra: &str, valor: Json) -> Result<Json, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido, esperava {palavra}"))
        }
    }
    fn numero(&mut self) -> Result<Json, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        std::str::from_utf8(&self.bytes[inicio..self.pos])
            .map_err(|_| "número inválido".to_string())?
            .parse::<f64>()
            .map(Json::Num)
            .map_err(|_| "número inválido".to_string())
    }
    fn texto(&mut self) -> Result<String, String> {
        self.pos += 1; // aspas iniciais
        let mut saida = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("texto sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(saida),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'n' => saida.push('\n'),
                        b't' => saida.push('\t'),
                        b'r' => saida.push('\r'),
                        b'"' => saida.push('"'),
                        b'\\' => saida.push('\\'),
                        b'/' => saida.push('/'),
                        b'u' => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos..self.pos + 4).ok_or("\\u curto")?,
                            )
                            .map_err(|_| "\\u inválido")?;
                            let codigo = u32::from_str_radix(hex, 16)
                                .map_err(|_| "\\u inválido")?;
                            saida.push(char::from_u32(codigo).unwrap_or('�'));
                            self.pos += 4;
                        }
                        _ => return Err("escape desconhecido".into()),
                    }
                }
                _ => {
                    // reconstrói o caractere UTF-8 inteiro
                    let mut fim = self.pos;
                    while fim < self.bytes.len() && (self.bytes[fim] & 0xC0) == 0x80 {
                        fim += 1;
                    }
                    saida.push_str(
                        std::str::from_utf8(&self.bytes[self.pos - 1..fim])
                            .map_err(|_| "UTF-8 inválido")?,
                    );
                    self.pos = fim;
                }
            }
        }
    }
}
