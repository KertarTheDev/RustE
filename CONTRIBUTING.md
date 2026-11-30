# Contributing to RustE

Use [GitHub Issues](https://github.com/KertarTheDev/RustE/issues) for bug
reports, documentation corrections, and feature proposals. For security
reports use the [security policy](SECURITY.md). Describe the behavior you
observed, the version you used, and how to reproduce it with disposable data.

RustE's runtime and SDK serve multiple applications. Changes to app-specific
prompts, data formats, and authority belong in the applications that own them.
Discuss changes to public APIs, isolation, or journal formats before investing
in a large pull request. Changes to English README behavior or requirements
should reach the matching sections of the translations. Translation-only
corrections are welcome.

## Build and check a change

Use Rust 1.89 or newer, a C compiler and linker, and the locked sources in the
offline SDK. In a source checkout, stage dependencies in development before
running the offline commands.
[Embedding and development](docs/embedding.md) · [Source staging](docs/release.md)

~~~sh
cargo fmt --all -- --check
cargo clippy --locked --offline --workspace --all-targets --all-features -- -D warnings
cargo test --locked --offline --workspace --all-features
~~~

For focused changes, run the affected tests and check their callers. Use
temporary projects and local scripted endpoints. Preserve license notices and
provenance when proposing dependency changes. Summarize the change and list the
checks you ran in the pull request.
