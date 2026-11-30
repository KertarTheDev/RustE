# local-agent-core (development)

An application-neutral model/tool loop, bounded SSE parser, strict tool-argument
JSON and shared request sizing. Without optional features its dependencies are
Serde and Serde JSON. It selects no Photosorter, HTTP/TLS client, SQLite or media
codec. The optional Unix `file-journal` feature adds SHA-256 for disk integrity
checks; it is disabled by default.

Applications supply trusted prompts, a Model, a Journal and an Executor. Schemas
describe calls; application adapters enforce argument and authority rules.
Durable journals must commit intent before returning and never replay a started
action during recovery. Model output cannot supply human-input callbacks.

Call `Runtime::validate` before creating or branching application-owned storage.
It checks trusted prompts and runtime limits without journal, model or controller
calls. Run/compaction entry points repeat it defensively. Provider configuration,
session bindings and application tool policy still need their separate checks.

`chat::parse_stream_with_failure` also returns accepted partial text, thinking,
tool fragments, usage and response identity on failure. `PartialReply` is
inspection data with separate bounds; it has no context/parameter conversion.
`parse_stream` keeps its original result and typed-error contract. Providers can
expose one pending snapshot through the optional `Model::take_reply_failure`
hook (default `None`). Historical failure metadata grants no retry or execution
authority. Runtime failures with a snapshot now append `Event::ReplyFailed`
before returning the original error or attempting context recovery. Rejected
summary responses are also retained. Storage failure stops recovery. Failed
records are excluded from provider context, pending tools and successful usage.

`RunControl::retry_policy` defaults to disabled. Trusted applications can enable
bounded retries of transient failures reported by the current Model, after the
failure record commits. The same messages/tools are sent again, without another
human append or executor call. Previously completed tools remain outside this
loop. `RetryPolicy` bounds retries at ten and delays at 24 hours, with exponential
backoff capped by `max_delay_ms`. Defaults are three retries, 2000 ms base and
60000 ms cap, but remain inactive until enabled. Models without failure metadata
are not retried. Context overflow retains its separate recovery path.

`Model::has_request_budget` and `retry_delay_hint` let providers retain their own
attempt limits and required waits. A hint above the cap stops recovery. Live
policy, budget and `Model::check` are polled during waiting; cancellation stops
before another request. Providers must classify current failures correctly and
expose cancellation in `check`. Durable historical data alone cannot trigger a
retry. `AgentEvent::ReplyFailed` follows the committed checkpoint; `Retry`
reports scheduled/starting/finished states. Applications should separate partial
attempts in transcripts and keep failed fragments out of copied final answers.

`retry::is_retryable_error` provides the bounded pinned-Pi text matcher for
current failed replies. Optional regex dots retain JavaScript UTF-16 behavior;
quota/limit matches take precedence. Provider adapters must separately handle
context, cancellation and malformed protocol, as the stream parser does.
`classify_provider_error` adds bounded structured-field inspection, explicit
authentication exclusions and account-limit code aliases such as `quota_exceeded`.
The exact Pi matcher remains separate. Classification discards provider diagnostics and
grants no journal or executor authority. `StreamFailureKind::Provider` preserves
the parser's current classification without exposing the provider's error text.

`Runtime::run_with_control` accepts a trusted `RunControl`. Its `next_messages`
returns distinct steering/follow-up messages; `finished=true` permits follow-ups.
The entire returned batch is validated before appending any of it (at most 32
messages, 1 MiB each, 4 MiB total). `accepted` acknowledges each durable user
append, allowing controllers to retain an unsaved suffix on failure. Queue
selection happens once per model-response boundary, including when resuming a
completed journal with new queued input. With no explicit prompt, an empty
journal also admits validated control input before its first model request.
An empty queue still produces the existing new-session error. The existing `run_controlled` callback
continues to deliver one message with automatic compaction enabled.

An `accepted` error occurs after the user append has succeeded: it does not
roll back the journal event. The callback may also have changed its own queue
before failing. Hosts with persistent queues must correlate and reconcile
admission before redelivery; this callback alone does not provide atomic
exactly-once delivery across two stores. The convenience `run_controlled`
callback has no acknowledgment hook.

`Limits::max_turns` counts logical `Model::reply` calls per runtime operation,
including summaries, overflow recovery and runtime retries. A provider may make
multiple HTTP attempts within one such call and enforce its own attempt ceiling.
When using the supplied OpenAI client, configure its `request_limit` as well
when a physical request ceiling is required.

`RunControl::automatic_compaction` defaults to true. False disables proactive
summaries and automatic context-overflow/pressure recovery, while preserving
the configured context and byte bounds. Provider context overflow returns
without retry; pressure-truncated tool calls are archived without execution.
Manual `Runtime::compact` remains explicit and independent of this policy.
`compact_with_control` additionally accepts trusted retry policy, without
reading or acknowledging any messages from that controller.
Compaction retains the whole latest consecutive human-message batch verbatim;
it refuses a cut that could retain only one of those messages. No journal
record/frame format or executor authority changes.

`Runtime::compact` is the separate manual context operation. It takes a journal,
model, optional focus (1..4096 bytes) and event callback, without an executor or
input queue. It summarizes under the configured request/token/byte bounds and
returns context estimates after committing `Event::Compaction`. It retains the
latest human request identity and a completed final assistant response, so it
does not turn completed work into a new continuation. The application decides
when a trusted user command invokes it; it never starts an agent turn itself.
Invalid, truncated or cancelled summaries publish no compaction. Pending-call
recovery can first append the backend's non-replay recovery results, while
preserving the original journal. The echo example remains explicitly volatile
and does not implement compaction storage.

New compaction events retain one `Usage` report per successful summary request,
in request order, including when a transcript needs several requests. The
reports are committed with the summary; interrupted, invalid or cancelled
compactions do not publish a partial summary or usage list. They describe
committed successful summaries, not complete billing for failed requests.

`Usage::reported` is `Some(true)` when the stream supplied both input and output
counters, including explicit zeros. Missing or partial reports use `Some(false)`
and preserve any available counters. `None` identifies old records whose
reporting coverage was not stored. A missing compaction `usage` field similarly
means the old journal did not record summary usage. Missing fields remain
omitted on serialization, preserving old checksummed records. Native OpenAI
`input` includes cached prompt tokens; `cached` is a subset, not extra input.
Imported Pi histories retain their original provider conventions in the
application adapter and original archive. No pricing or complete billing is
inferred from token counters.

This package owns a separate Cargo workspace and lockfile. From its directory,
run `cargo test --locked --offline`, `cargo clippy --locked --offline --all-targets
-- -D warnings`, and `cargo fmt --all -- --check`. Offline sources must be staged
explicitly for development; the library and example perform no downloads.

Run `cargo run --locked --offline --example echo -- 'hello'` for a small
application with its own tool schema, journal and executor. It uses a scripted
model and volatile memory, prints its echo result, and reads no API credentials.
It demonstrates the interfaces without a network or photo collection. Its
bounded journal intentionally does not implement durable resume or compaction.

## Optional durable file journal

Enable `file-journal` to use `file_journal::{Binding, FileJournal, Recovery}`.
The application supplies an existing, owned storage directory and an explicit
file path. `create` refuses existing destinations; `open` never creates a file.
Files are private and must be regular, single-link files. One writer owns the
advisory file lock for the journal's lifetime, including opening/recovery.

The expected `Binding` includes the application/authority namespace and policy
version, public model identity, system/summary prompts and complete tool registry.
Reopening requires that same binding. Do not construct it from an untrusted
saved header or include credentials. The backend checks registered names and
complete strict JSON arguments; application resolvers/executors must still
enforce their actual argument types, reference rules and filesystem authority.

Events, branch selections and optional names are appended as chained frames.
New files use format 2. A legacy format-1 file remains byte-identical on read;
its first failed-reply event appends a committed upgrade barrier before that
event. All old bytes and entry IDs remain intact, and old readers refuse the
barrier. Ordinary compatible appends alone retain format 1. Format and byte/
record limits are checked before upgrading; incomplete-tail recovery remains
explicit. `FileJournal::format_version` reports the active format.
Each successful append syncs its complete frame before returning; creation also
syncs the parent directory. Event IDs and original human request identities
survive restart and compaction. Branching preserves the original tree. Names
are session-wide display data and never model messages. An execution start on
another retained branch still marks that original intent uncertain during
recovery. `recover_pending` only appends explicit non-execution/uncertainty
results and has no executor or model client.

Use `Runtime::compact`/`compact_with_control` for manual compaction: they retain
completed-turn state as well as the exact human request. Direct
`Journal::append(Event::Compaction { ... })` is a lower-level host transition.
The journal validates source IDs and batch/request correlation, while the host
chooses the retained context. Removing a completed response from that projection
can select its retained user request for continuation, without rewriting the
original history. Hosts constructing these events directly own that policy.

An unsuccessful write poisons the open handle: further writes, pending-state
use and model-context reads require reopening. Normal opening rejects an
incomplete final frame. A trusted application can explicitly choose
`Recovery::DiscardIncompleteTail`; its report gives the discarded byte count.
Only the incomplete suffix after a verified, correctly bound prefix is removed.
Checksum, frame-order, marker and semantic mismatches are refused without repair.
Hashes detect changes and link frames; they are not authentication or an
independent guarantee against deletion/truncation by a file owner. Durability
relies on the filesystem honoring sync, not a claim of physical power-loss tests.
Sessions are bounded to 128 MiB, 100,000 frames and 16 MiB per frame.

The `durable_echo` example uses a scripted model and an echo executor. It writes
only the explicit journal path, reads no credentials and measures no model
quality. With an existing owned parent directory:

```sh
cargo run --locked --offline --features file-journal --example durable_echo -- create /your/owned-dir/session.log 'hello'
cargo run --locked --offline --features file-journal --example durable_echo -- inspect /your/owned-dir/session.log
cargo run --locked --offline --features file-journal --example durable_echo -- message /your/owned-dir/session.log 'next request'
```

`resume JOURNAL` continues only unfinished work; a completed turn is refused
without changing the file. The example uses strict opening, not implicit tail
repair. Run the feature checks with `cargo test --locked --offline --all-features`
and `cargo clippy --locked --offline --all-features --all-targets -- -D warnings`.
Linux x86-64 development execution is the validation target; the Unix cfg alone
does not establish support on other operating systems.

Photosorter retains its existing SQLite/import/reference backend. This file
format stores the core's native event contract; it does not import Pi JSONL or
replace Photosorter's historical image/reference handling. The sibling
[`local-agent-openai`](../local-agent-openai/README.md) supplies an explicit
HTTP/SSE Model adapter and an optional durable text example, with its own
workspace, lockfile and HTTP/TLS patch inputs. The sibling
[`local-agent-terminal`](../local-agent-terminal/README.md) supplies a physical
TTY lifecycle, editor and trusted application-controller interface, plus an
optional durable interactive echo example. Neither sibling is a default
dependency of this core package. Broader public frontend/API work and full
license/source review remain pending. See NOTICE.md and LICENSES/.

JSON parsing enables `serde_json/float_roundtrip` so stored binary64 values
retain their bits across parsing and serialization. The numeric and v1 journal
fixtures cover the previous parser configuration and preserve its saved frames.
This changes neither journal framing nor executor authority.

Read-only cache re-billing estimates are available through the independent
cache module. It accepts explicit recorded prompt categories, component costs
and optional cache-read prices, with no provider registry or network lookup.
Incomplete categories break comparison history; absent prices remain unknown.

The pricing module accepts explicit per-model schedules and request-wide tiers.
Native usage can retain immutable configured-rate snapshots and counter coverage.
Prices are estimates in USD, with absent cache breakdowns kept explicit and no
model-registry lookup. Older usage without these optional fields keeps its bytes.
