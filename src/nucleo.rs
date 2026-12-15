//! Núcleo do ARA 695: lembretes configuráveis (remédio/água/movimento),
//! registro de adesão e estatísticas. Só lembra o que o usuário configurou
//! — não prescreve nem substitui profissional de saúde.

use crate::json::{analisar, objeto, Json};
use crate::AVISO;
use std::collections::BTreeMap;

/// Referência fixa da demo: terça-feira, 2026-12-15, às 09:30.
pub const REF_DATA: &str = "2026-12-15";
pub const REF_HORA: &str = "09:30";

#[derive(Debug, Clone, PartialEq)]
pub struct Lembrete {
    pub nome: String,
    pub tipo: String, // remedio | agua | movimento
    pub detalhe: String,
    pub horarios: Vec<String>,
    pub dias: Vec<u32>, // 1=segunda .. 7=domingo
}

#[derive(Debug, Clone, PartialEq)]
pub struct Registro {
    pub data: String,
    pub lembrete: String,
    pub horario: String,
    pub feito: bool,
}

/// Dia da semana (1=segunda..7=domingo) de uma data ISO, sem crates.
/// Algoritmo de dias desde a época civil (Howard Hinnant).
pub fn dia_da_semana(data: &str) -> Option<u32> {
    let partes: Vec<i64> = data.split('-').filter_map(|p| p.parse().ok()).collect();
    if partes.len() != 3 {
        return None;
    }
    let (mut ano, mes, dia) = (partes[0], partes[1], partes[2]);
    if mes <= 2 {
        ano -= 1;
    }
    let era = if ano >= 0 { ano } else { ano - 399 } / 400;
    let ano_era = ano - era * 400;
    let mp = (mes + 9) % 12;
    let dia_ano = (153 * mp + 2) / 5 + dia - 1;
    let dia_era = ano_era * 365 + ano_era / 4 - ano_era / 100 + dia_ano;
    let dias = era * 146097 + dia_era - 719468; // dias desde 1970-01-01 (quinta)
    // 1970-01-01 foi quinta (4 na escala seg=1): desloca e normaliza
    Some((((dias % 7) + 7 + 3) % 7) as u32 + 1)
}

pub fn nome_dia(dia: u32) -> &'static str {
    ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"]
        [(dia.clamp(1, 7) - 1) as usize]
}

pub fn ler_dados(texto: &str) -> Result<(Vec<Lembrete>, Vec<Registro>), String> {
    let raiz = analisar(texto)?;
    let mut lembretes = Vec::new();
    for item in raiz.get("lembretes").map(|v| v.lista()).unwrap_or(&[]) {
        let tipo = item.get("tipo").map(|v| v.texto()).unwrap_or("remedio");
        if !matches!(tipo, "remedio" | "agua" | "movimento") {
            return Err(format!("tipo de lembrete desconhecido: {tipo}"));
        }
        lembretes.push(Lembrete {
            nome: item.get("nome").map(|v| v.texto().into()).unwrap_or_default(),
            tipo: tipo.into(),
            detalhe: item.get("detalhe").map(|v| v.texto().into()).unwrap_or_default(),
            horarios: item
                .get("horarios")
                .map(|v| v.lista().iter().map(|h| h.texto().into()).collect())
                .unwrap_or_default(),
            dias: item
                .get("dias")
                .map(|v| v.lista().iter().map(|d| d.numero() as u32).collect())
                .unwrap_or_else(|| vec![1, 2, 3, 4, 5, 6, 7]),
        });
    }
    let registros = raiz
        .get("registros")
        .map(|v| {
            v.lista()
                .iter()
                .map(|r| Registro {
                    data: r.get("data").map(|x| x.texto().into()).unwrap_or_default(),
                    lembrete: r.get("lembrete").map(|x| x.texto().into()).unwrap_or_default(),
                    horario: r.get("horario").map(|x| x.texto().into()).unwrap_or_default(),
                    feito: r.get("feito").map(|x| x.booleano()).unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok((lembretes, registros))
}

/// Lembretes de um dia, em ordem de horário, com o estado de adesão.
pub fn agenda_do_dia(
    lembretes: &[Lembrete],
    registros: &[Registro],
    data: &str,
) -> Vec<(String, Lembrete, Option<bool>)> {
    let dia = dia_da_semana(data).unwrap_or(1);
    let mut itens = Vec::new();
    for l in lembretes.iter().filter(|l| l.dias.contains(&dia)) {
        for h in &l.horarios {
            let feito = registros
                .iter()
                .find(|r| r.data == data && r.lembrete == l.nome && &r.horario == h)
                .map(|r| r.feito);
            itens.push((h.clone(), l.clone(), feito));
        }
    }
    itens.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.nome.cmp(&b.1.nome)));
    itens
}

/// Próximos lembretes ainda hoje (horário >= hora de referência).
pub fn proximos(
    lembretes: &[Lembrete],
    registros: &[Registro],
    data: &str,
    hora: &str,
) -> Vec<(String, Lembrete, Option<bool>)> {
    agenda_do_dia(lembretes, registros, data)
        .into_iter()
        .filter(|(h, _, feito)| h.as_str() >= hora && *feito != Some(true))
        .collect()
}

/// Taxa de adesão (%) por tipo, a partir dos registros.
pub fn adesao_por_tipo(
    lembretes: &[Lembrete],
    registros: &[Registro],
) -> BTreeMap<String, (usize, usize)> {
    let tipo_de: BTreeMap<&str, &str> =
        lembretes.iter().map(|l| (l.nome.as_str(), l.tipo.as_str())).collect();
    let mut mapa: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in registros {
        if let Some(tipo) = tipo_de.get(r.lembrete.as_str()) {
            let e = mapa.entry(tipo.to_string()).or_insert((0, 0));
            e.1 += 1;
            if r.feito {
                e.0 += 1;
            }
        }
    }
    mapa
}

pub fn percentual(feitos: usize, total: usize) -> u32 {
    if total == 0 {
        0
    } else {
        ((100 * feitos) as f64 / total as f64).round() as u32
    }
}

pub fn dados_demo() -> (Vec<Lembrete>, Vec<Registro>) {
    ler_dados(DEMO_JSON).expect("demo válida")
}

pub const DEMO_JSON: &str = r#"{
  "lembretes": [
    {"nome": "Vitamina D", "tipo": "remedio", "detalhe": "1 cápsula (como você configurou)",
     "horarios": ["08:00"], "dias": [1,2,3,4,5,6,7]},
    {"nome": "Remédio da pressão", "tipo": "remedio", "detalhe": "conforme sua receita",
     "horarios": ["08:00", "20:00"], "dias": [1,2,3,4,5,6,7]},
    {"nome": "Copo de água", "tipo": "agua", "detalhe": "250 ml",
     "horarios": ["09:00", "11:00", "15:00", "17:00"], "dias": [1,2,3,4,5]},
    {"nome": "Levantar e alongar", "tipo": "movimento", "detalhe": "5 minutos",
     "horarios": ["10:30", "16:30"], "dias": [1,2,3,4,5]},
    {"nome": "Caminhada leve", "tipo": "movimento", "detalhe": "20 minutos no seu ritmo",
     "horarios": ["18:00"], "dias": [2,4,6]}
  ],
  "registros": [
    {"data": "2026-12-15", "lembrete": "Vitamina D", "horario": "08:00", "feito": true},
    {"data": "2026-12-15", "lembrete": "Remédio da pressão", "horario": "08:00", "feito": true},
    {"data": "2026-12-15", "lembrete": "Copo de água", "horario": "09:00", "feito": false},
    {"data": "2026-12-14", "lembrete": "Vitamina D", "horario": "08:00", "feito": true},
    {"data": "2026-12-14", "lembrete": "Remédio da pressão", "horario": "08:00", "feito": true},
    {"data": "2026-12-14", "lembrete": "Remédio da pressão", "horario": "20:00", "feito": false},
    {"data": "2026-12-14", "lembrete": "Copo de água", "horario": "09:00", "feito": true},
    {"data": "2026-12-14", "lembrete": "Copo de água", "horario": "11:00", "feito": true},
    {"data": "2026-12-14", "lembrete": "Levantar e alongar", "horario": "10:30", "feito": true}
  ]
}"#;

fn icone(tipo: &str) -> &'static str {
    match tipo {
        "agua" => "💧",
        "movimento" => "🚶",
        _ => "💊",
    }
}

pub fn relatorio(lembretes: &[Lembrete], registros: &[Registro], data: &str, hora: &str) -> String {
    let dia = dia_da_semana(data).unwrap_or(1);
    let mut linhas = vec![
        format!("ARA 695 · Automações de Saúde — {data} ({}) às {hora}", nome_dia(dia)),
        String::new(),
        "Agenda de hoje:".into(),
    ];
    for (h, l, feito) in agenda_do_dia(lembretes, registros, data) {
        let marca = match feito {
            Some(true) => "✓ feito",
            Some(false) => "✕ não registrado como feito",
            None => "· pendente",
        };
        linhas.push(format!(
            "  {h} {} {} — {} [{marca}]",
            icone(&l.tipo),
            l.nome,
            l.detalhe
        ));
    }
    linhas.push(String::new());
    linhas.push("Próximos lembretes de hoje:".into());
    let prox = proximos(lembretes, registros, data, hora);
    if prox.is_empty() {
        linhas.push("  nenhum — dia encerrado por aqui. 🌙".into());
    }
    for (h, l, _) in prox {
        linhas.push(format!("  {h} {} {}", icone(&l.tipo), l.nome));
    }
    linhas.push(String::new());
    linhas.push("Adesão registrada (todos os dias no arquivo):".into());
    for (tipo, (feitos, total)) in adesao_por_tipo(lembretes, registros) {
        linhas.push(format!(
            "  {} {tipo}: {feitos}/{total} ({}%)",
            icone(&tipo),
            percentual(feitos, total)
        ));
    }
    linhas.push(String::new());
    linhas.push(AVISO.into());
    linhas.join("\n")
}

pub fn demo_texto() -> String {
    let (lembretes, registros) = dados_demo();
    relatorio(&lembretes, &registros, REF_DATA, REF_HORA)
}

pub fn demo_json() -> Json {
    let (lembretes, registros) = dados_demo();
    let agenda: Vec<Json> = agenda_do_dia(&lembretes, &registros, REF_DATA)
        .into_iter()
        .map(|(h, l, feito)| {
            objeto(vec![
                ("horario", Json::Texto(h)),
                ("nome", Json::Texto(l.nome)),
                ("tipo", Json::Texto(l.tipo)),
                ("detalhe", Json::Texto(l.detalhe)),
                (
                    "feito",
                    feito.map(Json::Bool).unwrap_or(Json::Nulo),
                ),
            ])
        })
        .collect();
    let adesao: Vec<Json> = adesao_por_tipo(&lembretes, &registros)
        .into_iter()
        .map(|(tipo, (f, t))| {
            objeto(vec![
                ("tipo", Json::Texto(tipo)),
                ("feitos", Json::Num(f as f64)),
                ("total", Json::Num(t as f64)),
                ("percentual", Json::Num(percentual(f, t) as f64)),
            ])
        })
        .collect();
    objeto(vec![
        ("data", Json::Texto(REF_DATA.into())),
        ("hora", Json::Texto(REF_HORA.into())),
        ("agenda", Json::Lista(agenda)),
        ("adesao", Json::Lista(adesao)),
        ("aviso", Json::Texto(AVISO.into())),
        ("texto", Json::Texto(demo_texto())),
    ])
}
