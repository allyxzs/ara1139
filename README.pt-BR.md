<p align="center"><img src="assets/demo.gif" alt="Demonstração do ARA 1139" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1139" width="120"></p>

# ARA 1139 — Plano de Visão

**Um horizonte gradual para o conforto visual: semana a semana, o intervalo entre pausas encurta até a pausa 20-20-20 — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1139/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1139 (Plano de Visão, família ARA 11xx) monta planos graduais de pausas e hábitos de conforto visual. A partir da sua meta, número de semanas, minutos de trabalho por dia, intervalo inicial e alvo entre pausas, duração da pausa e horário de início, ele calcula:

- Uma progressão semanal: o intervalo entre pausas encurta linearmente do valor inicial (semana 1) até a meta (semana final), com pausas/dia, minutos de pausa/dia e um foco de hábito rotativo (olhar para longe, piscar, luz/reflexo, distância da tela, postura)
- Uma agenda diária de pausas 20-20-20 da semana final, com horários exatos (as pausas caem dentro do bloco de trabalho, nunca exatamente no fim dele)
- Totais do plano assumindo 5 dias úteis/semana, além de avisos honestos (intervalo-alvo ainda > 30 min, dia de tela > 10 h, pausas mais curtas que 20 s)
- Validações e tetos sensatos: semanas 1–12, intervalo 10–90 min com meta ≤ início, pausa 10–300 s, trabalho 30–960 min/dia terminando até 24:00
- Interface trilíngue EN (padrão) / PT / ES com preferência salva, CLI + API JSON local, demo offline determinística, gráfico SVG gerado pelo próprio código

A pausa 20-20-20: a cada 20 minutos, olhe para algo a cerca de 6 m (20 pés) por 20 segundos. Aqui o intervalo e a duração são seus — o plano só te leva até lá aos poucos.

## Interface

![ARA 1139](assets/print.png)

O horizonte do amanhecer (rosa → violeta → azul) carrega as pausas da semana final como pontos sobre a linha do horizonte; abaixo, as barras da progressão semanal e a timeline diária de pausas.

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só a biblioteca padrão do Rust, zero crates externas.

```bash
./bin/ara1139 demo                 # adicione --lang pt ou --lang es
./bin/ara1139 plan exemplo/plano.json
./bin/ara1139 grafico assets/grafico.svg
./bin/ara1139 serve                # http://127.0.0.1:11390
make check
```

## Demo determinística

```text
ARA 1139 — Plano de Visão (demo, 2026-12-17)
Look far more often during screen work · 09:00 -> 17:00 · 480 min/day
- Semana 1: a cada 45 min · 10 pausas/dia · 3.33 min/day · olhe para longe (6 m)
- Semana 2: a cada 40 min · 11 pausas/dia · 3.67 min/day · pisque devagar e por completo
- Semana 3: a cada 35 min · 13 pausas/dia · 4.33 min/day · confira luz e reflexo
- Semana 4: a cada 30 min · 15 pausas/dia · 5.00 min/day · confira a distância da tela
- Semana 5: a cada 25 min · 19 pausas/dia · 6.33 min/day · relaxe os ombros, recoste-se
- Semana 6: a cada 20 min · 23 pausas/dia · 7.67 min/day · olhe para longe (6 m)
Agenda diária (semana final) (20s): 09:20 09:40 10:00 ... 16:20 16:40
Total do plano: 455 pausas · 151.67 min (5 dias úteis/semana)
```

## Exemplo de entrada

Veja [`exemplo/plano.json`](exemplo/plano.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline:

```json
{"goal": "Look far more often during screen work", "weeks": 6, "workMinutesPerDay": 480, "startBreakEveryMin": 45, "targetBreakEveryMin": 20, "breakSeconds": 20, "startTime": "09:00"}
```

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1139","porta":11390}` |
| GET | `/api/demo` | plano da demo determinística |
| POST | `/api/plan` | monta um plano a partir de `{goal, weeks, workMinutesPerDay, startBreakEveryMin, targetBreakEveryMin, breakSeconds, startTime}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

Os testes cobrem a progressão, a agenda diária, validações/tetos, avisos, o servidor (health/demo/plan), a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Roda só em `127.0.0.1:11390`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Só pausas de conforto e hábitos. Isto **não** trata nenhuma doença dos olhos, não faz promessa médica e não substitui oftalmologista, prescrição ou óculos. Perda súbita de visão, dor nos olhos ou flashes de luz são urgência — procure atendimento imediato.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
