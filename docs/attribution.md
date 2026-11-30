# Attribution

RustE uses the MIT license. The source of the three independent library crates
was extracted from the Photosorter Rust rewrite and retains Pi copyright and
license material. The `local-agent-*-source.json` files record the extracted
inputs. Standalone workspace manifests and documentation can differ from
those source records.

- [MIT license](../LICENSE)
- [Core notice](../crates/local-agent-core/NOTICE.md)
- [Provider notice](../crates/local-agent-openai/NOTICE.md)
- [Terminal notice](../crates/local-agent-terminal/NOTICE.md)

`dependency-sources.json` lists pinned registry source archives, notice files
and build hooks. The local patches in `third_party/` carry their source
notices and provenance records. The vendor directory in the offline SDK
retains every registry package's license. The terminal's syntax definitions
have individual credit records in its license directory and the bundled
two-face acknowledgements.
