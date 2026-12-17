<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1307" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1307" width="120"></p>

# ARA 1307 — Archivo de Patrimonio Cultural

**Cada registro patrimonial en su cajón: completitud de metadatos, riesgo de preservación, duplicados y próximos pasos — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1307/actions/workflows/ci.yml/badge.svg)

ARA 1307 · Arquivo de Patrimônio Cultural — preserva registros e metadados de patrimônio cultural (família ARA 13xx).

## Qué hace

ARA 1307 audita registros de patrimonio cultural para su preservación: para cada registro calcula la completitud de metadatos frente a 8 campos esperados (title, creator, date, description, subject, rights, provenance, identifier), un riesgo de preservación (0–100) a partir de lagunas de metadatos, copias de almacenamiento, checksum ausente, estado y obsolescencia de formato, detecta posibles duplicados (mismo título + año, o id repetido) y da recomendaciones de preservación por reglas, ordenadas por urgencia.

- Interfaz fichero azul archivo: un cajón por registro, con pestaña, rótulo mono y tirador
- Niveles de riesgo bajo / moderado / alto / crítico con recomendaciones por registro (completar metadatos, copias 3-2-1, checksum, migración de formato, estabilización, revisión de duplicados)
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1307](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1307 demo
./bin/ara1307 audit exemplo/registros.json
./bin/ara1307 grafico assets/grafico.svg
./bin/ara1307 serve   # http://127.0.0.1:13070
make check
```

## Demo determinista

```text
ARA 1307 — Cultural Heritage Archive (demo, 2026-12-17)
- HER-006  risk  89.50 critical metadata  25.0% copies 0 checksum no poor -> complete_metadata, add_copies, create_checksum, migrate_format, stabilize_condition
- HER-004  risk  81.75 critical metadata  37.5% copies 1 checksum no fragile -> complete_metadata, add_copies, create_checksum, migrate_format, stabilize_condition
- HER-003  risk  59.25 high     metadata  62.5% copies 1 checksum no poor -> complete_metadata, add_copies, create_checksum, stabilize_condition
- HER-005  risk  57.00 high     metadata  50.0% copies 1 checksum no fair [duplicate?] -> complete_metadata, add_copies, create_checksum, resolve_duplicate
- HER-002  risk  21.50 low      metadata  75.0% copies 2 checksum yes fair -> complete_metadata, add_copies
- HER-001  risk   3.00 low      metadata 100.0% copies 3 checksum yes good [duplicate?] -> resolve_duplicate
duplicate group: harbour festival photographs (1932) -> HER-001, HER-005
6 records · mean metadata 58.33% · mean risk 52.00 · 4 high/critical · 4 without checksum · worst HER-006
```

## Ejemplo de entrada

Ver [`exemplo/registros.json`](exemplo/registros.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Cada registro tiene `id`, `title`, `format`, `year`, `metadata` (campos presentes), `copies`, `checksum` y `condition` (`good|fair|poor|fragile`).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1307","porta":13070}` |
| GET | `/api/demo` | auditoría de la demo determinista |
| POST | `/api/audit` | audita `{"records":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + auditoría del ejemplo
```

Las pruebas cubren completitud/campos faltantes, componentes y niveles de riesgo, reglas de recomendación, detección de duplicados, parsing, determinismo del gráfico y la página trilingüe (mismo conjunto de claves i18n en EN/PT/ES) y los READMEs.

## Privacidad

Funciona solo en `127.0.0.1:13070`, sin conexión, sin telemetría, sin CDN y sin nube. Tus registros nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de preservación a partir de los datos que aportas. **No** sustituye a archiveros, conservadores ni organismos oficiales de patrimonio, no verifica los archivos en sí (sin cálculo real de checksum) y el riesgo es una heurística transparente, no un estándar oficial.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
