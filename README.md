# ARA 234 · Feiras & Bazares

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 234">

**Organizar vendas coletivas e trocas: mapa de barracas, escala por
turno e fila de espera — tudo local, sem planilha compartilhada.**

O ARA 234 recebe um JSON com a grade da feira (linhas × colunas), as
barracas confirmadas (expositor, produto, posição e turnos) e a fila de
espera. Ele devolve o **mapa em grade**, aponta **conflitos** (duas
barracas na mesma célula, expositor em dois lugares no mesmo turno),
monta a **escala** de manhã/tarde/noite e **aloca a fila de espera** nas
primeiras células livres, de forma determinística.

![print da interface](assets/print.png)

## Demo (saída real, determinística e offline)

```text
ARA 234 Feiras & Bazares — Feira da Praça (demo fictícia)
Referência: 2026-12-16 · grade 3×4 · ocupação 83% · células livres 2

Mapa de barracas:
  Ana        Beto       Cida       Iris*     
  Davi       Elisa      João*      Fabio     
  ·          Gabi       Heitor     ·         
  (* = veio da fila de espera)

Escala por turno:
  manha  5 expositor(es): Ana (L1C1), Beto (L1C2), Cida (L1C3), Fabio (L2C4), João (L2C3)
  tarde  7 expositor(es): Ana (L1C1), Cida (L1C3), Davi (L2C1), Elisa (L2C2), Heitor (L3C3), Iris (L1C4), João (L2C3)
  noite  4 expositor(es): Cida (L1C3), Elisa (L2C2), Gabi (L3C2), Heitor (L3C3)

Sem conflitos de célula ou de turno.
```

## Como rodar

Requer Rust (cargo) — zero crates externas, só a biblioteca padrão:

```bash
./bin/ara234 demo                                # simulação fictícia
./bin/ara234 organizar exemplo/feira-exemplo.json
./bin/ara234 grafico assets/grafico.svg
./bin/ara234 serve                               # http://127.0.0.1:2340
make check                                       # testes + gráfico byte a byte
```

O formato de entrada está em `exemplo/feira-exemplo.json`: `grade`,
`barracas` (posição 1-based em `linha`/`coluna`, `turnos` entre
`manha`/`tarde`/`noite`) e `fila_espera` opcional.

![gráfico de expositores por turno](assets/grafico.svg)

## API local

| Rota | O que faz |
| --- | --- |
| `GET /api/health` | `{"ok": true, "agente": "ara234", "porta": 2340}` |
| `GET /api/demo` | resultado da simulação fictícia em JSON |
| `POST /api/organizar` | corpo = JSON da feira; devolve mapa, conflitos e escala |

## Privacidade

Tudo roda em `127.0.0.1:2340`, sem rede externa, sem CDN e sem
telemetria. Campos como `token_organizador` na entrada são
**mascarados na saída** e nunca ecoados por inteiro.

## Testes

```bash
cargo test
```

Cobrem ocupação, alocação da fila, escala, conflitos de célula e de
turno, grade cheia, validações, mascaramento, demo/gráfico
determinísticos, JSON com acentos e o servidor
(health/demo/POST/página).

## Licença

MIT © 2026 allyxzs — veja `LICENSE`.
