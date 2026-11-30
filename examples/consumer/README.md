# Offline harness consumer

This example uses the terminal editor to compose a draft, saves it with the
core file journal, and reopens it in a separate process. It uses the OpenAI
adapter for the model identity recorded in the journal. Both commands run
offline and report the number of model requests.

## Run from the extracted SDK

Start in `examples/consumer` with a Rust toolchain and a system C linker
available. The RustE workspace supplies the pinned packages and configuration.
The example's own manifest and lockfile exercise a separate Cargo workspace.

```sh
(
  set -eu
  trial=$(mktemp -d)
  trial=$(realpath -- "$trial")
  trap 'rm -rf -- "$trial"' EXIT
  export CARGO_HOME="$trial/cargo-home" CARGO_TARGET_DIR="$trial/target"
  cargo build --locked --offline
  app="$CARGO_TARGET_DIR/debug/harness-consumer"
  "$app" create "$trial/session.jsonl"
  "$app" inspect "$trial/session.jsonl"
)
```

Both commands print the same session ID and the draft `Saved draft café`,
with one entry and zero requests. Creating a journal at an occupied path
refuses to overwrite it. The subshell removes its example journal and build
files on exit.

The [application](src/main.rs) shows the binding used to reopen the journal.
See the SDK [core](../../crates/local-agent-core/README.md),
[provider](../../crates/local-agent-openai/README.md), and
[terminal](../../crates/local-agent-terminal/README.md) guides
for the individual APIs and examples.
