//! CLI e servidor local do ARA 695 (só std, só 127.0.0.1:6950).

use ara695::grafico::grafico_svg;
use ara695::json::{analisar, objeto, Json};
use ara695::nucleo::{demo_json, demo_texto, ler_dados, relatorio, REF_DATA, REF_HORA};
use ara695::web::PAGINA;
use ara695::PORTA;
use std::io::{Read, Write};
use std::net::TcpListener;

const AJUDA: &str = "ARA 695 · Automações de Saúde\nuso:\n  \
ara695 demo                            demo determinística offline\n  \
ara695 hoje exemplo/lembretes.json     agenda e adesão do arquivo\n  \
ara695 grafico [arquivo.svg]           gráfico determinístico\n  \
ara695 serve                           piluleiro em 127.0.0.1:6950\n  \
ara695 --version\n\nAviso: não prescreve nem substitui profissional de saúde.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("");
    let codigo = match comando {
        "" | "-h" | "--help" | "ajuda" => {
            println!("{AJUDA}");
            0
        }
        "--version" => {
            println!("ara695 {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "demo" => {
            println!("{}", demo_texto());
            0
        }
        "hoje" => match args.get(1) {
            Some(caminho) => match std::fs::read_to_string(caminho)
                .map_err(|e| e.to_string())
                .and_then(|t| ler_dados(&t))
            {
                Ok((lembretes, registros)) => {
                    println!("{}", relatorio(&lembretes, &registros, REF_DATA, REF_HORA));
                    0
                }
                Err(e) => {
                    eprintln!("erro ao ler {caminho}: {e}");
                    2
                }
            },
            None => {
                eprintln!("uso: ara695 hoje <arquivo.json>");
                2
            }
        },
        "grafico" => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico escrito em {destino}");
                    0
                }
                Err(e) => {
                    eprintln!("erro ao escrever {destino}: {e}");
                    2
                }
            }
        }
        "serve" => servir(),
        outro => {
            eprintln!("comando desconhecido: {outro}\n{AJUDA}");
            2
        }
    };
    std::process::exit(codigo);
}

fn responder(fluxo: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {codigo} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn servir() -> i32 {
    let ouvinte = match TcpListener::bind(("127.0.0.1", PORTA)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("não consegui abrir 127.0.0.1:{PORTA}: {e}");
            return 2;
        }
    };
    println!("ARA 695 em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(mut fluxo) = fluxo {
            atender(&mut fluxo);
        }
    }
    0
}

fn atender(fluxo: &mut std::net::TcpStream) {
    let mut bruto = Vec::new();
    let mut pedaco = [0u8; 4096];
    // lê cabeçalho e, se houver Content-Length, o corpo inteiro
    let mut corpo_esperado = 0usize;
    loop {
        match fluxo.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                bruto.extend_from_slice(&pedaco[..n]);
                let texto = String::from_utf8_lossy(&bruto);
                if let Some(fim) = texto.find("\r\n\r\n") {
                    if corpo_esperado == 0 {
                        for linha in texto[..fim].lines() {
                            if let Some(v) = linha
                                .to_ascii_lowercase()
                                .strip_prefix("content-length:")
                            {
                                corpo_esperado = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                    if bruto.len() >= fim + 4 + corpo_esperado {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    let texto = String::from_utf8_lossy(&bruto).into_owned();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/api/health") => responder(
            fluxo,
            200,
            "application/json; charset=utf-8",
            &objeto(vec![
                ("ok", Json::Bool(true)),
                ("agente", Json::Texto("ara695".into())),
                ("porta", Json::Num(PORTA as f64)),
            ])
            .serializar(),
        ),
        ("GET", "/api/demo") => responder(
            fluxo,
            200,
            "application/json; charset=utf-8",
            &demo_json().serializar(),
        ),
        ("POST", "/api/hoje") => {
            // corpo: {"dados": {...lembretes/registros...}} ou os dados direto
            let resultado = analisar(corpo).and_then(|v| {
                let dados = v.get("dados").cloned().unwrap_or(v);
                ler_dados(&dados.serializar())
            });
            match resultado {
                Ok((lembretes, registros)) => responder(
                    fluxo,
                    200,
                    "application/json; charset=utf-8",
                    &objeto(vec![(
                        "texto",
                        Json::Texto(relatorio(&lembretes, &registros, REF_DATA, REF_HORA)),
                    )])
                    .serializar(),
                ),
                Err(e) => responder(
                    fluxo,
                    400,
                    "application/json; charset=utf-8",
                    &objeto(vec![("erro", Json::Texto(e))]).serializar(),
                ),
            }
        }
        ("GET", "/") | ("GET", "/index.html") => {
            responder(fluxo, 200, "text/html; charset=utf-8", PAGINA)
        }
        _ => responder(
            fluxo,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"não encontrado\"}",
        ),
    }
}
