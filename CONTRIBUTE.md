# Contributing

Before opening a pull request, run these commands from the project root.

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```
