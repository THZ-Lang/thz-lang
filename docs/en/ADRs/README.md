# Architectural Decision Records (ADRs) — THZ-LANG

This directory maintains the formal Architectural Decision Records (ADRs) documenting major architectural milestones, trade-offs, and technical invariants of the **THZ-LANG** ecosystem.

---

## Index of Decisions

1. [ADR-001: LLVM vs Cranelift/QBE for Native AOT Compilation](ADR-001-llvm-vs-cranelift.md)
2. [ADR-002: Ephemeral Memory Arenas O(1) vs Garbage Collection](ADR-002-arena-vs-gc.md)
3. [ADR-003: Scaled i128 vs Binary double for DECIMAL](ADR-003-i128-vs-double.md)
4. [ADR-004: GraalVM Native Image vs jpackage for Packaging](ADR-004-graalvm-vs-jpackage.md)
5. [ADR-005: Swing+FlatLaf vs WebView2 for UI Archetypes](ADR-005-swing-vs-webview.md) *(Superseded by [ADR-RUST-PRIMARY-HOST](../../adr/ADR-RUST-PRIMARY-HOST.md))*
6. [ADR-006: Unified Modern Syntax Without Parallel Dialect](ADR-006-unified-modern-syntax.md)
7. [ADR-RUST-PRIMARY-HOST: Transition to Rust as Primary Host Language (ThrustIDE)](../../adr/ADR-RUST-PRIMARY-HOST.md)
