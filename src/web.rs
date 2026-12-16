//! Servidor local do ARA 234 — só 127.0.0.1:2340, sem rede externa.

use crate::json::{analisar_json, serializar, Valor};
use crate::nucleo;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub const PORTA: u16 = 2340;

fn responder(stream: &mut TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        _ => "404 Not Found",
    };
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, tipo, corpo.len(), corpo);
    let _ = stream.write_all(resposta.as_bytes());
}

fn erro_json(msg: &str) -> String {
    let mut m = BTreeMap::new();
    m.insert("erro".to_string(), Valor::Texto(msg.to_string()));
    serializar(&Valor::Objeto(m))
}

fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut cabecalho_fim = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                if cabecalho_fim.is_none() {
                    let texto = String::from_utf8_lossy(&buffer);
                    if let Some(pos) = texto.find("\r\n\r\n") {
                        cabecalho_fim = Some(pos + 4);
                        for linha in texto[..pos].lines() {
                            let minuscula = linha.to_lowercase();
                            if let Some(v) = minuscula.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    if buffer.len() >= fim + tamanho_corpo {
                        break;
                    }
                }
                if buffer.len() > 1_048_576 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let primeira = texto.lines().next().unwrap_or("").to_string();
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("");
    let corpo = cabecalho_fim.map(|fim| texto[fim..].to_string()).unwrap_or_default();

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream, 200, "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara234\",\"porta\":2340}"),
        ("GET", "/api/demo") => responder(
            &mut stream, 200, "application/json; charset=utf-8",
            &serializar(&nucleo::demo())),
        ("POST", "/api/organizar") => {
            let resultado = analisar_json(&corpo).and_then(|dados| {
                let alvo = dados.get("dados").cloned().unwrap_or(dados);
                nucleo::organizar(&alvo)
            });
            match resultado {
                Ok(r) => responder(&mut stream, 200,
                                   "application/json; charset=utf-8", &serializar(&r)),
                Err(e) => responder(&mut stream, 400,
                                     "application/json; charset=utf-8", &erro_json(&e)),
            }
        }
        _ => responder(&mut stream, 404, "application/json; charset=utf-8",
                       &erro_json("rota não encontrada")),
    }
}

pub fn servir_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atender(s));
        }
    }
}

pub fn servir(porta: u16) {
    let listener = TcpListener::bind(("127.0.0.1", porta))
        .unwrap_or_else(|e| panic!("não consegui abrir 127.0.0.1:{}: {}", porta, e));
    println!("ARA 234 Feiras & Bazares em http://127.0.0.1:{} (Ctrl+C para parar)", porta);
    servir_em(listener);
}

pub const PAGINA: &str = r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 234 · Feiras &amp; Bazares</title>
<style>
:root{--fundo:#160a1e;--vidro:rgba(88,28,135,.32);--borda:rgba(192,132,252,.3);
--texto:#f7ecff;--suave:#cda9e8;--roxo:#c084fc;--rosa:#f472b6}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:var(--texto);
background:radial-gradient(900px 520px at 12% -10%,#4c1d95,transparent),
radial-gradient(800px 480px at 95% 0,#831843,transparent),var(--fundo)}
header{display:flex;justify-content:space-between;align-items:center;padding:22px 34px}
.marca{font-weight:800}.marca b{color:var(--rosa)}
nav{display:flex;gap:8px}nav span{padding:7px 16px;border:1px solid var(--borda);
border-radius:999px;color:var(--suave);font-size:14px}
nav span.ativo{background:linear-gradient(90deg,var(--roxo),var(--rosa));color:#2a0a2e;font-weight:800}
main{max-width:1180px;margin:0 auto;padding:8px 34px 48px}
.cartao{background:var(--vidro);border:1px solid var(--borda);border-radius:26px;
padding:26px;backdrop-filter:blur(10px);box-shadow:0 18px 50px rgba(0,0,0,.45)}
.topo{display:flex;gap:22px;align-items:stretch}.topo .cartao:first-child{flex:1}
.numero{font-size:84px;font-weight:800;line-height:1;
background:linear-gradient(90deg,var(--roxo),var(--rosa));
-webkit-background-clip:text;background-clip:text;color:transparent}
.rotulo{text-transform:uppercase;letter-spacing:.18em;font-size:12px;color:var(--suave)}
.mapa{display:grid;gap:12px;margin-top:16px}
.celula{min-height:104px;border-radius:18px;padding:14px;border:1px solid var(--borda);
background:rgba(255,255,255,.04)}
.celula b{font-size:18px}.celula .produto{color:var(--suave);font-size:14px;margin-top:4px}
.celula .turnos{margin-top:10px;display:flex;gap:6px;flex-wrap:wrap}
.pilula{font-size:12px;font-weight:700;padding:3px 10px;border-radius:999px;
background:rgba(244,114,182,.18);color:var(--rosa)}
.celula.fila{border-style:dashed;border-color:var(--rosa)}
.celula.livre{display:flex;align-items:center;justify-content:center;color:var(--suave);
border-style:dotted;font-size:26px}
.escala{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px;margin-top:16px}
.escala ul{margin:10px 0 0;padding-left:18px;color:var(--suave);line-height:1.7}
h2{margin:34px 0 6px;font-size:26px}.nota{color:var(--suave);font-size:14px}
textarea{width:100%;min-height:130px;background:rgba(0,0,0,.35);color:var(--texto);
border:1px solid var(--borda);border-radius:16px;padding:14px;font-family:monospace}
button{background:linear-gradient(90deg,var(--roxo),var(--rosa));color:#2a0a2e;border:0;
border-radius:999px;padding:12px 26px;font-weight:800;cursor:pointer;margin-top:12px}
@media(max-width:760px){.topo{flex-direction:column}.numero{font-size:60px}}
</style></head><body>
<header><div class="marca">ARA <b>234</b> · Feiras &amp; Bazares</div>
<nav><span class="ativo">Mapa de barracas</span><span>Escala</span><span>Fila de espera</span></nav></header>
<main>
<section class="topo">
<div class="cartao"><div class="rotulo" id="feira">Feira</div>
<div class="numero" id="ocupacao">–%</div>
<p class="nota" id="resumo">Carregando a simulação local…</p></div>
<div class="cartao"><div class="rotulo">Células livres</div>
<div class="numero" id="livres">–</div>
<p class="nota">Barracas com borda tracejada vieram da fila de espera.</p></div>
</section>
<h2>Mapa de barracas</h2>
<section class="cartao"><div class="mapa" id="mapa"></div></section>
<h2>Escala por turno</h2><section class="escala" id="escala"></section>
<h2>Organizar a sua feira</h2>
<section class="cartao"><p class="nota">Cole o JSON da feira (grade, barracas,
fila_espera). O cálculo acontece aqui, em 127.0.0.1.</p>
<textarea id="entrada" spellcheck="false"></textarea>
<button onclick="organizar()">Montar mapa e escala</button>
<pre id="saida" class="nota"></pre></section>
</main>
<script>
function render(r){
 document.getElementById('feira').textContent=r.feira;
 document.getElementById('ocupacao').textContent=r.ocupacao_pct+'%';
 document.getElementById('livres').textContent=r.celulas_livres;
 document.getElementById('resumo').textContent='grade '+r.linhas+'×'+r.colunas+' · '+
  r.barracas.length+' barracas · '+r.alocadas_da_fila.length+' da fila · referência '+r.data_referencia+
  (r.conflitos.length?' · ⚠ '+r.conflitos.join('; '):' · sem conflitos');
 const mapa={};
 r.barracas.forEach(b=>mapa[b.linha+'-'+b.coluna]={b:b,fila:false});
 r.alocadas_da_fila.forEach(b=>mapa[b.linha+'-'+b.coluna]={b:b,fila:true});
 let html='';
 for(let l=1;l<=r.linhas;l++)for(let c=1;c<=r.colunas;c++){
  const cel=mapa[l+'-'+c];
  html+=cel?'<div class="celula'+(cel.fila?' fila':'')+'"><b>'+cel.b.expositor+'</b>'+
   '<div class="produto">'+cel.b.produto+' · L'+l+'C'+c+'</div><div class="turnos">'+
   cel.b.turnos.map(t=>'<span class="pilula">'+t+'</span>').join('')+'</div></div>'
   :'<div class="celula livre">·</div>';
 }
 const el=document.getElementById('mapa');
 el.style.gridTemplateColumns='repeat('+r.colunas+',1fr)';
 el.innerHTML=html;
 document.getElementById('escala').innerHTML=['manha','tarde','noite'].map(t=>
  '<div class="cartao"><div class="rotulo">'+t+' · '+r.escala[t].length+' expositor(es)</div><ul>'+
  r.escala[t].map(q=>'<li>'+q+'</li>').join('')+'</ul></div>').join('');
}
fetch('/api/demo').then(r=>r.json()).then(render);
async function organizar(){
 const saida=document.getElementById('saida');
 try{
  const corpo=JSON.parse(document.getElementById('entrada').value);
  const resp=await fetch('/api/organizar',{method:'POST',
   headers:{'content-type':'application/json'},body:JSON.stringify(corpo)});
  const dados=await resp.json();
  if(!resp.ok) throw new Error(dados.erro||'erro');
  render(dados); saida.textContent='Mapa e escala atualizados acima.';
 }catch(e){ saida.textContent='Não deu: '+e.message; }
}
</script></body></html>
"#;
