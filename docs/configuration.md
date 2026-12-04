# Configuration reference

Choose a UTF-8 TOML profile with `ruste --config PATH COMMAND`. The default
path is `ruste.toml`. Paths inside a profile are resolved relative to the
profile's directory unless absolute. Reserved control paths stay outside tool
authority. Configuration parsing rejects unrecognized fields.

## Profile

| Field | Meaning |
| --- | --- |
| `version` | Required, currently `1` |
| `project` | Required, existing project directory |
| `system_prompt` | Required, UTF-8 file of at most 1 MiB |
| `tools` | Built-in names to enable. The generic default is empty |
| `model` | Required endpoint settings |
| `reviewer` | Optional independent veto settings |
| `audit_model` | Separate audit call settings. Required for a network-enabled tool |
| `read_grants` | Optional named exact files for `read_file` |
| `extensions` | Local MCP stdio processes and their approved tools |

`[model]`, `[reviewer.endpoint]`, and `[audit_model]` use these settings.

| Field | Default and meaning |
| --- | --- |
| `base_url` | Required OpenAI-compatible HTTP or HTTPS base URL |
| `model` | Required model name |
| `api_key_env` | `RUSTE_API_KEY`. Name of an environment variable, never its value |
| `allow_remote` | `false`. The transport permits local/LAN destinations by default. An explicitly allowed remote address requires HTTPS |
| `timeout_seconds` | `60`. An integer from 1 to 300 |
| `max_tokens` | `1024`. Positive and below the context window |
| `context_window` | `16384`. Validated by the provider and runtime |
| `request_limit` | `32` physical model requests per turn. Maximum 128 |

Use `[reviewer] mode = "all"` or `"mutating_and_external"` with a distinct
`[reviewer.endpoint]` authority. The reviewer sees the exact validated call,
declared tool permissions and a bounded excerpt of the user's current request.
The reviewer may veto. Timeouts, malformed replies and mismatched digests
deny the call. Audit requests receive sanitized observations and the declared
tool purpose in a separate, tool-free model request after the turn.

## Built-in tools

| Name | Arguments | Effect |
| --- | --- | --- |
| `list_files` | Optional relative directory `path`, defaults to `.` | List up to 256 entries |
| `read_file` | Relative `path` or `grant:NAME` | Read UTF-8 text and its SHA-256, up to 64 KiB |
| `search_files` | Optional directory `path` and required literal `query` | Bounded search, up to 64 matches |
| `create_file` | `path` and `text` | Create at an unoccupied path under an existing parent |
| `edit_file` | `path`, `text` and `expected_sha256` | Write after validation and journal an undo |

Creation and edits accept at most 64 KiB of UTF-8. The workspace uses Linux
descriptor-relative resolution for paths. Git metadata, configuration, the
prompt, pinned tool code, `.env`, `.ssh`, `.aws` and RustE work data are
protected. Regular single-link files and ordinary directories are supported.

An exact external UTF-8 input can be offered by configured name. Generic path
arguments stay inside the project.

~~~toml
[[read_grants]]
name = "reference"
path = "/home/operator/shared/reference.txt"
~~~

The approval identifies the pinned file; replacing it requires approving the
new effective input. Embedded applications can enforce their own exact read
grants for data such as images.

## Local MCP servers

Example using the generic [echo server](../examples/mcp/echo.py) and
[argument schema](../examples/mcp/echo.json). Replace paths with existing
absolute paths, including the resolved interpreter executable.

~~~toml
[[extensions]]
name = "demo"
program = "/usr/bin/python3.13"
args = ["-I", "/tool/assets/echo"]
assets = { echo = "/path/to/ruste/examples/mcp/echo.py" }

[[extensions.tools]]
name = "echo"
description = "Echo the operator's supplied text"
schema = "/path/to/ruste/examples/mcp/echo.json"
writes = false
~~~

The model-facing name is `demo__echo`. RustE pins the executable and declared
assets at approval, supplies them read-only under `/tool`, and compares the
live MCP input schema to the approved JSON. It supports protocol `2025-11-25`
over stdio, bounded discovery and text or structured JSON results. Register
the tool's object schema with `additionalProperties: false`, optional
`properties` and `required`. Nested arrays, objects, strings, integers,
numbers, booleans, null, enum and the documented size or integer bounds
are supported. Unknown keywords, including references, are refused. Strings
use `maxLength`, arrays use `maxItems`, integers use `minimum` and `maximum`.

Additional extension fields are `environment`, an explicit list of
environment-variable names, and `timeout_seconds`, which defaults to 15 and
has a maximum of 120. Model key variables and loader overrides are excluded
from the extension environment. Interpreter or OS runtime dependencies are
provided by the installed system.

A tool with `writes = true` sees a writable staged `/project`. RustE validates
and commits the diff on success. Staging requires a user-owned project
protected from other writers. The view accepts up to 16,384 regular
single-link files and directories and 512 MiB of file data, all on the same
mount. Unsupported metadata causes refusal. Control files and Git metadata
are excluded. Work over the limit needs a smaller project.
A read-only tool sees a read-only staged workspace.

A global extension may explicitly mount an outside file or directory:

~~~toml
[[extensions.global_paths]]
name = "shared"
path = "/home/operator/shared"
writable = false
~~~

The mount is visible only at `/grants/shared`. Writable mounts for write tools
have real global effects and are disclosed in the launch manifest. These
effects depend on the registered program and are outside project undo.

## Network and privacy

Each extension tool defaults to no network. A direct tool requires
`direct_network = true`, `expected_destinations = ["service.example"]`, and a
configured audit model. Expectations feed audit flags. Approval grants
monitored outbound IPv4 TCP and UDP
for that invocation. DNS questions are classified where visible. Connection
timing and bytes are observed. Encrypted paths and individual HTTPS requests
are opaque. Unexpected DNS names are hashed in the report.

RustE uses an isolated connection path for the extension and has no
telemetry, automatic updater, startup probe, runtime downloads or rendered
link fetches. The observer stops forwarding if it can no longer record.
Reports are stored privately with RustE state and stay out of conversation
journals, exports and later model context. The audit model receives connection
metadata and declared purpose, never protocol payloads, credentials or
headers. Treat its assessment as judgment alongside deterministic flags.

State is held under `$XDG_STATE_HOME/ruste` or `$HOME/.local/state/ruste`.
Use a trusted, user-owned, non-writable-by-others state parent outside the
project and any writable global grants.

If an interrupted write leaves an incomplete final session frame, run
`ruste --config PATH recover --session` with the same profile. The command
validates the committed frames, reports the number of discarded bytes, and
runs offline. A corrupt frame or a different profile binding leaves the saved
journal intact. Use `ruste --config PATH recover` for workspace transactions.
