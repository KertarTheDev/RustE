# RustE

RustE is a local-first Rust runtime for tool-using AI agents, with an embeddable
SDK, a configurable CLI, and explicit tool permissions. Use the CLI for a
project of your own, or embed the runtime and provide your own tools and
storage from a Rust application.

[Read this in another language](#languages)

## What you can do

- Choose the workspace, system prompt, model endpoint, and permitted tools in
  a profile. Review its effective permissions in a terminal. Once approved,
  the same profile can run interactively or headlessly.
- Let an agent list, read, and search project files. Enable writes when needed
  and use the workspace journal to undo supported changes.
- Add local MCP tools with filesystem isolation. Direct networking requires
  explicit approval and records connection metadata in a private report.
  Startup, inspection, and approval work offline.

## Quickstart on Linux

Download the Linux x86-64 binary archive and `SHA256SUMS` from
[GitHub Releases](https://github.com/KertarTheDev/RustE/releases). The v0.1.0
binary requires glibc 2.39 or newer and a kernel with `openat2` and procfs.
The built-in tools work without Bubblewrap or slirp4netns.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

Set `model.base_url` and `model.model` in `ruste.toml` to your OpenAI-compatible
inference endpoint and model. For a server on your machine, the base URL could
be `http://127.0.0.1:8080/v1`. Set `RUSTE_API_KEY` in the environment if the
server requires a key. Use `SYSTEM.md` to give the agent its instructions.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Review and approve the profile when prompted. Type a task to get started.
The [user guide](docs/user.md) covers headless runs, undo, and the optional
Bubblewrap and slirp4netns requirements for extensions.

## Embed the runtime

The release's offline SDK includes the library crates, locked dependencies,
and a standalone consumer. From the extracted SDK, use Rust 1.89 or newer
to run the scripted echo without a model server.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Embedding guide](docs/embedding.md) · [Configuration](docs/configuration.md) ·
[Release procedure](docs/release.md)

## Project and support

RustE is MIT-licensed. Pi-derived components retain their copyright and
source references. Third-party dependencies retain their own licenses.

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) ·
[Code of conduct](CODE_OF_CONDUCT.md) · [Security reporting](SECURITY.md) ·
[License](LICENSE) · [Attribution](docs/attribution.md)

## Languages

[العربية](docs/readme/ar.md) · [বাংলা](docs/readme/bn.md) ·
[Deutsch](docs/readme/de.md) · [Español](docs/readme/es.md) ·
[Français](docs/readme/fr.md) · [हिन्दी](docs/readme/hi.md) ·
[Bahasa Indonesia](docs/readme/id.md) · [Italiano](docs/readme/it.md) ·
[日本語](docs/readme/ja.md) · [한국어](docs/readme/ko.md) ·
[Português do Brasil](docs/readme/pt-BR.md) · [Русский](docs/readme/ru.md) ·
[Türkçe](docs/readme/tr.md) · [اردو](docs/readme/ur.md) ·
[Tiếng Việt](docs/readme/vi.md) · [简体中文](docs/readme/zh-CN.md) ·
[繁體中文](docs/readme/zh-TW.md)

The README translations cover installation, basic usage, and embedding.
The linked reference guides are in English.
