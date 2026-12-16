//! CLI do ARA 234: demo, organizar, grafico, serve, --version.

use ara234::json::analisar_json;
use ara234::{nucleo, web};
use std::process::ExitCode;

const AJUDA: &str = "ARA 234 Feiras & Bazares — vendas coletivas e trocas (local)

Uso:
  ara234 demo                       simulação determinística offline
  ara234 organizar <arquivo.json>   mapa, conflitos, escala e fila do seu JSON
  ara234 grafico [caminho.svg]      expositores por turno (demo)
  ara234 serve [--porta 2340]       página local em 127.0.0.1
  ara234 --version
";

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let cmd = argv.first().map(|s| s.as_str()).unwrap_or("");
    let resto = &argv[1.min(argv.len())..];
    let resultado: Result<(), String> = (|| {
        match cmd {
            "" | "-h" | "--help" | "ajuda" => print!("{}", AJUDA),
            "--version" => println!("ara234 {}", env!("CARGO_PKG_VERSION")),
            "demo" => println!("{}", nucleo::formatar_texto(&nucleo::demo())),
            "organizar" => {
                let caminho = resto.first().ok_or("informe o arquivo JSON")?;
                let conteudo = std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não li {}: {}", caminho, e))?;
                let dados = analisar_json(&conteudo)?;
                println!("{}", nucleo::formatar_texto(&nucleo::organizar(&dados)?));
            }
            "grafico" => {
                let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                std::fs::write(destino, nucleo::grafico_svg())
                    .map_err(|e| format!("não escrevi {}: {}", destino, e))?;
                println!("gráfico escrito em {}", destino);
            }
            "serve" => {
                let mut porta = web::PORTA;
                if let Some(pos) = resto.iter().position(|a| a == "--porta") {
                    porta = resto.get(pos + 1)
                        .and_then(|v| v.parse().ok())
                        .ok_or("--porta precisa de um número")?;
                }
                web::servir(porta);
            }
            outro => return Err(format!("comando desconhecido: {}\n\n{}", outro, AJUDA)),
        }
        Ok(())
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {}", e);
            ExitCode::FAILURE
        }
    }
}
