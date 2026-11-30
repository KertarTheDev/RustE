# Development terminal notice

The recorded Syntect 5.3.0 patch reports buffered/final-output errors and checks
compressed dump completion. Retain its source modification notice, patch,
LICENSES/Syntect-MIT.txt and Syntect-patch-reference.json. Existing embedded
grammar/default-asset notices and broader rights-review limits remain in force.

The input/editor and terminal behavior were ported from the pinned Pi reference
used by Photosorter. Retain LICENSES/Pi-MIT.txt and Pi-reference.json and the
source attribution in the corresponding files. This package extracts that
existing native implementation without selecting photo tools or HTTP by default.
The Photosorter contributions are distributed under the MIT license in LICENSE.

The shortcut identifier/packet helper and its comparison fixture use the same
pinned Pi key parser, now listed in LICENSES/Pi-reference.json. Native legacy
compatibility and additional function-key/Unicode forms are explicitly recorded
by the generating project's keybinding reference evidence. The checked-in Rust
fixture needs no Node runtime, model, network or development checkout at test time.

The Unicode math renderer, math tables and delimiter/layout behavior are also
adapted from Pi 0.85.1 at the pinned commit. Original mathematical renderer,
component and test sources are retained in the project's pi-math-reference
directory; LICENSES/Pi-reference.json records their hashes. Keep the Pi MIT
notice with this derived implementation and its comparison fixtures.

The width-aware table layout is translated from the same pinned Markdown
component, including weighted column allocation, box borders and narrow raw
fallback. Its source hash and MIT notice are recorded with the existing Pi
references; the rendering comparison fixtures retain their actual source.
Word-token wrapping is adapted from the pinned Pi utilities. CJK script
boundaries use generated Unicode 17.0.0 property data; retain
LICENSES/Unicode-3.0.txt and Unicode-CJK-reference.json. Generation is offline
development tooling and is not part of startup or compilation.

Syntax coloring uses Syntect 5.3.0 (MIT) and two-face 0.5.2+bat-0.26.1
(MIT OR Apache-2.0), with embedded syntax definitions curated by the bat project.
The pure Rust regex features are selected; no embedded theme is used.
Retain LICENSES/Syntect-MIT.txt, two-face-MIT.txt, two-face-APACHE.txt and the
complete grammar acknowledgements in Syntax-grammars.md. Syntax-reference.json
records registry/archive/asset hashes and the explicit regeneration limits.
The source archive also retains two-face's theme pack. Its twelve upstream
credit records are available in LICENSES/Syntax-themes.md. The terminal
continues to use its own palette.

The Fancy-regex path uses the pinned Bit-vec 0.8.0 dependency with local storage,
owned-iterator and logical change-detection corrections. Retain
LICENSES/Bit-vec-MIT.txt, Bit-vec-APACHE.txt and Bit-vec-reference.json with the
workspace's recorded modified dependency source, patch and original reference.
These notices do not select publication licensing or complete the wider audit.

The authenticated Syntect source dependency also contains serialized default
syntax/theme data, although this terminal does not select those defaults at
runtime. Supplemental notices from its pinned generation-source repositories
are retained as LICENSES/Syntect-default-{packages,rust-syntax,inspired-github,
solarized,spacegray}.txt. LICENSES/Syntect-default-reference.json records the
upstream commits, URLs, Git blob IDs and exact notice/content hashes. Preserve
these five files alongside the existing selected-grammar acknowledgements.
LICENSES/Syntect-default-grammar-credits.txt also retains file-specific
comments from the C#, CSS, JavaScript, Makefile and YAML grammar sources.
Source-tree correspondence does not independently regenerate the default packs
or complete asset-rights, attribution or distribution review.

The typed semantic colors and RGB-to-indexed approximation are adapted from the
same pinned Pi coding-agent theme implementation. Its source hash is retained
in LICENSES/Pi-reference.json. The generated Rust comparison data comes from
actual original schema/loader/color-method output on four valid documents and
two explicit modes, frozen by the generating project before native changes.
Retain the existing Pi MIT notice with this implementation and those vectors.

Typed terminal appearance parsing, luminance/environment fallback and query
precedence follow the same pinned Pi release's terminal-colors.ts and theme.ts.
LICENSES/Pi-reference.json binds both source hashes. Independent Rust comparison
data is generated from actual original method output; retain the Pi MIT notice.

Literal rendered-document search follows the pinned Pi alt-screen-search.ts and
utils.ts corpus/segment behavior. The generated comparison fixtures retain actual
original method outputs. Simple case folding uses the pinned Unicode 17.0.0
C/S mappings, compared with the original runtime. Retain LICENSES/Pi-MIT.txt,
Pi-reference.json, Unicode-3.0.txt and Unicode-search-reference.json. Generation
is offline development tooling, with no production download or input file.

Vertical viewport follow/suppression, transient scrollbar timing, width and
geometry follow Pi 0.85.1 scroll-view.ts and layout.ts. Pointer mapping follows
tui-alt-screen.ts. LICENSES/Pi-reference.json binds the complete source hashes;
retain the Pi MIT notice with the generated original-method comparisons.
The native implementation owns no renderer, timer, input or filesystem authority.

The bounded numbered-diff renderer follows the pinned Pi diff.ts component.
Its default word comparison is adapted from jsdiff 8.0.4, copyright Kevin
Decker, under BSD-3-Clause. Retain LICENSES/jsdiff-BSD-3-Clause.txt and
Diff-reference.json alongside the Pi MIT notice. The record identifies original
method output and exact installed source hashes; it does not complete jsdiff
source/license review or implement its general option/callback APIs.

Optional mouse subscriptions, multiplexer selection and focus lifecycle follow
the same pinned tui-alt-screen.ts source recorded in LICENSES/Pi-reference.json.
Retain the Pi MIT notice. The reusable View hook leaves routing and frontend
policy to applications; physical terminal compatibility requires separate checks.

The optional logical-line preview and tool-result comparison fixture follow the
generic fallback in pinned Pi 0.85.1 tool-execution.ts, now recorded in
LICENSES/Pi-reference.json. The fixture contains actual original-method outputs;
retain the Pi MIT notice. The application selects preview limits and shortcuts.
Image/custom renderers and per-tool mouse/header behavior remain outside it.

The pinned Walkdir 2.5.0 source has local post-order and nested-filter corrections.
Retain LICENSES/Walkdir-MIT.txt, Walkdir-UNLICENSE.txt and Walkdir-reference.json
with the recorded modified source, patch and original reference. These records
do not select publication licensing or complete the wider dependency audit.

The pinned Unicode-segmentation 1.13.3 dependency has local cursor-reset and
sentence-hint corrections. Its immutable generated partition fixture is retained
for finite regression controls. Keep LICENSES/Unicode-segmentation-MIT.txt,
Unicode-segmentation-APACHE.txt, Unicode-segmentation-COPYRIGHT.txt and
Unicode-segmentation-reference.json with the modified source, exact patch and
original reference. Original Unicode data/generator and broader rights review
remain separate.

The selected Unicode-width 0.2.2 local correction clears competing variation-selector
flags before retaining ligature state. Its original MIT/Apache and copyright notices
are retained under `LICENSES/Unicode-width-*`; the exact reference is recorded in
`LICENSES/Unicode-width-reference.json`. Broader source/data/rights review remains open.

Unicode 17 data used in the width tables and emoji fixture retains the pinned
Unicode License V3 notice in `LICENSES/Unicode-width-UNICODE.txt`. The data source
and notice hashes are recorded in `LICENSES/Unicode-width-reference.json`.

Flate2 1.1.10 uses the local empty-read/stream-completion correction. Its upstream
MIT and Apache-2.0 texts and source-reference hashes are retained in
LICENSES/Flate2-MIT.txt, LICENSES/Flate2-APACHE.txt and LICENSES/Flate2-reference.json.
