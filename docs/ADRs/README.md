# ADRs — Registros de Decisões Arquiteturais (THZ-LANG)

Registros de decisões arquiteturais imutáveis. Cada ADR explica contexto, decisão e consequências.

| ADR | Título | Status |
| :--- | :--- | :--- |
| [ADR-001](ADR-001-llvm-vs-cranelift.md) | LLVM vs Cranelift/QBE para AOT | Aceito |
| [ADR-002](ADR-002-arena-vs-gc.md) | Arena O(1) vs GC para lotes | Aceito |
| [ADR-003](ADR-003-i128-vs-double.md) | `i128` escalado vs `double` para DECIMAL | Aceito |
| [ADR-004](ADR-004-graalvm-vs-jpackage.md) | GraalVM Native vs jpackage | Aceito |
| [ADR-005](ADR-005-swing-vs-webview.md) | Swing+FlatLaf vs WebView2 para TELA | Substituído por [ADR-RUST-PRIMARY-HOST](../adr/ADR-RUST-PRIMARY-HOST.md) |
| [ADR-006](ADR-006-sintaxe-moderna-unificada.md) | Sintaxe moderna unificada sem dialeto paralelo | Aceito |
| [ADR-007](ADR-007-ecossistema-multi-repo-governanca.md) | Topologia multi-repositório e governança do ecossistema | Substituído por [ADR-012](ADR-012-consolidacao-monorepo.md) |
| [ADR-012](ADR-012-consolidacao-monorepo.md) | Consolidação em monorepo (`THZ-Lang/thz-lang`) | Aceito |
| [ADR-RUST-PRIMARY-HOST](../adr/ADR-RUST-PRIMARY-HOST.md) | Transição para Rust como linguagem host primária (ThrustIDE) | Aceito |


Novo ADR? Copie `ADR-001-llvm-vs-cranelift.md` e preencha Contexto → Decisão → Consequências.
