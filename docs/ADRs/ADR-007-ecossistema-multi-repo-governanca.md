# ADR-007: Topologia Multi-Repositório e Governança do Ecossistema THZ-LANG

**Status:** Substituído por [ADR-012](ADR-012-consolidacao-monorepo.md) (2026-12-27)  
**Data:** 09/10/2026  
**Decisores:** Time THZ-LANG  
**Contexto Técnico:** Transição do monorepo original para repositórios federados sob a organização GitHub `THZ-Lang`.

---

## 1. Contexto e Problema

Inicialmente, o THZ-LANG foi concebido como um monorepo contendo todos os subsistemas: núcleo JVM, CLI, GUI Swing, extensões de editor, compilador self-hosted em THZ, runtime em Rust e suítes de benchmark. 

Com a evolução independente das tecnologias (Java 25 GraalVM, Rust 2024, TypeScript/Node para VS Code e código nativo THZ), o modelo monorepo único gerou sobrecarga de CI/CD, dependências cruzadas rígidas no controle de versão e ruído em histórico de commits e versionamento semântico.

## 2. Decisão Arquitetural

Decidiu-se particionar o ecossistema em **repositórios modulares** sob a organização [`THZ-Lang`](https://github.com/THZ-Lang), mantendo orquestração centralizada via *Gradle Composite Build* para os módulos JVM.

Conforme a [ADR-RUST-PRIMARY-HOST](../adr/ADR-RUST-PRIMARY-HOST.md) (2026-12-26, atualizada em 2026-12-27), o ecossistema adota fronteira clara entre **Rust** (produto final leve, UI GPU e runtime crítico) e **Java 25** (ecossistema enterprise, Virtual Threads de I/O e oráculo Stage 0):

1. **`thz-lang`** *(Ativo — Orquestração)*: Repositório orquestrador, especificações, manuais, diretrizes de governança e composite build via `includeBuild` para os módulos JVM.
2. **`thz-runtime-rs`** *(Ativo — Rust)*: Runtime nativo Rust (Arenas O(1), SIMD, C-ABI, Criptografia, WASM).
3. **`thz-core-jvm`** *(Ativo — Java 25, Oráculo Stage 0)*: Referência semântica, AST, Parser, Interpretador, Runtime JVM e testes de paridade com `thz_core` (Rust) e `thz-compiler`.
4. **`thz-api-jvm`** *(Ativo — Java 25, Enterprise)*: APIs HTTP/REST Spring Boot, WebSocket, bancos, mensageria, documentos e I/O com Virtual Threads.
5. **`thz-lang-cobol`** *(Ativo — Java 25, Legado/Interoperabilidade)*: Modernização, interoperabilidade e transpilação COBOL para THZ-LANG e LLVM IR nativo.
6. **`thz-agent-jvm`** *(Ativo — Java 25, I/O/Orquestração)*: Agente autônomo de tarefas, RAG e automação.
7. **`thz-cli-jvm`** *(Ativo — Java 25, Transição)*: Linha de comando `thz`, REPL e rotinas de packaging enquanto o host nativo Rust atinge paridade.
8. **`thz-lsp-jvm`** *(Ativo — Java 25, Transição)*: Language Server Protocol (LSP4J) para editores fora do ThrustIDE.
9. **`thz-bench-jvm`** *(Ativo — Java 25)*: Benchmarks JMH de referência.
10. **`thz-compiler`** *(Ativo — THZ)*: Compilador experimental self-hosted escrito em THZ.
11. **`thz-vscode`** *(Ativo — TypeScript)*: Extensão para VS Code / Antigravity IDE.
12. **`thz-gui-jvm`** *(Legado / Congelado)*: Antiga Desktop IDE / Studio em Java Swing + FlatLaf — mantida apenas para referência e compatibilidade; substituída por `egui` + `wgpu` no **ThrustIDE** (`thz_core`, `thz_ui`, `thrust_thz_ext`).

### Orquestração e Workspace Local
- A pasta raiz `thz-lang-repo` atua como agregador de desenvolvimento local.
- Um arquivo Multi-Root Workspace (`thz-ecosystem.code-workspace`) fornece visibilidade unificada nos editores.
- Scripts de conveniência (`thz-repo.ps1` e `thz-repo.sh`) padronizam operações em lote (`status`, `fetch`, `pull`, `build`, `test`, `health`).

## 3. Diretrizes de Governança Git

1. **Branches Atômicas:** Proibidos commits e pushes diretos na branch `main` em todos os repositórios.
2. **Pull Requests Obrigatórios:** Todas as mudanças estruturais e novas funcionalidades devem trafegar por branches `feat/...` ou `fix/...` com PRs auditados no GitHub.
3. **Rastreabilidade:** Decisões estruturais e técnicas devem ser registradas em ADRs mantidos sob `thz-lang/docs/ADRs/`.

## 4. Consequências

### Positivas
- Ciclo de vida e versionamento independentes por módulo.
- Pipelines de CI/CD rápidos e focados em cada stack.
- Construção composta no Gradle permite desenvolver os módulos JVM localmente com recarga automática como se fossem monorepo.

### Negativas / Mitigações
- Necessidade de coordenar atualizações conjuntas entre módulos (mitigado pelo script `thz-repo.ps1` e tarefa `sincronizarVersao` no Gradle).
