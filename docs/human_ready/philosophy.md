# Nokyma Philosophy

Welcome to Nokyma. If you are tired of abstract factories, magic ORMs, and dependency injection containers that make debugging a nightmare, you are in the right place.

## The Problem
Modern architectures (Hexagonal, DDD) were designed for humans to manage complexity through layers. But in the era of AI, these layers are just noise. When an AI agent (or a junior dev) tries to understand a flow, they have to jump through 8 files to find the actual SQL query or business rule.

## The Solution: Vertical Scaffolding & AI-First
Nokyma enforces **Share-Nothing Architecture**. 
- A use case is a vertical pipe. Data goes in, contracts validate it, state mutates explicitly, and data goes out.
- **Zero Magic:** No hidden states. If a function needs a database, it takes it as an explicit parameter.
- **Safe Concurrency:** Threads (`spawn`) cannot share memory by reference (`borrow`). You must hand over ownership (`unique`).

Code should be read like a book, top to bottom.
