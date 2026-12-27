# ADR-MODERN-SYNTAX-DEFAULT: Sintaxe Moderna como Padrão & Emissão Automática em `DSL/`

- **Status:** Aceito
- **Data:** 2026-12-27
- **Escopo:** `THZ-Lang/thz-lang` (monorepo oficial) e `ThrustIDE`

## Contexto

A THZ-Lang suporta dois dialetos equivalentes:
1. **Canônico (Clássico):** palavras-chave em caixa alta em português (`PROGRAMA`, `METADADOS_ARQUITETURA`, `ESTRUTURA`, `REGRA_NEGOCIO`, `OPERACAO`, `INICIO`/`FIM`, `FIM_*`, `VARIAVEL ... <- ...`, `SE ... ENTAO ... FIM_SE`, `EXIBA`, `RETORNE`).
2. **Moderno:** sintaxe concisa com chaves `{}` e inferência fluida (`programa`, `metadados`, `struct`, `regra`, `exige`, `garante`, `invariante`, `fn`, `val`/`var`, `if`/`else`/`while`/`for`/`match`, `print`, `return`), preservando o DNA de domínio da THZ-Lang em minúsculas.

Para maximizar produtividade no dia a dia, legibilidade em code reviews/PRs e adoção por desenvolvedores vindos de Rust/Kotlin/TypeScript/C# — **sem perder a força formal e auditável da linguagem canônica** — decidimos adotar a **Sintaxe Moderna como padrão**.

## Decisão

1. **Moderna como sintaxe padrão**
   - Novos arquivos `.thz`, templates, stubs gerados por `thz_core::generate_thz_form_stub` / `thz_core::ensure_thz_handler_stub` e exemplos gerados no `ThrustIDE` utilizam a **Sintaxe Moderna** por padrão.
   - Os diferenciais corporativos da THZ-Lang (`metadados`, `regra`, `exige`, `garante`, `invariante`) continuam obrigatórios quando aplicável e fazem parte da sintaxe moderna.
   - A sintaxe **Canônica** permanece 100% suportada como dialeto formal de compatibilidade, auditoria e oráculo Stage 0 (`jvm/thz-core-jvm` e `compiler/`).

2. **Emissão Automática da Versão Canônica em `DSL/<nome-do-codigo-fonte>.thz` (Zero Atrito)**
   - **Sempre que compilar ou transpilar um arquivo `.thz` escrito em Sintaxe Moderna**, o ferramental (`thz_core::canonical::emit_canonical_dsl`, `thz_core::transpile_forms_in` e `thz-rs check`/`run`/`dsl`) deve gerar automaticamente sua versão canônica formal em:
     ```text
     <diretorio-do-fonte>/DSL/<nome-do-codigo-fonte>.thz
     ```
   - Assim, qualquer pessoa (auditoria, negócio, conformidade LGPD/ISO ou revisão técnica) já encontra a versão canônica formal pronta para consulta, com **zero atrito**.

## Consequências

- `crates/thz_core` passa a expor o módulo puro `canonical` (zero dependências externas):
  - `is_modern_thz(src)`
  - `modern_to_canonical(src)`
  - `emit_canonical_dsl(source_path, src)`
  - `emit_canonical_dsl_to_dir(dsl_dir, stem, src)`
- `thz-rs` ganha o subcomando `thz-rs dsl <arquivo.thz>` e gera `DSL/<nome>.thz` automaticamente em `check` e `run` quando o código-fonte é Moderno.
- O `ThrustIDE` gera todos os templates e code-behinds `.thz` em Sintaxe Moderna e herda a geração automática de `DSL/<nome>.thz` via `thz_core::transpile_forms_in`.
- Fixtures do compilador self-hosted (`compiler/`) e do oráculo Stage 0 JVM (`jvm/thz-core-jvm/exemplos/`) permanecem em sintaxe canônica até migração dedicada na branch `feat/self-hosting-llvm-autonomy`.
