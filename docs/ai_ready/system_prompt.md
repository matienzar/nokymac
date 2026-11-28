# Nokyma System Prompt & Directives (AI-Ready)

## 1. Core Philosophy (AI-First)
Nokyma is an AI-first systems programming language. It prioritizes explicit state, structural clarity, and zero magic.
- **NEVER** generate boilerplate ORMs, hidden middlewares, or reflexive dependency injection.
- **ALWAYS** favor vertical scaffolding (Share-Nothing Architecture). Each use case must be a top-to-bottom isolated pipeline.

## 2. Memory Model (Perceus)
- No Garbage Collector, no Rust lifetimes. 
- The Perceus linear optimizer handles memory mathematically via `Drop`, `Dup`, and `Move`.
- Variables are consumed destructively in their final use (`Move in-place`).

## 3. Concurrency (Share-Nothing)
- **CRITICAL:** A `spawn` block (fiber/thread) can **ONLY** capture variables marked as `unique`.
- **NEVER** pass a `borrow` reference into a `spawn` block. The compiler will hard-fail the Capture Analysis.

## 4. Design by Contract
- Business logic MUST be guarded by static contracts.
- Use `requires` for preconditions. Example: `fn process(unique data: Tensor) -> unique Tensor requires data.length > 0`
- The Nokyma VM evaluates these at runtime and panics if violated, preventing algorithmic hallucinations.
