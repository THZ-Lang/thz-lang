# ADR: Transition to Rust as Primary Host Language (ThrustIDE)

- **Status:** Accepted
- **Date:** 2026-12-26

## Decision

Effective immediately, **Rust** (hosted inside **ThrustIDE** via isolated native crates `thz_core`, `thz_ui`, and `thrust_thz_ext`) is the **new primary host language** for the **THZ-Lang** ecosystem.

## Impact on Legacy JVM / Swing Stack

- Java / JVM / Swing repositories (including `thz-gui-jvm`) are now considered **legacy / frozen** for reference and backward compatibility.
- New language engine features, declarative `TELA` / `.thzui` rendering (`egui` + `wgpu`), and IDE tooling are developed in pure Rust inside the **ThrustIDE** workspace under two isolated quarantines (opt-in Language Pack).
