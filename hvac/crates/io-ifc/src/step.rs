//! Leitor do formato STEP (ISO 10303-21), o texto do arquivo IFC.
//!
//! Cada linha da seção DATA é `#id=TIPO(argumento, argumento, …);`. Os argumentos são números,
//! textos ('…' com '' para o apóstrofo e \X2\…\X0\ para Unicode), enumerações (.T.), referências
//! (#12), listas ((…)), valores tipados (IFCLABEL('…')), ausente ($) e derivado (*).

use std::collections::HashMap;

/// Um valor de argumento.
#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    /// Número.
    Num(f64),
    /// Texto.
    Texto(String),
    /// Enumeração (sem os pontos).
    Enum(String),
    /// Referência a outra entidade.
    Ref(u64),
    /// Lista.
    Lista(Vec<Valor>),
    /// Valor tipado: tipo e o valor.
    Tipado(String, Box<Valor>),
    /// Ausente (`$`) ou derivado (`*`).
    Nulo,
}

impl Valor {
    /// A referência, se for uma.
    pub fn r(&self) -> Option<u64> {
        if let Valor::Ref(r) = self {
            Some(*r)
        } else {
            None
        }
    }

    /// O número (também dentro de um valor tipado).
    pub fn n(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            Valor::Tipado(_, v) => v.n(),
            _ => None,
        }
    }

    /// O texto (também dentro de um valor tipado).
    pub fn t(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            Valor::Tipado(_, v) => v.t(),
            _ => None,
        }
    }

    /// Os itens, se for lista.
    pub fn lista(&self) -> &[Valor] {
        if let Valor::Lista(v) = self {
            v
        } else {
            &[]
        }
    }
}

/// Uma entidade: tipo (em maiúsculas) e argumentos.
#[derive(Debug, Clone, PartialEq)]
pub struct Entidade {
    /// Tipo ("IFCSPACE").
    pub tipo: String,
    /// Argumentos.
    pub args: Vec<Valor>,
}

/// Decodifica as sequências de escape de texto do STEP.
fn decodificar(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut resto = s;
    while let Some(i) = resto.find('\\') {
        o.push_str(&resto[..i]);
        let r = &resto[i..];
        if let Some(fim) = r
            .strip_prefix("\\X2\\")
            .and_then(|x| x.find("\\X0\\").map(|f| (x, f)))
        {
            let (x, f) = fim;
            let hex = &x[..f];
            for k in (0..hex.len()).step_by(4) {
                if let Some(c) = hex
                    .get(k..k + 4)
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .and_then(char::from_u32)
                {
                    o.push(c);
                }
            }
            resto = &x[f + 4..];
        } else if let Some(x) = r.strip_prefix("\\X\\") {
            if let Some(c) = x.get(..2).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                o.push(c as char);
            }
            resto = x.get(2..).unwrap_or("");
        } else if let Some(x) = r.strip_prefix("\\S\\") {
            // \S\c = caractere c + 128 (ISO 8859-1)
            if let Some(c) = x.chars().next() {
                o.push(char::from_u32(c as u32 + 128).unwrap_or(c));
                resto = &x[c.len_utf8()..];
            } else {
                resto = x;
            }
        } else {
            o.push('\\');
            resto = &r[1..];
        }
    }
    o.push_str(resto);
    o
}

/// Leitor de argumentos sobre os caracteres de uma entidade.
struct Leitor<'a> {
    s: &'a [u8],
    i: usize,
}

impl Leitor<'_> {
    fn espacos(&mut self) {
        while self.i < self.s.len() && (self.s[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }

    /// Lê uma lista `( … )` (o cursor está no `(`).
    fn lista(&mut self) -> Vec<Valor> {
        self.i += 1;
        let mut v = Vec::new();
        loop {
            self.espacos();
            match self.s.get(self.i) {
                None => return v,
                Some(b')') => {
                    self.i += 1;
                    return v;
                }
                Some(b',') => self.i += 1,
                _ => v.push(self.valor()),
            }
        }
    }

    /// Um texto entre apóstrofos ('' é o apóstrofo dentro do texto).
    fn texto(&mut self) -> Valor {
        let mut bytes = Vec::new();
        self.i += 1;
        while self.i < self.s.len() {
            if self.s[self.i] == b'\'' {
                if self.s.get(self.i + 1) == Some(&b'\'') {
                    bytes.push(b'\'');
                    self.i += 2;
                    continue;
                }
                self.i += 1;
                break;
            }
            bytes.push(self.s[self.i]);
            self.i += 1;
        }
        Valor::Texto(decodificar(&String::from_utf8_lossy(&bytes)))
    }

    fn valor(&mut self) -> Valor {
        self.espacos();
        let c = self.s.get(self.i).copied().unwrap_or(b')');
        match c {
            b'(' => Valor::Lista(self.lista()),
            b'$' | b'*' => {
                self.i += 1;
                Valor::Nulo
            }
            b'#' => {
                let ini = self.i + 1;
                self.i = ini;
                while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                    self.i += 1;
                }
                Valor::Ref(
                    std::str::from_utf8(&self.s[ini..self.i])
                        .ok()
                        .and_then(|x| x.parse().ok())
                        .unwrap_or(0),
                )
            }
            b'\'' => self.texto(),
            b'.' => {
                let ini = self.i + 1;
                self.i = ini;
                while self.i < self.s.len() && self.s[self.i] != b'.' {
                    self.i += 1;
                }
                let e = String::from_utf8_lossy(&self.s[ini..self.i]).into_owned();
                self.i += 1;
                Valor::Enum(e)
            }
            c if c.is_ascii_alphabetic() => {
                let ini = self.i;
                while self.i < self.s.len()
                    && (self.s[self.i].is_ascii_alphanumeric() || self.s[self.i] == b'_')
                {
                    self.i += 1;
                }
                let nome = String::from_utf8_lossy(&self.s[ini..self.i]).to_uppercase();
                self.espacos();
                let dentro = if self.s.get(self.i) == Some(&b'(') {
                    self.lista()
                } else {
                    Vec::new()
                };
                Valor::Tipado(
                    nome,
                    Box::new(dentro.into_iter().next().unwrap_or(Valor::Nulo)),
                )
            }
            _ => {
                let ini = self.i;
                while self.i < self.s.len() && !matches!(self.s[self.i], b',' | b')') {
                    self.i += 1;
                }
                let t = String::from_utf8_lossy(&self.s[ini..self.i])
                    .trim()
                    .to_string();
                t.parse().map(Valor::Num).unwrap_or(Valor::Nulo)
            }
        }
    }
}

/// Lê todas as entidades da seção DATA.
pub fn ler(conteudo: &str) -> HashMap<u64, Entidade> {
    let mut m = HashMap::new();
    let dados = conteudo
        .find("DATA;")
        .map_or(conteudo, |i| &conteudo[i + 5..]);
    // as entidades terminam em ";" fora de texto: separa respeitando os apóstrofos
    let mut atual = String::new();
    let mut em_texto = false;
    for c in dados.chars() {
        if c == '\'' {
            em_texto = !em_texto;
        }
        if c == ';' && !em_texto {
            if let Some((id, e)) = entidade(atual.trim()) {
                m.insert(id, e);
            }
            atual.clear();
        } else {
            atual.push(c);
        }
    }
    m
}

/// `#id=TIPO(args)` → (id, entidade).
fn entidade(t: &str) -> Option<(u64, Entidade)> {
    let t = t.strip_prefix('#')?;
    let (id, resto) = t.split_once('=')?;
    let resto = resto.trim();
    let p = resto.find('(')?;
    let tipo = resto[..p].trim().to_uppercase();
    let mut l = Leitor {
        s: resto.as_bytes(),
        i: p,
    };
    Some((
        id.trim().parse().ok()?,
        Entidade {
            tipo,
            args: l.lista(),
        },
    ))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_os_tipos_de_valor() {
        let m = ler("DATA;\n#1=IFCSPACE('2x',#5,'Sala d''água','A\\X2\\00E7\\X0\\o',$,(1.5,-2.E-1),.T.,IFCLABEL('x'),*);\nENDSEC;");
        let e = &m[&1];
        assert_eq!(e.tipo, "IFCSPACE");
        assert_eq!(e.args[1], Valor::Ref(5));
        assert_eq!(e.args[2].t(), Some("Sala d'água"));
        assert_eq!(e.args[3].t(), Some("Aço"));
        assert_eq!(e.args[4], Valor::Nulo);
        assert_eq!(e.args[5].lista()[1].n(), Some(-0.2));
        assert_eq!(e.args[6], Valor::Enum("T".into()));
        assert_eq!(e.args[7].t(), Some("x"));
    }

    #[test]
    fn ponto_e_virgula_dentro_de_texto() {
        let m = ler("DATA;#2=IFCLABEL('a;b');#3=IFCLABEL('c');");
        assert_eq!(m[&2].args[0].t(), Some("a;b"));
        assert!(m.contains_key(&3));
    }
}
