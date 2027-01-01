# Changelog

## 0.13.1 (unreleased, ledger #4784)

- Add `ikigai_fn::json::check_nesting` to check the depth of arrays and objects
  before parsing JSON. It reports the first depth past the caller's limit and
  rejects incomplete input.

## 0.13.0 (ledger #4625)

- Moved to ikigai-core 0.5.7, which enables clean reuse by default. The public API now
  uses core 0.5 types.

## 0.12.1 (ledger #4002)

- Scan template markers in linear time. Finding the `}` that closes a `$a{`, `$r{`, `$h{` or
  `$j{` used to read to the end of the text at every opener that has none, so a template of
  many unterminated openers filled in time quadratic in its length: 300 KB of `$h{` took
  5.5 s. The node budget never saw it, because such a template is one literal node. The
  scan now remembers what it has settled for each position, so a fill reads each byte a
  bounded number of times; the same 300 KB fills in about 12 ms. The marker grammar and
  every fill's output are unchanged: a differential test checks the new scan against the
  old one on every short input and on generated ones.

## 0.12.0 (unreleased; core 0.4.0 cascade, ledger #3910)

- Require `ikigai-core` 0.4.0 (scope opacity, structured denials). The public API now speaks
  core 0.4 types, so this is a minor release: a consumer on core 0.3 cannot mix them.
- Add `prefix_expand(&Kernel, &Scope, &Iri) -> Option<Iri>` (ledger #3377): the full name a
  short one stands for inside a scope's prefix corridors, so a composition can store the
  canonical name. It reads the tables `prefix_space` has bound (each passing `prefix_check`)
  from `Kernel::topology_in`, the declared arrangement, and rewrites with core's
  `AliasTable::canonicalize`, so there is one implementation of the rules. `None` when the
  corridors refuse the name, as resolution does, and `None` when a corridor that is not a
  prefix table stands in the walk: core 0.4 keeps live corridors inside the kernel, so such
  a corridor is never probed, and expansion can only decline, never name a different answer.
- Tests: drop the `ikigai-engine` dev-dependency (still on core 0.3) and its one REPL test in
  `tests/compose_arguments.rs`; it returns when engine moves to core 0.4. Conformance is
  0.15.0.

## 0.11.0 (ledger #3280)

- Add `ikigai_fn::markdown`: `render_untrusted` and `try_render_untrusted` turn Markdown from
  people the host does not trust into a well-formed XHTML fragment, and `map_text_nodes` lets a
  host run its own linkify over the result. The same walker is served by the pure, cacheable
  `markdown()` endpoint at `urn:iki:fn:markdown`. New dependency: `pulldown-cmark = "0.13.6"`,
  without its HTML writer.
- Add the pure, cacheable `digest()` endpoint at `urn:iki:fn:digest`, using core's
  BLAKE3 content identity for exact UTF-8 text. Include shared vectors for ports.

## 0.10.0 (ledger #2965)

- Move to ikigai-core 0.3.0, the scoped content store, so the public API now speaks core
  0.3 types. A host links this release with core 0.3. This crate calls neither
  `ContentStore::put` nor `put_replay`, so nothing else changes in what it serves.
- Test with ikigai-conformance 0.14.0. Drop the `ikigai-engine` dev-dependency until a
  release on core 0.3 is published: `tests/compose_arguments.rs` now issues the REPL's
  compose request through the kernel instead of parsing the REPL line.
- Add `html::form_pairs`, a strict form/query parser that preserves ordered pairs
  and reports malformed escapes and invalid UTF-8 at byte offsets in the original
  input. Add shared form vectors for ports and document which errors the text and
  byte percent decoders can return.

## 0.8.0 (ledger #2506)

- Compose marker arguments written as unquoted `<iri>` values are issued as
  references. The kernel settles them by the target contract; quoted angle values
  remain inline text. Quote literal markup arguments that begin and end with angle
  brackets (for example, `in="<i>x</i>"`). Template variables inside references are percent-encoded,
  and query delimiters inside angle brackets stay in the reference IRI. Requires
  ikigai-core 0.2.8 for contract-based reference settlement (K1).

## 0.7.2 (ledger #2528)

- `html::to_text` and the `html-to-text` endpoint at `urn:iki:fn:html-to-text`, in
  `space()`: the words HTML shows a reader, as one line of plain text. It is built on
  html5ever's WHATWG tokenizer (new dependency, `html5ever = "0.40"`, wasm-clean). Tags,
  attribute values, comments and `script`/`style`/`template` bodies are dropped and
  references are decoded. A block boundary or `<br>` separates words, and whitespace
  collapses. With it, a search over an RSS description or `content:encoded` matches words,
  not `strong`, `img` or `href`, and a page can show a summary as text. Declared pure
  and held to it by the conformance walk.

## 0.7.1 (ledger #2498)

- Declare compose's Source arguments as open, so REPL requests such as
  `source urn:iki:fn:compose src=urn:file:param.txt min=6` pass `min` to the
  template's `{min}` marker. The required `src` input is unchanged. This changes
  compose's contract IRI because the open argument set is part of the contract.
