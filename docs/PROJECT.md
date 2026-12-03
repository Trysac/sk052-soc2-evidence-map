# Project record

## Objective

Map SOC 2 trust criteria to evidence found in a repository, IaC and CI configuration, and list gaps with suggested owners. The scan is file-only, with no cloud access.

## Scope

- In scope: the `soc2map` command line (`scan`, `report`, `rules`), the `soc2_evidence_map` library API and the six criteria with rules SK052-R01 to SK052-R06 plus the stale-data check SK052-R07.
- Out of scope: issuing SOC 2 reports, replacing the auditor, and connectors to cloud providers or GRC tools.

## Timeline

| Date | Event |
|---|---|
| 2026 | Repository created from the factory utility template. |

## Effort metrics

Measured values only; a value that has not been measured stays "pending measurement".

| Metric | Value |
|---|---|
| Tokens (input / output) | 1170180 / 394808 |
| Hours (human) | pending measurement |
| Cost (USD) | 2.6111 |

## Factory run sk052 (measured from API usage)

| Date (UTC) | Phase | Model | Batch | Input | Output | Cache write | Cache read | Cost (USD) |
|---|---|---|---|---|---|---|---|---|
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 5033 | 128000 | 0 | 5845 | 0.6453 |
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 5033 | 116848 | 0 | 5845 | 0.5896 |
| 2026-12-03 | fix-1 | claude-sonnet-5-5 | no | 4 | 270 | 18603 | 18309 | 0.0510 |
| 2026-12-03 | fix-2 | claude-sonnet-5-5 | no | 6 | 1368 | 10868 | 48655 | 0.0457 |
| 2026-12-03 | fix-3 | claude-sonnet-5-5 | no | 10 | 2156 | 11764 | 84531 | 0.0594 |
| 2026-12-03 | fix-4 | claude-sonnet-5-5 | no | 6 | 637 | 9947 | 47930 | 0.0360 |
| 2026-12-03 | audit | claude-sonnet-5-5 | no | 22 | 7914 | 54624 | 380020 | 0.2537 |
| 2026-12-03 | docs | claude-haiku-5-5 | no | 38002 | 9815 | 0 | 0 | 0.0087 |
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 5560 | 96895 | 5845 | 0 | 0.5017 |
| 2026-12-03 | fix-1 | claude-sonnet-5-5 | yes | 22 | 3282 | 47262 | 269745 | 0.1244 |
| 2026-12-03 | fix-2 | claude-sonnet-5-5 | yes | 8 | 1603 | 32068 | 66385 | 0.0755 |
| 2026-12-03 | audit | claude-sonnet-5-5 | yes | 4 | 2147 | 30723 | 1069 | 0.0722 |
| 2026-12-03 | fix-3 | claude-sonnet-5-5 | yes | 14 | 11893 | 37883 | 147814 | 0.1426 |
| 2026-12-03 | docs | claude-haiku-5-5 | yes | 40308 | 11980 | 0 | 0 | 0.0050 |

Total: $2.6111. Prices: Anthropic list prices. Providers serve the current version of each model id, so the date tells which version answered; versions, launch stages and price sources per line are in the factory's model register (docs/MODELS.md).
