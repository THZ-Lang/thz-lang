# AGENTS.md — Diretrizes de Engenharia e Operação para Agentes de IA

Este documento define o contexto técnico, restrições arquiteturais e diretrizes de desenvolvimento para agentes de IA operando no repositório **THZ-LANG Engine**.

---

## 1. Visão Geral e Identidade do Projeto

* **Nome do Projeto:** THZ-LANG (`.thz`, `.thzui`)
* **Paradigma:** Linguagem Corporativa de Sistemas, Governança de Negócio (DDD), Arquitetura Viva e Processamento de Dados de Alta Performance.
* **Sintaxe:** Dual-syntax em português com tipagem estática e *Design by Contract*. **Sintaxe Moderna como padrão** (`programa`, `metadados`, `struct`, `regra`, `exige`, `garante`, `invariante`, `fn`, `val`/`var`, `if`/`else`, `return`, `print`, `{}` — veja [ADR-MODERN-SYNTAX-DEFAULT](docs/adr/ADR-MODERN-SYNTAX-DEFAULT.md)), mantendo a **Sintaxe Canônica** como dialeto formal de compatibilidade e auditoria.
* **Regra de Emissão Canônica (`DSL/`):** Sempre que compilar ou transpilar um arquivo `.thz` escrito em Sintaxe Moderna, o ferramental (`thz_core::canonical` / `thz-rs`) gera automaticamente sua versão canônica formal em `<dir>/DSL/<nome-do-codigo-fonte>.thz` (zero atrito para auditoria e consulta formal).

### Papéis do Ecossistema (Fronteira Rust + Java 25 — [ADR-RUST-PRIMARY-HOST](docs/adr/ADR-RUST-PRIMARY-HOST.md)):
> **Rust** entrega o produto final leve, UI GPU e runtime crítico; **Java 25** permanece ativo onde brilha: ecossistema enterprise (APIs, docs, bancos, mensageria), Virtual Threads de I/O e referência/oráculo do compilador (Stage 0).

1. **Host Primário, UI GPU & Runtime Nativo (Rust):** Workspace [**ThrustIDE**](https://github.com/lucasmrthomaz/ThrustIDE) (`thz_core`, `thz_ui`, `thrust_thz_ext` com `egui` + `wgpu` para `TELA`/`.thzui`) e repositório irmão `../thz-runtime-rs/` (C ABI pura para SIMD, Arena de Memória O(1), Criptografia e WebAssembly).
2. **Enterprise, I/O & Oráculo Stage 0 (Java 25 — repositórios irmãos via Gradle Composite Build):** `../thz-core-jvm` (oráculo semântico e testes de paridade Stage 0), `../thz-api-jvm` (Spring Boot REST, docs PDF/POI, bancos, mensageria, Virtual Threads), `../thz-lang-cobol` (modernização/interoperabilidade COBOL), `../thz-agent-jvm` (orquestração/RAG), `../thz-cli-jvm` (CLI de transição), `../thz-lsp-jvm` (LSP4J para editores externos) e `../thz-bench-jvm` (JMH).
3. **Desktop IDE Legada (Congelada):** `../thz-gui-jvm` (Swing + FlatLaf) — mantida apenas para referência e compatibilidade retroativa; sem novos recursos de UI/editor.
4. **Compilação AOT & Performance:** Backend LLVM Clang AOT (`scripts/build-llvm.ps1`) para gerar binários nativos de negócio linkando com o runtime Rust.
5. **VS Code Extension:** Extensão oficial isolada (`../thz-vscode`).

---

## 2. Invariantes Técnicos e Normas Obrigatórias

1. **Aritmética Financeira e Decimais (ISO/IEC 10967):**
   * É terminantemente proibido o uso de ponto flutuante IEEE 754 binário (`float` / `double` / `number`) para operações monetárias e fiscais.
   * Toda aritmética decimal utiliza inteiros escalados com `BigInt` (classe `DecimalFixo` no runtime TypeScript/Java) ou inteiros de 128 bits (`i128`) no codegen LLVM, com arredondamento bancário meio-par (*Half-Even*).

2. **Gerenciamento de Memória e Estrutura de Dados:**
   * Processamento em lote deve respeitar alocação em Arena (`ArenaMemoria` / `BlocoMemoria`), permitindo descarte de memória contígua em $O(1)$.
   * Estruturas com modificador `LAYOUT_COLUNAR` operam sob modelo *Structure of Arrays* (SoA) para viabilizar vetorização SIMD (AVX2/AVX-512).

3. **Arquitetura Viva e Contratos Formais (ISO/IEC/IEEE 42010 & ISO/IEC TR 24772):**
   * O bloco `METADADOS_ARQUITETURA` é obrigatório em programas corporativos, módulos de domínio e componentes sujeitos a rastreabilidade ou auditoria. Bibliotecas utilitárias, ferramentas internas e scripts pequenos podem usar uma forma reduzida da linguagem.
   * `REGRA_NEGOCIO` deve ser exigido quando houver comportamento corporativo, contratos formais ou rastreabilidade de requisitos; não deve ser imposto a código utilitário sem regras de negócio.
   * Cláusulas `EXIGE` (pré-condições) e `GARANTE` (pós-condições) devem ser validadas em tempo de execução/compilação, gerando falhas explícitas em caso de violação.

---

## 3. Mapa de Estrutura do Ecossistema (Multi-Repo)

* `../thz-core-jvm/`: Núcleo Stage 0 / oráculo semântico em Java 25 (Léxico, Sintático, AST, Semântico, Runtime de Arena, DecimalFixo, Interpretador, IR, Governança, DocGen, DAP).
* `../thz-cli-jvm/`: Interface de linha de comando (`ThzCli`), REPL e servidor de desenvolvimento (transição).
* `../thz-api-jvm/`: API REST Spring Boot, conectores corporativos, documentos e I/O com Virtual Threads.
* `../thz-lang-cobol/`: Módulo de modernização, interoperabilidade e transpilação COBOL.
* `../thz-agent-jvm/`: Agente autônomo de IA (ReAct, RAG, Tool Calling).
* `../thz-lsp-jvm/`: Servidor de protocolo de linguagem (LSP4J) para IDEs externas.
* `../thz-bench-jvm/`: Suíte de benchmarks JMH para referência e regressão.
* `../thz-gui-jvm/`: *(Legado / congelado)* Antiga Desktop IDE em Swing + FlatLaf; substituída por `egui` + `wgpu` no **ThrustIDE**.
* `../thz-runtime-rs/`: Único runtime nativo oficial em Rust (Arena, SIMD, Crypto, ML, WASM, C ABI).
* `../thz-vscode/`: Extensão oficial do VS Code (TextMate Grammar + Language Client).
* `../thz-compiler/`: Compilador self-hosted escrito na própria linguagem THZ (`driver.thz`, `lexer.thz`, `parser.thz`, `codegen.thz`).
* `scripts/`: Scripts PowerShell/Shell de automação (`build-llvm.ps1`, `setup-rust.ps1`, `setup.ps1`, `health-check.ps1`, `test-all.ps1`).
* `exemplos/`: Programas canônicos de teste e demonstração (`faturamento.thz`, `pedidos.thz`, `rust_embutido.thz`, `streaming_eventos.thz`, `regra_wasm.thz`).

---

## 4. Regras de Conduta e Diretrizes de Engenharia

* **Branch para Self-Hosting e Autonomia LLVM:** Quando for trabalhar em tarefas relacionadas ao compilador self-hosted (`compilador/`), codegen LLVM, runtime C (`thz_runtime.c`) ou autonomia total (Zero JVM), **SEMPRE alterne para a branch `feat/self-hosting-llvm-autonomy`**.
* **Sintaxe Moderna Padrão & Compatibilidade Canônica:** Novos códigos `.thz`, templates e stubs usam a Sintaxe Moderna (`programa`, `metadados`, `struct`, `regra`, `exige`, `garante`, `fn`, `val`/`var`, `{}`) conforme [ADR-MODERN-SYNTAX-DEFAULT](docs/adr/ADR-MODERN-SYNTAX-DEFAULT.md). A sintaxe canônica (`PROGRAMA`, `METADADOS_ARQUITETURA`, `ESTRUTURA`, `REGRA_NEGOCIO`, `EXIGE`, `GARANTE`, `VETORIZAR_PARA`, `USAR_BLOCO_MEMORIA`) permanece 100% preservada e é emitida automaticamente em `DSL/<nome>.thz` ao compilar código moderno.
* **Tratamento de Erros:** Todo erro sintático ou semântico deve reportar linha e coluna exatas no formato `[Erro Sintático][Linha L:C]`.
* **Idioma:** Toda documentação, mensagens e testes DEVEM estar em português do Brasil (PT-BR).
* **Semântica Dual-OS:** Mantenha compatibilidade estrita de caminhos de arquivos e comandos tanto no Windows quanto no Linux.


---

## 5. Conformidade Normativa 1 a 1

* **ISO/IEC 10967:** Proibição de float binário para decimais/moedas. Aritmética 100% exata via `DecimalFixo` com arredondamento bancário meio-par (*Half-Even*).
* **ISO 4217:** Validação rigorosa de códigos de moedas alfa-3 e proibição de operações monetárias diretas entre moedas distintas sem conversão explícita.
* **ISO/IEC/IEEE 42010:** Preservação obrigatória de metadados de arquitetura no nó `METADADOS_ARQUITETURA` da AST.
* **ISO/IEC TR 24772:** Mitigação de vulnerabilidades de linguagem via alocação contígua em arena (`USAR_BLOCO_MEMORIA`) com checagem rigorosa de limites.
* **RFC 4122 / RFC 8259 / SemVer 2.0.0:** Conformidade universal de UUID v4, JSON UTF-8 e versionamento semântico.

## 6. Diretrizes de Testes e Documentação
* Todos os arquivos de documentação DEVEM estar em português do Brasil (PT-BR).
* Todos os arquivos de código-fonte e testes DEVEM seguir as diretrizes do AGENTS.md.

## 7. Planos de evolução
* Antes de alterar gramática, lexer, parser, AST ou codegen, consulte os planos versionados em [`plans/`](plans/), especialmente o [plano de refatoração do parser self-hosted](plans/plano-refatoracao-parser-self-hosted-31082026.md).
* Ao concluir um marco, atualize o plano correspondente com evidências de testes; não declare paridade sem validação JVM/self-hosted.
