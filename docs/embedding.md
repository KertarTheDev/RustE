# Embed and build RustE

Use the independent crates for your application's model and storage choices.
`local-agent-core` supplies `Model`, `Journal`, `Executor` and `Runtime`.
`local-agent-openai` supplies explicit HTTP/SSE inference. The
`local-agent-terminal` crate is optional. The `ruste` library adds the
tool registry and the Linux approval gate used by the executable.

## Try the generic runtime example

The SDK archive includes a locked, vendored workspace. Run this from its root
with a compatible Rust toolchain.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

The echo model is scripted and contacts no endpoint. The independent
[consumer example](../examples/consumer) combines all three crates and
demonstrates reopening the same draft in a second process.

Implement `Executor` with typed parameters and application authority checks.
Populate `authority::Registry` from the trusted host and use its definitions
when binding the journal. Create one `authority::Manifest` from the actual
effective configuration and the complete registry, then use
`approval::ApprovalStore` and `authority::GuardedExecutor` to bind launch
approval and enforce schemas. Supply a `Preflight` when your application
needs to check resource scope before sending a validated action for review.
An optional `Reviewer` can veto. The executor rechecks its capabilities
when it performs filesystem operations.
The launcher never derives permissions from model output or stored history.

The reusable library does not own your app's databases, storage policy,
tool side effects or special confirmation commands. An embedded app can
compose its own tools with selected standard tools. App-specific scenarios
and projects remain in separate repositories.

## Build offline

Use the SDK release or stage the locked registry dependencies explicitly in
development. Cargo applies patches from the consuming workspace root. Copy the
appropriate `[patch.crates-io]` entries and source replacement configuration
into an independent consumer, as shown in the consumer example. The release
pins source, patch and notice provenance in the workspace. [Cargo patch rules](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html)

~~~sh
cargo build --locked --offline --bin ruste
cargo test --locked --offline --workspace
cargo clippy --locked --offline --workspace --all-targets --all-features -- -D warnings
cargo doc --locked --offline --workspace --all-features --no-deps
cargo fmt --all -- --check
~~~

The file-journal interface and formats remain compatible with the extracted
core. RustE binds new journals to the effective profile. Photosorter keeps its
own storage and Pi interchange. Linux process and network isolation remain
in the launcher modules so future platform ports can supply their own
verified implementations.
