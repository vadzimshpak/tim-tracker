# Contributing

In Codex, use [`$clean-code`](.agents/skills/clean-code/SKILL.md) and [`$rust-best-practices`](.agents/skills/rust-best-practices/SKILL.md) directly from this repository.

Before opening a pull request, run these commands from the project root.

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```
