# local-agent-openai (development)

An independent OpenAI-compatible HTTP/SSE provider for local-agent-core. The
application supplies an explicit `Config`, including endpoint/model, credential
variable name, retry/request limits and timeouts. It includes no photo catalog,
media codec, filesystem executor, configuration discovery or runtime download.
`Client` implements `local_agent_core::harness::Model`; applications can also use
its `chat`/`json_chat` exchange and shared cancellation handle. `Client::identity`
and the `Model` identity both contain endpoint/model, so either can bind a generic
journal; output limits remain request configuration. Application-specific caches
must include any additional inputs that affect their results.

`stream` and the `Model` implementation build model/output/stream fields from
the client's cloned configuration. Low-level `chat`/`json_chat` instead send the
caller's payload: they do not insert or enforce its model or output limit.
Their configured identity remains unchanged, so direct callers own any
payload-specific cache or journal-binding policy. Editing the original Config
after construction does not reconfigure a Client.

Cancellation handle clones share a one-way flag for that client. Idle-setting
updates do not reset it. Construct a new Client for later work; another client
with the same identity has independent cancellation and a fresh request counter.
`Model::check` tests cancellation while `has_request_budget` tests the separate
attempt ceiling. Hosts enforce any budget spanning multiple clients.

When used with the core runtime, its `Limits::max_turns` counts logical replies;
SDK HTTP retries happen inside those calls. Set `request_limit` to cap actual
client attempts as well. Account for failed SSE bodies and nested retries
when setting the ceilings.

`Client::take_reply_failure` (also the optional `Model` hook) consumes the latest
failed exchange's inspection metadata without a request. Accepted SSE text,
thinking, incomplete/noncontiguous tool fragments, usage and response identity
are retained independently of a successful assistant. Physical timeouts,
disconnects and incomplete tails are distinguished from protocol, context,
cancellation and consumer failures. Starting any exchange clears an unconsumed
snapshot; an HTTP failure before SSE parsing has `partial: None`. Original
typed errors remain available. The stream parser does not itself replay or persist
an SSE response. The core runtime can opt into agent retries using this metadata;
its journal supplies durability. `Model::has_request_budget` also exposes the
remaining provider request budget. Bounded current error code/type/message and
OpenRouter raw detail use the pinned Pi transient/limit patterns, with quota and
authentication exclusions taking precedence. Native account-limit aliases such
as `quota_exceeded` and `QuotaExceededError` are permanent as well. HTTP 408/409/429 and 5xx responses
can be transient. Invalid assistant protocol, JSON-shaped malformed error bodies,
redirects, invalid hints and unknown physical errors remain permanent. Plain HTTP
error text can still use its status fallback. `x-should-retry: false` prevents retries.
Recognized context rejections retain their separate typed path only for HTTP
400/413/422 or SSE errors. Other statuses cannot initiate context compaction.
Provider error text is discarded after classification and never enters saved
diagnostics, context or executor authority. Accepted partial SSE deltas remain
inspection data regardless of error kind.

`Model::retry_delay_hint` forwards `Retry-After-ms` or `Retry-After` on the failed
exchange. Numeric values round upward to milliseconds; HTTP dates support the
three RFC 9110 forms, including the rolling two-digit-year rule. Malformed or
duplicate selected delay fields prevent recovery. SDK waits above 60 seconds
return to the caller with the full hint; they are never shortened to the cap.
The core runtime can then apply its separately configured agent cap. Both layers
check cancellation and request budgets. Native SDK backoff without a server hint
retains its existing 1/2/4-second progression, distinct from Pi's jittered provider
timer; the agent backoff policy is separately configurable. These rules preserve
the existing `Config` fields, dependency graph and saved journal formats.

Agent streams and
JSON responses have independent read limits. Low-level `chat` returns a raw
HTTP response; its caller must apply a response read limit.

`Client::set_http_idle_timeout(Some(Duration))` sets a response-header deadline
and a limit on each physical transport read for future exchanges (1 ms through
24 hours). The constructor leaves this optional limit disabled. Passing `None`
disables it again; the configured global request deadline still applies. Active
responses retain their existing timeout. Body reads that keep progressing can
outlast one idle interval. Physical reads include TLS handshakes; DNS/connection
establishment retain their existing connect/global limits. Changing this limit
preserves request counts, cancellation, endpoint/model identity and HTTP policy.
It does not add agent-level stream retries.

Set `allow_remote` to false for local/LAN operation. Remote addresses require
explicit permission and HTTPS; every resolved address is checked. Proxy,
redirect and ambient CA discovery remain disabled. Only the named credential
variable is read, at request time; credential values and response bodies stay
out of diagnostics. Library wire logging is disabled in every build. Request
budgets count attempts per client instance, including retries. `TransportError`
identifies cancellation, budget exhaustion, unsupported transfer coding, HTTP
status and connection failure without claiming that work was saved or cached.
Storage guarantees come from the application's journal/executor, and applications
can add their own contextual diagnostics. Typed `ContextOverflow` remains separate
for runtime recovery; transport does not replay it.

This workspace depends on the sibling local-agent-core and the same five local
HTTP/TLS patches used by Photosorter. Development and review bundles must retain
the pinned patches and their provenance/notices. A direct copy of only this
package is insufficient. The vendored review bundle preserves the directory
layout and has an explicitly reviewed offline Cargo source configuration.

From this package directory, after staging the locked sources and Rust tools:

```sh
cargo test --locked --offline
cargo test --locked --offline --all-features
cargo clippy --locked --offline --all-targets -- -D warnings
cargo clippy --locked --offline --all-features --all-targets -- -D warnings
cargo fmt --all -- --check
```

The optional Unix `durable-example` feature enables `examples/local_chat.rs`.
This real provider example exposes only an echo tool and writes the explicitly
selected journal. With an already owned parent directory and a local model
endpoint, use:

```sh
cargo run --locked --offline --features durable-example --example local_chat -- create /your/owned-dir/session.log http://localhost:11434/v1 YOUR_MODEL 'Echo hello using the echo tool'
cargo run --locked --offline --features durable-example --example local_chat -- inspect /your/owned-dir/session.log http://localhost:11434/v1 YOUR_MODEL
cargo run --locked --offline --features durable-example --example local_chat -- message /your/owned-dir/session.log http://localhost:11434/v1 YOUR_MODEL 'Echo another message'
```

The example reads `LOCAL_AGENT_API_KEY` only when a request needs it; do not put
credential values in command arguments or journal bindings. Endpoint/model and
fixed prompt/tool policy must match to reopen a journal. `resume` accepts only
unfinished work; completed work is refused without another request. Strict
opening never silently discards a partial journal. The example's per-process
budget is eight requests and it permits no remote addresses. It does not add a
photo/file tool or authenticate human deletion input.

`tests/local_chat_fixture.py` supplies scripted loopback SSE replies through the
compiled example, with a synthetic credential and temporary files. These are
protocol/state fixtures, not real model or visual accuracy measurements.
The package remains experimental. Isolated source builds and scripted fixtures
establish protocol/state behavior on the recorded Linux host. Broader API and
source/license review, trusted terminal adapters, additional target execution
and publication remain pending.
