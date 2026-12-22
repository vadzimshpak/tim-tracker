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

# Component Organization

- Keep page-specific UI in `src/view/pages/<page>/components/` and compose the page in `page.rs`.
- Keep page components private to their page and re-export the page's `render` function.
- Keep shared UI in `src/view/components/`. Start new components locally and promote them when another page needs them.
- Keep application shell components in `src/view/layout/`.
- Avoid redundant page prefixes in local component names.
- Limit `mod.rs` files to module declarations and re-exports.
- Group related ViewModels under `src/viewmodel/<page>/` and keep them independent of the View.
