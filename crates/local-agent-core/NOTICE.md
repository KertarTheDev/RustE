# Attribution and development status

Streaming/orchestration/session behavior, retry error patterns and cache-accounting/pricing estimates are ported from the pinned Pi reference
recorded in `LICENSES/Pi-reference.json` (Pi 0.85.1, commit
`71dca871bc80b6bc97be37f0ca3189399d651fff`). The upstream repository is
https://github.com/earendil-works/pi. Pi copyright and MIT
permission text are retained in `LICENSES/Pi-MIT.txt`. The Photosorter contributions are distributed under the MIT license in LICENSE. Dependency notices are inventoried separately for review.

No code or binary independence implies a completed security or correctness
audit. Generic durable storage, transport and terminal adapters remain separate
work. The example/test memory journal is explicitly volatile.
