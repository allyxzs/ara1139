<p align="center"><img src="assets/demo.gif" alt="Demostración de ARA 1139" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1139" width="120"></p>

# ARA 1139 — Plan de Visión

**Un horizonte gradual para el confort visual: semana a semana, el intervalo entre pausas se acorta hasta la pausa 20-20-20 — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1139/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1139 (Plano de Visão, familia ARA 11xx) crea planes graduales de pausas y hábitos de confort visual. A partir de tu meta, número de semanas, minutos de trabajo por día, intervalo inicial y meta entre pausas, duración de la pausa y hora de inicio, calcula:

- Una progresión semanal: el intervalo entre pausas se acorta linealmente desde el valor inicial (semana 1) hasta la meta (semana final), con pausas/día, minutos de pausa/día y un enfoque de hábito rotativo (mirar a lo lejos, parpadear, luz/reflejos, distancia de la pantalla, postura)
- Una agenda diaria de pausas 20-20-20 de la semana final, con horarios exactos (las pausas caen dentro del bloque de trabajo, nunca justo al final)
- Totales del plan suponiendo 5 días laborables/semana, además de avisos honestos (intervalo meta todavía > 30 min, día de pantalla > 10 h, pausas más cortas que 20 s)
- Validaciones y topes sensatos: semanas 1–12, intervalo 10–90 min con meta ≤ inicio, pausa 10–300 s, trabajo 30–960 min/día terminando antes de las 24:00
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada, CLI + API JSON local, demo sin conexión determinista, gráfico SVG generado por el propio código

La pausa 20-20-20: cada 20 minutos, mira algo a unos 6 m (20 pies) durante 20 segundos. Aquí el intervalo y la duración son tuyos: el plan solo te lleva hasta allí poco a poco.

## Interfaz

![ARA 1139](assets/print.png)

El horizonte del amanecer (rosa → violeta → azul) lleva las pausas de la semana final como puntos sobre la línea del horizonte; debajo, las barras de la progresión semanal y la línea de tiempo diaria de pausas.

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo la biblioteca estándar de Rust, cero crates externas.

```bash
./bin/ara1139 demo                 # añade --lang pt o --lang es
./bin/ara1139 plan exemplo/plano.json
./bin/ara1139 grafico assets/grafico.svg
./bin/ara1139 serve                # http://127.0.0.1:11390
make check
```

## Demo determinista

```text
ARA 1139 — Plan de Visión (demo, 2026-12-17)
Look far more often during screen work · 09:00 -> 17:00 · 480 min/day
- Semana 1: cada 45 min · 10 pausas/día · 3.33 min/day · mira a lo lejos (6 m)
- Semana 2: cada 40 min · 11 pausas/día · 3.67 min/day · parpadea despacio y por completo
- Semana 3: cada 35 min · 13 pausas/día · 4.33 min/day · revisa luz y reflejos
- Semana 4: cada 30 min · 15 pausas/día · 5.00 min/day · revisa la distancia de la pantalla
- Semana 5: cada 25 min · 19 pausas/día · 6.33 min/day · relaja los hombros, recuéstate
- Semana 6: cada 20 min · 23 pausas/día · 7.67 min/day · mira a lo lejos (6 m)
Agenda diaria (semana final) (20s): 09:20 09:40 10:00 ... 16:20 16:40
Total del plan: 455 pausas · 151.67 min (5 días laborables/semana)
```

## Ejemplo de entrada

Mira [`exemplo/plano.json`](exemplo/plano.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión:

```json
{"goal": "Look far more often during screen work", "weeks": 6, "workMinutesPerDay": 480, "startBreakEveryMin": 45, "targetBreakEveryMin": 20, "breakSeconds": 20, "startTime": "09:00"}
```

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1139","porta":11390}` |
| GET | `/api/demo` | plan de la demo determinista |
| POST | `/api/plan` | crea un plan desde `{goal, weeks, workMinutesPerDay, startBreakEveryMin, targetBreakEveryMin, breakSeconds, startTime}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

Las pruebas cubren la progresión, la agenda diaria, validaciones/topes, avisos, el servidor (health/demo/plan), la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Se ejecuta solo en `127.0.0.1:11390`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Solo pausas de confort y hábitos. Esto **no** trata ninguna enfermedad ocular, no hace promesas médicas y no sustituye a un oftalmólogo, una receta ni las gafas. La pérdida súbita de visión, el dolor ocular o los destellos de luz son una urgencia: busca atención inmediata.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
