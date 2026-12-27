# ADR-005 — Swing+FlatLaf vs WebView2 for UI Archetypes

**Date:** 2025-08-25 · **Status:** Superseded by [ADR-RUST-PRIMARY-HOST](../../adr/ADR-RUST-PRIMARY-HOST.md) (2026-12-26) · **Context:** UI rendering engine for `SCREEN` (`.thzui`) and Desktop IDE.

> [!NOTE]
> **Update (2026-12-26):** Per [ADR-RUST-PRIMARY-HOST](../../adr/ADR-RUST-PRIMARY-HOST.md), Rust (inside **ThrustIDE** via `thz_core`, `thz_ui`, and `thrust_thz_ext`) is now the primary host language. The Java/JVM/Swing stack (`thz-gui-jvm`, Swing + FlatLaf) is **legacy / frozen**; new declarative `TELA` / `.thzui` rendering uses `egui` + `wgpu` in pure Rust.

## Context

We evaluated graphical rendering engines for cross-platform desktop execution: Native Win32 GDI, Swing with FlatLaf modern styling, and WebView2 (Chromium).

## Decision

- **Desktop IDE:** Swing + FlatLaf modern Dark/Light theme for `thz gui`.
- **Declarative Screens (`.thzui`):** HTML5 / Glassmorphism renderer and WebView2 bridge for declarative screens.
