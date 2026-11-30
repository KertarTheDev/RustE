# Development provider notice

This package extracts Photosorter's existing explicit HTTP transport and
connects it to local-agent-core's Pi-derived stream parser. Retain the core's
NOTICE.md and pinned Pi MIT notice when distributing the combined harness.
Retry status/header behavior also references Pi's pinned `provider-retry.ts`;
error patterns reference `retry.ts`, recorded with digests in the core's
LICENSES/Pi-reference.json. The bounded HTTP-date parser is authored here from
RFC 9110's format requirements; no RFC code component is copied.
The five HTTP/TLS patches referenced by this workspace retain their separate
upstream licenses, provenance records and notices. The standalone review bundle
must contain those exact sources; do not silently substitute upstream versions.
The Photosorter contributions are distributed under the MIT license in LICENSE.
