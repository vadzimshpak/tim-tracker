# Engineering Principles

- Follow Clean Code principles.
- Follow SOLID where applicable to idiomatic Rust.
- Follow DRY, KISS and YAGNI.
- Prefer composition over inheritance.
- Avoid premature abstractions.
- Avoid unnecessary dependencies.

# Rust

- Prefer borrowing over cloning.
- Prefer explicit error handling.
- Avoid unnecessary unwrap() and expect().
- Prefer strong types and enums.
- Follow Rust API Guidelines.
- Run cargo fmt, cargo clippy and cargo test.

# Architecture

- Follow lightweight MVVM.
- Keep business logic outside the View.
- Keep ViewModels independent of Rune.
- Separate storage implementations from domain models.
- Maintain a single source of truth.

# UI Components

- Keep render() focused on composition.
- Extract complex child elements into separate functions.
- Avoid deeply nested UI trees.
- Prefer reusable components.
- Keep visual calculations inside the View.