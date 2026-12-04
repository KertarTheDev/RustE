# Changelog

## v0.1.1

- Recover an incomplete final session frame explicitly with `ruste recover --session`.
- Flush validated workspace preimages before moving them to undo storage.

## v0.1.0

- Linux x86-64 CLI with profiles for the workspace, system prompt, model and
  selected tools. Terminal approval binds to the effective profile and is
  reusable in headless runs.
- Project-scoped file tools, reversible workspace writes and recovery for
  interrupted writes. An independent reviewer can veto validated calls.
- Rootless local MCP tools with opt-in direct IPv4 networking and a private
  connection audit. The built-in tools have no sandbox helper requirement.
- Rust SDK with the runtime, file journal, OpenAI-compatible adapter and
  optional terminal library. The offline archive includes locked dependency
  sources and a standalone consumer.

The prebuilt Linux binary requires glibc 2.39 or newer and a kernel with
`openat2` and procfs. The SDK supports Rust 1.89 or newer. The terminal
syntax stack includes an unmaintained bincode dependency.
[Configuration](docs/configuration.md) · [Advisory](https://rustsec.org/advisories/RUSTSEC-2025-0141.html)
