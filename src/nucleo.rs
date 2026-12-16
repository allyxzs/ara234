//! Núcleo do ARA 234 Feiras & Bazares.
//!
//! Organiza uma venda coletiva a partir de um JSON local: mapa de
//! barracas em grade, conflitos de célula/turno, escala por turno e
//! alocação determinística da fila de espera nas células livres.
//! Nada sai da máquina; segredos da entrada são mascarados na saída.

use crate::json::Valor;
use std::collections::{BTreeMap, BTreeSet};

pub const DATA_REFERENCIA: &str = "2026-12-16";
pub const TURNOS: [&str; 3] = ["manha", "tarde", "noite"];

pub fn mascarar(valor: &str) -> String {
    let chars: Vec<char> = valor.chars().collect();
    if chars.len() <= 4 {
        return "••••".to_string();
    }
    format!("{}•••{}", chars[..2].iter().collect::<String>(),
            chars[chars.len() - 2..].iter().collect::<String>())
}

fn sem_acento(s: &str) -> String {
    s.trim().to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o',
        'ú' => 'u',
        'ç' => 'c',
        c => c,
    }).collect()
}

fn texto_obrigatorio(v: &Valor, campo: &str, contexto: &str) -> Result<String, String> {
    match v.get(campo).and_then(|x| x.texto()) {
        Some(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        _ => Err(format!("{} sem '{}'", contexto, campo)),
    }
}

fn turnos_de(v: &Valor, contexto: &str) -> Result<Vec<String>, String> {
    let lista = v.get("turnos").and_then(|x| x.lista())
        .ok_or_else(|| format!("{} sem lista 'turnos'", contexto))?;
    if lista.is_empty() {
        return Err(format!("{} precisa de ao menos um turno", contexto));
    }
    let mut turnos = Vec::new();
    for t in lista {
        let bruto = t.texto().ok_or("turno precisa ser texto")?;
        let turno = sem_acento(bruto);
        if !TURNOS.contains(&turno.as_str()) {
            return Err(format!("turno inválido '{}' (use manha, tarde ou noite)", bruto));
        }
        if !turnos.contains(&turno) {
            turnos.push(turno);
        }
    }
    turnos.sort_by_key(|t| TURNOS.iter().position(|x| x == t).unwrap_or(9));
    Ok(turnos)
}

#[derive(Clone)]
struct Barraca {
    expositor: String,
    produto: String,
    linha: usize,
    coluna: usize,
    turnos: Vec<String>,
}

fn barraca_json(b: &Barraca) -> Valor {
    let mut m = BTreeMap::new();
    m.insert("expositor".into(), Valor::Texto(b.expositor.clone()));
    m.insert("produto".into(), Valor::Texto(b.produto.clone()));
    m.insert("linha".into(), Valor::Numero(b.linha as f64));
    m.insert("coluna".into(), Valor::Numero(b.coluna as f64));
    m.insert("turnos".into(),
             Valor::Lista(b.turnos.iter().map(|t| Valor::Texto(t.clone())).collect()));
    Valor::Objeto(m)
}

pub fn organizar(dados: &Valor) -> Result<Valor, String> {
    let grade = dados.get("grade").ok_or("informe 'grade' com linhas e colunas")?;
    let linhas = grade.get("linhas").and_then(|v| v.numero())
        .ok_or("grade sem 'linhas'")? as i64;
    let colunas = grade.get("colunas").and_then(|v| v.numero())
        .ok_or("grade sem 'colunas'")? as i64;
    if linhas < 1 || colunas < 1 || linhas > 50 || colunas > 50 {
        return Err("grade precisa ter de 1 a 50 linhas e colunas".to_string());
    }
    let (linhas, colunas) = (linhas as usize, colunas as usize);

    let mut barracas: Vec<Barraca> = Vec::new();
    for (i, b) in dados.get("barracas").and_then(|v| v.lista())
        .ok_or("informe a lista 'barracas'")?.iter().enumerate()
    {
        let contexto = format!("barraca {}", i + 1);
        let linha = b.get("linha").and_then(|v| v.numero())
            .ok_or_else(|| format!("{} sem 'linha'", contexto))? as i64;
        let coluna = b.get("coluna").and_then(|v| v.numero())
            .ok_or_else(|| format!("{} sem 'coluna'", contexto))? as i64;
        if linha < 1 || linha as usize > linhas || coluna < 1 || coluna as usize > colunas {
            return Err(format!("{} fora da grade (linha {}, coluna {})",
                               contexto, linha, coluna));
        }
        barracas.push(Barraca {
            expositor: texto_obrigatorio(b, "expositor", &contexto)?,
            produto: texto_obrigatorio(b, "produto", &contexto)?,
            linha: linha as usize,
            coluna: coluna as usize,
            turnos: turnos_de(b, &contexto)?,
        });
    }

    // Conflitos: mesma célula, ou mesmo expositor em duas barracas no turno.
    let mut conflitos: Vec<String> = Vec::new();
    let mut celulas: BTreeMap<(usize, usize), Vec<String>> = BTreeMap::new();
    for b in &barracas {
        celulas.entry((b.linha, b.coluna)).or_default().push(b.expositor.clone());
    }
    for ((l, c), quem) in &celulas {
        if quem.len() > 1 {
            conflitos.push(format!("célula L{}C{} disputada por {}",
                                   l, c, quem.join(" e ")));
        }
    }
    let mut presenca: BTreeMap<(String, String), usize> = BTreeMap::new();
    for b in &barracas {
        for t in &b.turnos {
            *presenca.entry((sem_acento(&b.expositor), t.clone())).or_insert(0) += 1;
        }
    }
    for ((quem, turno), n) in &presenca {
        if *n > 1 {
            conflitos.push(format!("{} aparece em {} barracas no turno da {}",
                                   quem, n, turno));
        }
    }
    conflitos.sort();

    // Fila de espera: aloca nas células livres, linha a linha.
    let ocupadas: BTreeSet<(usize, usize)> =
        barracas.iter().map(|b| (b.linha, b.coluna)).collect();
    let mut livres: Vec<(usize, usize)> = Vec::new();
    for l in 1..=linhas {
        for c in 1..=colunas {
            if !ocupadas.contains(&(l, c)) {
                livres.push((l, c));
            }
        }
    }
    let mut alocadas: Vec<Barraca> = Vec::new();
    let mut sem_vaga: Vec<String> = Vec::new();
    if let Some(fila) = dados.get("fila_espera").and_then(|v| v.lista()) {
        for (i, f) in fila.iter().enumerate() {
            let contexto = format!("fila de espera {}", i + 1);
            let expositor = texto_obrigatorio(f, "expositor", &contexto)?;
            let produto = texto_obrigatorio(f, "produto", &contexto)?;
            let turnos = turnos_de(f, &contexto)?;
            if alocadas.len() < livres.len() {
                let (linha, coluna) = livres[alocadas.len()];
                alocadas.push(Barraca { expositor, produto, linha, coluna, turnos });
            } else {
                sem_vaga.push(expositor);
            }
        }
    }
    let livres_restantes = livres.len() - alocadas.len();
    let total_celulas = linhas * colunas;
    let ocupacao = ((barracas.len() + alocadas.len()) as f64 / total_celulas as f64
        * 100.0).round();

    // Escala por turno (barracas confirmadas + alocadas da fila).
    let todas: Vec<&Barraca> = barracas.iter().chain(alocadas.iter()).collect();
    let mut escala = BTreeMap::new();
    for turno in TURNOS {
        let mut quem: Vec<String> = todas.iter()
            .filter(|b| b.turnos.iter().any(|t| t == turno))
            .map(|b| format!("{} (L{}C{})", b.expositor, b.linha, b.coluna))
            .collect();
        quem.sort();
        escala.insert(turno.to_string(),
                      Valor::Lista(quem.into_iter().map(Valor::Texto).collect()));
    }

    let mut segredos = Vec::new();
    if let Some(obj) = dados.objeto() {
        for (campo, valor) in obj {
            let chave = sem_acento(campo);
            if ["token", "senha", "chave", "segredo"].iter().any(|s| chave.contains(s)) {
                if let Some(v) = valor.texto() {
                    let mut m = BTreeMap::new();
                    m.insert("campo".into(), Valor::Texto(campo.clone()));
                    m.insert("valor_mascarado".into(), Valor::Texto(mascarar(v)));
                    segredos.push(Valor::Objeto(m));
                }
            }
        }
    }

    let mut r = BTreeMap::new();
    r.insert("feira".into(), Valor::Texto(
        dados.get("feira").and_then(|v| v.texto()).unwrap_or("Feira").trim().to_string()));
    r.insert("data_referencia".into(), Valor::Texto(DATA_REFERENCIA.into()));
    r.insert("linhas".into(), Valor::Numero(linhas as f64));
    r.insert("colunas".into(), Valor::Numero(colunas as f64));
    r.insert("total_celulas".into(), Valor::Numero(total_celulas as f64));
    r.insert("barracas".into(),
             Valor::Lista(barracas.iter().map(barraca_json).collect()));
    r.insert("alocadas_da_fila".into(),
             Valor::Lista(alocadas.iter().map(barraca_json).collect()));
    r.insert("sem_vaga".into(),
             Valor::Lista(sem_vaga.into_iter().map(Valor::Texto).collect()));
    r.insert("celulas_livres".into(), Valor::Numero(livres_restantes as f64));
    r.insert("ocupacao_pct".into(), Valor::Numero(ocupacao));
    r.insert("conflitos".into(),
             Valor::Lista(conflitos.into_iter().map(Valor::Texto).collect()));
    r.insert("escala".into(), Valor::Objeto(escala));
    r.insert("segredos_mascarados".into(), Valor::Lista(segredos));
    Ok(Valor::Objeto(r))
}

pub fn dados_demo() -> Valor {
    crate::json::analisar_json(DEMO_JSON).expect("demo válida")
}

const DEMO_JSON: &str = r#"{
  "feira": "Feira da Praça (demo fictícia)",
  "grade": {"linhas": 3, "colunas": 4},
  "token_organizador": "tok-demo-234-nao-compartilhar",
  "barracas": [
    {"expositor": "Ana", "produto": "Doces caseiros", "linha": 1, "coluna": 1, "turnos": ["manha", "tarde"]},
    {"expositor": "Beto", "produto": "Livros usados", "linha": 1, "coluna": 2, "turnos": ["manha"]},
    {"expositor": "Cida", "produto": "Plantas e mudas", "linha": 1, "coluna": 3, "turnos": ["manha", "tarde", "noite"]},
    {"expositor": "Davi", "produto": "Roupas de brechó", "linha": 2, "coluna": 1, "turnos": ["tarde"]},
    {"expositor": "Elisa", "produto": "Artesanato em madeira", "linha": 2, "coluna": 2, "turnos": ["tarde", "noite"]},
    {"expositor": "Fabio", "produto": "Queijos da roça", "linha": 2, "coluna": 4, "turnos": ["manha"]},
    {"expositor": "Gabi", "produto": "Bijuterias", "linha": 3, "coluna": 2, "turnos": ["noite"]},
    {"expositor": "Heitor", "produto": "Discos de vinil", "linha": 3, "coluna": 3, "turnos": ["tarde", "noite"]}
  ],
  "fila_espera": [
    {"expositor": "Iris", "produto": "Velas aromáticas", "turnos": ["tarde"]},
    {"expositor": "João", "produto": "Mel e própolis", "turnos": ["manha", "tarde"]}
  ]
}"#;

pub fn demo() -> Valor {
    let mut r = organizar(&dados_demo()).expect("demo organiza");
    if let Valor::Objeto(m) = &mut r {
        m.insert("rotulo".into(), Valor::Texto(
            "simulação local determinística (dados fictícios, offline)".into()));
    }
    r
}

fn lista_textos(v: Option<&Valor>) -> Vec<String> {
    v.and_then(|x| x.lista()).map(|l| {
        l.iter().filter_map(|i| i.texto().map(|s| s.to_string())).collect()
    }).unwrap_or_default()
}

pub fn formatar_texto(r: &Valor) -> String {
    let feira = r.get("feira").and_then(|v| v.texto()).unwrap_or("Feira");
    let num = |c: &str| r.get(c).and_then(|v| v.numero()).unwrap_or(0.0) as i64;
    let mut s = format!(
        "ARA 234 Feiras & Bazares — {}\nReferência: {} · grade {}×{} · ocupação {}% · células livres {}\n\nMapa de barracas:\n",
        feira, DATA_REFERENCIA, num("linhas"), num("colunas"),
        num("ocupacao_pct"), num("celulas_livres"));
    let mut mapa: BTreeMap<(i64, i64), String> = BTreeMap::new();
    for chave in ["barracas", "alocadas_da_fila"] {
        if let Some(lista) = r.get(chave).and_then(|v| v.lista()) {
            for b in lista {
                let l = b.get("linha").and_then(|v| v.numero()).unwrap_or(0.0) as i64;
                let c = b.get("coluna").and_then(|v| v.numero()).unwrap_or(0.0) as i64;
                let quem = b.get("expositor").and_then(|v| v.texto()).unwrap_or("?");
                let marca = if chave == "alocadas_da_fila" { "*" } else { "" };
                mapa.insert((l, c), format!("{}{}", quem, marca));
            }
        }
    }
    for l in 1..=num("linhas") {
        let celulas: Vec<String> = (1..=num("colunas"))
            .map(|c| format!("{:<10}", mapa.get(&(l, c)).cloned().unwrap_or_else(|| "·".into())))
            .collect();
        s.push_str(&format!("  {}\n", celulas.join(" ")));
    }
    s.push_str("  (* = veio da fila de espera)\n\nEscala por turno:\n");
    for turno in TURNOS {
        let quem = lista_textos(r.get("escala").and_then(|e| e.get(turno)));
        s.push_str(&format!("  {:<6} {} expositor(es): {}\n",
                            turno, quem.len(), quem.join(", ")));
    }
    let conflitos = lista_textos(r.get("conflitos"));
    if conflitos.is_empty() {
        s.push_str("\nSem conflitos de célula ou de turno.\n");
    } else {
        s.push_str("\nConflitos para resolver:\n");
        for c in &conflitos {
            s.push_str(&format!("  ⚠ {}\n", c));
        }
    }
    let sem_vaga = lista_textos(r.get("sem_vaga"));
    if !sem_vaga.is_empty() {
        s.push_str(&format!("Sem vaga (grade cheia): {}\n", sem_vaga.join(", ")));
    }
    s.trim_end().to_string()
}

pub fn grafico_svg() -> String {
    let r = demo();
    let contagens: Vec<(String, usize)> = TURNOS.iter().map(|t| {
        (*t, lista_textos(r.get("escala").and_then(|e| e.get(t))).len())
    }).map(|(t, n)| (t.to_string(), n)).collect();
    let maior = contagens.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
    let cores = ["#c084fc", "#f472b6", "#818cf8"];
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"880\" height=\"330\" viewBox=\"0 0 880 330\">\n\
         <rect width=\"100%\" height=\"100%\" fill=\"#1b0f24\"/>\n\
         <text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#f5e9ff\">Expositores por turno — Feira da Praça (demo)</text>\n");
    for (i, (turno, n)) in contagens.iter().enumerate() {
        let y = 92 + i * 72;
        let w = *n as f64 / maior as f64 * 560.0;
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"19\" fill=\"#e9d5ff\">{}</text>\n\
             <rect x=\"150\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"10\" fill=\"{}\"/>\n\
             <text x=\"{:.1}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"19\" fill=\"{}\">{}</text>\n",
            y + 24, turno, y, w, cores[i], 162.0 + w, y + 24, cores[i], n));
    }
    s.push_str("</svg>\n");
    s
}
