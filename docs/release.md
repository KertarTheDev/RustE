# Qualify and publish RustE

The first release uses GitHub and Linux x86-64. Keep Cargo registry
publication disabled. Select a commit and verify the exact binaries,
docs and SDK archive. Run the minimum Rust 1.89 SDK checks, default and
all-feature suites, Clippy, formatting, Rustdoc and downstream workflows
using locked offline inputs. Use disposable directories and controlled
loopback model fixtures.

Stage locked packages explicitly in development, or start from a verified
SDK. The source repository excludes the staged package directory.

~~~sh
cargo --config net.offline=false vendor --locked --versioned-dirs \
  --sync examples/consumer/Cargo.toml vendor
python3 -B scripts/package.py /your/new/empty/candidate-directory
~~~

The packager builds from the clean standalone commit and compares the
registry package checksums, file hashes and license notices. Each archive
contains `RELEASE.json` with the commit, compiler, binary checksum and
the glibc version required by the released ELF. Use `SHA256SUMS` to verify
the two archives.

Verify a clean binary receiver, the quickstart, an independently extracted SDK
consumer and artifact hashes. Test terminal approval and headless reuse,
hostile calls, private reports, workspace recovery, and failure of optional
isolation or observation. Qualification for direct networking requires a
TAP-capable Linux host and an end-to-end monitored fixture. Check egress
attempts from the exact candidate, including failed attempts. The release
record distinguishes executed cases, platform evidence and remaining limits.

Review licenses and applicable advisories for the exact input graph. Confirm
the public source selection contains no credentials, runtime state, personal
collections or original Photosorter history. Preserve the pinned notices and
third-party patches. Attach the binary kit, vendored SDK and `SHA256SUMS` to the
same commit.

Push the reviewed standalone source and CI to the RustE repository. Confirm
the exact commit passes hosted CI. Create a draft release for that commit and
verify the uploaded downloads against the local checksums before publishing it.
The repository owner controls visibility. After publication, verify the public
clone and release downloads from a detached directory.
