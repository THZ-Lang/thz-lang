# ADR-012: Consolidação em Monorepo (`THZ-Lang/thz-lang`)

- **Status:** Aceito
- **Data:** 2026-12-27
- **Substitui:** [ADR-007](ADR-007-ecossistema-multi-repo-governanca.md)
- **Relacionado:** [ADR-RUST-PRIMARY-HOST](../adr/ADR-RUST-PRIMARY-HOST.md)

## Contexto

O modelo multi-repositório (12 repositórios separados) exigia múltiplos clones para setup local, coordenar 3–4 PRs simultâneos durante a migração Java → Rust e gerou drift de versões e ADRs (ex.: `docs/adr/` vs `docs/ADRs/`). Com a transição para Rust como linguagem host primária ([ThrustIDE](https://github.com/lucasmrthomaz/ThrustIDE)), é mais eficiente unificar o núcleo ativo sob um único repositório com Cargo Workspace e Gradle Composite Build interno.

## Decisão

Consolidar todos os módulos ativos do ecossistema dentro do repositório **`THZ-Lang/thz-lang`** (cópia limpa; histórico completo preservado nos repositórios originais arquivados):

- **`crates/thz-runtime-rs/`** — Runtime nativo Rust em Cargo Workspace (`Cargo.toml` na raiz).
- **`compiler/`** — Compilador self-hosted em THZ.
- **`extensions/thz-vscode/`** — Extensão oficial para VS Code / Antigravity IDE.
- **`jvm/`** — Módulos JVM ativos (`thz-core-jvm`, `thz-cli-jvm`, `thz-api-jvm`, `thz-lsp-jvm`, `thz-bench-jvm`, `thz-agent-jvm`, `thz-lang-cobol`) via `includeBuild("jvm/...")`.

### Itens excluídos / mantidos separados
- **`thz-gui-jvm`** (Swing + FlatLaf): legado/congelado conforme `ADR-RUST-PRIMARY-HOST`, mantido fora do monorepo como repositório separado para arquivamento/referência.
- `thz-cli-jvm` teve sua dependência de compile-time em `thz-gui-jvm` removida; chamadas opcionais a Swing usam reflexão (`Class.forName`) com fallback real para Console/WebView.

## Consequências

- **Positivas:** 1 `git clone`, 1 PR atômico para mudanças entre spec + Rust + oráculo JVM + extensão VS Code, Cargo Workspace unificado e fim do drift entre repositórios irmãos.
- **Mitigação de CI:** Workflows futuros podem usar `paths:` no GitHub Actions para rodar apenas os jobs impactados (`crates/**`, `jvm/**`, `extensions/**`).
