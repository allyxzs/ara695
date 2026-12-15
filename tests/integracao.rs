use ara695::grafico::grafico_svg;
use ara695::json::analisar;
use ara695::nucleo::*;
use ara695::web::PAGINA;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command};
use std::time::Duration;

#[test]
fn dia_da_semana_conhecido() {
    assert_eq!(dia_da_semana("2026-12-15"), Some(2)); // terça
    assert_eq!(dia_da_semana("1970-01-01"), Some(4)); // quinta
    assert_eq!(dia_da_semana("2026-12-20"), Some(7)); // domingo
    assert_eq!(dia_da_semana("lixo"), None);
}

#[test]
fn agenda_da_terca_demo() {
    let (lembretes, registros) = dados_demo();
    let agenda = agenda_do_dia(&lembretes, &registros, REF_DATA);
    // vitamina 08:00 + pressão 08:00/20:00 + água x4 + alongar x2 + caminhada = 10
    assert_eq!(agenda.len(), 10);
    assert_eq!(agenda[0].0, "08:00");
    assert!(agenda.iter().any(|(_, l, _)| l.nome == "Caminhada leve"));
}

#[test]
fn proximos_depois_das_0930() {
    let (lembretes, registros) = dados_demo();
    let prox = proximos(&lembretes, &registros, REF_DATA, REF_HORA);
    assert_eq!(prox[0].1.nome, "Levantar e alongar");
    assert_eq!(prox[0].0, "10:30");
    assert!(prox.iter().all(|(h, _, _)| h.as_str() >= REF_HORA));
}

#[test]
fn adesao_por_tipo_demo() {
    let (lembretes, registros) = dados_demo();
    let adesao = adesao_por_tipo(&lembretes, &registros);
    assert_eq!(adesao["remedio"], (4, 5));
    assert_eq!(percentual(4, 5), 80);
    assert_eq!(adesao["agua"], (2, 3));
    assert_eq!(adesao["movimento"], (1, 1));
}

#[test]
fn tipo_desconhecido_e_recusado() {
    let erro = ler_dados(r#"{"lembretes":[{"nome":"X","tipo":"magia"}]}"#);
    assert!(erro.is_err());
}

#[test]
fn demo_tem_aviso_de_saude() {
    let texto = demo_texto();
    assert!(texto.contains("não prescreve"));
    assert!(texto.contains("não substitui"));
    assert_eq!(demo_texto(), demo_texto());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("80% (4/5)"));
}

#[test]
fn json_ida_e_volta() {
    let v = analisar(r#"{"a":[1,true,"água"],"b":{"c":null}}"#).unwrap();
    assert_eq!(v.get("a").unwrap().lista()[2].texto(), "água");
    assert_eq!(analisar(&v.serializar()).unwrap(), v);
}

#[test]
fn pagina_e_piluleiro_com_aviso() {
    assert!(PAGINA.contains("piluleiro"));
    assert!(PAGINA.contains("não prescreve"));
    assert!(PAGINA.contains("SEG"));
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn requisicao(pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", ara695::PORTA)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let bin = env!("CARGO_BIN_EXE_ara695");
    let _servidor = Servidor(
        Command::new(bin)
            .arg("serve")
            .spawn()
            .expect("sobe o servidor"),
    );
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", ara695::PORTA)).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let health = requisicao("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara695\""), "{health}");
    assert!(health.contains("\"porta\":6950"));
    let demo = requisicao("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("Vitamina D"));
    let pagina = requisicao("GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("piluleiro"));
    let corpo = r#"{"dados":{"lembretes":[{"nome":"Água","tipo":"agua","detalhe":"1 copo","horarios":["10:00"],"dias":[2]}],"registros":[]}}"#;
    let post = requisicao(&format!(
        "POST /api/hoje HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    ));
    assert!(post.contains("Água"), "{post}");
    assert!(post.contains("não prescreve"));
}
