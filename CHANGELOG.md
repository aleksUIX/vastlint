# Changelog

All notable changes to vastlint are documented here.
Versions follow [Semantic Versioning](https://semver.org/).
GitHub Releases: <https://github.com/aleksUIX/vastlint/releases>

---

## [Unreleased]

- **`vastlint-cli` moved to [vastlint-tools](https://github.com/aleksUIX/vastlint-tools).** This repository keeps the engine, FFI, ABI, WASM, NIF and gRPC server. CLI tags in the tools repository publish the crate, binaries, container image and Homebrew formula. The gRPC conformance test remains here and runs when `VASTLINT_BIN` or a `vastlint` binary on `PATH` is available.

## [0.18.1] - 2026-12-28

### Dependencies

- Refresh `tokio`, `quick-xml`, `js-sys`, and `mimalloc` lockfile pins.

## [0.18.0] - 2026-12-27

### Wrapper inspection preserves query parameters

Inspection now decodes XML references across text and CDATA segments. An empty `VASTAdTagURI` no longer picks up the next impression pixel. Duplicate URI fields leave the next hop unset. Inspection observes the parser’s document size, element count and depth limits.

Inspection reads embedded VAST ads in VMAP, recognizes DAAST audio redirects and counts legacy verification trackers in VAST 2.0, 3.0 and 4.0. VMAP break trackers and private extension events stay out of ad counts. A JSON-escaped VAST response must decode to well-formed XML before inspection returns a redirect.

### Repairs preserve unrelated XML

HTTPS upgrades target the leading scheme in supported URL fields. The fixer leaves namespace declarations, comments, redirect parameters and inline HTML intact. It removes `conditionalAd` only from `Ad` start tags and leaves malformed XML unchanged.

### Validation catches more malformed responses

- [`VAST-2.0-root-unknown-child`](https://github.com/aleksUIX/vastlint/blob/v0.18.0/docs/vast-root-children.md) flags misspelled elements such as `Ads` directly under `VAST`. The catalog now contains 248 rules.
- The existing ad response rule catches two `InLine` or two `Wrapper` children in one ad. An empty wrapper URI produces a single URL error.
- Foreign attributes no longer satisfy required VAST attributes. Embedded SIMID HTML uses the namespace of its own VAST document inside VMAP.
- Character references preserve internal whitespace in durations and other values. HTTP warnings recognize mixed-case schemes.

### Validation reuses path buffers

On macOS arm64, validation of the 170 XML fixtures took 4.56 ms per pass on 0.17.0 and 4.36 ms on 0.18.0. That is 4.5% less time and 17.9% fewer allocation calls. The single wrapper fixture took 24.1% less time to inspect and 23.8% less time to repair. The DAAST fixture took 5.5% more time to validate. These are local medians from 128 paired batches per workload across four release-mode runs.

## [0.17.0] - 2026-12-21

### VAST 4.4.1 adds inline SIMID HTML

VASTlint now accepts one non-empty `HTMLResource` inside a SIMID `InteractiveCreativeFile` in Linear and NonLinear ads. Keep `version="4.4"` in the XML. Existing HTTPS URLs and HTML data URIs remain supported.

The new `VAST-4.4-simid-payload` error catches conflicting forms, empty or duplicate inline children and malformed payloads. A URL beside an empty child is still a conflict. Supply a URI alone or a single child containing CDATA or XML-escaped HTML. VASTlint checks the XML without executing the HTML.

VAST 4.4 is published. `VastVersion::is_draft()` now returns false for 4.4. The existing version notice explains that both schema releases use the same declaration.

[IAB release](https://github.com/InteractiveAdvertisingBureau/VAST/releases/tag/v4.4.1) · [SIMID implementation note](https://github.com/InteractiveAdvertisingBureau/VAST/blob/v4.4.1/VAST_4.4.1_SIMID_implementation_note.md)

## [0.16.12] - 2026-12-21

### Changed

- **`tokio` 1.54.1 → 1.54.2**, **`tonic` / `tonic-prost` / `tonic-prost-build` / `tonic-health` / `tonic-reflection` 0.14.10 → 0.14.11**: dependency updates.

## [0.16.11] - 2026-12-14

### Changed

- **`serde` 1.0.229 → 1.0.230**, **`tonic` / `tonic-prost` / `tonic-prost-build` / `tonic-health` / `tonic-reflection` 0.14.9 → 0.14.10**: dependency updates.

## [0.16.10] - 2026-12-09

### Changed

- **`serde_json` 1.0.154 → 1.0.157**: security fix for RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659.

## [0.16.9] - 2026-12-09

### Changed

- **`http` 1.5.0 → 1.6.0**, **`sha2` 0.11.2 → 0.11.3**: dependency updates.

## [0.16.8] - 2026-11-30

### Changed

- **`sha2` 0.11.1 → 0.11.2**: dependency update.

## [0.16.7] - 2026-11-23

### Changed

- **`url` 2.5.8 → 2.5.9**: security fix for RUSTSEC-2026-0592 (stack overflow in `Url::origin()` on nested `blob:` URLs).
- **`regex` 1.13.1 → 1.13.2**, **`clap` 4.6.7 → 4.6.9**, **`apache-avro` 0.22.0 → 0.23.0**: dependency updates.

## [0.16.6] - 2026-11-17

### Changed

- **`prost` 0.14.4 → 0.14.6**, **`toml` 1.2.0+spec-1.1.0 → 1.2.1+spec-1.1.0**: dependency updates.

## [0.16.5] - 2026-11-10

### Changed

- **`toml` 1.1.8+spec-1.1.0 → 1.2.0+spec-1.1.0**, **`js-sys` 0.3.106 → 0.3.107**: dependency updates.

## [0.16.4] - 2026-11-02

### Changed

- **`tonic` / `tonic-prost` / `tonic-prost-build` / `tonic-health` / `tonic-reflection` 0.14.6 → 0.14.9**, **`js-sys` 0.3.104 → 0.3.106**: dependency updates.

## [0.16.3] - 2026-11-01

### Changed

- **`pulldown-cmark` 0.13.4 → 0.13.6**: fixes RUSTSEC-2026-0414 (exponential event growth with `ENABLE_WIKILINKS`).

### Changed

- **Applications moved to [vastlint-tools](https://github.com/aleksUIX/vastlint-tools).** The Chrome and VS Code extensions, the MCP server, the `vastlint-client` and `vastlint-react` runtimes, the application examples and the agent integration manifests now live in their own repository with their own release tags and marketplace pipelines. Their development history was carried over with the original authors and dates. This repository keeps the engine, CLI and daemon, FFI, ABI and WASM builds, NIF, gRPC server and binding synchronization. The hosted MCP endpoint, the extension identities and the MCP Registry name are unchanged.
- **`vastlint-mcp` is no longer a workspace member.** The MCP smoke test, extension smoke jobs and marketplace publication run in the tools repository, which consumes published engine releases. The `chrome/`, `vscode/` and `crates/vastlint-mcp/` directories keep a README that points to the new location.

## [0.16.2] - 2026-10-26

### Fixed

- **Release artifacts carry the release version.** The FFI (`libvastlint`) and Erlang NIF builds now stamp the git tag into the crate version like the crates, binaries and wasm builds already did. The v0.16.1 `vastlint-ffi-*` tarballs report `0.16.0` from `vastlint_version()` and are refused by vastlint-go v0.16.3; use this release's tarballs with vastlint-go v0.16.4 or later.
- Crate and package versions are synced in the release commit again.

## [0.16.1] - 2026-10-26

### Changed

- **`tokio` 1.53.3 → 1.54.1**, **`rmcp` 3.5.1 → 3.7.0**: dependency updates.

## [0.16.0] - 2026-10-25

### Added

- **mimalloc is an optional default feature of `vastlint-ffi`**: hosts that embed the library in a process with its own allocator strategy build with `--no-default-features` and get the system allocator; the default is unchanged.
- **wasm engine module as a release asset**: `vastlint-abi-vX.Y.Z.wasm` with its SHA-256, built from the `vastlint-abi` crate with the release-wasm profile and simd128, for runtimes such as wazero. The release workflow now feeds it to vastlint-go, which embeds the module and pins its checksum, in place of the prebuilt static libraries it used to carry.
- **`input_status` on `ValidationResult`**: `supported`, `unsupported` or `malformed`, decided independently of rule severity overrides, so callers can tell "not VAST" from "VAST with findings". Rust callers that construct `ValidationResult` literals gain one field.
- **`vastlint_core::json`**: the one JSON writer for result documents, the rule catalog and error documents, shared by the FFI library and the new ABI crate. Result documents gain `document_type` and `input_status`; existing fields are unchanged.
- **`vastlint-abi` crate**: plain C-ABI exports of the engine for WebAssembly runtimes without a JavaScript host (wazero, Chicory). Length-prefixed buffers, text rule overrides, strict about unknown rule ids and levels. Not published to crates.io; the build artifact is the wasm module.
- **`vastlint_core::find_rule(id)`**: catalog lookup built once per process, used by the FFI and ABI rule-override parsers instead of rebuilding an index on every call.
- **`vastlint_rules_json()` FFI export**: the rule catalog with default severity, source and revenue-impact flag, for bindings to validate configuration and hash the catalog they run.

### Changed

- **npm wasm build passes the module's feature set to wasm-opt** (bulk memory, nontrapping float-to-int, sign extension, mutable globals, reference types, multivalue), which current Rust toolchains enable for wasm32 by default and the bundled wasm-opt otherwise rejects. CI now runs the wasm-pack build on every pull request.
- **Parser rejects malformed XML and bounds resource use** (from #170): unclosed or multiple roots, duplicate or malformed attributes, undefined entities and invalid XML 1.0 characters now produce the parse-error finding instead of a verdict. Limits: 4 MiB input, 128 element levels, 100,000 elements. DOCTYPE and XML 1.1 are unsupported. The whole-document character check scans bytes rather than decoding characters, which keeps the cost of the new checks to about 15 percent on a corpus of real tags instead of 40 percent. See `docs/parser-safety.md`.
- **FFI panic guard**: `vastlint_validate` and `vastlint_validate_with_options` catch a Rust panic and return NULL instead of unwinding into the host process.
- **Release profile**: fat LTO, one codegen unit and stripped symbols for every release artifact. The native static library drops from 21 MB to about 7 MB on disk and about 1 MB of linked code.
## [0.15.3] - 2026-10-21

### Security

- Update VS Code publishing dependencies to Open VSX CLI 1.3.0 and patched redirect handling. Remove the obsolete Markdown and glob dependency chains.
- Replace the Chrome asset-copy plugin with Node filesystem operations. Cover packaged runtime assets and repeated watch-mode HTML updates with an integration test.
- Update all three Vite examples to 6.4.5 and audit runtime and development JavaScript dependencies in CI.
- Use maintained Node 24 for release tooling.

### Fixed

- Preserve active playback state during client readiness checks so pause and resume tracking events are dispatched.

---

## [0.15.2] - 2026-10-21

### Fixed

- **`rustls-webpki` 0.103.14 → 0.103.16**, **`webpki-roots` 1.0.9 → 1.0.10**: address RUSTSEC-2026-0382 and RUSTSEC-2026-0381 (emSign distrusted intermediate certificates).

---

## [0.15.1] - 2026-10-20

### Fixed

- **`rustls` 0.23.45 → 0.23.46**, **`sha2` 0.11.0 → 0.11.1**, **`tokio` 1.53.2 → 1.53.3**, **`rustler` 0.38.0 → 0.39.0**, **`serde_json` 1.0.151 → 1.0.154**: dependency updates.

---

## [0.15.0] - 2026-10-13

### Added

- Validate supplied CTV Addendum 2024 extensions for UniversalAdId, Mezzanine, InteractiveCreativeFile and Icon at their specified VAST 2.0/3.0 locations. Support the richer SIMID creative-extension encoding on VAST 4.x, including CDATA HTMLResource, HTML data URIs and AdParameters.
- Validate explicit creativeId/mediaFileId bindings within the same ad, surface implicit first-creative binding as info on multi-creative ads, and validate Icon regs as 0 or 1 on native and extension encodings. Optional addendum features remain optional.
- Twelve addendum rules are catalogued separately with RuleSource::CtvAddendum2024. The gRPC RuleSource enum gains the additive value RULE_SOURCE_CTV_ADDENDUM_2024 = 15. Rust callers with exhaustive RuleSource matches need a new `CtvAddendum2024` arm.

### Fixed

- Recognized addendum payloads no longer trigger misplaced-element warnings or raise the inferred native VAST version.
- OMID AdVerifications extensions on VAST 2.0, 3.0 and 4.0 use the VAST 4.1 content model. Arbitrary vendor extension payloads are no longer scanned for verification semantics. The existing native browserOptional advisory is preserved; legacy OMID extensions follow the 4.1 model where the attribute is optional.
- UniversalAdId extension checks accept `unknown` IDs with blank registries and named registries such as `googlevideo` and `AmazonDSP`. Missing registry attributes, blank registries for actual IDs and malformed registry values still produce findings.

---

## [0.14.5] - 2026-10-13

### Fixed

- **`tokio` 1.53.1 → 1.53.2**, **`rmcp` 3.5.0 → 3.5.1**, **`protox` 0.9.1 → 0.10.0**, **`toml` 1.1.6 → 1.1.8**: dependency updates.

---

## [0.14.4] - 2026-10-13

### Fixed

- **`quinn-proto` 0.11.16 → 0.11.19** (RUSTSEC-2026-0338, RUSTSEC-2026-0339, RUSTSEC-2026-0340, RUSTSEC-2026-0341, RUSTSEC-2026-0342): transitive dependency advisories.

---

## [0.14.3] - 2026-10-09

### Fixed

- Empty VAST 2.0 responses are valid under the IAB VAST 2.0.1 XSD. The obsolete `VAST-2.0-root-has-ad-or-error` rule is removed. Empty VAST 2.0 and later responses now validate as no-ad results.

---

## [0.14.2] - 2026-10-09

### Fixed

- Empty VAST 3.0 and later responses are valid no-ad responses. The validator no longer reports `VAST-2.0-root-has-ad-or-error` for them. VAST 2.0 behavior is unchanged.

---

## [0.14.1] - 2026-10-05

### Changed

- Bump `rmcp` from 3.4.1 to 3.5.0 (MCP server dependency).

---

## [0.14.0] - 2026-10-03

Line and column numbers are computed with a cursor that scans each byte once. Findings are unchanged: same rule, path, line, and column. The old scan restarted at byte 0 for every element, so a pod or a tracker-heavy tag grew with the square of its size.

On an Apple M4 release build, a 200-ad pod (117 KB) went from 35 ms to 1.8 ms, and a synthetic 10 MB pod went from 9.2 minutes to 361 ms. Across 2,254 production tags the median was already under 0.05 ms. The slowest of those, 58 KB, went from 27.7 ms to 0.39 ms.

### Changed

- `parse` keeps a line cursor (`pos`, `line`, `line_start`) and counts newlines only from the previous element. An offset behind the cursor rescans from byte 0.

---

## [0.13.13] - 2026-10-03

### Fixed

- Plain Node `import { validate } from "vastlint"` no longer throws `ERR_UNKNOWN_FILE_EXTENSION .wasm`. The `node` export condition loads the CommonJS WASM build through `index.node.mjs`. Bundlers still get the static `.wasm` import.

---

## [0.13.12] - 2026-09-30

### Added

- `VAST-2.0-json-escaped` (error). A document whose `<VAST version>` quotes are still JSON escapes is unescaped before the other checks, and reported once. The missing-attribute pile from `version=\"3.0\"` is the escape, not fifty absent attributes.
- `VAST-2.0-mediafile-image` (warning). A Linear `<MediaFile>` whose type is `image/*` cannot play, so quartiles and complete will not fire.
- `VAST-2.0-duration-zero` (warning). A `<Duration>` of `00:00:00` matches the format and still cannot fire quartiles or complete.

### Changed

- `VAST-4.1-tracking-event-value` names the event in the path, and says which VAST version added `playerExpand`, `playerCollapse`, `loaded`, `interactiveStart`, and the VAST 3.0 events when the document declares an earlier version.

---

## [0.13.11] - 2026-09-30

### Changed

- Bump `rmcp` 3.4.0 to 3.4.1.
- VS Code extension build chain: `fast-uri` 3.1.6 to 3.1.7 (GHSA-7p8r-x3mc-p8w7, high).

### Fixed

- Ecosystem smoke: authenticate GitHub API calls when resolving the VSCodium release tarball (avoids 403/429 rate limits on scheduled runs).

---

## [0.13.10] - 2026-09-22

### Added

- Claude Code plugin: skills `validate-vast` and `inspect-vast`, agent `vast-tag-reviewer`, and hosted MCP in `.mcp.json` at the plugin root.
- `Dockerfile.mcp`, a `FROM scratch` stdio image for `vastlint-mcp` (Glama release and local MCP clients). CI builds it on every pull request.

### Changed

- Restore the stock Apache-2.0 `LICENSE` text so GitHub licensee (and Glama) detect Apache-2.0. Copyright stays in `NOTICE`.
- Bump `rmcp` 3.3.0 to 3.4.0.
- Bump `clap` 4.6.6 to 4.6.7.
- Bump `@vscode/vsce` 3.9.2 to 4.0.0.

---

## [0.13.9] - 2026-09-14

### Changed

- Bump `rmcp` 3.2.0 to 3.3.0.
- Bump `toml` 1.1.5+spec-1.1.0 to 1.1.6+spec-1.1.0.
- Bump yanked `chacha20` 0.10.1 to 0.10.2.

### Security

- Bump `rustls` 0.23.43 to 0.23.45 (RUSTSEC-2026-0285).

---

## [0.13.8] - 2026-09-07

### Changed

- Bump `rmcp` 3.1.4 to 3.2.0.
- Bump `toml` 1.1.4+spec-1.1.0 to 1.1.5+spec-1.1.0.

---

## [0.13.7] - 2026-09-03

### Changed

- Bump `quick-xml` 0.41.0 to 0.42.0; port `inspect.rs` and `parse.rs` onto the 0.42 string API.

### Security

- VS Code extension build chain: `fast-uri` 3.1.5 to 3.1.6 (GHSA-7p8r-x3mc-p8w7, GHSA-4c8g-83qw-93j6, high).

---

## [0.13.6] - 2026-08-28

### Chrome extension

- Popup **Website** button opens vastlint.org. Pasting XML or a tag URL into
  the popup textarea opens the hosted tester with the tag already in the editor
  (`#vast=` fragment, or `?url=` for http(s) tags). Tags too large for a share
  link still open the local analysis tab.
- Popup points to the full analysis studio (`vastlint.org/tester`) and SIMID
  studio on the Next-Gen VAST Tester.

### Changed

- Patch tags skip the production approval gate; minor and major still wait.

---

## [0.13.5] - 2026-08-24

### Changed

- Bump `rmcp` to 3.1.4.

### Security

- Bump `h2` to 0.4.18 (RUSTSEC-2026-0258).

---

## [0.13.4] - 2026-08-21

**SIMID auto-fix.** Catalog stays at 232. `vastlint fix` now repairs the one-legal-form
SIMID XML defects. `javascript:` URLs and an existing `type` MIME stay manual.

### Changed

- `vastlint fix` now repairs SIMID near-miss `apiFramework` to `SIMID`, true-intent
  `variableDuration` (`yes`, `1`, `True`) to `true`, missing SIMID `type="text/html"`,
  and credits SIMID HTTP upgrades including `HTTP://`. `javascript:` URLs and an
  existing `type` MIME are left alone.
- `<IFrameResource>` under `<NonLinear>` accepts `type` and `apiFramework`
  (SIMID 1.1 §3.5.1). Those attributes no longer fire `VAST-2.0-unknown-attribute`.

---

## [0.13.3] - 2026-08-21

**Four SIMID XML leftovers.** Catalog 228 to 232. A tag that validated clean on
0.13.2 can report findings here if `apiFramework` is a near-miss (`simid`,
trailing space), the creative URL is `HTTP://` / `javascript:` / `file:`, a
`data:` URI is not HTML, a 4.2+ linear SIMID omits `interactiveStart`, or a
linear SIMID ships a Mezzanine with only a streaming MediaFile.

### Added

- `SIMID-1.0-simid-apiframework-case` (warning). `apiFramework` must be exactly
  `"SIMID"` per SIMID §5. Near-miss values still get the type and URL checks.
- `SIMID-1.0-simid-url-data-html` (error). VAST 4.3 allows `data:` URIs; SIMID
  §3.1 still requires an HTML document, so `data:text/javascript` is rejected.
- `SIMID-1.0-simid-interactive-start` (info). VAST 4.2+ linear SIMID without an
  `interactiveStart` tracker.
- `SIMID-1.0-simid-ssai-no-client` (info). Linear SIMID with a `<Mezzanine>` and
  no progressive `<MediaFile>`: a stitcher cannot run the iframe.

### Changed

- `SIMID-1.0-simid-url-https` and `SIMID-1.1-iframe-simid-url-https` now reject
  case-insensitive `http://` plus `javascript:`, `file:`, `ftp://`, and `ws://`.

---

## [0.13.2] - 2026-08-17

**Partner tallies on the gRPC sidecar.** No rule changes; the catalog stays at
228 and any tag that validated on 0.13.1 validates identically here.

### Added

- `vastlint_grpc_verdicts_total{caller,valid}` and
  `vastlint_grpc_findings_total{caller,rule_id,revenue_impact}` on `/metrics`.
  `x-vastlint-caller` is the partner name. Empty or junk becomes `anonymous`;
  more than 256 distinct ids collapse to `other`. Independent of the Avro
  results stream.
- Grafana dashboard and `docker compose --profile pipeline` in
  `deploy/pipeline/`. The k8s starter manifest carries Prometheus scrape
  annotations.

---

## [0.13.1] - 2026-08-17

**SIGTERM on the gRPC server, plus dependency maintenance.** No rule changes;
the catalog stays at 228 and any tag that validated on 0.13.0 validates identically
here.

### Fixed

- `vastlint-grpc` now exits on SIGTERM as well as SIGINT, so Kubernetes can
  stop the process. The starter manifest also carries a liveness probe and
  resource bounds.

### Changed

- `sha2` 0.10 to 0.11 (catalog digest).
- `apache-avro` 0.21 to 0.22. Event encoding uses `GenericDatumWriter` /
  `GenericDatumReader`.
- `github/codeql-action/upload-sarif` 4.37.6 to 4.37.7.

---

## [0.13.0] - 2026-08-15

**Five new schema rules.** A tag that validated clean on 0.12.1 can report
findings here if it puts junk inside `<AdVerifications>`, `<Verification>` or
`<ViewableImpression>`, sets a Wrapper boolean to something other than
`true`/`false`/`1`/`0`, or puts a non-integer in `<Expires>`. Catalog: 223 to
228.

The walker also stops two false positives it had been sitting on: `<Expires>`
was reported as an unknown InLine child, and `<Pricing>` as an unknown Wrapper
child. Both are in `vast_4.2.xsd`.

### Added

- `VAST-4.0-adverifications-unknown-child` (error). `<AdVerifications>` may
  only contain `<Verification>` elements.
- `VAST-4.0-verification-unknown-child` (error). `<Verification>` children are
  `<JavaScriptResource>`, `<ExecutableResource>`, `<TrackingEvents>` and
  `<VerificationParameters>`.
- `VAST-4.0-viewableimpression-unknown-child` (error). `<ViewableImpression>`
  children are `<Viewable>`, `<NotViewable>` and `<ViewUndetermined>`.
- `VAST-4.0-wrapper-bool-attr` (warning). `followAdditionalWrappers`,
  `allowMultipleAds` and `fallbackOnNoAd` are `xs:boolean`.
- `VAST-4.1-expires-integer` (warning). `<Expires>` is an integer number of
  seconds until the ad response should be refetched.

`<Category>` and `<BlockedAdCategories>` are now walked as text-only with
`authority`, so a nested child fires `VAST-2.0-text-only-element` and a stray
attribute fires `VAST-2.0-unknown-attribute`.

### Fixed

- A legal `<Expires>` no longer fires `VAST-2.0-inline-unknown-child`.
- A legal `<Pricing>` on `<Wrapper>` no longer fires
  `VAST-2.0-wrapper-unknown-child`. `Pricing` lives on `AdDefinitionBase_type`,
  which Wrapper extends.

---

## [0.12.1] - 2026-08-15

**Dependency maintenance only.** No rule changes, no behaviour changes; the
catalog stays at 223 and any tag that validated on 0.12.0 validates identically
here.

### Security

- `nanoid` raised to 3.3.18 in the Vite example lockfiles, closing
  GHSA-2v37-7h3g-55p8 (infinite loop when `customAlphabet` / `customRandom` is
  given size 0). The package reaches this repo only as a transitive Vite
  dependency of the example apps, so exposure was limited to local demo
  tooling, never to shipped code.

### Changed

- Cargo.lock refreshed within existing semver: `rustls` 0.23.37 to 0.23.43,
  `hyper` 1.9.0 to 1.11.0, `wasm-bindgen` 0.2.117 to 0.2.127, `rmcp` 3.1.1 to
  3.1.2, plus related TLS/QUIC/ICU patches.
- Docker builder image `rust:alpine` digest moved to the current
  `rust:alpine` index (Rust 1.97.1, Alpine 3.24.1).
- `esbuild` 0.28.1 to 0.28.2 (VS Code and Chrome, dev only).
- `ovsx` 1.1.0 to 1.1.1 and `@types/node` 26.1.2 to 26.2.0 (VS Code
  publishing, dev only).

---

## [0.12.0] - 2026-08-14

**Adds a gRPC surface.** No rule changes and no behaviour changes to existing
surfaces; the catalog stays at 223 and any tag that validated on 0.11.8
validates identically here. The minor bump is for the new crate and the new
wire contract, not for anything that moved underneath existing callers.

### Added

- **`openadtech.vastlint.v1` wire contract**, in `proto/`. Hand-written rather
  than generated from the Rust types, so the Rust API can move within a minor
  release without dragging consumers with it. Two decisions are argued in the
  file itself: rule IDs are strings rather than a proto enum, with a stability
  policy (IDs permanent and never reused, rules deprecate rather than
  disappear, `ListRules` for discovery) that is what makes the string safe to
  depend on; and every response carries `Provenance`, since a verdict is only
  reproducible against the ruleset that produced it.
- **`vastlint-grpc`**, a gRPC server exposing `Validate`, `Fix`, `ListRules`,
  and a bidirectional `ValidateStream`. Server reflection on v1 and v1alpha,
  `grpc.health.v1`, and client deadlines honoured from `grpc-timeout`.
- **Ingress control** on that server: adaptive AIMD concurrency limiting that
  sheds to `RESOURCE_EXHAUSTED` rather than queueing, a per-caller token
  bucket, request size caps enforced at the decoder, and Prometheus metrics on
  a separate port so they stay scrapeable when the main port is saturated.
  Measured with a load harness: p999 improves 6.1x at offered concurrency 128
  (47.42ms to 7.79ms) for 5 to 7% of goodput and 2.4% of requests refused.
  Below capacity the limited and unlimited curves are within noise. Method,
  full ramp, and the published SLO are in `crates/vastlint-grpc/LOAD-TEST.md`.
- **An Avro schema for validation events**, in `schemas/`, with BACKWARD
  compatibility enforced by tests on every commit rather than only by a
  registry at registration time. No broker client ships: events are encoded and
  discarded unless a `Sink` is implemented.
- **`Dockerfile.grpc`**, a `FROM scratch` image for the server, published
  alongside the CLI image from the existing tag-gated pipeline.

### Changed

- `vastlint_core::VERSION` is now public, so callers reporting a verdict to
  someone else can record which engine produced it.

### CI

- `buf lint`, `buf format`, and `buf breaking` against `main` now run on every
  pull request, so backward compatibility of the wire contract is a machine
  check rather than a review convention.
- Both Docker images are built on every pull request. Previously nothing built
  them outside a release, so a broken Dockerfile surfaced during publishing.
- A conformance test requires the CLI and the gRPC surface to report the same
  verdict, counts, findings, and ordering for the same document. Presentation
  may differ between them; meaning may not.

---

## [0.11.8] - 2026-08-10

**Dependency maintenance only.** No rule changes, no behaviour changes; the
catalog stays at 223 and any tag that validated on 0.11.7 validates identically
here.

### Security

- `js-yaml` override raised to 4.3.1, closing GHSA-5p4m-2wfm-xmqj (quadratic CPU
  consumption resolving `!!omap`). The package reaches this repo only as a
  transitive `@vscode/vsce` dev dependency, so exposure was limited to
  extension packaging, never to shipped code.

### Changed

- `clap` 4.6.4 to 4.6.6, `rmcp` 3.0.1 to 3.1.1.
- `ovsx` 1.0.2 to 1.1.0 (VS Code publishing, dev only).
- CI actions: `github/codeql-action/upload-sarif` 4.37.4 to 4.37.6,
  `actions/attest-build-provenance` 4.1.1 to 4.2.2, `Swatinem/rust-cache` 2.9.1
  to 2.9.2, and `dtolnay/rust-toolchain` moved to a newer pinned commit.

---

## [0.11.7] - 2026-08-09

**One new rule for a class nothing was checking: elements that repeat where the
spec allows one.** A tag that validated clean on 0.11.6 can report findings
here. Catalog: 222 to 223.

### Added

- `VAST-2.0-duplicate-singular-element` (error). Every VAST schema from 2.0 to
  4.2 caps children such as `<AdSystem>`, `<AdTitle>`, `<AdServingId>`,
  `<VASTAdTagURI>`, `<Duration>` and `<ClickThrough>` at one occurrence per
  parent. Nothing here had ever counted them, and a repeat is genuinely
  ambiguous: two `<VASTAdTagURI>` in a wrapper do not say which chain hop the
  player should follow, and two `<Duration>` in a `<Linear>` do not say how long
  the ad is.

  The gap was invisible while the XSD covered it. `vast_4.4.xsd` wraps
  `vastInLine_type` and `vastWrapper_type` in
  `<xs:choice minOccurs="0" maxOccurs="unbounded">`, which drops cardinality for
  every child it contains, so on a 4.4 document neither the schema nor this
  validator noticed. Reported upstream as IAB VAST issue #58 with a fix in PR
  #59; the rule stands regardless of how that lands, because the prose has
  required these cardinalities since 2.0.

  Forty (parent, child) pairs, derived from `vast_4.2.xsd` rather than by hand,
  dispatched through the element walker so a container is covered wherever it
  appears. Verified against the full IAB `VAST_Samples` corpus and every fixture
  in this repo: 196 files, zero false positives. A guard test fails the build if
  the rule ever fires on a fixture not named `err_duplicate_*`.

### Changed

- Rule count corrected across the surfaces that had drifted: `ROADMAP.md`,
  `docs/tutorial.md`, `docs/mcp-agentic.md`, the `vastlint-core` crate
  description, the MCP `server.json`, and the Chrome, VS Code and npm package
  manifests all quoted 220 against a catalog of 222.

---

## [0.11.6] - 2026-08-05

**Two new rules and one newly-reachable existing rule.** A tag that validated
clean on 0.11.5 can report findings here: `<Duration>` is now format-checked
under `<NonLinear>`, and QR geometry without an image is reported. Catalog:
220 to 222.

### Added

- `VAST-4.4-qrcode-missing-image-url` (warning). The mirror of
  `-missing-scan-url` for the other asset. Geometry tells the platform where to
  draw a QR code and how big; without `<QrCodeImageUrl>` there is nothing to
  draw. Like every rule in that group it comes from the guidance rather than the
  XSD, which requires none of the four QR children (they sit in an unbounded
  choice with `minOccurs="0"`).
- `VAST-3.0-adparameters-xmlencoded-value` (warning). `xmlEncoded` is a boolean
  that nothing had ever looked at, so `xmlEncoded="yes"` validated clean. The
  player reads it to decide whether to XML decode the payload before handing it
  to VPAID or SIMID, and a value it cannot parse means it guesses. Accepts
  `true`, `false`, `1` and `0`, case-insensitively.

### Fixed

- **`<Duration>` is format-checked under `<NonLinear>`.** The CTV Ad Portfolio
  put a `<Duration>` there on 4.x, and the format rule had only ever been
  reached under `<Linear>` and, since 0.11.4, inside the extension container. No
  traversal was written for the NonLinear case and no fixture covered it, so
  nothing failed. Migrating the rule to element dispatch covered it without a
  line of code aimed at the case, which is the clearest evidence so far that the
  0.11.5 architecture does what it claims.

### Changed

- **`<Icon>`, `<Tracking>` and `<Duration>` migrated to element dispatch**,
  removing the last of the duplicated element traversals. `<Icon>` had three
  call sites across two modules; `<Tracking>` had two.

  Two constraints surfaced doing it, both now explicit and tested. `<Tracking>`
  is genuinely position-dependent: `<Verification>` tracking uses its own
  vocabulary (`verificationNotExecuted`) and its own checker, so the Linear and
  NonLinear event enum must not be applied there. And the element gates had to
  become per element rather than per subtree, because `<AdParameters>` is valid
  under a VAST 2.0 `<NonLinear>` while the 4.x content model around it is not.

  Both were found by diffing the full fixture corpus rather than by the test
  suite, which is the argument for running that diff on every migration of this
  kind. Regression tests added for each.

  Rules whose subject really is a location keep their own traversals:
  `VAST-2.0-nonlinear-resource`, `SIMID-1.0-simid-mediafile-required`, the
  quartile-coverage warning, and the CTV Ad Portfolio container rules.

## [0.11.5] - 2026-08-05

**No rule changed and no finding moved.** All 631 findings across the
127-fixture corpus are byte-identical to 0.11.4, paths included. This release
changes how the element rules reach their subject, not what they report, so a
tag that validated a particular way on 0.11.4 validates identically here.

### Changed

- **Element rules are dispatched by name instead of by hand-written traversal.**
  Twice now the same defect has shipped: the CTV Ad Portfolio moved
  `<MediaFiles>` somewhere new, the rules that check its contents did not
  follow, and a defective `<MediaFile>` validated clean until someone wrote
  another traversal. 0.11.1 fixed it for `<NonLinear>`, 0.11.4 for the VAST 2.0
  extension container. A third location would have been a third fix.

  `rules/walk.rs` visits every element belonging to the document proper, paired
  with the location to report it at. It descends into standardised IAB extension
  containers, whose children are real VAST, and stops at any other
  `<Extension>` or `<CreativeExtension>`, whose payload is a vendor's private
  format. That allowlist is now the entire maintenance surface for a new
  container: one entry, rather than one traversal per rule module.

  `rules/elements.rs` registers the position-independent rules against the
  element name. `<MediaFile>`, `<Mezzanine>` and `<InteractiveCreativeFile>`
  move first, collapsing three call sites into one dispatch.

  Position-dependent rules keep their own traversals, which is correct: their
  subject really is a location. `SIMID-1.0-simid-mediafile-required` stays
  Linear-only, and the `ctv_portfolio.rs` rules are about the container rather
  than any one child. The two version constraints survive intact and are
  tested: `<Mezzanine>` attributes stay 4.1+, and the NonLinear content model
  stays 4.x so a 3.0 document still reports the construct once as an unknown
  child rather than twice.

### Performance

Measured against 0.11.4 with criterion, same bench file on both revisions.

The pods and the CTV Ad Portfolio fixtures are at parity (no change detected,
p > 0.05). Small fixtures are within 0-3%. `valid_4.3_with_verification` is the
outlier at roughly +10%, about 1.3 µs on a 16 µs validation.

The cost lands on documents that gain nothing from the dispatch, which is worth
stating plainly. Where a portfolio container exists the walker replaces the
hand-written traversals it deletes, so the work nets out; where one does not,
the walk is pure addition. It is largest on small, element-dense tags, where a
fixed per-node cost is a bigger fraction of a smaller total.

An eager first implementation built a path string for every visited node and
cost +16% to +19% across the board. Paths are now joined on demand, and sibling
counting is limited to elements that carry an index.

### Added

- Benchmark cases for the CTV Ad Portfolio path (`ctv_portfolio_9_ads`,
  `ctv_portfolio_clean`) and for element-count scaling (`pod_50_ads`). None of
  the previous cases contained a standardised extension container, so the
  benchmark could not see the cost of the code that walks one.
- `the_same_defective_media_file_reports_identically_everywhere`: the same bare
  `<MediaFile>` placed in every container the spec has put one in must report
  the same rules. This test fails on 0.11.0 and again on 0.11.3, so it would
  have caught both original bugs. Verified non-vacuous by mutation.

## [0.11.4] - 2026-08-05

**Upgrading can fail a build that passed.** Existing rules now fire inside the
CTV Ad Portfolio extension container, at their existing severities, most of them
errors. No rule id is new and no setting changed, so a tag that validated clean
on 0.11.3 can report errors without anything on your side changing. Only VAST
2.0 and 3.0 tags using `<Extension type="ctv_ad_portfolio">` are affected. If
you gate CI on vastlint and serve the CTV Ad Portfolio on the legacy path,
validate a sample before you bump.

### Fixed

- **The CTV Ad Portfolio extension container now reuses the element rules that
  already existed.** This is the same defect 0.11.1 fixed for the 4.x
  `<NonLinear>` content model, one container over. That release taught the
  element rules to traverse `<NonLinear><MediaFiles>`; the VAST 2.0 container
  has the identical shape and did not get the same treatment, so everything
  inside it arrived with no validation at all.

  `<Extension type="ctv_ad_portfolio">` exists to give VAST 2.0 and 3.0 the
  media delivery model those versions have no element for. Its children are the
  ad's real media, duration, icons and tracking, not a vendor payload. A
  `<MediaFile>` in there with no `delivery`, `type`, `width` or `height`
  produced nothing; the identical element under `<Linear>` produces three
  errors. Since the container is the only delivery vehicle on the legacy path,
  a portfolio tag could carry an unusable media file and validate clean.

  No new rule ids. `VAST-2.0-mediafile-delivery`, `-type`, `-dimensions`, the
  `VAST-2.0-mediafile-*` value rules, `VAST-4.1-mezzanine-*`,
  `VAST-4.0-interactive-creative-no-api`, `VAST-4.1-interactive-creative-type`,
  `VAST-3.0-icon-program`, `-width`, `-height`, `-xposition`, `-yposition`,
  `-attrs`, `VAST-2.0-duration-format` and `VAST-4.1-tracking-event-value` now
  fire wherever their element appears. Catalog stays at 220. Both the `InLine`
  and `Wrapper` containers are covered.

  Unlike the NonLinear traversal, this one is **not** version gated. The
  container is the legacy encoding, so gating on 4.x would switch the checks off
  in the only place it is ever used. Per-rule version gating still applies:
  `VAST-4.1-mezzanine-*` stays 4.1+, so a 2.0 document is not told about a
  requirement its schema never had.

  Scoped by `Node::is_standardised_iab_extension` rather than by a literal type
  string. A vendor `<Extension>` carrying its own private `<MediaFile>` is left
  alone, and a future IAB container inherits the traversal by being added to
  that one allowlist rather than by hand-writing another walk.

### Added

- `err_ctv_portfolio_legacy_all_modes.xml`, which exercises every failure mode
  of the legacy extension path in one document, nine ads isolating rules that
  are mutually exclusive inside a single container. Three tests read it: an
  exact-set assertion that fails in both directions, a guard that every
  legacy-reachable rule in the category appears in it (checked against the
  catalog, so the fixture cannot fall behind), and a 2.0-versus-3.0 comparison.
- Regression tests that the extension path is not version gated: both 2.0
  fixtures re-declared as 3.0 must report identical issue sets, and the 4.x
  `<Extension ext="adcom">` shape rules must stay off below 4.0 whichever
  legacy version the document declares.
- A test that the two gating models compose. The traversal ignores the document
  version; the rules it reaches do not. `<Mezzanine>` proves it, firing inside
  the container on 4.2 and staying silent on 2.0, which has no such requirement.
  A traversal that deliberately ignores the version is exactly where the 0.11.2
  bug class would come back.
- A test that a vendor `<Extension>` carrying its own `<MediaFile>` and
  `<Duration>` is left alone, so the traversal cannot start reporting private
  payloads as defective VAST.

## [0.11.3] - 2026-08-04

Dependency maintenance. No rule changed, nothing was added or removed from the
catalog, and the MCP surface is byte-identical, so a tag that passed on 0.11.2
produces the same findings on 0.11.3.

### Security

- Three transitive dev-dependencies of `@vscode/vsce` had advisories open
  against the versions the extension pinned. All three are packaging-time
  tools, so none of them ship in the CLI, the WASM package, or the published
  extensions.

  - `undici` 7.28.0 → 7.29.0, clearing five advisories: GHSA-4cwx-7wf7-3272
    (high, cross-user information disclosure and parse-time crash via
    degenerate private cache directives), GHSA-8xcm-r25x-g524 (downstream
    response desynchronization via the retry interceptor),
    GHSA-m8rv-5g2x-5cg5 (CRLF injection via a blob-like body `type` property),
    GHSA-jr45-8vmc-qm54 (cross-user information disclosure via whitespace
    around equals in `Cache-Control` directives), and GHSA-v3r7-h72x-cjcm
    (cookie attribute injection via an unsanitized domain and unparsed
    `setCookie` fields).
  - `brace-expansion` 5.0.8 → 5.0.9 (GHSA-rgw5-rvv9-x895, high): denial of
    service via unbounded intermediate arrays, which bypasses the
    CVE-2026-14257 mitigation.
  - `fast-uri` 3.1.4 → 3.1.5 (GHSA-7p8r-x3mc-p8w7, high): host confusion via a
    backslash authority introducer.

- `brace-expansion` and `fast-uri` were both pinned in 0.10.1 against earlier
  advisories. Each of those pins has now been superseded by a new finding
  against the version that fixed the last one.
- `npm audit`: 0 vulnerabilities in `vscode/`, `npm/`, `chrome/` and the root
  workspace. `cargo audit`: no known vulnerabilities across 252 crates.

### Maintenance

- `rmcp` 2.2.0 → 3.0.1, a major version of the MCP SDK. 3.0 makes
  `schema_for_output` infallible: it returns `Arc<JsonObject>` where 2.x
  returned `Option<Arc<JsonObject>>`. vastlint's local wrapper existed only to
  unwrap that `Option`, so it is gone and the upstream function is aliased at
  the import instead. The server still advertises protocol version
  `2024-11-05`, the same `tools` capability and the same seven tools, so MCP
  clients see no change.
- `toml` 1.1.3+spec-1.1.0 → 1.1.4+spec-1.1.0, semver-compatible inside the
  existing range. Lockfile-only.
- CI action pins refreshed: `github/codeql-action/upload-sarif` 4.37.3 →
  4.37.4, `docker/login-action` 4.5.1 → 4.6.0.
- VS Code extension: `@types/node` 26.1.1 → 26.1.2 (dev-dependency).

## [0.11.2] - 2026-08-01

**This release only removes findings.** Four checks reported against documents
that their own schema accepts, all of them because a requirement introduced by
one VAST version was applied to every version. Nothing new fires, so a tag that
passed on 0.11.1 still passes. Tags that failed on attributes their spec never
required now pass, or report warnings instead of errors.

### Fixed

- **A VAST 1.0 document is named as one instead of being called malformed.**
  VAST 1.0's root element is `<VideoAdServingTemplate>`, so every 1.0 tag
  collected `VAST-2.0-root-element` at error severity, message "Root element
  must be `<VAST>`". That describes a document written to a published IAB spec
  as broken. Legacy 1.0 tags are still served, and the four samples IAB ships in
  its own VAST 1-2.0 sample set are all of this shape.

  The rule now recognises the root, reports it as a warning naming the version
  ("Document is VAST 1.0 ... superseded by VAST 2.0 and is not validated
  further"), and stops. VAST 1.0 has its own element vocabulary (`<Video>`,
  `<URL>` inside `<Impression>`), so continuing would report every element of a
  correct 1.0 document as unknown.

- **`<Mezzanine>` attributes are required from 4.1, not from 4.0.** VAST 4.0
  declares `<Mezzanine>` as a bare `xs:anyURI` element with no attributes at all
  (`<xs:element name="Mezzanine" type="xs:anyURI">`). `delivery`, `type`,
  `width` and `height` arrive in 4.1, where it becomes a complexType. A 4.0
  document with a mezzanine URL produced four errors for attributes its schema
  does not define. The four `VAST-4.1-mezzanine-*` rules are now gated on 4.1+.

- **`<Icon>` placement attributes drop to warning on 4.x.** VAST 3.0 §2.3.6.4
  marks `program`, `width`, `height`, `xPosition` and `yPosition` required, and
  they stay errors there. The 4.1 and 4.2 XSDs declare all five without a `use`
  attribute, which makes them optional, and the 4.3 Icon attribute table has no
  required column at all. A player still needs dimensions and position to place
  an icon, so 4.x omissions are still reported, as warnings.

- **`vendor` and `apiFramework` drop to warning on 4.0.** VAST 4.0 introduced
  `<AdVerifications>` with `vendor` on `<Verification>` and `apiFramework` on
  `<JavaScriptResource>` both `use="optional"` in vast4.xsd. The requirement is
  4.1 prose (the 4.1 and 4.2 schemas still say optional; it only reaches the
  schema in the 4.4 draft). `VAST-4.1-verification-vendor` and
  `VAST-4.1-js-resource-apiframework` stay errors from 4.1 and are warnings on
  4.0.

  Default severities in the rule catalog are unchanged: they describe the
  version that made the attribute required, and `RULES.md` lists defaults.

### Changed

- Every in-repo version number now equals the released tag. They had drifted
  across 0.5.0 (`server.json`), 0.6.2 (crates and npm), 0.9.1 (Chrome) and
  0.10.1 (VS Code) while every published artifact carried the tag, because CI
  stamps the tag into each of them at build time and never pushes the result.
  Nothing shipped was ever wrong. The stale values only misled readers of the
  repo, and made a local `cargo run --version` report 0.6.2.

  `RELEASE.md` is the cause and is rewritten: it asked for manual VS Code and
  Chrome version bumps that CI overwrites, so those numbers were maintained by
  hand and published by nobody. It now states the tag as the single source,
  lists which job stamps which file, and drops the manual steps.

  Two earlier entries name extension versions that were never published
  (0.9.0/0.8.0 in 0.10.0, 0.10.0/0.9.0 in 0.11.0). The Marketplace received
  0.10.0 and 0.11.0. Left as written rather than rewriting released notes.

- `README.md` showed `vastlint-core = "0.1"` as the dependency snippet and
  `ROADMAP.md` still described the core library as v0.8. Both now say 0.11.

## [0.11.1] - 2026-07-30

**Upgrading from 0.11.0 can fail a build that passed.** Existing rules now fire
in places they previously skipped, at their existing severities, most of them
errors. No rule id is new and no setting changed, so a tag that validated clean
on 0.11.0 can report errors on 0.11.1 without anything on your side changing.
Every one of those findings was always true; 0.11.0 simply could not see them.
Only CTV Ad Portfolio NonLinear creative is affected. If you gate CI on
vastlint and serve NonLinear ads, validate a sample before you bump.

### Fixed

- **The CTV Ad Portfolio content model now reuses the element rules that already
  existed.** Moving `<MediaFiles>` under `<NonLinear>` and `<Icons>` under
  `<NonLinearAds>` changed where those elements live, not what they require, but
  the rules that check them only ever traversed `<Linear>`. A `<MediaFile>`
  inside a NonLinear with no `delivery`, `type`, `width` or `height` produced
  nothing at all; the identical element under `<Linear>` produced three errors.
  Same for an `<Icon>` under `<NonLinearAds>` missing `program`, `width`,
  `height`, `xPosition` or `yPosition`, which is five errors and a warning under
  `<Linear>`.

  This was the widest hole in the 4.4 support, since delivering video through
  NonLinear is the entire point of the new content model. Both traversals are
  gated on 4.x, the same gate the content model itself uses, so a 3.0 document
  still reports the construct once as an unknown child rather than twice.

  The rest of the container had the same problem, so the fix covers it:
  `<Mezzanine>` and `<InteractiveCreativeFile>` inside a NonLinear
  `<MediaFiles>` were unvalidated too, and the SIMID pattern the guidance calls
  preferred puts an `<InteractiveCreativeFile>` exactly there.

  No new rule ids. `VAST-2.0-mediafile-delivery`, `-type`, `-dimensions`,
  `VAST-4.1-mezzanine-delivery`, `-type`, `-width`, `-height`,
  `VAST-4.0-interactive-creative-no-api`, `VAST-4.1-interactive-creative-type`,
  `VAST-3.0-icon-program`, `-width`, `-height`, `-xposition`, `-yposition` and
  `VAST-3.0-icon-attrs` now fire wherever their element appears. Catalog stays
  at 220.

- `VAST-4.0-interactive-creative-no-api` and
  `VAST-4.1-interactive-creative-type` reported the line and column of the
  enclosing `<Linear>` rather than of the `<InteractiveCreativeFile>` they are
  about. Editors and CI annotations pointed at the wrong element.

### Added

- Fixtures for the three CTV Ad Portfolio formats that had none: Screensaver
  (`plcmt` 6), Squeezeback (8) and In-Scene (9), modelled on IAB's published
  examples. Every format in the portfolio now has a tag that must validate
  clean, which is what proves the Format-to-Signal rules do not false-positive
  on the reference implementation.
- Regression tests for the four CTV rules that shipped without one:
  `VAST-4.4-nonlinear-mediafiles-empty`, `VAST-4.4-qrcode-size-percent`,
  `VAST-4.4-qrcode-position-attrs` and
  `VAST-2.0-ctv-portfolio-mediafiles-empty`. All four were reachable and
  correct; none had a test asserting they fire. Every rule in the category now
  has one.

### Changed

- The VS Code and Chrome extensions pick up the corrected traversal. Both ship
  at the release version, as they always have.

## [0.11.0] - 2026-07-30

### Added

- CTV Ad Portfolio support for the **VAST 2.0 extension path**. The pull
  request that landed `vast_4.4.xsd` on 2026-07-17 also added
  `extensions/ctv_ad_portfolio.md` and `extensions/ctv_qrcode.md`, which
  deliver the same six formats through VAST 2.0 rather than 4.x. That path
  had no coverage: none of the AdCOM value or QR checks were reachable, and
  the generic extension rules reported IAB's own examples as defective.
  Six new rules for the container's own failure modes:
  `VAST-2.0-ctv-portfolio-creative-id-required` (the binding that fails
  silently when an ad has multiple creatives),
  `VAST-2.0-ctv-portfolio-creative-id-unmatched`,
  `VAST-2.0-ctv-portfolio-mediafiles-required`,
  `VAST-2.0-ctv-portfolio-mediafiles-empty`,
  `VAST-2.0-ctv-portfolio-no-renderable-asset` and
  `VAST-2.0-ctv-portfolio-no-duration`. Catalog: 212 to 218 rules.

- **Format-to-Signal consistency**, two rules that read the AdCOM signals as a
  set rather than one at a time: `VAST-4.4-adcom-pos-format-mismatch` and
  `VAST-4.4-adcom-playbackmethod-format-mismatch`. `plcmt`, `pos` and
  `playbackmethod` can each sit inside its own enumeration and still describe
  two formats at once, which is invisible to the per-value rules: `plcmt=5`
  (Pause) with `pos=12` (a Squeezeback layout) passed all three. The scope is
  the container that carries the signals, so both encodings are covered: the
  whole `<Extensions>` block on 4.x, the single
  `<Extension type="ctv_ad_portfolio">` on 2.0. Catalog: 218 to 220 rules.

  Both stay quiet where the guidance hedges. `pos` is checked for the four
  formats with a published value set, never for In-Scene, whose table cell
  reads "NA", and never for `pos=0`, AdCOM "unknown". `playbackmethod` is
  checked only against the two rows the reference table states outright, 8/9
  Pause and 10/11 Screensaver, in both directions; the other three rows read
  "typically 1 or 2", which is advice rather than a constraint, so an Overlay
  declaring an autoplay method is not reported. An out-of-range `plcmt`
  suppresses both, since `VAST-4.4-adcom-plcmt-value` has already reported it
  and the pairing would be guesswork.

- `explain_rule` in the MCP server returns fix guidance for the CTV Ad
  Portfolio rules instead of the generic fallback.

### Fixed

- `VAST-2.0-extension-misplaced-element` no longer fires inside a
  standardised IAB extension container. `<Extension
  type="ctv_ad_portfolio">` carries `MediaFiles`, `Duration`,
  `TrackingEvents`, `Icons` and `AdParameters` by design, because it exists
  to give VAST 2.0 a NonLinear delivery model it never had.
- Version inference ignores elements inside those containers. A conforming
  2.0 tag carrying a SIMID `InteractiveCreativeFile` in its extension was
  reported as `VAST-2.0-version-mismatch`, which is the one thing the
  extension is designed to do.
- `VAST-4.4-adcom-attr-not-motion` accepts 19 and 20. AdCOM 1.0-202607 added
  19 Contains advertiser QR Code and 20 Support alpha channel transparency
  alongside the three motion attributes, and IAB's own examples declare 19.
- The media rules only apply when the extension is the delivery vehicle. A
  creative that renders from a native `StaticResource` and uses the container
  only to declare AdCOM signals is conforming.

All five VAST 2.0 examples published in the two extension documents now
validate clean.

### Changed

- VS Code extension 0.10.0 and Chrome extension 0.9.0 pick up the new rules.
  The `vastlint.vastVersion` setting offers `4.4`, which the CLI has accepted
  since 0.10.0.
- `specs/vast_4.4_reference.md` covers the VAST 2.0 extension path, the
  Format-to-Signal cross-check and its deliberate gaps, and corrects the
  `attr=20` entry in its list of defects in IAB's published examples: AdCOM
  1.0-202607 defines 20, so it was never a defect.

## [0.10.2] - 2026-07-27

### Maintenance

- Dependency updates via Dependabot: `tokio` 1.53.0 → 1.53.1, `clap` 4.6.2 → 4.6.4 (`clap_derive` 4.6.1 → 4.6.4, which moves its macro backend to `syn` 3). Both are semver-compatible inside the existing `tokio = "1"` and `clap = "4"` ranges, so the change is lockfile-only.
- CI action pins refreshed: `actions/checkout` 7.0.0 → 7.0.1, `github/codeql-action/upload-sarif` 4.37.1 → 4.37.3, `docker/login-action` 4.4.0 → 4.5.1, `ossf/scorecard-action` 2.4.3 → 2.4.4.
- `cargo audit`: no known vulnerabilities. `npm audit`: 0 vulnerabilities, unchanged since 0.10.1.

## [0.10.1] - 2026-07-26

### Security

- Cleared all six open Dependabot alerts. Every one is a transitive dev-dependency of the build tooling, so none of them ship in the CLI, the WASM package, the published extensions, or any other runtime artifact.
- VS Code extension build chain (transitive under the `@vscode/vsce` dev-dependency): `brace-expansion` 5.0.7 → 5.0.8 (GHSA-mh99-v99m-4gvg, unbounded expansion length causing an out-of-memory crash), `fast-uri` 3.1.2 → 3.1.4 (GHSA-4c8g-83qw-93j6 host confusion via failed IDN canonicalization, GHSA-v2hh-gcrm-f6hx host confusion via a literal backslash authority delimiter), `linkify-it` 5.0.1 → 5.0.2 (GHSA-v245-v573-v5vm, quadratic-complexity DoS in the `mailto:` validator scan-loop).
- Example apps `vastlint-client-browser`, `vastlint-client-react-scratch` and `vastlint-react-demo` (transitive under `vite`): `postcss` 8.5.15 → 8.5.23 (GHSA-r28c-9q8g-f849, path traversal in previous-source-map auto-loading via `sourceMappingURL` leading to arbitrary `.map` file disclosure).
- The `brace-expansion` 5.0.7 pin from 0.9.1 was superseded by a new advisory a week after it landed. 5.0.8 raises its floor to Node 20.
- All four fixes resolved in-range, so no `overrides` entries were added and no `package.json` changed. Lockfile-only.
- `npm audit`: 0 vulnerabilities in the root workspace, `npm/`, `vscode/`, `chrome/` and all three example apps. `cargo audit`: no known vulnerabilities across 248 crates.

## [0.10.0] - 2026-07-25

### Added

- **VAST 4.4 and the IAB CTV Ad Portfolio** (`ctv_portfolio.rs`, new rule category). IAB Tech Lab finalised the CTV Ad Portfolio signaling guidance on 2026-07-22 and landed `vast_4.4.xsd` in the VAST repo on 2026-07-17. vastlint now recognises `version="4.4"`, accepts the new content model, and adds 17 rules for it. Catalog: 195 → 212 rules.

  The two sources are at different stages of the same process and vastlint weights them accordingly. The **signaling guidance is final**, so rules derived from it (`RuleSource::CtvAdPortfolio`, new) carry normal weight. The **4.4 XSD is a working-group draft** by its own annotation, so schema-only findings stay at warning or info rather than getting ahead of the working group. The only errors are constructs malformed under any version: a non-integer AdCOM payload, a QR position in pixels.

  New content model accepted on **any VAST 4.x document**, not just 4.4: `<MediaFiles>`, `<Duration>` and `<NonLinearCustomClick>` under `<NonLinear>`, and `<Icons>` under `<NonLinearAds>`. This is deliberate: every VAST example in IAB's final guidance declares `version="4.2"` while using these constructs, so gating on 4.4 would have rejected conforming CTV traffic. `VAST-2.0-nonlinear-resource` now accepts `<MediaFiles>` as a fourth resource form. VAST 3.0 and below are unchanged; a regression fixture guards this.

  Rules: `VAST-4.4-version-attribute` (info, flags the draft status), `VAST-4.4-nonlinear-no-renderable-asset`, `VAST-4.4-nonlinear-mediafiles-empty`, `VAST-4.4-nonlinear-simid-iframe`, `VAST-4.4-nonlinear-video-no-duration`, `VAST-4.4-adcom-extension-unknown-signal`, `VAST-4.4-adcom-extension-type-mismatch`, `VAST-4.4-adcom-signal-not-integer`, `VAST-4.4-adcom-plcmt-value`, `VAST-4.4-adcom-playbackmethod-value`, `VAST-4.4-adcom-pos-value`, `VAST-4.4-adcom-attr-not-motion`, `VAST-4.4-qrcode-position-attrs`, `VAST-4.4-qrcode-position-percent`, `VAST-4.4-qrcode-size-attr`, `VAST-4.4-qrcode-size-percent`, `VAST-4.4-qrcode-missing-scan-url`.

- **SIMID in NonLinear `<MediaFiles>`**: the CTV Ad Portfolio guidance names `<InteractiveCreativeFile apiFramework="SIMID">` inside the NonLinear `<MediaFiles>` container "the preferred VAST 4.4 pattern" and deprecates `<IFrameResource apiFramework="SIMID">`. The existing SIMID type/URL/HTTPS/variableDuration rules now apply there. `SIMID-1.0-simid-mediafile-required` stays Linear-only (`VAST-4.4-nonlinear-no-renderable-asset` covers the NonLinear case, where a static resource is an equally valid fallback), and `SIMID-1.1-nonlinear-simid-no-iframe` no longer fires when the creative already uses the preferred form.

- **`specs/vast_4.4_reference.md`**: the delta against 4.3, the full AdCOM signal tables (plcmt 5–9, playbackmethod 8–11, pos to 17, attr 21–23), and two things worth knowing before trusting the draft schema. The draft is **scoped to the CTV work**: `AltText`, `BlockedAdCategories`, `Expires` and `IconClickFallbackImage(s)` are not carried over, and since nothing in the guidance touches them, vastlint reads that as scope rather than deprecation and models 4.4 as 4.3 plus the additions. The draft is also stricter on `Extension` than 4.2 (`@type` required, custom children restricted to `##other`), which would flag a lot of deployed tags, so vastlint waits for the schema to settle before enforcing either.

### Changed

- `--vast-version` accepts `4.4`. `VAST-2.0-root-version-value` recognises `4.4` so a 4.4 tag is told about the draft status rather than that its version string is unrecognised.
- `RuleSource` gains `CtvAdPortfolio` for rules sourced from the finalised signaling guidance, distinct from `VastXsd` for rules sourced from the draft schema.
- VS Code extension 0.9.0 and Chrome extension 0.8.0 pick up the 4.4 rule set. `chrome/package.json` and `chrome/manifest.json` are unified on one version number.

## [0.9.1] - 2026-07-20

### Maintenance

- Dependency updates via Dependabot: `tokio` 1.52.3 → 1.53.0, `criterion` 0.7.0 → 0.8.2 (dev-dependency, benches), `serde` 1.0.228 → 1.0.229, `serde_json` 1.0.150 → 1.0.151, `toml` 1.1.2+spec-1.1.0 → 1.1.3+spec-1.1.0, `regex` 1.13.0 → 1.13.1, `clap` 4.6.1 → 4.6.2.
- CI action pins refreshed: `softprops/action-gh-release` 3.0.1 → 3.0.2, `github/codeql-action/upload-sarif` 4.37.0 → 4.37.1, `dtolnay/rust-toolchain` pinned commit refreshed, `taiki-e/setup-cross-toolchain-action` 1.41.0 → 1.42.0, `actions/setup-node` 6.4.0 → 7.0.0.
- `cargo audit`: no known vulnerabilities.

## [0.9.0] - 2026-07-16

### Added

- **Content quality rules** (`quality.rs`, new rule category): `VAST-2.0-adtitle-quality` (warning) flags known placeholder `<AdTitle>` values (`test`, `Ad 1`, `untitled`, empty, ...); `VAST-2.0-adsystem-quality` (info) flags placeholder `<AdSystem>` values; `VAST-2.0-adsystem-no-version` (info) flags `<AdSystem>` without a `version` attribute. Conservative placeholder lists (phf sets) keep false positives near zero; all three can be disabled per-rule in `vastlint.toml`. Catalog: 191 → 195 rules.
- **`VMAP-1.0-display-break-no-companions`** (info): an `<AdBreak>` whose `breakType` includes `display` but whose inline `<VASTAdData>` VAST contains no `<CompanionAds>` has nothing to display. `<AdTagURI>` sources are not checked (zero-I/O core).
- **`vastlint init`**: generates a starter `vastlint.toml` with every rule listed at its default severity, commented out. `--out <path>` and `--force` flags; refuses to overwrite without `--force` (exit 2).
- **Criterion benchmark** (`cargo bench -p vastlint-core`): validation throughput per fixture plus a 10-ad pod. Confirms the sub-1ms ARCHITECTURE.md target with wide margin (7-16 µs typical, ~140 µs for the pod).
- **WASM: `document_type` in validation results**: `validate()`/`validateWithOptions()` now return `document_type: "VAST" | "VMAP" | "DAAST"`, matching the CLI and MCP surfaces. npm TypeScript definitions updated.

### Fixed

- **Namespace-prefixed attributes no longer false-flag as `VAST-2.0-unknown-attribute`**: attributes in a foreign namespace (`xsi:type`, `xsi:schemaLocation`, `xmlns`, `xmlns:*`, vendor prefixes) are not governed by VAST's per-element attribute allowlists and are now skipped. Schema-annotated, spec-compliant tags stay clean. Separately, `AdID` (the VAST 2.0 casing of the `<Creative>` creative-id attribute, renamed `adId` in 3.0+) is now accepted on `<Creative>`. Both were false positives flagged on real-world compliant tags.

---

## [0.8.4] - 2026-07-16

### Fixed

- **VS Code extension build broken by TypeScript 7**: `vscode/tsconfig.json` set `moduleResolution: "node"` (alias for `node10`), an option TypeScript 7.0 removed outright (`error TS5108`). Introduced by the `typescript` 6.0.3 → 7.0.2 dependabot bump in v0.8.2; PR CI didn't catch it because the VS Code build only runs inside the release workflow's smoke-test job, not the PR CI matrix, so it surfaced as two failed release runs (v0.8.2, v0.8.3) instead. Removed the explicit option; `tsc` infers the equivalent resolution from `module: "commonjs"`.

---

## [0.8.3] - 2026-07-16

### Security

- **`quick-xml` 0.40.1 → 0.41.0 in `fuzz/Cargo.lock`** (RUSTSEC-2026-0194, quadratic-time duplicate-attribute check; RUSTSEC-2026-0195, unbounded namespace-declaration allocation). `fuzz/` is excluded from the main workspace and resolves independently; its lockfile had drifted behind the root `Cargo.lock`, which has carried the patched version since v0.8.1.
- **Removed `crates/vastlint-nif/Cargo.lock`.** `vastlint-nif` is a workspace member, so real builds (including the release workflow's `cargo build -p vastlint_nif`) always resolve against the root `Cargo.lock`. This nested lockfile was orphaned since Release 0.4.24, still pinned `crossbeam-epoch 0.9.18` / `quick-xml 0.40.1`, and was never consumed by any actual build — but Scorecard's OSV scan reads every `Cargo.lock` in the repo regardless of whether cargo would use it, which is why alert #11 (RUSTSEC-2026-0194/0195/0204) kept reappearing across releases going back to April despite the real, shipped artifacts never being affected.

No source or runtime behavior changes; both fixes are lockfile-only.

---

## [0.8.2] - 2026-07-15

### Maintenance

- **`regex`** 1.12.4 → 1.13.0.
- **`rmcp`** 2.1.0 → 2.2.0 (MCP server).
- **`@types/node`** 26.1.0 → 26.1.1 (vscode dev dependency).
- **`typescript`** 6.0.3 → 7.0.2 (vscode dev dependency).
- CI action pin refreshed: `github/codeql-action/upload-sarif` 4.36.3 → 4.37.0.
- Fixed a stale branch-protection configuration on `main`: required status check contexts referenced CI jobs (`CI / Clippy`, `CI / Test (*)`) from before the CI workflow consolidated clippy into the `test` job, which was blocking every PR merge regardless of actual CI result. Updated to the current job names (`Test (ubuntu-latest)`, `Test (macos-latest)`, `Test (windows-latest)`, `Security audit`).

No source or behavior changes; dependency and infra maintenance only. `cargo audit` clean (0 vulnerabilities), 0 open Dependabot security alerts.

---

## [0.8.1] - 2026-07-06

### Security

- **`crossbeam-epoch` 0.9.18 → 0.9.20** (RUSTSEC-2026-0204): the `fmt::Pointer`/`fmt::Display` impl for `Atomic`/`Shared` dereferenced the underlying pointer, causing an invalid dereference when that pointer was null. Transitive dependency via `rayon` (used by the Erlang NIF); not reachable at runtime, patched in the lockfile.

### Maintenance

- **`rmcp` 1.8.0 → 2.1.0** (MCP server): upgrade to the 2.x line of the Rust MCP SDK. MCP smoke tests (initialize, tools/list, and tools/call across validate_vast, fix_vast, list_rules, explain_rule) pass unchanged.
- Dependency update via Dependabot: `@types/node` 26.0.1 → 26.1.0 (vscode dev dependency).
- CI action pins refreshed: `docker/build-push-action` 7.2.0 → 7.3.0, `docker/setup-qemu-action` 4.1.0 → 4.2.0, `docker/setup-buildx-action` 4.1.0 → 4.2.0, `docker/login-action` 4.2.0 → 4.4.0, `github/codeql-action/upload-sarif` 4.36.2 → 4.36.3, and `dtolnay/rust-toolchain` pinned commit refreshed.

---

## [0.8.0] - 2026-07-05

### Core

- **IAB Content Taxonomy authority validation** (4 new rules, catalog now 191): `authority` attribute values on `<Category>` (4.0+) and `<BlockedAdCategories>` (4.1+) are validated for URL well-formedness (`VAST-4.0-category-authority-not-uri`, `VAST-4.1-blockedadcategories-authority-not-uri`, Warning) and recognition against the IAB Content Taxonomy registry hosts, `iabtechlab.com` and subdomains plus `iab.com`, including version-qualified forms such as `iabtechlab.com/IABTC/2.2` (`VAST-4.0-category-authority-unknown`, `VAST-4.1-blockedadcategories-authority-unknown`, Info). Custom taxonomies stay legal; only malformed values warn.

### Project

- New `GOVERNANCE.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1), rewritten `CONTRIBUTING.md` (DCO, coding standards, test policy), and a SECURITY.md assurance case, as part of OpenSSF Best Practices Silver work.
- Release workflow: crates.io publish failures are no longer silently swallowed (v0.6.3 through v0.7.2 never reached crates.io; re-published via the new `publish-crates.yml` recovery workflow).

---

## [0.7.2] - 2026-07-04

### CLI

- **`--share`**: uploads a validation report (rule IDs, severities, XPath locations, summary counts) to vastlint.org and prints a public `vastlint.org/r/<id>` link for pasting into Slack/GitHub/PRs. Never sends the input XML.
- **`--contribute-sample`**: opt-in only, off by default. Sends the tag's raw XML to vastlint.org to help refine rules. Known tracking identifiers (device IDs, IPs, consent strings) are redacted server-side before storage; samples are never made public. Independent of `--share` and `--telemetry`.

---

## [0.7.1] - 2026-06-30

### Security

- **`ws` 8.20.1 → 8.21.0** (GHSA-96hv-2xvq-fx4p): memory-exhaustion DoS from tiny fragments and data chunks. Transitive dev-tooling dependency (jsdom), not shipped in any runtime artifact.
- **`quinn-proto` 0.11.14 → 0.11.15** (RUSTSEC-2026-0185): transitive dependency advisory.

### Maintenance

- Dependency updates via Dependabot: `rmcp` 1.7.0 → 1.8.0 (MCP server), `@types/node` 26.0.0 → 26.0.1 and `ovsx` 1.0.0 → 1.0.2 (vscode dev dependencies).
- CI action pins refreshed: `github/codeql-action/upload-sarif` 3.28.18 → 4.36.2, `actions/attest-build-provenance` 4.1.0 → 4.1.1.

---

## [0.7.0] - 2026-06-27

### Core validator

- **VAST macro validation**: a new `macros` rule chain inspects `[MACRO]` substitution tokens in tracking, click, error, impression, and media URLs against the IAB VAST macro list. Five new rules:
  - `VAST-2.0-macro-unknown` (warning): bracketed token that is not a recognised IAB macro (typo, or a vendor-specific macro to allowlist).
  - `VAST-2.0-macro-lowercase` (warning): a recognised macro not written in uppercase, which players never substitute.
  - `VAST-4.1-macro-deprecated` (info): `[CONTENTPLAYHEAD]`/`[MEDIAPLAYHEAD]`, deprecated in 4.1 in favour of `[ADPLAYHEAD]` (fires on 4.1+ only).
  - `VAST-2.0-macro-wrong-context` (info): a context-restricted macro used where it has no defined value (`[ERRORCODE]` outside `<Error>`, `[REASON]` outside `verificationNotExecuted`).
  - `VAST-2.0-macro-uri-unencoded` (warning, RFC 3986): a macro-bearing URL with characters that must be percent-encoded.
- The scanner is a single bounded, linear byte pass (`MAX_MACRO_LEN`): only URL-bearing elements are inspected (free text such as `<AdTitle>` is never treated as a macro), numeric array indices like `key[0]` are skipped, and adversarial input (large runs of `[`) cannot cause super-linear scanning. Root-level `<Error>` beacons are scanned with the correct context.
- **Rule catalog grown to 187** (`all_rules()`, RULES.md, VS Code rule list).

### Documentation / metadata

- **RULES.md and VS Code README updated**: the five macro rules listed with severities and spec references; rule count updated to 187.
- **Rule count updated to 187** across README.md, ROADMAP.md, docs/tutorial.md, docs/mcp-agentic.md, crate/npm/vscode/chrome/MCP descriptions, and the vastlint.org site (new "Macros" rule category with per-rule doc pages).

---

## [0.6.3] - 2026-06-24

### Maintenance

- Dependency updates via Dependabot: `phf` 0.13.1 → 0.14.0 (core crate), `@types/node` 25.9.3 → 26.0.0 (vscode dev dependency).
- CI action pins refreshed: `actions/checkout` 6.0.3 → 7.0.0, `softprops/action-gh-release` 3.0.0 → 3.0.1, `dtolnay/rust-toolchain` advanced to the latest pinned SHA.

---

## [0.6.2] - 2026-06-19

### Security

- Patched 16 Dependabot alerts across npm dependency trees: `undici` 7.28.0, `form-data` 4.0.6, `js-yaml` 4.2.0, `tmp` 0.2.7 (vscode); `vite` 6.4.3 (3 example manifests); `esbuild` 0.28.1 (chrome extension).

### Versioning

- Aligned all package versions (npm, vscode extension, chrome extension, all Rust crates) to the core release version. Previously these drifted across 0.4.24 and 0.5.0.

---

## [0.5.0] - 2026-06-13

### Core validator

- **VMAP 1.0 validation**: `validate()` now recognises `<vmap:VMAP>` documents and runs a dedicated 24-rule VMAP chain — `<AdBreak>` structure, `timeOffset`/`breakType`/`repeatAfter` formats, `<AdSource>` content constraints (exactly one of `VASTAdData`/`AdTagURI`/`CustomAdData`, CDATA requirements), VMAP tracking events, and `repeatAfter`/`timeOffset` conflict detection. Inline VAST inside `<vmap:VASTAdData>` is validated with the full VAST rule chain; issues surface with `/VMAP/AdBreak[i]/AdSource/VASTAdData`-prefixed paths and document-absolute line/col.
- **DAAST 1.0 validation**: `<DAAST>` documents run a dedicated 29-rule chain covering the audio-specific deltas from VAST 3.0 — required `<Category>`, optional `<AdSystem>`, `<DAASTAdTagURI>` wrappers, `<AdInteractions>` (with detection of VAST leftovers like `<VideoClicks>` and `<VASTAdTagURI>`), audio MediaFile attributes, the DAAST tracking event set, DAAST pricing models (incl. `cpo`), root-level `<Error>` URI presence, and `[ERRORCODE]` macro inclusion.
- **`ValidationResult.document_type`**: new `DocumentType` enum (`Vast` / `Vmap` / `Daast`) reporting which rule chain ran. `version` stays VAST-specific and is `Unknown` for VMAP/DAAST documents. New `RuleSource` variants: `VmapSpec`, `DaastSpec`, `DaastXsd`. Breaking change: callers that destructure `ValidationResult` must add the new field.
- **Rule catalog grown to 182** (`all_rules()`, RULES.md, VS Code rule list).

### Documentation / metadata

- **RULES.md and VS Code README updated**: all 182 rules listed with correct severities and spec references.
- **README.md rule count updated**: three occurrences of "129 rules" updated to "182 rules"; VMAP 1.0 and DAAST 1.0 added to category list.
- **vastlint.org rule pages**: 53 new per-rule doc pages for all VMAP and DAAST rule IDs, with category impact descriptions, spec links, and XML examples.

### Release metadata

- **Semver bump to 0.5.0**: breaking change due to new public `document_type` field on `ValidationResult`.

## [0.4.24] - 2026-06-09

### Core validator

- **OMID coverage expanded inside core validation**: `validate()` and `validate_with_context()` now validate OMID compatibility blocks carried in pre-4.1 `Extension type="AdVerifications"` payloads, enforce Verification tracking semantics, and warn when `verificationNotExecuted` tracking URLs omit the `[REASON]` macro.
- **Verification tracking tightened**: `<Tracking>` under `<Verification>` now only accepts `event="verificationNotExecuted"`, matching the VAST verification schema instead of the generic Linear tracking event set.

### Documentation / metadata

- **Public docs updated for shipped OMID support**: README, ROADMAP, MCP docs, tutorial copy, and package metadata now describe OMID validation as shipped instead of upcoming.
- **Rule count aligned to 129**: release-facing docs and package descriptions now reflect the current catalog size.

### Release metadata

- **Channel versions aligned**: bumped the Rust crates, npm package, VS Code extension, Chrome extension, and tracked lockfiles to `0.4.24`.

## [0.4.23] - 2026-06-09

### Branding

- **VASTlint display branding aligned**: updated the user-facing product name across the root docs, Chrome extension UI, VS Code extension metadata, MCP docs, and package descriptions to use `VASTlint` while keeping commands, repo names, package names, URLs, and config keys unchanged.

### Release metadata

- **Channel versions aligned**: bumped the Rust crates, npm package, VS Code extension, Chrome extension, and tracked lockfiles to `0.4.23`.

## [0.4.22] - 2026-06-08

### CI / release

- **Ecosystem smoke stabilized**: fixed the Erlang path/build issues in the published package smoke workflow so release verification now covers the shipped ecosystem again.
- **Release workflow inputs refreshed**: updated pinned GitHub Action dependencies including `actions/checkout` and `docker/setup-qemu-action` for the next patch release.

### VS Code extension

- **Packaging toolchain patched**: bumped `@vscode/vsce` to `3.9.2`, `@types/node` to `25.9.2`, and kept `ovsx` on `1.0.0` in the extension release surface.

### Client

- **Client package refreshed**: pulled in the current `vastlint-client` update from `main` for the patch release train.

### Release metadata

- **Channel versions aligned**: bumped the Rust crates, npm package, VS Code extension, Chrome extension, workflow version pins, and tracked lockfiles to `0.4.22`.

## [0.4.21] - 2026-05-31

### Security / supply chain

- **`vastlint-client` CDATA parsing hardened**: replaced the regex-based CDATA stripper with linear scanning so untrusted XML no longer hits the polynomial-regex CodeQL finding.
- **VS Code packaging dependencies patched**: forced `tmp` to `0.2.6` in the extension build lockfile to clear `GHSA-ph9p-34f9-6g65`.
- **Repo artifact hygiene tightened**: stopped tracking generated example `dist/` output so demo WASM bundles are no longer committed as source artifacts.
- **Action smoke workflow pinned**: the published `vastlint-action` smoke workflow now uses the `v1` commit SHA instead of a mutable tag.

## [0.4.20] - 2026-05-31

### Chrome extension

- **Issue panel rendering fixed**: the inline/floating panel now mounts lint issue rows as DOM nodes instead of coercing them into `[object HTMLDivElement]` strings inside the shadow-root template.

### Packaging / release

- **Channel versions aligned**: bumped the Rust crates, npm package, VS Code extension, Chrome extension, and tracked lockfiles to `0.4.20` for the patch release.

## [0.4.19] - 2026-05-31

### CI / release

- **MCP canary aligned with the live endpoint**: the GitHub Actions canary now parses `list_rules` as an array payload and validates `get_adcp_capabilities` against the current MCP contract without the removed top-level `status` field.
- **Channel versions aligned**: bumped the Rust crates, npm package, VS Code extension, Chrome extension, lockfiles, example lockfile references, and tracked generated package metadata to `0.4.19`.

## [0.4.17] - 2026-05-16

### Core validator

- **Version floor consistency fixed**: declared newer VAST versions no longer raise false `VAST-2.0-version-mismatch` warnings when the XML only uses older structural features.
- **Malformed XML short-circuits cleanly**: parse failures now emit `VAST-2.0-parse-error` without cascading required-field noise.

### Packaging / release

- **Channel versions aligned**: bumped the Rust crates, npm package, VS Code extension, Chrome extension, lockfiles, and tracked generated package metadata to `0.4.17`.
- **Packaged runtime sanity-covered**: the npm runtime smoke path now validates the built package against the shared fixture corpus before release tagging.

### Tests

- **Corpus expanded**: added malformed XML, wrapper-heavy, and mixed vendor pod fixtures plus directory-wide fixture sweeps to reduce regression gaps before release.

## [0.4.16] - 2026-05-14

### Security

- **Browser UI hardening**: removed HTML string rendering paths in the Chrome extension and popup so untrusted VAST content is rendered via DOM nodes instead of `innerHTML` sinks.
- **Release supply-chain tightening**: pinned mutable GitHub Actions, Docker image inputs, and CLI install versions used by the release workflow and local packaging script.

### Release metadata

- **Channel versions aligned**: bumped the Rust crates, npm package, VS Code extension, and Chrome extension manifests and lockfiles to `0.4.16` so shipped artifacts match the tagged security release.

## [0.4.15] - 2026-05-13

### Docs

- **React drop-in example**: added `npm/examples/VastLintTakeHomePage.jsx`, a copy-paste frontend starting point with live validation, issue filtering, line-aware source navigation, and auto-fix preview.
- **Main README onboarding link**: linked the root README directly to the new `npm/examples` guide so frontend consumers can find the example without hunting through the repo.

### CI / release workflow

- **Homebrew tap sync**: the release workflow now updates `aleksUIX/homebrew-tap` automatically after tagged releases so the formula version and SHA-256 checks stay aligned with published CLI assets.

## [0.4.14] - 2026-05-12

### Release metadata

- **Channel versions aligned**: bumped the Rust crates, npm package, VS Code extension, and Chrome extension manifests and lockfiles to `0.4.14` so all published artifacts share the same release version.
- **Chrome popup version sourced from the manifest**: the extension footer now reads `chrome.runtime.getManifest().version` instead of a hardcoded string, preventing future UI version drift.

## [0.4.13] - 2026-05-11

### VS Code extension

- **Packaging compatibility restored**: aligned the extension typing floor with `engines.vscode` so `vsce package` works without raising the minimum supported VS Code version above 1.85.
- **Release metadata aligned**: the VS Code package manifest and lockfile now carry the correct extension version for packaged builds.

### Dependencies

- **Rust dependency refresh**: bumped `quick-xml` to `0.40.0` and `tokio` to `1.52.3`.
- **Tooling updates**: bumped VS Code dev typing support to `@types/node 25.7.0` and upgraded `actions/dependency-review-action` to `v5.0.0`.

### CI

- **Formatting gate fixed**: normalized Rust test formatting so the cross-platform CI matrix and dependency PR reruns pass cleanly again.

## [0.4.12] - 2026-05-11

### Core validator

- **CDATA-aware leaf payload checks**: the parser now preserves adjacent text and CDATA segments, retains entity references in plain text, and enables accurate warnings for URL, `Extension`, and `CreativeExtension` payloads that should be wrapped in CDATA.
- **New advisory rules**: added `VAST-2.0-url-cdata`, `VAST-2.0-extension-cdata`, and `VAST-2.0-creative-extension-cdata` as warning-level guidance for fragile leaf-text payloads.

### Docs

- **Rules catalog fixed**: `RULES.md` now matches the shipped 121-rule catalog, including SIMID entries, the quartile-tracking warning, and correct warning severity for the HTTP transport rules.
- **Count drift removed**: refreshed stale `118 rules` references across the main README, package metadata, MCP docs, roadmap, and architecture docs.
- **VS Code README resynced**: restored the embedded rule list with `vastlint.org` links and added parity coverage so the extension README stays aligned with the canonical rule catalog.

### Tests

- **Rules markdown parity**: added `crates/vastlint-core/tests/rules_markdown.rs` so `RULES.md` count, IDs, and severities must stay aligned with `all_rules()`.

## [0.4.11] - 2026-05-10

### VS Code extension

- **Cleaner diagnostics UI**: Problems entries now stay focused on the human-readable issue text while hovers link straight to the per-rule docs page. Quick fixes still resolve the correct rule ID even when VS Code does not surface `diagnostic.code` directly.
- **Utility coverage**: extracted template-ignore, multi-block extraction, and block-relative position mapping into `vscode/src/utils.ts`, with dedicated unit tests covering template masking and embedded multi-block coordinates.

### Core tests

- **SIMID fixtures expanded**: added valid and invalid SIMID integration fixtures covering missing media files, missing MIME types, HTTPS enforcement, and variable-duration warnings.
- **Large-tag regression coverage**: added large Publica-style fixtures so oversized production tags stay covered by integration tests.

### CI / release workflow

- **MCP canary sweep**: `validate_vast` canary coverage now runs a deterministic 15-case batch across VAST 2.0-4.2, wrappers, SIMID, and representative error fixtures instead of sampling a smaller XML pool.
- **Release smoke tests**: the release workflow now asserts that default CLI text output includes severity and a rule reference, and it runs the VS Code extension unit test suite before publishing.
- **Fuzz install compatibility**: removed `--locked` from `cargo install cargo-fuzz` in CI to avoid the nightly `rustix` resolver failure.

### Docs

- Updated the main README's VS Code section to match the cleaned Problems/hover experience.
- Corrected the public rules catalog header to reflect the current 118-rule set.

## [0.4.10] - 2026-05-05

### Crates

- **Version alignment**: bumped all crate `Cargo.toml` files to `0.4.10` in-repo so `crates.io` always reflects the current release even when the CI auto-bump skips a version.

## [0.4.9] - 2026-05-05

### CLI

- **Line/column in output**: `vastlint` CLI now prints `file:line:col` (or `file:line`) alongside the XPath location for every issue, making it easier to jump to the exact source position.

### Chrome extension

- **Release stamping fixed**: both Chrome publish workflows now inject the extension version correctly before build instead of dropping the `version` field from `manifest.json`.
- **Release guardrail**: both workflows now assert that `manifest.json` contains the expected version before packaging or publishing.
- **Chrome package version**: bumped source `chrome/package.json` and `chrome/manifest.json` to `0.4.9` for the next Web Store release.

### Docs

- Main README no longer says the Chrome Web Store listing is pending review.
- Release checklist now documents the actual Chrome publish paths and reminds you to commit both Chrome version files.

## [0.4.7] - 2026-05-01

### CI / release workflow

- **Smoke test**: updated MCP tool-count assertion from 5 → 6 to include `inspect_vast`; added `inspect_vast` to the per-tool name check.
- **Chrome extension publish**: replaced non-existent `trmcnvn/upload-google-chrome-extension` action (fake SHA) with the correct `mnao305/chrome-extension-upload@fdfe79400af990f5145a319e834aee64907ccff4` (v6.0.0); corrected input name `extension` → `file-path`; pinned `actions/setup-node` in chrome job to SHA `48b55a011bda9f5d6aeb4c2d9c7362e8dae4041e` (v6.4.0).

### Other

- Committed docs, GitHub workflow helpers, METHODOLOGY.md, and test fixtures that were staged but not included in the v0.4.6 release commit.

---

## [0.4.6] - 2026-05-01

### MCP server (`vastlint-mcp`)

- **`inspect_vast`** — new tool that follows a VAST wrapper chain hop-by-hop, returning creative metadata (AdSystem, AdTitle, Duration, impressions, tracking events, media files, companions) and full validation results for every level of the chain. Accepts a starting URL and an optional `max_depth` (default 5). Returns `hop_count`, `resolved`, `chain_valid`, `total_errors`, `total_warnings`, and a `stopped_reason` (`resolved` | `max_depth` | `fetch_error` | `parse_error`) alongside per-hop detail.
- `quick-xml` added as a direct dependency for hop metadata extraction.
- Server info string updated to describe all six tools.

---

## [0.4.5] - 2026-05-01

### VS Code extension

- **Updated extension description** — flyout text in the VS Code extensions panel now reflects CLI backend, any-file-type support, and 108 rules.
- **Settings table** — README now documents all six settings including `vastlint.templateIgnoreRegex`, `vastlint.vastVersion`, and `vastlint.cliPath`.
- **Full rule reference** — collapsed rule table (108 rules, each linking to `vastlint.org/docs/rules/{id}/`) added to the extension README.

---

## [0.4.4] - 2026-04-30

### VS Code extension

- **CLI backend** — the extension now spawns the local `vastlint` binary (searched on PATH and common install locations: `~/.cargo/bin`, `/opt/homebrew/bin`, `/usr/local/bin`) and falls back to the bundled WASM when no binary is found. Using the CLI enables `vastlint.toml` config, rule overrides, and future CLI features automatically.
- **Multi-block support** — files with multiple `<VAST>…</VAST>` documents (e.g. batch response files) are now fully validated; each block gets its own set of squiggles with accurate positions.
- **Template ignore regex** (`vastlint.templateIgnoreRegex`) — a JS regex whose matches are replaced with same-length zeros before validation, preserving all line/col offsets. Strips Mustache `{{…}}`, ERB `<%…%>`, Go templates, or any ad-server macro syntax without shifting squiggle positions.
- **VAST version override** (`vastlint.vastVersion`) — force a specific spec version (2.0–4.3) regardless of the `version=` attribute. Passed as `--vast-version` to the CLI.
- **Any file type** — activation changed to `onStartupFinished`; `<VAST` anywhere in a file triggers linting regardless of file extension (`.erb`, `.go`, `.html`, etc.).
- **`vastlint.cliPath`** setting — override the binary path when not on PATH.

---

## [0.4.3] - 2026-04-30

### CLI (`vastlint-cli`)

- **`--vast-version <version>`** (`check` and `fix`) — override the VAST version used for validation, ignoring the `version=` attribute in the XML. Accepts `2.0`, `3.0`, `4.0`, `4.1`, `4.2`, `4.3`. Useful for enforcing a floor version across all incoming tags or testing how a tag scores against a target version.
- **`--ignore-pattern <regex>`** (`check` and `fix`) — replace all matches of the supplied regular expression with a valid HTTPS placeholder before validation. Designed for ad-server templating macros (`${IMPRESSION_URL}`, `%%CACHEBUSTER%%`) that would otherwise trigger URL-format errors on unresolved placeholders. The substitution is in-memory only — the original file is never modified.

### vastlint-core

- `ValidationContext` gains `forced_version: Option<VastVersion>` — when `Some`, skips XML version detection entirely and uses the supplied value. Used by the CLI flags above; available to library consumers.
- `VastVersion` now derives `Copy`.

### OTP port daemon

- **`vastlint daemon`** subcommand — speaks the Erlang `{:packet, 4}` binary framing protocol over stdin/stdout. Reads 4-byte big-endian length + raw UTF-8 VAST XML; writes 4-byte big-endian length + JSON validation result. Safe for production Elixir pipelines via `NimblePool` (each worker holds one persistent `Port`). Does not require the NIF.

---

## [0.4.2] - 2026-04-28

### VS Code extension

- **Kiro compatibility**: lowered `engines.vscode` minimum from `1.116.0` to `1.85.0` so the extension installs on Amazon Kiro and other VS Code forks with older API versions

---

## [0.4.1] - 2026-04-26

### VS Code extension

- **Hover tooltip redesign**: severity icons replaced with flat color squares (🟥 error, 🟨 warning, 🟦 info); 🔧 for fix hints
- **Compact hover layout**: collapsed from 5 spaced lines to 3 tight lines per issue
- **Rule ID links to docs**: each rule ID in the hover footer is now a clickable link to `vastlint.org/docs/rules/<id>/`
- **Fix hints coverage**: added missing hints for `VAST-3.0-bitrate-conflict`, `VAST-3.0-minmaxbitrate-pair`, `VAST-2.0-nonlinear-resource`, `VAST-4.0-interactive-creative-no-api`, `VAST-4.1-interactive-creative-type`, `VAST-3.0-pricing-model-case`; removed stale key `VAST-2.0-mediafile-bitrate-conflict`

---

## [0.4.0] - 2026-04-29

### Revenue impact classification (vastlint-core)

- **New `RuleSource::IndustryBestPractice`** - distinct from `VastSpec` and `Inferred`; renders as `"revenue impact"` in all output formats
- **New `RuleMeta::revenue_impact()`** - returns `true` for 12 rules where a structural defect causes direct measurement or delivery loss; no catalog field added, no breaking schema change
- **5 rules reclassified** from `Inferred` → `IndustryBestPractice`: `VAST-2.0-mediafile-https`, `VAST-2.0-tracking-https`, `VAST-2.0-duplicate-impression`, `VAST-4.1-mezzanine-recommended`, `VAST-4.1-vpaid-in-interactive-context`
- **HTTP tracker rules promoted** `Info` → `Warning`: `VAST-2.0-mediafile-https` and `VAST-2.0-tracking-https` - on HTTPS inventory these are guaranteed delivery failures, not advisory notices
- **New rule `VAST-2.0-linear-tracking-quartiles`** (`Warning`, `IndustryBestPractice`) - fires when a `<Linear>` creative has no `<TrackingEvents>` containing any of `start`, `firstQuartile`, `midpoint`, `thirdQuartile`, or `complete`; absence of all five is a complete measurement blackout. Spec reference: IAB VAST 4.1 §3.14.2

### Monitoring-friendly CLI (vastlint-cli)

- **`--fail-on-warning`** - exits non-zero when any warning is found; all 12 revenue-impact rules fire at `Warning` or `Error` severity, making this flag sufficient for a CI revenue gate
- **URL input with wrapper chain following** - `vastlint check https://…` fetches the tag and recursively follows `<VASTAdTagURI>` wrapper chains
- **`--max-depth N`** (default `5`) - controls how deep wrapper chains are followed, matching the IAB VAST 4.x recommendation
- **`--summary`** - prints aggregate pass/fail counts after validation; includes a `$revenue` line when any revenue-impact rules fired; works in both plain and JSON output modes

### Rule list (`vastlint rules`)

- New `$` column - marks the 12 revenue-impact rules
- Legend line added at the bottom of the table

### Rule count

118 rules total (was 108 before v0.3.x additions; 117 before this release).

---

## [0.3.7] - 2026-04-25

- CI: harden release pipeline (SLSA provenance, deploy key scoping)
- VS Code: align `engines.vscode` to `^1.116.0`

## [0.3.6] - 2026-04-25

- **Chrome extension**: v0.2.0 - HTML-rendered VAST detection, inline overlay annotations, privacy policy; CWS submission workflow
- CI: SLSA provenance signing; Smithery and MCP Registry idempotent publish

## [0.3.4] - 2026-04-18

- Security: patched two advisories (`idna` RUSTSEC-2024-0421, `rustls-webpki` RUSTSEC-2026-0098/0099); added `cargo audit` to CI
- Fuzz: cargo-fuzz targets for `validate`, `fix`, and `validate_wrapper`

## [0.3.3] - 2026-04-18

- **SIMID rules**: 9 rules covering SIMID 1.0 (linear) and SIMID 1.1 (nonlinear) - type, URL, HTTPS, `variableDuration`, `<MediaFile>` fallback, `<IFrameResource>` presence
- Docs: SIMID coverage expanded to all spec versions (1.0, 1.1, 1.2) on vastlint.org

## [0.3.2] - 2026-04-17

- **MCP server**: `vastlint-mcp` crate published to MCP Registry; tools: `validate_vast`, `validate_vast_url`, `list_rules`, `explain_rule`, `fix_vast`

## [0.3.1] - 2026-04-17

- **Auto-fix in VS Code**: inline quick-fix actions wired up; fix API exported from npm package
- **Open VSX**: extension now published to Open VSX Registry in addition to VS Code Marketplace

## [0.3.0] - 2026-04-17

- **Erlang/Elixir NIF** (`vastlint_nif`): native binding for BEAM-based ad servers and RTB platforms
- Performance docs updated to production-realistic benchmarks (17–44 KB tags)

---

## [0.2.6] - 2026-04-12

- Build: idempotent `cargo publish` and `vsce publish` (skip if version already exists)
- WASM: smoke test fixes; both targets built before assemble step

## [0.2.5] - 2026-04-11

- npm + WASM packages added; `vastlint` available on npm for browser and Node.js use

## [0.2.4] - 2026-04-11

- **Line/column positions**: all issues now include `line` and `col` in JSON output and VS Code diagnostics

## [0.2.3] - 2026-04-08

- **FFI C layer** (`vastlint-ffi`): `libvastlint` shared library with C header; Go binding (`vastlint-go`) backed by the same core
- `mimalloc` global allocator in CLI and FFI for lower memory overhead

## [0.2.2] - 2026-04-08

- Release pipeline fixes: provenance cascade on skipped jobs, version bump order

## [0.2.1] - 2026-04-08

- Telemetry endpoint fix

## [0.2.0] - 2026-04-08

- **Go binding** (`vastlint-go`): full Go FFI wrapper; same 108 rules, zero CGO complexity for callers
- Version equalization: all crates and bindings move to a unified version scheme

---

## [0.1.0] - 2026-04-03

- Initial public release
- **vastlint-core**: 108 rules derived from IAB VAST 2.0–4.3; zero-dependency, zero-I/O Rust library; validates in under 1 ms on typical production tags
- **CLI**: `vastlint check` with single-file, glob, stdin, JSON output; `vastlint fix` auto-repair with `--dry-run` and `--out`
- **Web validator**: vastlint.org/validate - client-side WASM, no data leaves the browser
- **VS Code extension**: inline diagnostics with rule IDs and spec references
- **REST API**: `/api/validate` on RapidAPI, WASM-powered, sub-millisecond response
- **Homebrew tap**: `brew install aleksUIX/tap/vastlint`
