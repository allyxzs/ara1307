<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1307" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1307" width="120"></p>

# ARA 1307 — Arquivo de Patrimônio Cultural

**Cada registro de patrimônio na sua gaveta: completude de metadados, risco de preservação, duplicados e próximos passos — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1307/actions/workflows/ci.yml/badge.svg)

ARA 1307 · Arquivo de Patrimônio Cultural — preserva registros e metadados de patrimônio cultural (família ARA 13xx).

## O que faz

O ARA 1307 audita registros de patrimônio cultural para preservação: para cada registro, calcula a completude de metadados frente a 8 campos esperados (title, creator, date, description, subject, rights, provenance, identifier), um risco de preservação (0–100) a partir de lacunas de metadados, cópias de armazenamento, checksum ausente, estado e obsolescência de formato, detecta possíveis duplicados (mesmo título + ano, ou id repetido) e dá recomendações de preservação por regras, ordenadas por urgência.

- Interface fichário azul arquivo: uma gaveta por registro, com aba, rótulo mono e puxador
- Níveis de risco baixo / moderado / alto / crítico com recomendações por registro (completar metadados, cópias 3-2-1, checksum, migração de formato, estabilização, revisão de duplicados)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1307](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1307 demo
./bin/ara1307 audit exemplo/registros.json
./bin/ara1307 grafico assets/grafico.svg
./bin/ara1307 serve   # http://127.0.0.1:13070
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/registros.json`](exemplo/registros.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Cada registro tem `id`, `title`, `format`, `year`, `metadata` (campos presentes), `copies`, `checksum` e `condition` (`good|fair|poor|fragile`).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1307","porta":13070}` |
| GET | `/api/demo` | auditoria da demo determinística |
| POST | `/api/audit` | audita `{"records":[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + auditoria do exemplo
```

Os testes cobrem completude/campos faltando, componentes e níveis de risco, regras de recomendação, detecção de duplicados, parsing, determinismo do gráfico e a página trilíngue (mesmo conjunto de chaves i18n em EN/PT/ES) e os READMEs.

## Privacidade

Roda só em `127.0.0.1:13070`, offline, sem telemetria, sem CDN e sem nuvem. Seus registros nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local de preservação a partir dos dados que você fornece. **Não** substitui arquivistas, conservadores nem órgãos oficiais de patrimônio, não verifica os arquivos em si (sem cálculo real de checksum) e o risco é uma heurística transparente, não um padrão oficial.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
