# local-agent-terminal (development)

Shared physical terminal lifecycle, bounded input/grapheme editor and event loop.
Applications implement the trusted View/controller; model output is displayed
as data and never passed to the terminal input parser. The loop checks all three
standard streams before constructing application state, restores terminal state
on normal/error exits and leaves command authority in the application.

The core/provider/filesystem contracts remain separate. This package has no
photo catalog, media codec or filesystem executor. HTTP and a durable chat
example are optional. The low-level editor parser alone does not authenticate a
human; only physical TTY routing plus application confirmation policies can do
that. Photosorter keeps its own fresh human deletion challenge.

## Application interface

On Unix, implement `View` and pass its constructor to the foreground `run` entry
point, or select `run_with_signal_policy` for a continuing host. The constructor
runs only after stdin, stdout and stderr have been checked as terminals and raw
mode has opened. `View::updates` polls application work; `key` receives physical
input events; `frame` returns the rendered screen. Rendering is trusted code:
escape model, journal, file and error text with `editor::safe` before adding it
to terminal control sequences. Never feed displayed text into `editor::Input`.
The public parser is useful for testing and does not establish human identity.

Errors returned by `key` or `input_event` go to `View::error` and leave the loop
running, including a lone Escape resolved after the input deadline. The view
sanitizes error text and can choose to quit. Loop I/O, `updates`, appearance and
other lifecycle-hook errors propagate to the caller with terminal restoration.

`View::finish` completes accepted application metadata before exit. The optional
`View::after_restore(terminal, size)` hook then runs after raw mode and the alternate
screen are restored. The selected signal source remains active during this hook. A
trusted frontend can print a sanitized transcript or resume hint there; the
default hook emits nothing. `terminal.write_restored(bytes)` uses nonblocking
stdout writes, checks cancellation at most every 50 ms, and stops after five
seconds. It restores the original stdout status flags on success and failure;
interruption or timeout can leave partial output. Stop other stdout writers
before using it and bound any other hook work. It also runs after a failed `finish`, and that first
error takes precedence if both hooks fail. Constructor, event-loop and terminal
restoration errors skip the hook. It grants no model or journal authority.

### Editor history and host state

`editor::Editor` exposes `text`, its byte `cursor`, and input `history` for trusted
frontend integration. A host that writes text/cursor directly must keep the
cursor at an extended grapheme boundary within the text. `set` moves it to the
end and accepts trusted restored text without applying `MAX_INPUT`; `insert`
and undoable `replace` refuse oversized edits. Bound externally loaded history
in the frontend. `submit` bounds its own retained history by count and bytes.

Empty insertions, text events and bracketed pastes leave the draft and cursor
untouched, add no undo step and retain redo. The
[empty-input cases](tests/editor_noop.rs) exercise these public paths, including
an empty bracketed paste decoded one byte at a time.

A host may replace or truncate history while an item is selected. Subsequent
Up navigation clamps a stale selection to the available nonempty list. Empty
history leaves the current text untouched; Down past the last available item
restores the unsent draft and its original cursor. `Key::HistoryPrevious` and
`Key::HistoryNext` browse history regardless of the current line, while Up/Down
keep their existing line-navigation policy. Hosts can bind these dedicated
actions independently. History refresh adds no edit snapshot or submission.
The [public API cases](tests/editor_history.rs) cover refresh, clear/refill,
Unicode drafts, undo/redo and stable/extended navigation. These fields represent
editor state; changing them does not update a durable conversation journal.

Restored text may use LF or CRLF line separators. Navigation preserves its
bytes and keeps the cursor outside the complete separator, including when
moving vertically to a shorter line. End and KillEnd stop before the CRLF pair;
Delete and Backspace remove that pair as one grapheme. Undo/redo and history
retain the original bytes. A lone CR remains an ordinary escaped control,
following the existing LF-based line policy. See the
[public line-editing cases](tests/editor_lines.rs).

Word movement rounds outward to complete extended graphemes when Unicode word
segmentation splits a cluster. Word deletion removes complete original clusters,
and undo/redo retains the exact draft bytes and cursor. The
[public word-action cases](tests/editor_words.rs) cover Prepend characters with
spaces and symbols, existing letter/word behavior and a finite mixed-text corpus.

The workspace selects a pinned Unicode-segmentation correction for suspended
cursor resets and sentence iterator hints. The
[dependency contracts](tests/unicode_segmentation_contracts.rs) include the
immutable packaged partition corpus and finite empty/exhausted/chunk controls.
Keep the source patch and the Unicode-segmentation notices listed in NOTICE.md
when building this workspace independently.

### Signal ownership

`run` and `Terminal::open` use `SignalPolicy::ProcessOwned`, preserving foreground
CLI behavior. This reserves SIGINT, SIGTERM, SIGHUP and SIGQUIT for the process
lifetime. Terminal drop unregisters its callbacks, but the pinned signal-hook
registry leaves its dispatcher installed; previous/default signal dispositions
are therefore not restored. Foreground callers finish their command and exit.

A continuing host uses `run_with_signal_policy(SignalPolicy::HostManaged(flag),
initialize)` or `Terminal::open_with_signal_policy` with the same policy. `flag`
is a dedicated `Arc<AtomicUsize>` initialized to zero. The host owns its handlers
or forwarding loop and keeps them alive through the return from `run`, including
`after_restore`. The terminal installs/removes no handler in this mode. It
consumes flag values during its loop: SIGINT cancels active work or clears idle
input, and any other nonzero value disconnects. Restored output observes pending
values without consuming them. Use a dedicated flag because the event loop
atomically clears received values; the host retains its own independent state.

The [host lifecycle contract](tests/host_signal_contract.rs) shows a complete
application-neutral host with safe flag registrations outside the terminal.
Its private-PTY fixture checks continuation, default dispositions, forwarded
events, error paths and restored output. Model/provider callbacks do not select
this policy or write signal flags.

`View::key` keeps the original semantic `Key` stream by default. A frontend that
needs configurable bindings can opt in with `View::use_input_events` and handle
`View::input_event`. `input::InputEvent::Key` retains the original complete key
packet and an optional legacy fallback, so Ctrl+A and Home remain distinguishable
even though both normally move to the beginning. Unknown packets such as Ctrl+R
and F1 are available to opted-in views; release packets remain omitted. The
default `input_event` implementation forwards supported semantic keys to `key`.
`editor::{Input, InputEvent, Key}` remains a supported re-export.

`Input::feed_events` exposes the same event stream for parser callers. Ordinary
text stays batched as received, rather than inventing individual key presses
from a fast text chunk. Bracketed paste always has its own literal event, including
embedded commands and control bytes. An application must never treat paste as
shortcut input. `Input::feed` retains semantic fallback and original text batching.
Fragmented Alt+Unicode is consumed as one packet; unsupported modified text no
longer leaks its trailing bytes into the editor. Complete and pending escape
packets share the 128-byte bound. Frontend-owned binding configuration and action
precedence remain outside this library.

`keys::KeyId` validates named keys (including F1–F12), individual Unicode
characters and Shift/Ctrl/Alt/Super combinations. `keys::decode` accepts one
complete legacy, CSI-u or modifyOtherKeys packet and returns its shortcut
identity separately from literal printable text. It ignores release packets
and unsupported modifier flags; lock bits do not change shortcut identity.
Base-layout aliases never replace actual printable content. Call it only for
individual physical packets or a single-character text event, never for paste
or a text batch. Frontends own configuration, context, overrides and actions.
Key identifiers refuse empty modifier segments such as `+a` and `++`.
Use `+` or `plus` for an unmodified plus key and `ctrl++` or `ctrl+plus` for
a modified plus key. Leading separators are not aliases for unmodified keys.

Legacy LF/Alt+LF retain native Enter/follow-up interpretation; ambiguous raw
Ctrl+I/M/H and similar aliases cannot be physically disambiguated. No negotiated
global keyboard-mode state is inferred. Received CSI-u associated-text packets
retain their actual Unicode text separately from known shortcut identities.
Code-zero text events keep their literal semantic fallback without inventing a
`KeyPress` identity. Both input streams also retain alternate shifted text;
Ctrl/Alt/Super combinations remain shortcut input, releases remain omitted and
bracketed paste remains literal. Omitted modifiers default to no modifiers;
invalid scalars/control text and packets beyond 128 bytes are refused. This does
not enable additional terminal reporting modes. See the
[external API cases](tests/key_text.rs). Physical IME/terminal
interoperability and uncommon encodings remain outside current acceptance.

The editor bounds input, paste, escape sequences, history and undo storage. It
edits Unicode graphemes and measures display columns. Applications retain their
own bounds for workers and queues. Legacy and enhanced Ctrl+T/Ctrl+O input produces
`Key::Control('t')`/`Key::Control('o')` for the frontend; the editor ignores them. Bracketed paste keeps
control bytes inside the paste event instead of producing frontend actions.
The optional `transcript::Transcript` display
helper supplies bounded, role-aware text history. `View::cancel` and
`disconnect` must cancel application work; `finished` should remain false until
workers have stopped. The loop calls `View::finish` before exiting, allowing
accepted metadata to be committed or an error to reach the caller. Terminal
restoration also runs after constructor, rendering, close-hook and input errors.
No background model task is supplied by the library itself.

Photosorter's adapter keeps its existing commands, SQLite journal, import and
reference policies, workers and rendering. Its fresh human deletion challenge
remains application code, including flushing queued input around confirmation.
`Terminal::suspend` and `resume` support that application-controlled interaction.
Both are idempotent: repeated calls do not push additional keyboard state or
repeat restoration. If resume switches input modes but entry output fails, it
attempts to restore the original terminal modes before returning the original
error. A caller can retry after repairing its output connection. Restoration
output remains best effort when that connection is unavailable.

### Optional terminal appearance

`View::terminal_appearance` returns an optional `TerminalScheme` fallback.
The default `None` sends no appearance queries or notification controls. An
opted-in view receives typed `terminal_theme_changed` callbacks; return whether
the view needs repainting. The loop queries the scheme and background together,
prefers a scheme report, and settles background/fallback detection after 500 ms
without waiting on keyboard input. Scheme notifications remain active until
disabled or the terminal exits. Increment `terminal_appearance_generation` to
request fresh detection after a human changes/reloads a display selection.
Temporary terminal suspension disables notifications; resuming restores the
subscription and issues fresh queries. No model/provider callback opts in.

`TerminalScheme::from_colorfgbg` and `from_rgb` are pure fallback/classification
helpers. The frontend supplies environment data and chooses actual palettes or
resources. Typed terminal reports are removed from both physical input paths;
they never become text, shortcut packets or paste. Standalone parser callers
can collect at most one background and one scheme via
`Input::take_terminal_responses`. Bracketed paste keeps report-looking bytes
literal. OSC buffering is bounded and discarded control strings remain separate
from later keyboard input. This API introduces no filesystem policy, model
requests, runtime dependency or visual color-accuracy guarantee.

### Optional mouse tracking

`View::mouse_tracking()` defaults to `MouseTracking::Disabled`, emitting no mouse
controls for existing views. An opted-in frontend selects `ButtonMotion` or
`AllMotion`; the latter also reports unpressed pointer movement for hover. The
frontend owns multiplexer policy, physical packet decoding, routing and painting.
Reports arrive through the existing physical `InputEvent` path. Bracketed paste
keeps report-looking bytes literal and must never be routed as pointer input.

The terminal saves the selected private mouse/focus modes once per active period,
resets conflicting encodings and enables SGR reporting with focus events. Tracking
changes preserve the original snapshot. Suspension and exit disable/restore the
modes before human prompts or restored output; resume saves a fresh baseline.
This uses XTerm private-mode save/restore, whose one-level parameter cache requires
coordination with embedding hosts using the same parameters. The PTY contracts
check emitted bytes and modeled mixed parent values; they do not establish
physical terminal or multiplexer compatibility. No model callback opts in or
receives command authority.

## Transcript display

`Transcript::push(Role, text)` adds a complete display block;
`stream(text)` appends to the current assistant block and `finish()` closes it.
`stream_role(role, text)` supports separate frontend-selected channels, including
`Role::Thinking`; switching roles starts a new block. `set_role_collapsed(role,
true)` replaces that role's body with a trusted `[hidden]` label in every renderer
while retaining its bounded text. Uncollapsing restores the retained body;
clearing the view retains the visibility policy. Visibility changes invalidate
pending colored frames and change no application journal or provider request.
`set_role_line_limit(role, Some(lines))` previews that many logical source lines,
before wrapping, with a count of omitted lines. `None` restores full display and
is the library default; zero displays only the omission marker.
`role_line_limit(role)` reads the frontend's policy. It survives `clear`, applies
to every renderer and invalidates pending frames without changing retained text,
byte/line accounting or application context. Photosorter selects ten lines for
tool results/errors and owns its transient physical shortcut; this library
assigns no action or persistence policy.
`render(width)` returns sanitized literal terminal rows, with labels and visible
continuation gutters. `render_markdown(width, color)` formats human/assistant/thinking
Markdown and optionally adds only fixed SGR styles; tool results, notices and
imported-history display blocks remain literal. Roles come from the application;
strings such as `Tool:` inside a reply never choose a role. Both the native
Photosorter frontend and the durable chat example use this helper.

`set_theme(Theme::Terminal | Theme::Dark | Theme::Light)` selects a compiled
palette. The default `Terminal` palette preserves the earlier ANSI output and
inherited canvas. Dark/light use fixed RGB foreground, background and syntax
colors. Theme changes invalidate pending frames, survive `clear`, and preserve
text, roles and visibility. Rendering with `color=false` ignores the palette and
adds no SGR. The frontend still chooses whether coloring is enabled, including
its `NO_COLOR` policy.

Frontends that paint a complete canvas can use `Theme::base_sgr()` before
clearing/drawing a colored frame. When returning from a palette to inherited
colors, emit `Theme::Terminal.base_sgr()` once. An initially uncolored frame
needs no SGR. The native frontend also uses the palette for menus and blank
cells; its preference persistence belongs to the application. Selecting a theme
loads no files and does not enable terminal appearance detection. A frontend
opts into appearance reports separately through the hooks described above.

`Theme::custom(Palette::new(foreground, background, syntax))` accepts caller-owned
`Rgb` colors and a `SyntaxColors` value. `SyntaxColors::DARK` and `::LIGHT` are
the existing compiled syntax defaults; named fields allow individual overrides.
Palette construction prepares bounded numeric SGR strings, shared immutably by
cloned themes and background render snapshots. It accepts no escape strings,
resource paths or serialization format. The frontend owns file loading, reload,
validation and `NO_COLOR` policy; `color=false` still emits the same plain view.

For example, `Theme::custom(Palette::new(Rgb::new(240, 240, 240),
Rgb::new(20, 24, 32), SyntaxColors { keyword: Rgb::new(180, 140, 220),
..SyntaxColors::DARK }))` supplies a complete palette. Switching themes invalidates
pending colors while keeping retained text and semantic syntax caches. `Theme`
is now `Clone` rather than `Copy`; clones share custom data. `base_sgr` borrows
the theme and returns a string valid for that borrow, preserving call syntax
for compiled themes. This is a development API change with first-party callers
updated together; public API acceptance and publication remain separate.

`Theme::colors(Colors::new(foreground, background, mode))` prepares a complete
semantic palette. The arrays contain one `Color` per `Foreground::ALL` (49)
and `Background::ALL` (7), indexed by their typed slot. Values are
`Color::Default`, `Color::Indexed(u8)` or `Color::Rgb(Rgb)`. The explicit
`ColorMode::TrueColor` or `::Ansi256` changes RGB encoding; authored indexed
and terminal-default values keep their form in both modes. The 256-color
approximation follows the pinned Pi reference and preserves nearly neutral
grays separately from saturated cube colors. `foreground_sgr` and
`background_sgr` return cached renderer-owned sequences; `name`/`from_name`
map only the declared semantic slots and perform no I/O.

The semantic base uses the text foreground and terminal-default background.
Code tokens use their semantic syntax/diff slots; inline and fenced plain code
use `MdCode` and `MdCodeBlock` separately. Other component styles remain the
frontend's responsibility. The earlier RGB `Palette` constructor, getters and
compiled palettes keep their existing API and output. Semantic palettes are
also immutable and shared across clones/background snapshots. This library
does not parse Pi documents, resolve aliases, load resources, choose the mode
from the environment or automatically apply every component slot. Those are
frontend integration work, separate from the typed color representation.

Frontends can bind display fragments to their own `u64` group with `push_group`
and `stream_group`. `anchor_group` retains an otherwise empty group without a
visible row. `set_annotation(group, role, text)` replaces one literal annotation
after the group's last retained block, even when unrelated input is interleaved.
Annotations share the history bounds, retain at most 8 KiB each and disappear
when their group is evicted. `clear_annotations(role)` removes derived text;
`set_role_hidden(role, true)` hides a role without a placeholder and invalidates
pending colored frames. `Role::Diagnostic` is available for such frontend-owned
annotations. These APIs supply display mechanics; the frontend chooses when a
saved event warrants an annotation and owns persistence and visibility policy.

`Presentation::{Literal, HumanMarkdown, AssistantMarkdown}` lets a trusted
frontend choose formatting independently from the block's role. Use
`push_with_presentation` or `stream_with_presentation`, and their grouped
variants, to show formatted historical content while retaining `Role::History`
labels, colors and visibility. Human Markdown preserves source list markers and
escaped punctuation. Plain views retain the sanitized source in every case.
Changing presentation during a stream starts a new block, as changing its role
or group does. Previews, trimming and background frames retain that choice;
clipped or over-budget Markdown falls back to labelled literal text. Existing
push/stream defaults are unchanged. Group annotations always remain literal,
including when their trusted role normally supports Markdown.

The view retains at most 2 MiB of sanitized text, 4,096 blocks and 16,384 explicit
line breaks after each append. Crossing a limit drops older blocks toward half
those bounds. An oversized surviving block keeps its role and newest UTF-8 text,
with a continuation label and an omission notice. Trimming does not modify the
application journal. Reflow uses assembled Unicode graphemes so streamed chunks
can split a combining sequence or emoji without changing the finished display.
Very narrow rows use the editor's `?` fallback when a grapheme cannot fit.

Markdown supports headings, emphasis, inline/fenced/indented code, lists/tasks,
quotes, tables, raw HTML as text, and visible link/image destinations. Images and
URLs are displayed without downloads or terminal hyperlink protocols. Human
list markers and escaped punctuation stay visible. Tables use Pi-style box
borders, weighted column widths and wrapped cells, with left-aligned values
matching the pinned renderer. Very narrow tables show their raw Markdown;
that fallback also restores original math delimiters. Parsed text is sanitized again after entity decoding.
The frontends honor `NO_COLOR`; the literal renderer always emits plain rows.

Labelled fenced code uses embedded Syntect/two-face grammars and compiled palette
colors for keywords, strings, numbers, comments, functions, types, variables,
operators, punctuation and diffs. Common language names and extensions are
listed in [the embedded inventory](LICENSES/Syntax-languages.tsv). Unknown,
unlabelled and plain-text blocks keep their single code style; language detection
is disabled. Code coloring never executes code or loads grammar/theme files.
Color-disabled rendering skips the highlighter entirely. The saved text and
provider context stay exact, including during partial-fence streaming.

Highlighting accepts blocks up to 32 KiB, 256 lines and 2,048 bytes per line;
larger blocks keep their code style. At most 16,384 spans are retained per block.
A thread-local cache holds at most 64 input/span entries within a 2 MiB accounting
budget, including unknown-language results, so unchanged redraws reuse scopes.
The existing Markdown work/row/grapheme bounds apply after coloring. Grammar
and token/color choices differ from Pi's Highlight.js implementation; broader
theme and exact grammar parity are not claimed. Embedded notices and input
hashes are retained under `LICENSES/Syntax-*` and with the pinned dependencies.

Interactive controllers use `render_markdown_live(width, color)` and include
`Transcript::render_updates()` in their `View::updates` dirty flag. The first
frame keeps complete Markdown text and basic styles; exact syntax colors repaint
when the worker finishes, including while the model is idle. The synchronous
`render_markdown` API remains available for deterministic complete rendering.
Both native Photosorter and the durable example use the live API.

Each transcript lazily owns at most one display worker, one active snapshot and
one replacement snapshot. Repeated changes replace queued work. Source changes,
resize, plain display and `NO_COLOR` discard superseded results; source and width
must match before a colored frame is used. Clearing preserves an idle worker;
dropping the transcript cancels and joins it. Cancellation is checked between
grammar lines and display blocks, and cannot preempt an individual regex call.
The worker receives owned sanitized text and returns rows; it has no model,
journal, filesystem or terminal-input authority. Lexical caching retains its
existing bounds; snapshot and rendered-row storage are additional and bounded
by the retained transcript and formatting limits. `Transcript` keeps `Send + Sync`.

Inline and display mathematics supports Pi's common Unicode symbols, scripts,
fractions, roots, operator limits, matrices and aligned equations. Dollar and
backslash delimiters are recognized outside code and destinations. Unsupported
or incomplete expressions keep their source spelling; literal display keeps
the original formula. Conversion uses native Rust without external renderers
or downloads. It changes display only, leaving journal and provider text exact.

Formatting bounds tree events, nesting, expanded text and rows. On a formatting
limit, the message retains its role and literal source with an explicit notice;
clipped display blocks also remain literal. Image display and broader Pi
grammar/theme/extension parity remain separate work.
Applications add trusted cursor controls and must never feed display rows to
the input parser. The parser and its helper are pinned in both lockfiles; its
HTML emitter, CLI, SIMD and test-generation features are disabled.

## Numbered diff display

The application-neutral `diff::Diff` helper formats Pi's numbered tool-diff
text (`-12 old`, `+12 new`, ` 13 context`). `Diff::parse` returns a complete
immutable display snapshot with typed line kinds and whole-grapheme changed
spans. A single adjacent removed/added pair gets default word-level emphasis;
larger blocks retain line-level colors. Parsed content expands tabs to three
spaces, following the original component. The helper sanitizes terminal controls
before preparing text; it has no file, journal, model or execution authority.

`Diff::render(width, color, &theme)` uses the three semantic `toolDiff*` slots,
existing RGB syntax-color fallbacks or terminal defaults. Trusted frontends
select color/`NO_COLOR` policy. Narrow wrapping preserves whole graphemes and
uses the editor's existing oversized-grapheme replacement. Parsing limits are
32 KiB input, 256 rows, 512 tokens per compared row, 131,072 comparison-work
budget and 256 KiB expanded text. Limits return an error for the complete
input; callers can retain a literal view. Default word comparison can normalize
whitespace in unchanged segments, including the removed row; retain original
source text for exact evidence. This is a numbered display format,
not a unified-patch parser or an instruction to edit files.

```rust
use local_agent_terminal::{diff::Diff, Theme};
let view = Diff::parse("-1 old name\n+1 new name")?;
let rows = view.render(80, false, &Theme::Terminal);
assert_eq!(rows, ["-1 old name", "+1 new name"]);
# Ok::<(), local_agent_terminal::diff::Limit>(())
```

## Optional durable chat example

The `durable-chat` feature selects the sibling provider and core file journal;
it is disabled by default. The example uses a real OpenAI-compatible HTTP/SSE
endpoint and exposes only a bounded `echo` tool. Its application identity,
prompts, schema and public endpoint/model identity bind the saved journal.
The existing parent directory must be owned by the user. Creation refuses an
existing journal; opening uses strict validation without automatic tail repair.

From this package directory, with a local endpoint and staged dependencies:

```sh
cargo run --locked --offline --features durable-chat --example durable_chat -- create /your/owned-dir/session.log http://127.0.0.1:8000/v1 your-model
cargo run --locked --offline --features durable-chat --example durable_chat -- open /your/owned-dir/session.log http://127.0.0.1:8000/v1 your-model
```

If the endpoint needs a token, set `LOCAL_AGENT_API_KEY` in the environment. The
example reads it only for an actual request. It permits loopback/LAN endpoints,
not public remote addresses; there are no implicit model or fixture downloads.
It has no photo, shell, deletion or general file-operation tool. The journal is
the only application output file selected by this example.

Enter sends or steers the current turn; Alt+Enter queues a follow-up; Esc or
Ctrl+C cancels active inference. The example supports `/help`, `/continue`,
`/compact [FOCUS]`, `/name [NAME]`, `/tree [ENTRY_ID]`, `/queue`, `/discard` and
`/quit`. Cancellation retains unsent input. Compaction is explicit and does not
dispatch queued messages. Names wait for workers to release the journal and
remain display metadata outside model messages. Failed saves remain visible in
the queue and cause a failed exit if quitting cannot commit them. Completed
branch continuation makes no request. Reopening retains original journal bytes
and event IDs; only new committed records are appended.

Queued text remains available until its user event is successfully appended to
the journal. Initial input on a new session uses the same acknowledgement path.
Cancellation or an append failure retains the unsaved text for inspection and
retry. Acknowledgements identify the reserved item, so discarding it and typing
identical replacement text cannot remove the replacement. The unsent queue lives
in memory until admission, explicit discard or exit; committed events survive
restart in the journal.

## Development checks and limits

This package owns its own workspace and lockfile. Run:

```sh
cargo test --locked --offline
cargo test --locked --offline --all-features
cargo clippy --locked --offline --all-targets -- -D warnings
cargo clippy --locked --offline --all-features --all-targets -- -D warnings
cargo fmt --all -- --check
```

The workspace retains a pinned local Bit-vec correction for the syntax
renderer. `tests/bit_vec_contracts.rs` checks storage, owned iterator and logical
change flags with independent Boolean-vector oracles and primitive word
boundaries. Keep the workspace patch and its MIT/Apache notices alongside the
other recorded dependency sources; a registry-only substitution drops the fix.

`tests/durable_chat_fixture.py EXAMPLE_BINARY` uses temporary files, actual PTYs,
loopback HTTP and a synthetic credential. It checks interaction and persistence,
not live model or visual accuracy. The project development checker
`scripts/check_standalone_terminal.py` stages recorded sources and authenticated
dependencies, then builds and checks all three generic packages without the
Photosorter checkout, photo SDK or network mounted in its build namespace.
`tests/tty_input.rs` runs bounded actual-PTY fixtures for the opt-in packet path
and the unchanged semantic path. Its ignored child controller is explicitly
invoked by each parent fixture; it is not an uncovered interactive test.

Linux x86-64 is the executed development target. Unix cfgs do not establish
support on other systems. This is an experimental source package with
`publish = false`, not a published or fully audited release. A complete public
frontend/controller API and source/dependency/license review remain pending.
Retain the pinned upstream Pi notices in NOTICE.md and LICENSES/.

The `search` module supplies a cancellable literal index over an entire rendered
document, independent of a viewport. It normalizes original-style whitespace,
uses pinned Unicode 17 simple case folding and returns display-cell segments
and stable match keys. `SearchMatches` keeps compact complete hit ranges and
materializes selected/visible segments on demand. `positions` returns first/last
merged segments; `highlights` projects complete hits onto requested rows and
coalesces scalar matches within a grapheme, giving the selected hit priority.
Exact line/query cache keys
and failed/cancelled update isolation preserve the preceding complete snapshot.
Budgets reject a whole oversized document/query explicitly. This pure library
API has no model, filesystem, journal or terminal-input access. Frontends own
query editors, modal lifetime, input routing, styles and viewport policy.

The `viewport` module supplies deterministic vertical scroll state and scrollbar
geometry. `Options` selects end following, primary/overscroll metadata, hidden/
auto/always policy and hide delay. Callers supply monotonic `Duration` timestamps,
integer dimensions and their existing repaint loop. State changes return repaint
demand; `scroll_by` also returns unused movement for frontend-owned ancestor
routing. `update_layout` retains a pinned top row, follows the end when enabled,
and respects explicit follow suppression at the current end. `poll` expires auto
visibility; active hover/drag holds it. Always reserves a column where possible;
auto overlays without reflow.

`Rect`, `ScrollbarGeometry` and `ScrollbarCell` describe checked coordinates,
rounded thumb placement, track/thumb rows and clamped pointer-to-scroll mapping.
Geometry rejects unrepresentable screen coordinates. Geometry preserves Pi's
floating-point operation order for exact JavaScript integer operands, including
values just below a half-row boundary. Checked integer arithmetic handles
dimensions outside that range. Original equivalence applies to the frozen
representable reference cases, not arbitrary floating-point input.
The module owns no timer task, renderer, mouse parser, TTY, journal, model or
filesystem. Frontends still own painting, clipping rows, physical input, mouse
subscription/restore, persisted policy and scroll routing. Photosorter's current
adapter integrates these responsibilities; the module remains application-neutral.

The pinned Walkdir dependency includes post-order and chained-filter corrections.
`tests/walkdir_contracts.rs` covers the neutral traversal contracts on owned
temporary directories. Its ignored foreign-device case requires an explicitly
provided owned tmpfs fixture; a default ignore is not execution evidence. Preserve
the Walkdir patch/source records and the notices under `LICENSES/Walkdir-*`.

The workspace pins a local `unicode-width` correction for mixed variation-selector
ligature widths. `tests/unicode_width_contracts.rs` supplies application-neutral
regressions. Retain the patch sources and original notices when moving this workspace;
complete package/source/data/rights review remains pending.
