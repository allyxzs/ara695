# ARA 695 · Automações de Saúde

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> **Lembretes de remédio, água e movimento no seu ritmo.** Família ARA 6xx · Automação & Integrações.

> ⚠️ **Ressalva de saúde:** este agente apenas lembra horários que **você** configurou. Ele **não prescreve, não diagnostica e não substitui** orientação de profissional de saúde. Em dúvida sobre remédios, doses ou sintomas, procure seu médico ou farmacêutico.

A interface é um **piluleiro semanal de plástico**: sete compartimentos coloridos (SEG a DOM), tampas que abrem no clique, pílulas bicolores dentro. Abaixo, a agenda do dia com botão "Marcar feito" e as barras de adesão registrada.

## O que faz

- **Lembretes configuráveis** de três tipos — `remedio` 💊, `agua` 💧, `movimento` 🚶 — cada um com horários e dias da semana (1=segunda … 7=domingo). O detalhe ("1 cápsula", "250 ml") é texto seu, do seu jeito.
- **Agenda do dia** em ordem de horário, com estado de cada item (✓ feito / ✕ não feito / · pendente).
- **Próximos lembretes** a partir da hora atual.
- **Registro de adesão e estatísticas**: percentual de itens feitos por tipo, a partir dos registros no seu arquivo local.
- Dia da semana calculado no próprio código (sem crates): Rust puro, só biblioteca padrão.

## Exemplo conferido (demo determinística, terça 2026-12-15 às 09:30)

```text
$ ./bin/ara695 demo
ARA 695 · Automações de Saúde — 2026-12-15 (terça) às 09:30

Agenda de hoje:
  08:00 💊 Remédio da pressão — conforme sua receita [✓ feito]
  08:00 💊 Vitamina D — 1 cápsula (como você configurou) [✓ feito]
  09:00 💧 Copo de água — 250 ml [✕ não registrado como feito]
  10:30 🚶 Levantar e alongar — 5 minutos [· pendente]
  ...
  20:00 💊 Remédio da pressão — conforme sua receita [· pendente]

Próximos lembretes de hoje:
  10:30 🚶 Levantar e alongar
  ...
Adesão registrada (todos os dias no arquivo):
  💧 agua: 2/3 (67%)
  🚶 movimento: 1/1 (100%)
  💊 remedio: 4/5 (80%)

Aviso: este agente apenas lembra horários que você configurou. Ele não prescreve,
não diagnostica e não substitui orientação de profissional de saúde.
```

![print do piluleiro](assets/print.png)

![gráfico de adesão](assets/grafico.svg)

## Como rodar

Requer Rust/cargo (zero crates externas — nada é baixado).

```bash
./bin/ara695 demo                            # demo offline
./bin/ara695 hoje exemplo/lembretes.json     # sua agenda/adesão
./bin/ara695 grafico assets/grafico.svg      # gráfico determinístico
./bin/ara695 serve                           # http://127.0.0.1:6950
make check                                   # testes + diff do gráfico
```

Formato de entrada: veja [`exemplo/lembretes.json`](exemplo/lembretes.json) — chaves `lembretes` e `registros`.

## API local (127.0.0.1:6950)

| Rota | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara695","porta":6950}` |
| `GET /api/demo` | agenda, adesão, aviso de saúde e texto da demo |
| `POST /api/hoje` | `{"dados":{...}}` → relatório do dia com seus lembretes |

## Testes

```bash
cargo test
```

Cobrem dia da semana, agenda/próximos/adesão, tipo inválido recusado, aviso de saúde presente, determinismo da demo/gráfico, JSON ida-e-volta e o servidor (health, demo, página, POST).

## Privacidade

100% local e privado: servidor só em `127.0.0.1:6950`, sem rede externa, sem CDN, sem telemetria. Seus lembretes e registros de saúde ficam na sua máquina — e, de novo: **não substitui profissional de saúde**.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
