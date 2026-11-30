# Security policy

Test security reports against the latest release. Include the version, OS,
scope of the configured tool, and the smallest reproducible example with
disposable data. Remove credentials, private paths, model prompts, and
connection reports containing private information before sharing.

Use **Report a vulnerability** under the repository's **Security** tab when
available. If the button is unavailable, open a brief issue asking the
maintainers for a private security contact. Share the vulnerability details
through that private conversation. [Repository security](https://github.com/KertarTheDev/RustE/security)

## Security boundaries

RustE trusts the operator, the approved model endpoints, and explicitly
approved global grants. The CLI validates tool calls against the effective
permissions. Workspace writes use a recovery journal. Local MCP tools
require working rootless isolation. Direct network grants are opt-in and
audited at the connection level. The approved network observer records
metadata and keeps its assessment outside the model conversation. HTTPS
request contents are opaque to the observer.
[Permissions and privacy](docs/configuration.md)
