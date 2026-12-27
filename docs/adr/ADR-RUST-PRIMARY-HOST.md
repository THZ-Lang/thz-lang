# ADR: Transition to Rust as Primary Host Language (ThrustIDE)

- **Status:** Accepted
- **Date:** 2026-12-26 *(updated 2026-12-27 with explicit Rust vs. Java 25 boundary)*

## Decision

Effective immediately, **Rust** (hosted inside [**ThrustIDE**](https://github.com/lucasmrthomaz/ThrustIDE) via isolated native crates `thz_core`, `thz_ui`, and `thrust_thz_ext`) is the **new primary host language** for the **THZ-Lang** ecosystem.

The ecosystem adopts an explicit **dual-role architecture**:

> **Rust** delivers the lightweight end-user product, GPU UI, and critical runtime; **Java 25** remains active where it excels: enterprise integrations (APIs, documents, databases, messaging), I/O concurrency via Virtual Threads, and the Stage 0 compiler/semantic oracle.

## Responsibility Matrix

### 1. Rust — Primary Host & Critical Path (Active)
- **ThrustIDE Workspace (`thz_core`, `thz_ui`, `thrust_thz_ext`):** native language engine, declarative `TELA` / `.thzui` rendering (`egui` + `wgpu`), and IDE tooling developed under two isolated quarantines (opt-in Language Pack).
- **`thz-runtime-rs`:** zero-GC C ABI runtime (O(1) Arena allocator, AVX2/AVX-512 SIMD, cryptography, ML/on-device, WebAssembly).
- **End-user native binaries:** AOT compilation via LLVM IR/Clang producing small, standalone executables with predictable latency.

### 2. Java 25 — Enterprise Ecosystem & Stage 0 Oracle (Active)
- **`thz-api-jvm`:** Spring Boot REST API, JDBC/JPA, messaging (Kafka, RabbitMQ, SQS), security (OAuth2/OIDC), and corporate document generation (OpenPDF, Apache POI), powered by **Virtual Threads (Project Loom)** for high-throughput I/O.
- **`thz-lang-cobol`:** legacy modernization, batch/ETL pipelines, and native interoperability (including **Project Panama FFM** bindings).
- **`thz-core-jvm`:** **Stage 0 reference / semantic oracle** for rapid grammar iteration (`sealed interface`, `record`, exhaustive pattern matching) and cross-implementation parity tests against `thz_core` (Rust) and `thz-compiler` (self-hosted).
- **`thz-agent-jvm`:** I/O-bound agent orchestration, RAG, and tool calling.
- **`thz-lsp-jvm` & `thz-bench-jvm`:** transitional LSP4J compatibility for non-ThrustIDE editors and JMH benchmark baseline.
- **`thz-cli-jvm`:** JVM-hosted CLI tooling while native CLI/host parity completes.

### 3. Legacy / Frozen
- **`thz-gui-jvm` (Swing + FlatLaf):** **legacy / frozen** for reference and backward compatibility only. Replaces nothing new; superseded by `egui` + `wgpu` inside **ThrustIDE** (see [ADR-005](../ADRs/ADR-005-swing-vs-webview.md)).

## Impact on Legacy JVM / Swing Stack

- No new UI, editor, or `TELA` / `.thzui` features are added to `thz-gui-jvm`.
- Non-GUI Java 25 repositories stay actively maintained within their enterprise, I/O, and Stage 0 oracle scope above.
- New language engine features, declarative `TELA` / `.thzui` rendering (`egui` + `wgpu`), and IDE tooling are developed in pure Rust inside the **ThrustIDE** workspace.
