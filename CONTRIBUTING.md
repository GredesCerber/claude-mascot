# Contributing

**English** | [Русский](CONTRIBUTING.ru.md)

The project is finished: fixes of faults are welcome, new scenes and games are not planned.

The Windows app lives in `rust/`; the working branch is `main`.
Send each change as a separate pull request. For a bug report, include the app
version, Windows version, display scaling, number of pets, FPS and steps to
reproduce. Do not include personal paths, folder contents or other people's windows.

Before opening a PR, run from `rust/`:

```powershell
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

The Rust version is pinned in `rust-toolchain.toml`; MSVC and GNU instructions are in
[rust/README.md](rust/README.md).
Keep the single Claude pixel style, FPS-independent physics, user actions taking
priority over background reactions, and a bounded rate of background chatter.
Cover behavior changes with reproducible simulation tests.

## Releasing

1. Bump the version in `Cargo.toml`/`Cargo.lock` and add `rust/docs/releases/<version>.md`.
2. Wait for green CI on that exact commit in `main`, then run
   `Rust MSI install gate` on it (Actions → Run workflow).
3. Create and push the tag `rust-v<version>` on that commit.
4. The release workflow checks the sources, builds the EXE, MSI, ZIP and SHA256SUMS,
   uploads a draft, verifies the asset digests and publishes the release.
5. Check that an older portable EXE downloads and detects the new version.

Never overwrite published tags or files; fixes ship as a new version. MSI installs are
managed by Windows Installer; the portable helper does not replace them.
