<p align="center"><img src="assets/demo.gif" alt="ARA 2039 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2039 logo" width="140"></p>

# ARA 2039 — Planificador de Robots de Respuesta a Desastres

**Planifica robots de búsqueda y rescate sobre cuadrículas de escombros: celdas por rastrear frente a capacidad de robots y comunicaciones por sector, sectores más urgentes primero.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2039/actions/workflows/ci.yml/badge.svg)

## Qué hace

Planifica robots de búsqueda y rescate sobre cuadrículas de escombros: celdas por rastrear frente a capacidad de robots y comunicaciones por sector, sectores más urgentes primero.

Cada elemento lleva `demand`, `capacity` y `urgency` (1–5). El planificador calcula utilización, margen, puntuación de prioridad (urgencia × utilización), estado OK/atención/crítico, totales y una recomendación (ampliar, reequilibrar o monitorear).

- Unique dark premium dashboard: rubble search grid, accent `#facc15`
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 2039](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Rust, standard library only.

```bash
./bin/ara2039 demo
./bin/ara2039 plan exemplo/items.json
./bin/ara2039 grafico assets/grafico.svg
./bin/ara2039 serve   # http://127.0.0.1:20390
make check
```

## Demo determinista

```text
$ ./bin/ara2039 demo
ARA 2039 — Disaster Response Robot Planner (demo, 2026-12-18)
... utilization, headroom, priority score and status per item (cells) ...
```

## Ejemplo de entrada

Datos ficticios y fijos en [`exemplo/items.json`](exemplo/items.json), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2039","porta":20390}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/plan` | plan from JSON body `{"items":[...]}` |

## Pruebas

```bash
make check
```

Cubre las matemáticas del núcleo, validación, los tres diccionarios de la UI (mismas claves), enlaces de los README y la API local.

## Privacidad

Local primero: escucha solo en `127.0.0.1`, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar, cero dependencias.

## Límites honestos

Solo apoyo a la planificación, basado únicamente en los números que usted proporciona. No lee sensores, no controla equipos ni reemplaza la orientación profesional, de seguridad, ambiental u oficial. Los datos de la demo son ficticios y fijos (2026-12-18).

## Licencia

MIT © 2026 allyxzs
