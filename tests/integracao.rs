use ara234::json::{analisar_json, serializar, Valor};
use ara234::{nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn demo() -> Valor {
    nucleo::demo()
}

#[test]
fn demo_ocupa_dez_de_doze_celulas() {
    let r = demo();
    assert_eq!(r.get("ocupacao_pct").unwrap().numero(), Some(83.0));
    assert_eq!(r.get("celulas_livres").unwrap().numero(), Some(2.0));
    assert_eq!(r.get("total_celulas").unwrap().numero(), Some(12.0));
}

#[test]
fn fila_e_alocada_nas_primeiras_celulas_livres() {
    let r = demo();
    let alocadas = r.get("alocadas_da_fila").unwrap().lista().unwrap();
    assert_eq!(alocadas.len(), 2);
    // Livres em ordem: L1C4, L2C3, L3C1, L3C4.
    assert_eq!(alocadas[0].get("expositor").unwrap().texto(), Some("Iris"));
    assert_eq!(alocadas[0].get("linha").unwrap().numero(), Some(1.0));
    assert_eq!(alocadas[0].get("coluna").unwrap().numero(), Some(4.0));
    assert_eq!(alocadas[1].get("expositor").unwrap().texto(), Some("João"));
    assert_eq!(alocadas[1].get("linha").unwrap().numero(), Some(2.0));
    assert_eq!(alocadas[1].get("coluna").unwrap().numero(), Some(3.0));
}

#[test]
fn escala_por_turno() {
    let r = demo();
    let escala = r.get("escala").unwrap();
    assert_eq!(escala.get("manha").unwrap().lista().unwrap().len(), 5);
    assert_eq!(escala.get("tarde").unwrap().lista().unwrap().len(), 7);
    assert_eq!(escala.get("noite").unwrap().lista().unwrap().len(), 4);
}

#[test]
fn demo_sem_conflitos() {
    let r = demo();
    assert!(r.get("conflitos").unwrap().lista().unwrap().is_empty());
}

#[test]
fn conflito_de_celula_e_detectado() {
    let dados = analisar_json(r#"{"grade":{"linhas":1,"colunas":2},"barracas":[
        {"expositor":"Ana","produto":"Doces","linha":1,"coluna":1,"turnos":["manha"]},
        {"expositor":"Beto","produto":"Livros","linha":1,"coluna":1,"turnos":["tarde"]}]}"#)
        .unwrap();
    let r = nucleo::organizar(&dados).unwrap();
    let conflitos = r.get("conflitos").unwrap().lista().unwrap();
    assert_eq!(conflitos.len(), 1);
    assert!(conflitos[0].texto().unwrap().contains("L1C1"));
}

#[test]
fn conflito_de_expositor_no_mesmo_turno() {
    let dados = analisar_json(r#"{"grade":{"linhas":1,"colunas":3},"barracas":[
        {"expositor":"Ana","produto":"Doces","linha":1,"coluna":1,"turnos":["manhã"]},
        {"expositor":"Ana","produto":"Bolos","linha":1,"coluna":2,"turnos":["manha"]}]}"#)
        .unwrap();
    let r = nucleo::organizar(&dados).unwrap();
    assert_eq!(r.get("conflitos").unwrap().lista().unwrap().len(), 1);
}

#[test]
fn grade_cheia_deixa_fila_sem_vaga() {
    let dados = analisar_json(r#"{"grade":{"linhas":1,"colunas":1},"barracas":[
        {"expositor":"Ana","produto":"Doces","linha":1,"coluna":1,"turnos":["manha"]}],
        "fila_espera":[{"expositor":"Beto","produto":"Livros","turnos":["tarde"]}]}"#)
        .unwrap();
    let r = nucleo::organizar(&dados).unwrap();
    assert_eq!(r.get("sem_vaga").unwrap().lista().unwrap().len(), 1);
    assert_eq!(r.get("ocupacao_pct").unwrap().numero(), Some(100.0));
}

#[test]
fn posicao_fora_da_grade_e_erro() {
    let dados = analisar_json(r#"{"grade":{"linhas":2,"colunas":2},"barracas":[
        {"expositor":"Ana","produto":"Doces","linha":3,"coluna":1,"turnos":["manha"]}]}"#)
        .unwrap();
    assert!(nucleo::organizar(&dados).is_err());
}

#[test]
fn turno_invalido_e_erro() {
    let dados = analisar_json(r#"{"grade":{"linhas":1,"colunas":1},"barracas":[
        {"expositor":"Ana","produto":"Doces","linha":1,"coluna":1,"turnos":["madrugada"]}]}"#)
        .unwrap();
    assert!(nucleo::organizar(&dados).is_err());
}

#[test]
fn segredo_mascarado_nunca_inteiro() {
    let texto = serializar(&demo());
    assert!(!texto.contains("tok-demo-234-nao-compartilhar"));
    assert!(texto.contains("to•••ar"));
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(serializar(&demo()), serializar(&demo()));
    assert_eq!(nucleo::grafico_svg(), nucleo::grafico_svg());
    assert!(nucleo::grafico_svg().contains("Expositores por turno"));
}

#[test]
fn json_ida_e_volta_com_acentos() {
    let v = analisar_json(r#"{"nome":"João","n":2.5,"lista":[true,null]}"#).unwrap();
    let volta = analisar_json(&serializar(&v)).unwrap();
    assert_eq!(v, volta);
}

fn requisitar(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || web::servir_em(listener));

    let health = requisitar(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"));
    assert!(health.contains(r#"{"ok":true,"agente":"ara234","porta":2340}"#));

    let demo_resp = requisitar(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_resp.contains("Feira da Praça"));

    let pagina = requisitar(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Mapa de barracas"));

    let corpo = r#"{"grade":{"linhas":1,"colunas":2},"barracas":[
        {"expositor":"Ana","produto":"Doces","linha":1,"coluna":1,"turnos":["manha"]}]}"#;
    let pedido = format!(
        "POST /api/organizar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(), corpo);
    let post = requisitar(porta, &pedido);
    assert!(post.contains("200 OK"));
    assert!(post.contains("\"ocupacao_pct\":50"));
}
