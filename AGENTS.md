# styloria: detail for code agents and maintainers

`README.md` is the short introduction. This file holds the detail, and is
kept true at every release. API docs: <https://docs.rs/styloria>. Past changes:
`CHANGELOG.md`.

## Scope

A pure-Rust, general-purpose CSS parser and serializer, following
[CSS Syntax Level 3](https://www.w3.org/TR/2026/CRD-css-syntax-3-20261001/) as
of the 1 October 2026 Candidate Recommendation Draft. It has no dependencies,
and nothing in it is specific to EPUB, although
[epubveri](https://github.com/veripublica/epubveri) is its main consumer.

Rules the code follows:

- **The spec decides.** Where a specification and another tool disagree, the
  code follows the specification.
- **Three-valued answers.** Matching, the cascade and value checks answer
  Yes, No or Unknown. What cannot be settled from the input is Unknown, with
  a reason where the API has one, never a guess.
- **Errs toward silence.** A value is invalid only when even a lenient reading
  fails. Vendor-prefixed names and `var()` are left alone, and a custom
  property (`--*`) is invalid only outside `<declaration-value>?`, as in
  `--x: a)`.
- **Bounded on hostile input.** See [Limits](#limits).

## What it declines to do

- **No browser engine.** No computed values, layout, inheritance, or
  user-agent and user styles. The cascade covers author declarations only.
- **No environment.** `@media` conditions are parsed, not evaluated, because
  there is no device to evaluate them against. A rule under a condition is
  Unknown. `@media all` and an empty list count as always holding.
- **No value normalization in comparisons.** `compare_to` reads values as
  written.
- **No document tree.** The caller supplies one through the `Element` trait.
- **No fetching.** `@import` is followed only when the caller hands over the
  imported sheet (`Cascade::with_imports`).
- **No formatting preservation in the serializer.** It writes equivalent CSS:
  comments and original whitespace are gone. To change one rule and keep the
  rest, edit the source text using spans, and use `decode_stylesheet` and
  `encode_stylesheet` for the bytes.
- **No guessing an encoding.** Without the `legacy-cjk` feature, a multi-byte
  legacy encoding is `DecodeError::Unsupported`.
- **No judgement on whether something is allowed where it stands.** Blocks are
  lists of declarations and nested rules in source order, whatever rule holds
  them. Context rules belong to the caller, apart from the checks `validate`
  and `css2` list below.

## API

`src/lib.rs` re-exports the public API. Spans are byte offsets into the input,
and tree nodes borrow from it.

### Parsing

- `parse_stylesheet(css)` returns `(Stylesheet, Vec<SyntaxError>)`: the whole
  tree, a span on every node, and every recovered error sorted by position.
- `parse_block_contents(css)` does the same for the inside of a block, such
  as a `style="…"` attribute.
- `syntax_errors(css)` is a convenience for callers that want only the errors.
- `declaration_removal_span(source, span)` gives what to delete to remove a
  declaration, with its `;` and the whitespace up to the next token.
- `Tokenizer` exposes the tokens (`next_token`, `next_token_spanned`,
  `spanned`).

`SyntaxErrorKind`: `BadString`, `BadUrl`, `MalformedDeclaration`,
`UnterminatedRule`, `StrayCloseBrace`, `UnexpectedToken`,
`UnterminatedComment`, `UnterminatedString`, `UnterminatedUrl`,
`UnterminatedEscape`, `InvalidEscape`, `InvalidUnicodeRange`,
`InvalidSelector`, `InvalidSelectorStructure`, `UnknownPseudo`,
`NarrowedIdent`, `UndeclaredNamespacePrefix`, `NestingTooDeep`.

An error is reported where CSS Syntax names a parse error, and nowhere else.
A block, simple block or function that reaches the end of input is closed
there without one, and a top-level `--foo:hover { … }` is dropped without one.
`NestingTooDeep` is the exception: it is this parser's own limit, not a CSS
error.

A rule's `Block` says which: `closed` is true when its own `}` closed it,
false when the end of input did. The source text cannot tell you this alone:
`p { "}` ends in a `}` byte and never closed.

### Decoding

- `decode_stylesheet(bytes, protocol, environment)` follows CSS Syntax's
  order: byte order mark, protocol label, `@charset`, the referring document's
  encoding, UTF-8.
- `encode_stylesheet(text, encoding, bom)` is its inverse. A decode whose
  `Decoded::lossless` is true encodes back to the original bytes.
- `charset_rule(bytes)` reads the `@charset` label.

Supported: UTF-8, UTF-16, every single-byte encoding of the Encoding Standard,
and `replacement` (decode only).

### Selectors and matching

- `parse_selector_list`, `parse_relative_selector_list`: a `SelectorList` tree,
  with `specificity()` on its nodes, `An+B` and `resolve_nesting`.
- `SelectorList::matches(&element, &namespaces)` returns `Match`: `Yes`, `No`
  or `Unknown`. Unknown means the answer depends on something a static tree
  does not say (`:hover`, `:has()`), unless the caller answers it through
  `Element::pseudo_class`. Answers are about the element itself, so a
  pseudo-element answers `No`.
- `Element` is the caller's tree: nine required methods (`parent`,
  `prev_sibling`, `next_sibling`, `has_children`, `local_name`, `namespace`,
  `attribute`, `attribute_ns`, `is_html_document`) and four with defaults
  (`id`, `has_class`, `each_class`, `pseudo_class`). Overriding `has_class`
  requires overriding `each_class` too, because the cascade finds rules through
  it.
- `pseudo_class(name)` answers an argument-less pseudo-class the tree does not
  settle (`link`, `visited`, `active`, `hover`, …; lowercase, no colon). The
  default is `Unknown`. A caller that fixes a state, such as "every link
  unvisited", answers it. The matcher asks on every element it walks to, so
  `parent()` and the sibling methods must return elements that answer the same
  way. Which elements are links, and keeping the states consistent, are the
  caller's. Pseudo-classes with arguments, `:has()`, and a pseudo-class after a
  pseudo-element stay `Unknown`. Browsers take only colours from `:visited`
  rules; the specifications leave that to them, so the cascade does not.
- `Match` converts from `bool`.
- `Namespaces::from_stylesheet` collects `@namespace` prefixes. A selector
  using a prefix they do not declare is invalid and matches nothing, inside
  `:not()` too; `:is()` and `:where()` drop only that argument.
  `undeclared_prefix` finds it.

### Cascade

- `Cascade::new(&[Sheet])` or `Cascade::with_imports(&[Sheet], import)`, built
  once per document, in document order.
- `cascade.style_for(&element, inline)` returns an `ElementStyle`: every
  declaration that could apply, highest precedence first.
- `style.property(name)` returns a `PropertyAnswer`, with `status`,
  `decided_by()` and `decided_by_certain()`.
- `cascade.pseudo_elements_for(&element)` names the pseudo-elements rules could
  style on an element, and `cascade.style_for_pseudo(&element, name)` gives an
  `ElementStyle` for one. `style_for` covers the element itself only.
- `before.compare_to(&after)` returns a `StyleComparer`.
  `comparer.element(&a, a_inline, &b, b_inline)` returns a `StyleComparison`:
  a `status` and a list of `StyleDifference` (`pseudo`, `property`, `status`,
  `reasons`). The caller says which element corresponds to which.

It handles `!important`, the `style` attribute, `@layer`, specificity, order,
CSS Nesting, `@import` and shorthands with their longhands (`longhands(name)`).
A declaration whose value is certainly invalid is dropped, as a browser drops
it. `@supports` conditions go through `evaluate_supports`, where `Yes` means
"can hold" and `No` holds everywhere.

What a comparison answers:

- `Yes`: the possible winners are the same for every property, on the element
  and its pseudo-elements. `Yes` on every element of a document means the same
  computed values, as far as the limits below allow.
- `No`: two certain winners, or a certain winner and none, differ as written.
  `red` and `#f00` differ, since values are not normalized. So do
  `url(missing.png)` and `none`: whether that draws the same is the caller's to
  know.
- `Unknown`: a possible winner is uncertain and not the same in both states;
  or the winners are written under different names (`margin: 0` and
  `margin-left: 0`, `all`); or one side has a CSS-wide keyword and the other
  nothing; or `differing_at_rules` is not empty.

`!important` alone does not count when the winner stays the same. A property no
data source knows is ignored. Limits: a `url()` is compared as text, so moving a
sheet is not seen, and the condition behind `Sheet::conditional` is the
caller's and is not compared.

`UnknownReason`: `Selector`, `Conditional`, `ConditionalSheet`, `Nested`,
`Logical`, `Prefixed`, `Revert`, `NarrowedIdent`.

### CSSOM

`cssom_declarations(&sheet)` and `cssom_block_declarations(&items)` (a `style`
attribute) return every declaration in source order as a `CssomDeclaration`
(`declaration`, `context`, `kept`). The field `kept` says whether the parsed
stylesheet, the CSS Object Model a browser builds, still holds the declaration:

- `Kept::Yes`: it is there, even when nothing applies it. A rule inside a false
  `@supports` or `@media` condition stays, and so does a `var()` value.
- `Kept::No { reason, span }`: it is dropped. `span` is what drops it, the
  outermost cause when there are several. `DropReason`: `InvalidValue`,
  `InvalidSelector`, `UndeclaredPrefix`, `UnknownAtRule`, `InvalidAtRule`,
  `InvalidLayer`, `InvalidSupports`, `NotAllowedHere`, `ImportantNotAllowed`.
- `Kept::Unknown { reason, span }`: the specifications leave it open, or this
  crate cannot tell. A drop inside it still gives `No`. `KeptUnknown`: `Value`,
  `VendorSelector`, `Selector7129`, `NonstandardAtRule`, `UnreadAtRule`,
  `PageSelector`, `PageUndefined`, `KeyframeAnimationProperty`,
  `ImportantDescriptor`.

`DeclarationContext`: `Style`, `Keyframe`, `Page`, `PageMargin`, `Descriptors`,
`PositionTry`, `Unread`.

It differs from the cascade, which asks what can style an element. The cascade
drops a false `@supports` and skips `@font-face`; this does neither. The
contexts follow their specifications:
- `@page` takes the page properties of CSS Paged Media 3 Appendix A.1, and a
  margin rule those of A.2;
- a keyframe drops `!important`;
- `@position-try` takes only its own properties.

The results were checked against Firefox 160's `cssRules` on about 125
stylesheets. Two cases follow the specification instead:
- Firefox drops `@page { direction: rtl }`;
- Firefox drops `font-family` in `@font-face { p { … } font-family: x }`.

### At-rule preludes

`parse_namespace_rule`, `parse_import_rule`, `parse_layer_rule` and
`parse_media_query_list` return structure. `MediaQueryList::always_holds` says
whether a list is empty, `all` or `only all`.

### Validation

- `validate_stylesheet(css)`, `validate_parsed_stylesheet(&sheet)`,
  `validate_declaration_list(css)`, `validate_parsed_block(&items)` return
  `Diagnostic`s, each with `span`, `kind` and `name`. For `InvalidValue`, the
  span covers the value and `name` is the property. Its `at_rule` names the
  at-rule the declaration is in, and its `valid_under` says if an older reading
  would take the value: `ValidUnder::Css2` (the 1998 Recommendation) or
  `ValidUnder::QuirksMode` (CSS Values 4 Appendix C). A browser reading to
  today's specs still drops it; what that means for a document is the caller's.
  `UnknownDescriptor` has `at_rule` and `valid_under` as well, and
  `UnknownProperty` has `valid_under`: `Css2` when CSS2 had the name and its
  grammar takes the value.
- `check_value`, `check_declaration`, `check_descriptor` return `ValueCheck`:
  `Valid`, `Invalid` or `Unknown(UnknownValue)`. `valid_under` and
  `descriptor_valid_under` give the older reading of one declaration, also when
  its name is the part that is unknown.

`DiagnosticKind`: `UnknownProperty { valid_under }`,
`UnknownDescriptor { at_rule, valid_under }`,
`InvalidValue { at_rule, valid_under }`,
`UnknownAtRule`, `MisplacedAtRule`, `UnknownMediaFeature`,
`ImportantInKeyframe`.

`UnknownValue`: `UnknownProperty`, `PrefixedProperty`, `NoGrammar`, `Empty`,
`Substitution`, `BadToken`, `OtherSpecification`, `PrefixedValue`, `Unread`,
`TooComplex`, `NarrowedIdent`.

Grammars come from mdn-data (`MDN_DATA_VERSION`, now 2.37.2), read in CSS Values
4's value definition syntax, with cited corrections where the specifications
are ahead of it. A value in a specification's grammar is Valid even if no engine
has it yet. The CSS-wide keywords fit properties, and descriptors only in
`@page`. CSS2's grammars come from its own Appendices F and G, with the 2003
errata's Known Errors, and serve `valid_under` and `css2`.

### CSS2

`css2_departures(&sheet)`, `css2_block_departures(&items)` (a `style`
attribute) and `css2_declaration_departures(&decl)` list what is outside CSS2
(REC-CSS2-19980512), in source order, each with a `Css2DepartureKind` and a
span. CSS2 §3.1 is the test: written to Appendix D's grammar, with only the
at-rules, property names and values CSS2 defines. EPUB 2 cites that
Recommendation, but nothing here is specific to EPUB.

`Css2DepartureKind`: `AtRule { name }`, `MisplacedAtRule { name }`,
`AtRulePrelude { name }`, `Namespace { prefix, used }`, `MediaQuery`,
`NestedRule`, `MisplacedDeclaration`, `Property { name, why }`,
`Value { property }`, `Selector(SelectorDeparture)`.

- `PropertyDeparture` splits names: `VendorPrefixed { prefix }` (CSS 2.1
  §4.1.2.1's shape), `Custom` (`--*`) and `Undefined`. All three are outside
  CSS2.
- `SelectorDeparture`: `PseudoElement` (`::`), `Combinator` (`~`, `||`),
  `AttributeOperator` (`^=` `$=` `*=`), `AttributeFlag`, `AttributeValue`,
  `Namespace`, `FunctionalPseudoClass` (an argument other than one
  identifier), `Nesting`, `Identifier` (a name starting with `-`) and
  `Other`.
- `Namespace`'s `used` says whether a type or attribute selector carries the
  prefix; a default namespace is always used.
- Values are matched against CSS2's own base types: its units only, no math
  functions, `#rgb` and `#rrggbb` only, no exponent. In `@page`, an `em` or `ex`
  length is out too (§13.2.1).

Where the grammar takes any identifier, the name is not judged: a pseudo-class
or pseudo-element after one colon (`:last-child`), a media type
(`@media amzn-kf8`). A rule that is out is one finding, and nothing inside it
is checked again.

### References

`url_references(&sheet)` and `block_url_references(&items)` give every URL with
its context and form. `selector_references(&sheet)` gives every element name,
class, id and attribute the selectors name, with escapes resolved.

### Serialization

- `serialize_stylesheet(&sheet)`, `serialize_block_contents(&items)`, and
  functions for the smaller pieces (`serialize::serialize_rule` and others).
- `serialize_stylesheet_for_xml(&sheet)` writes CSS that can stand inside an
  XHTML `<style>` as it is: no `<`, `&` or `]]>`, with CSS escapes where a
  string or name holds one. It returns `XmlSafeError` with the span where
  nothing can stand in (a `<` delimiter in a media query, the nesting selector
  `&`).

### Features

`legacy-cjk`, off by default, adds Shift_JIS, EUC-JP, ISO-2022-JP, GBK, gb18030,
Big5 and EUC-KR, decode and encode, from the Encoding Standard's indexes dated
2024-09-18. It adds about 310 KiB to a WebAssembly build.

### Stability

styloria is pre-1.0, so a breaking change lands in a `0.x.0`. The error and
diagnostic enums are exhaustive on purpose: a new class of error is a new
variant, and an exhaustive `match` has to take it. The `NarrowedIdent` variants
exist because w3c/csswg-drafts#7129 is open, and may change when it is decided.

## Limits

| Constant | Value | What happens past it |
| --- | --- | --- |
| `MAX_NESTING_DEPTH` | 256 | The parser skips to the matching close bracket and reports `NestingTooDeep`; the rest of the sheet still parses. |
| `MAX_SELECTOR_DEPTH` | 32 | Deeper pseudo-class arguments are kept unread and not reported as errors; `resolve_nesting` returns `None`. |
| `MAX_RESOLVED_SIMPLES` | 4096 | `resolve_nesting` returns `None`; the cascade gives `UnknownReason::Nested`. |
| `MAX_MATCH_STEPS` | 4096 | The match answers `Unknown`. |
| `MAX_VALUE_STEPS` | 65536 | The value check answers `Unknown(TooComplex)`. |
| `MAX_IMPORT_DEPTH` | 32 | Imports are followed no deeper. |

Value verdicts are cached per thread, at most 8,192 of them. Parsing is linear:
the input is tokenized once and brackets are paired up front.

## Measurements

Measured on 0.18.0, on an Apple M2 Pro, best of 10 passes, over the stylesheets
of one shelf of 562 real EPUB books: 878 sheets, 2.6 MB, and 64,404 `style`
attributes. They are not benchmarks of your input.

| Stage, whole shelf | Time |
| --- | --- |
| Parse (about 140 MB/s) | 19 ms |
| Validate the parsed sheets | 8 ms |
| Build each sheet's cascade | 16 ms |
| Parse and validate the `style` attributes | 25 ms |

100,000 nested `@media` rules parse and validate in about 10 ms.

`compare_to` was checked against Firefox 158's computed styles, on the element and
its `::before`, `::after`, `::first-line`, `::first-letter` and `::marker`, in 1,506
sampled documents with images and fonts left out. In the 1,001 where every element
compared `Yes`, no computed style differed; the edit reached an element in 113 of
those. It is one browser and a horizontal, left-to-right shelf.

## Layout

No `tests/` directory: tests sit beside the code, in `#[cfg(test)]` modules and
`src/values/tests.rs`, `src/cssom/tests.rs` and `src/css2/tests.rs`, plus doc
tests.

| Path | Holds |
| --- | --- |
| `src/lib.rs` | Public re-exports |
| `src/tokenizer.rs`, `src/token.rs` | CSS Syntax §4; byte-based, tokens borrow from the input |
| `src/parser.rs` | CSS Syntax §5, property-blind; tree and errors |
| `src/span.rs` | `Span`, `Spanned` |
| `src/decode.rs`, `src/cjk.rs` | Bytes to text and back; multi-byte encodings |
| `src/selector.rs`, `src/matching.rs` | Selector tree and specificity; matching |
| `src/narrowed.rs` | The reading from before csswg-drafts#7129 |
| `src/cascade.rs` | The per-element query |
| `src/cssom.rs` | Which declarations the parsed sheet keeps |
| `src/at_rule.rs` | At-rule preludes, `evaluate_supports` |
| `src/validate.rs`, `src/values/` | Diagnostics; value grammars |
| `src/css2.rs` | What is outside CSS2 |
| `src/properties.rs` | Shorthands and logical properties |
| `src/references.rs` | What a sheet points at |
| `src/serialize.rs` | The tree back to CSS |

`#[allow(clippy::if_same_then_else)]` on `serialize_name` is deliberate; the
comment above it says why.

## Build and test

CI runs these on every push to `main` and on pull requests:

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --all-features
cargo build --lib --target wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --all-features
cargo +1.95 check --lib
```

The minimum supported Rust version is 1.95, the one version every veripublica
crate declares. The wasm32 builds matter because epubveri ships WebAssembly.
`Cargo.lock` is not committed, since this is a library. A dependency, even a
dev one, is not added casually: there are none today.

CI also checks out
[epub-test-books](https://github.com/veripublica/epub-test-books) at a pinned
tag, unzips the books' `.css` files and names the directory in
`STYLORIA_TEST_BOOKS_CSS`. `tests/test_books.rs` then checks styloria's own
invariants on them:
- decoding works, and a lossless decode encodes back;
- nothing panics;
- every span lies in the text;
- `cssom_declarations` gives every declaration once, in source order;
- serializing is a fixed point.

Without the variable, that test says it skipped.

Any change to the tokenizer or the parser's hot paths should be measured on
real stylesheets, not only on synthetic tests.

## Contributing and security

Pull requests are welcome under AGPL-3.0-only, inbound = outbound: the
contributor keeps the copyright and signs no agreement; see `CONTRIBUTING.md`.
Report security problems as `SECURITY.md` says, not in a public issue.

## Licence

`AGPL-3.0-only`: see `LICENSE`. Releases up to 0.23.2 were also offered under
a commercial licence; that offer has ended.
