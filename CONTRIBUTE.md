# Contributing

In Codex, use [`$clean-code`](.agents/skills/clean-code/SKILL.md) and [`$rust-best-practices`](.agents/skills/rust-best-practices/SKILL.md) directly from this repository.

Before opening a pull request, run these commands from the project root.

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Publishing a Windows release

Set the package version in `Cargo.toml`, refresh `Cargo.lock` with `cargo check`,
and commit both files with the release changes. Push the tested commit to
`master`, then tag that commit with the matching stable version.

```sh
git tag v1.0.0
git push origin v1.0.0
```

Pushing the tag triggers [Windows release](.github/workflows/release.yml).
The workflow rejects mismatched or prerelease tags, runs the tests, builds
TiM for Windows x64, and publishes a GitHub Release with generated notes,
a per-user installer and a ZIP containing `tim.exe`. Both variants store
the database in `%LOCALAPPDATA%\TiM`.
