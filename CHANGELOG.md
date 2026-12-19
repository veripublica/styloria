# Changelog

All notable changes to `styloria` are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
styloria is pre-1.0, so new features and breaking changes both land as
minor-version bumps (`0.x.0`), per [Cargo's SemVer compatibility
rules](https://doc.rust-lang.org/cargo/reference/semver.html).

## [0.26.0] - 2026-12-20

### Changed

- **A single trailing comma in a media query list adds no entry.**
  `parse_media_query_list` gave `screen,` as `[screen, Invalid]`, following
  the 2021 Editor's Draft. CSS Syntax 3 §5.4.10, in the Candidate
  Recommendation Draft of 1 October 2026, stops once the last comma is
  discarded, so the list is `[screen]`. A trailing comma followed only by
  whitespace (`@media screen, {`) also adds no entry, just as an
  all-whitespace list is the empty list. A leading or doubled comma (`,screen`,
  `screen,,print`) still makes an `Invalid` entry. Only the list a caller
  reads changes. Cascade and validation answers stay the same, because an
  `Invalid` entry never matched and was never reported.
- **An `@layer` statement after an `@import` or `@namespace` ends their
  place.** Before, an `@layer` statement was skipped anywhere among them. In
  `@import "a.css"; @layer x; @import "b.css";` the second `@import` is now
  misplaced, as CSS Cascade 5 says ("Declaring a Layer Without Styles": any
  `@layer` rule after an `@import` or `@namespace` makes every later one
  ignored). The same goes for an `@namespace` after one, as in
  `@namespace x url(u); @layer y; @namespace z url(v);`. Firefox 162 drops
  all three. An `@layer` statement before the first one still stands
  (`@layer a; @import "b.css";`). Only a rule that counts moves the order: a
  dropped `@import`, or an invalid `@layer` statement, moves nothing. Three
  things change with it. The validator reports `MisplacedAtRule` for such a
  rule. `Namespaces` does not declare its prefix. The cascade does not follow
  such an `@import`.

## [0.25.0] - 2026-12-09

### Added

- **`css2` module: what a stylesheet holds outside CSS2**
  (REC-CSS2-19980512), the Recommendation EPUB 2 cites.
  `css2_departures(&sheet)`, `css2_block_departures(&items)` and
  `css2_declaration_departures(&decl)` list each construct outside Appendix D's
  grammar or CSS2's at-rules, property names and values, in source order, each
  with a `Css2DepartureKind` and a span. The kinds:
  - at-rules CSS2 lacks, or in a place its grammar has none;
  - `@namespace`, with its prefix and whether a selector uses it;
  - media queries where CSS2 takes a media type;
  - nested rules, and declarations directly in `@media`;
  - property names (vendor-prefixed, custom or undefined);
  - values;
  - selector pieces (`::`, `~`, `^=`, `:not(.a)`, `ns|E`, …).

  A name after one colon and a media type name are not judged, since the
  grammar takes any identifier there.

### Changed

- **CSS2's value grammars now include the 2003 errata's Known Errors and CSS2's
  own base types.** This affects `valid_under`, `descriptor_valid_under` and
  the `valid_under` of diagnostics. The errata add `transparent` as a border
  colour and allow `0` without a unit for angles, times and frequencies. A
  shorthand takes `inherit` only alone. The base types are CSS2's own: its
  units only, no `calc()`, `#rgb` and `#rrggbb` only, no exponent, and
  identifiers that do not start with `-`. So `marker-offset: 1rem` is no longer
  `ValidUnder::Css2`.

## [0.24.0] - 2026-12-05

### Changed

- **styloria is now licensed under AGPL-3.0-only alone.** Releases up to
  0.23.2 were also offered under a commercial licence; that offer has ended,
  and `LICENSE-COMMERCIAL.md` is gone. Nothing changes for anyone already
  using styloria under the AGPL.
- **Pull requests are welcome** under AGPL-3.0-only. Contributors keep their
  copyright and sign no agreement; `CONTRIBUTING.md` says how.

## [0.23.2] - 2026-11-28

### Changed

- **The manifest no longer sets `homepage`.** It was the same URL as
  `repository`, which crates.io already shows, and newer Cargo releases
  warn about the duplicate.

## [0.23.1] - 2026-11-22

### Changed

- **The minimum supported Rust version is now 1.95** (was 1.88). Every
  veripublica crate now declares the same version, so one toolchain builds
  them all. Nothing in styloria needs it. With Cargo's MSRV-aware resolver
  (resolver 3, the edition 2024 default), a project on an older toolchain
  stays on 0.23.0.

## [0.23.0] - 2026-11-22

### Added

- **`Element::pseudo_class`: the caller can answer a state.** The matcher asks
  it for every argument-less pseudo-class it cannot settle from the tree
  (`:link`, `:visited`, `:any-link`, `:active`, `:hover`, …), on every element
  it walks to. The default answers `Unknown`, as before, so nothing changes
  until a caller overrides it. A caller asking "if every link were unvisited"
  wraps its element type and answers `link`, `visited` and `any-link` for the
  elements its host language calls links. Arguments (`:lang()`, `:dir()`),
  `:has()` and a pseudo-class after a pseudo-element stay `Unknown`.
- `impl From<bool> for Match`.

## [0.22.0] - 2026-11-21

### Added

- **`cssom_declarations` and `cssom_block_declarations`: does the parsed
  stylesheet keep this declaration?** They return every declaration in source
  order with a `Kept`: `Yes`, `No` with a `DropReason` and the span that drops
  it, or `Unknown` with a `KeptUnknown`. The answer reflects what the CSS Object
  Model holds, not what applies. A rule in a false `@supports` or `@media`
  stays, and so does a `var()` value. The rule drops for an invalid selector,
  an undeclared prefix, an unknown at-rule, an at-rule whose prelude fails its
  grammar, or a place its context does not allow. Each at-rule's context
  follows its specification: `@page` takes CSS Paged Media 3's page properties,
  including `direction`. The results were checked against Firefox 160.

## [0.21.0] - 2026-11-18

### Changed

- **`Block` is a struct, with a new `closed` field.** It was an alias of
  `Spanned<Vec<BlockItem>>`; its `node` and `span` fields keep their names, so
  code that only reads a block still builds. Code that builds one, or names
  the alias's type, does not.
- **Only the pseudo-classes a specification allows may follow a
  pseudo-element** (Selectors 4 §3.6.3). Any other one makes the selector an
  `InvalidSelectorStructure`, and the rule is dropped: `p::before:first-child`,
  `p::after:checked` and `p::before:not(.x)` are now in this group. These stay
  valid:
  - the user action pseudo-classes, `:is()`, `:where()`, and a `:not()` of
    allowed pseudo-classes (`p::before:hover`, `p::before:not(:focus)`), after
    any pseudo-element;
  - anything after `::part()` and `::details-content`;
  - `:disabled` after `::scroll-button()`, and `:target-current`,
    `:target-before` and `:target-after` after `::scroll-marker`;
  - `:current` after `::search-text`;
  - `:only-child` after the view-transition pseudo-elements below
    `::view-transition`.

  `:is()` and `:where()` pass the restriction to their arguments and, being
  forgiving, drop the ones it rules out: `p::before:is(.x)` is valid, with an
  empty `:is()` (`dropped: 1`) that matches nothing.
- **`::part()::part()` is valid.** CSS Pseudo-Elements 4 §5 allows every
  pseudo-element after an element-backed one, and such a selector never
  matches. 0.20 reported it as an `InvalidSelectorStructure`.
- **A pseudo-class right after a vendor-prefixed pseudo-element is not an
  `UnknownPseudo`.** WebKit's scrollbar pseudo-classes are unprefixed
  (`::-webkit-scrollbar:horizontal`, `:decrement`, `:window-inactive`), and
  a prefixed name was already exempt. A pseudo-element after it, or an error
  inside a known pseudo-class's arguments, is still reported.
- **`column-width` and `columns` take no sizing keywords.** `stretch`,
  `contain`, `min-content`, `max-content` and `fit-content` were Unknown, from
  an at-risk section of CSS Sizing 3. The CSSWG resolved to drop that section
  (w3c/csswg-drafts#14574, 2026-10-26), so under Multicol 2's
  `auto | <length [0,∞]>` they are Invalid and report `InvalidValue`.
- **`ui-serif`, `ui-sans-serif`, `ui-monospace` and `ui-rounded` are no family
  names.** CSS Fonts 4 §2.1.1 keeps every `<generic-font-family>` keyword out
  of `<font-family-name>`, so `@font-face { font-family: ui-serif }` and
  `font-family: ui-serif foo` are Invalid, as `serif` already was. WebKit,
  Gecko and Blink all accept the `@font-face` form. As a generic family,
  `font-family: ui-serif` stays Valid.

### Added

- **`Block::closed`**: true when the block's own `}` closed it, false when
  the end of input did (§5.5.4 names no parse error, so since 0.20 no
  `SyntaxError` says so). Reading this off the source is not safe: a block
  that never closed can end in a `}` byte of a token it dropped, as in
  `p { "}`, `p { ; \}` or `p { a: b; [}`.

## [0.20.0] - 2026-11-12

### Changed

- **Syntax errors follow CSS Syntax's parse errors.** Where the specification
  names a parse error there is a `SyntaxError`, and where it names none there is
  none. This breaks any code matching `SyntaxErrorKind`:
  - `UnterminatedBlock` is gone. A rule's block, a simple block or a function
    that reaches the end of input is closed there without a parse error
    (§5.5.4, §5.5.9, §5.5.10), so `p { color: red` is a complete rule.
  - `DroppedCustomPropertyRule` is gone. A top-level `--foo:hover { … }` is
    still dropped, but §5.5.3 names no parse error for it.
  - New: `UnterminatedComment`, `UnterminatedString`, `UnterminatedUrl` (a
    comment, string or unquoted url that reaches the end of input),
    `UnterminatedEscape` (a `\` as the last code point), `InvalidEscape` (a `\`
    before a newline, outside a string), and `StrayCloseBrace` (a `}` in a
    top-level rule's prelude, which reports alongside the rule's own error).
- **A custom property's value must fit `<declaration-value>?`** (CSS Syntax 3
  §7.2): `--x: a)`, `--x: { a ] }` and `--x: a ! b` are Invalid, report
  `InvalidValue` and drop from the cascade.
- **Only defined sub-pseudo-elements may follow a pseudo-element.**
  `p::before::before` and `p::marker::before` are an `InvalidSelectorStructure`;
  `::before::marker`, `::part(x)::before`, `::slotted(*)::marker` and
  `::column::scroll-marker` are fine.

### Added

- **`SyntaxErrorKind::UndeclaredNamespacePrefix`**: a style rule whose selector
  uses a prefix no `@namespace` before it declares (`svg|rect`, `[xlink|href]`).
  Such a selector is invalid (CSS Namespaces 3). A prefix counts only for the
  rules after its `@namespace`, and a rule dropped for it does not make a later
  `@namespace` misplaced.
- `SelectorList::undeclared_prefix` and `ComplexSelector::undeclared_prefix`.

### Fixed

- **A selector with an undeclared prefix matches nothing, `:not()` included.**
  `:not(svg|rect)` matched every element when `svg` was not declared; the rule
  is now dropped, in `matches` and in the cascade. `:is()` and `:where()` drop
  only that argument.

## [0.19.0] - 2026-11-02

### Added

- **`DiagnosticKind::InvalidValue` says where a value came from and where it
  would fit.** It is now `InvalidValue { at_rule, valid_under }`, which breaks
  any code matching the old unit variant. `at_rule` names the at-rule (`None` in
  a style rule). `valid_under` is a new `ValidUnder`: `Css2` when CSS2's own
  grammar (1998) takes the value, such as `@font-face { font-family: Arial,
  sans-serif }` or `display: compact`, and `QuirksMode` for a unitless number in
  a property of CSS Values 4 Appendix C, such as `width: 150`.
- `valid_under` and `descriptor_valid_under` ask the same of one value.
- **`DiagnosticKind::UnknownDescriptor` and `UnknownProperty` say the same.**
  They are now `UnknownDescriptor { at_rule, valid_under }` and `UnknownProperty
  { valid_under }`, which breaks any code matching them. `valid_under` is `Css2`
  when CSS2 had the name and its grammar takes the value: `@font-face {
  font-variant: small-caps }` and `marker-offset: 1px`, but not `font-variant:
  banana`. `descriptor_valid_under` and `valid_under` answer for these too.

### Changed

- **Descriptors no longer take the CSS-wide keywords.** `@font-face {
  font-weight: inherit }` is Invalid now: CSS Values 4 gives those keywords to
  properties, and a descriptor is not inherited. `@page` is left as it was.
- **A generic family cannot be, or start, an unquoted family name.** `@font-face
  { font-family: serif }`, `src: local(serif)` and `font-family: serif foo` are
  Invalid (CSS Fonts 4 §2.1.1). `ui-serif` and the like stay Valid, since every
  engine tested keeps them.

### Fixed

- **A keyword inside a longer family name is Valid.** `inherit simple`, `simple
  default` and `local(inherit A)` were Invalid. Web Platform Tests and the
  engines tested keep them, and w3c/csswg-drafts#13692 is open on the text.
- **Descriptors the specifications define are no longer unknown.** `@font-face`
  takes `font-width`, `font-named-instance` and `font-language-override` (CSS
  Fonts 4), and `font-size` and the four `superscript-*` and `subscript-*`
  overrides (CSS Fonts 5). `ascent-override`, `descent-override` and
  `line-gap-override` take two values (CSS Fonts 5). `@page` takes
  `page-margin-safety`, whose grammar was already here. So `@font-face {
  font-size: 12 }` is Valid and `font-size: 12pt` is `InvalidValue` with `Css2`.
- **Properties the specifications define are no longer unknown.** 21 names, from
  CSS Sizing 4 (`size`, `min-size`, `max-size`), CSS Animations 2, Pointer
  Animations 1, CSS Animation Triggers 1, CSS GCPM 4, CSS Grid 3, CSS Flexbox 2,
  CSS Overflow 5, CSS Shapes 2, CSS Text 5 and SVG 2, each with its grammar. A
  value in a style rule goes by that grammar: `size: 10px 2em` is Valid, `size:
  landscape` is `InvalidValue` with `Css2`. `@supports` reads these names as any
  other: a fitting value is Yes.
- **The cascade reads the shorthands among them.** `size`, `min-size` and
  `max-size` set their width and height, so `style_for` counts `size: 10px`
  against `width`. So do `event-trigger`, `pointer-timeline` and
  `timeline-trigger-range`. `animation-delay` is a shorthand of
  `animation-delay-start` and `animation-delay-end` and takes both (CSS
  Animations 2).
- `path-length` has SVG 2's grammar: mdn has the range outside the type.
- `revert-rule` is a CSS-wide keyword (CSS Cascade 5 §7.3.6), in value checks and
  in the cascade, where it is Unknown like `revert`.
- Value checking follows the specifications' grammars for 51 more properties,
  descriptors and types where mdn-data lags. Among them are `font-style: left`,
  `text-align: "."`, `@font-face { font-style: auto }`, `<line-width>`'s
  `hairline`, and the logical and page-float values of `float` and `clear`.
  A value in a specification's grammar is Valid whether or not an engine has it
  yet. `text-align: "ab"` is Invalid, as CSS Text 4 asks for one character.
- `column-width: min-content` and its like are Unknown: the section adding them
  is likely to be dropped (w3c/csswg-drafts#14574).

## [0.18.0] - 2026-11-01

### Added

- **Pseudo-elements in the cascade.** `Cascade::style_for_pseudo` gives the
  declarations that could apply to one pseudo-element of an element, and
  `Cascade::pseudo_elements_for` names the ones rules could style on it.
  `ComplexSelector::matches_pseudo` and `ComplexSelector::pseudo_element` are
  the same on one selector. `:before` and `::before` are one name. A
  pseudo-class on the pseudo-element (`::before:hover`) and a functional one
  (`::part(x)`) are at most Unknown. `style_for` does not change: a
  pseudo-element is still not the element.
- **Comparing two states of a document.** `Cascade::compare_to` gives a
  `StyleComparer`, whose `element` answers whether a change to the stylesheets,
  or to the document, reaches an element and its pseudo-elements: `Yes` (the
  same), `No` (a property certainly differs as written) or `Unknown`, with each
  `StyleDifference` by property. Values are read as written and not normalized.
  An uncertain declaration is the same only under the same conditions, so
  `@media print` and `@media screen` differ though the rule inside is one. Rules
  that style no element (`@font-face`, `@keyframes`, `@page`, …) are compared
  for the document as a whole (`differing_at_rules`); a difference among them
  turns every `Yes` into `Unknown`.

## [0.17.0] - 2026-10-28

### Added

- **The multi-byte legacy encodings**, behind a new `legacy-cjk` feature
  (off by default): Shift_JIS, EUC-JP, ISO-2022-JP, GBK, gb18030, Big5 and
  EUC-KR decode and encode as the Encoding Standard says, byte for byte,
  from tables generated from its indexes (2024-09-18). They add about
  300 KiB to a WebAssembly build, which is why they are optional. Without
  the feature nothing changes: a stylesheet in one of them is still
  `DecodeError::Unsupported`. With it, the same 7 encodings were checked
  against encoding_rs: every 1- and 2-byte input, every 3-byte EUC-JP
  input, every gb18030 4-byte shape, every code point, and random input,
  with no difference.
- **`replacement` decodes**, feature or not: any input but none becomes a
  single U+FFFD, as the Encoding Standard and CSS Syntax say for labels
  such as `iso-2022-kr` and `hz-gb-2312`. It used to be
  `DecodeError::Unsupported`. It has no encoder, so `encode_stylesheet`
  still gives `EncodeError::Unsupported`.

`Decoded::lossless` now says what the round trip promise needs: every byte
decoded, *and* none was one of two spellings of a character. Only the
multi-byte encodings have such spellings (Shift_JIS's NEC and IBM rows, a
redundant ISO-2022-JP escape, gb18030's 0x80), so nothing changes for the
encodings supported before.

### Changed

The 2026 CSS Syntax CRD took some code points at or above U+0080 out of the
ident code points (U+00A0, `‣`, `◰`, …), so they now stand alone as delims.
w3c/csswg-drafts#7129 is open again, and engines still read them as names.
Where that change alone decides, the answer is now Unknown rather than
invalid. The tokenizer is unchanged: it follows the current text.

The old reading is rebuilt from the tokens exactly, checked against the
same text with those code points escaped. The one shape it leaves unsure is
a name ending at an exponent's sign (`‣1e+3`).

- **Breaking:** `UnknownValue::NarrowedIdent`. A value that fails its
  grammar, but fits when such code points are read as name code points
  (`@counter-style { symbols: ‣ }`), is Unknown, not Invalid. A value whose
  old reading fails too (`content: ‣`, `width: ‣1.5`) stays Invalid.
- **Breaking:** `SyntaxErrorKind::NarrowedIdent`. A style rule's selector
  that fails only in the same way (`.‣`, `p:not(.a‣)`) reports this kind at
  the code point, instead of `InvalidSelector`. One that fails in both
  readings keeps its old error.
- **Breaking:** `UnknownReason::NarrowedIdent`. The cascade reads such a
  rule both ways, nested rules following their parent's two readings,
  forgiving `:is()`/`:where()` arguments included. Where the readings answer
  an element alike, the answer stands; where they differ, in the match or
  in its specificity, it is Unknown with this reason. A rule only the old
  reading keeps is no longer dropped.
- **Breaking:** `SelectorReference::narrowed_ident`. `selector_references`
  gives the references of both readings: one found in only one of them
  (`#◰` names the id `◰` only before #7129), or in a rule dropped in only
  one, is marked. `dropped` now means dropped in both.

The `NarrowedIdent` variants (`UnknownValue`, `SyntaxErrorKind` and
`UnknownReason`) and the `narrowed_ident` field of `SelectorReference` track
w3c/csswg-drafts#7129, which is open. They may change or be removed once the
CSS WG decides, in a further breaking release, so do not build on them as
settled API.

## [0.16.1] - 2026-10-22

Value checking follows the specifications where mdn-data's grammars lag
behind them, and keywords a specification leaves to the UA are Unknown rather
than Invalid. No API change.

### Fixed

- `check_value` no longer calls spec-valid values invalid where mdn-data's
  grammars lag behind the specifications. Each correction names its source
  in the grammar generator:
  - CSS Text 3: `text-align: justify-all`, `text-justify: distribute`.
  - CSS Images 3: `image-rendering: optimizeSpeed` and `optimizeQuality`,
    which a UA must accept.
  - CSS Sizing 3 and 4: `stretch`, `contain`, `stretch()` and `calc-size()`
    on `width`, `height`, their `min-`/`max-` and logical forms.
  - CSS Values 5: the `size` keyword in `calc-size()`'s calculation.
  - MathML Core: `display: math`, `block math`, `inline math`.
  - CSS Shapes 1 on CSS Images 4's `<radial-size>`: `circle(50%)`.
  - CSS Color 5: relative colors (`rgb(from red r g b)`, and likewise
    `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`, `color()`)
    and `alpha()`.
- Keywords whose support a specification leaves to the UA are
  `Unknown(OtherSpecification)`, not Invalid: SVG 1.1's `writing-mode`
  values (`tb-rl`, `lr-tb`, …, optional for non-SVG UAs per CSS Writing
  Modes 4) and `invert` in `outline-color` and `outline` (CSS UI 3). Such a
  keyword now counts anywhere in the value, so a shorthand holding one is
  Unknown too.

## [0.16.0] - 2026-10-22

Serialization gains an XML-safe mode for an XHTML `<style>` element
(`serialize_stylesheet_for_xml`), and the serializer no longer runs two
comment-separated tokens together. Five spec checks are added: unknown
pseudo-classes and pseudo-elements (a syntax error), and unknown and misplaced
at-rules, unknown media features and `!important` inside keyframes (diagnostics).
The cascade evaluates `@supports`
and drops what no browser applies. This is a breaking release: `SyntaxErrorKind`
gains one variant and `DiagnosticKind` four, so an exhaustive `match` on either
must take them.

### Added

- **XML-safe serialization**: `serialize_stylesheet_for_xml` writes a
  stylesheet that can be the text of an XHTML `<style>` element as it
  stands, with no XML escaping: no `<`, `&` or `]]>`, and only characters
  XML 1.0 allows. In strings, identifiers, hashes, units and URLs they
  become CSS escapes (`\3c `, `\26 `, `\3e `), which an XML and an HTML
  parser both pass through. Where no escape keeps the meaning it returns an
  `XmlSafeError` with the span and an `XmlSafeErrorKind`: a `<` or `&`
  delimiter (`@media (width < 600px)`, the nesting selector `&`), a `<!--`,
  a `]]>` spelled by tokens, or a `<bad-url-token>` holding one of these
  characters.

- **Unknown pseudo-classes and pseudo-elements are reported**, as
  `SyntaxErrorKind::UnknownPseudo`: `:hovr`, `::befor`, `:hover()`, a bare
  `:not`. Selectors Level 4 makes a selector holding a pseudo the UA does
  not know invalid, and a browser drops the rule, so the cascade drops it
  too. The names are MDN's `selectors.json` plus what the specs' Editor's
  Drafts define and MDN does not list yet (`src/pseudos.rs`, generated).
  Vendor-prefixed names are never reported. Inside `:is()` and `:where()`
  the argument is dropped, as for any error there. `SyntaxErrorKind` gains
  a variant, which breaks an exhaustive `match` on it.

- **Unknown and misplaced at-rules are reported**:
  `DiagnosticKind::UnknownAtRule` for an at-rule no specification defines
  (`@medai`, `@fontface`; vendor-prefixed names exempt), and
  `DiagnosticKind::MisplacedAtRule` for an `@import` after another valid
  rule, an `@namespace` after one other than `@import`, or either inside a
  block. A browser ignores both.
- **Unknown media features are reported**, as
  `DiagnosticKind::UnknownMediaFeature`: `(min-widht: 600px)`,
  `(min-orientation: portrait)`, in `@media` and `@import` queries at any
  depth of `not`/`and`/`or`. Media Queries 4 evaluates an unknown feature
  as unknown, so the query never holds. Vendor-prefixed features are exempt
  and media types are not checked.
- **`!important` inside a keyframe is reported**, as
  `DiagnosticKind::ImportantInKeyframe`: CSS Animations 1 has such a
  declaration ignored. `DiagnosticKind` gains four variants in all.

- **`@supports` conditions are evaluated**: `evaluate_supports` answers
  `Yes`, `No` or `Unknown` for an `@supports` prelude (CSS Conditional 3,
  4 and 5). A declaration is judged by its value grammar, `selector()` by
  the selector parser, `<general-enclosed>` is `No`, and `font-tech()`,
  `font-format()` and `at-rule()` are `Unknown`. The cascade drops an
  `@supports` rule, or an `@import` whose `supports()` is `No`: no browser
  applies it. A `Yes` stays conditional, since a reading system may not
  implement the feature.

### Changed

- **Rules a browser drops no longer end the `@import` section.** CSS
  Cascade 5 requires `@import` to precede every other *valid* rule, so an
  unknown at-rule or a style rule with an invalid selector before it no
  longer keeps it out of the cascade. The same holds for `@namespace` and
  the namespaces a selector resolves against.

### Fixed

- **The serializer kept tokens apart only by luck.** Comments are not
  written, so two tokens a comment separated ran together: `1px/**/2px`
  came out as the dimension `1px2px`, `a/**/b{}` as the selector `ab`,
  `@media/**/screen` as `@mediascreen`. Every `serialize_*` function now
  writes `/**/` between two tokens that would merge (CSS Syntax's
  serialization table, plus a number before `-` and a `<` before `!`). The
  output changes in three more ways: a run of whitespace is written as one
  space, so serializing is a fixed point; a `\` delimiter keeps its
  newline; and output that would start with U+FEFF gets `/**/` first, so it
  is not read back as a byte-order mark. Checked on the shelf with `/**/` at
  every token boundary (35,916 variants): the output always reads back to
  the input's tokens. One tree has no text: a nested rule whose prelude is
  only `name:` reads back as a declaration (a browser drops both).

## [0.15.0] - 2026-10-21

Descriptor values are checked against their at-rule's grammar: `check_descriptor`
answers for `@font-face`, `@counter-style`, `@page` and the other descriptor
at-rules, reporting `DiagnosticKind::InvalidValue` where a value is certainly
invalid, and `@font-face`'s `src` follows CSS Fonts 4. Parsing is 11% faster. This
release is additive: no enum gains a variant, but `validate` reports new
`InvalidValue` diagnostics inside descriptor at-rules, where 0.14 was silent.

### Added

- **Descriptor values are checked** against their at-rule's grammar:
  `@font-face`, `@counter-style`, `@page`, `@font-palette-values`,
  `@property` and `@view-transition`, from mdn-data's `at-rules.json`.
  `check_descriptor(at_rule, name, value)` answers as `check_value` does,
  and `validate` reports an invalid descriptor value as
  `DiagnosticKind::InvalidValue`, with the descriptor as its name.
  Properties inside `@page` are checked as properties.
- `@font-face`'s `src` follows CSS Fonts 4, not mdn's older grammar:
  `format()` takes keywords (`format(woff2)`), `tech()` is read, and since a
  browser skips an entry it cannot parse, `src` is Invalid only when no
  entry fits.
- `<unicode-range-token>` is read, so `unicode-range` is checked.

### Changed

- `parse_stylesheet` no longer builds a selector tree to check a plain
  selector list (types, `*`, classes and ids joined by combinators), whose
  validity it can see without one: parsing the shelf is 11% faster. Trees
  and errors are unchanged.
- `validate` now reports values inside descriptor at-rules, where 0.14 was
  silent: a consumer sees `InvalidValue` diagnostics it did not see before.
  On the 878 shelf sheets that is 18 distinct values (470 declarations), and
  Firefox 158 drops every one of them, most often a fallback list in
  `@font-face`'s `font-family` (`"Arial", sans-serif`), which leaves the
  whole rule without a family. Property verdicts are unchanged.

## [0.14.0] - 2026-10-21

The cascade becomes a query: for each element and property, `Cascade` answers
`Yes`, `No` or `Unknown`, with the reason an answer cannot be settled, and it
follows CSS Nesting and `@import`. Alongside it come a shorthand table generated
from MDN's data, stylesheet decoding and encoding as CSS Syntax 3 defines them,
listings of the URLs and selectors a stylesheet references, and value checking
against mdn-data's grammars, which reports `DiagnosticKind::InvalidValue`. This is
a breaking release: `DiagnosticKind` gains a variant, so an exhaustive `match` must
take it, and `type_selector_names` is replaced by `selector_references`.

### Added

- **The cascade, as a query** (`cascade` module). `Cascade::new` takes a
  document's stylesheets in order (each `Sheet` may be marked conditional,
  for a `<link media>`); `style_for(element, inline)` matches every rule
  once and returns every declaration that could apply, highest precedence
  first, the element's own `style` attribute included;
  `ElementStyle::property(name)` answers `Match::Yes`, `No` or `Unknown`
  for one property, with every setter's declaration and rule (and so their
  spans). Precedence follows CSS Cascade 5: `!important`, the `style`
  attribute, `@layer` order (reversed for `!important`), specificity, order
  of appearance. Shorthands set their longhands and `all` sets everything
  but `direction`, `unicode-bidi` and custom properties. What cannot be
  settled is Unknown and says why (`UnknownReason`): an Unknown selector, a
  rule inside `@media`/`@supports`/`@container`/`@scope`/`@document`/
  `@starting-style`, a conditional sheet, a nested style rule too large to
  resolve, a logical property standing for a physical one (or the reverse),
  a vendor prefix, `revert`. A declaration whose value is certainly invalid
  sets nothing.
- **`longhands(name)`**: the longhands a shorthand sets, nested shorthands
  expanded, from a table generated from MDN's data (mdn-data 2.37.2) and
  completed with the reset-only sub-properties the specs name (`border`
  resets `border-image`, `font` resets `font-variant-*` and
  `font-size-adjust`, …).
- **CSS Nesting in the cascade.** A nested style rule is resolved through
  its parent (`SelectorList::resolve_nesting`): `&` becomes `:is(parent)`
  and counts the parent list's highest specificity, a selector with no `&`
  or a leading combinator gets `&` put in front, and `&` outside any style
  rule is the root. Declarations after a nested rule come after it in the
  order of appearance. Only a rule whose resolved selector would pass
  `MAX_RESOLVED_SIMPLES` stays Unknown (`UnknownReason::Nested`); inside
  `@scope`, `&` at the top stays Unknown.
- **`Cascade::with_imports`** follows `@import`: the caller returns the
  imported sheet, and its rules count where the `@import` stands, in its
  `layer()`, conditional under a media list or `supports()`. Only imports
  in their proper place count; cycles are followed once, nesting is bounded
  by `MAX_IMPORT_DEPTH`.
- **Stylesheet decoding** (`decode` module). `decode_stylesheet(bytes,
  protocol, environment)` follows CSS Syntax 3 §3.2 and the Encoding
  Standard: byte order mark, protocol label, byte-exact `@charset "…";`
  (`utf-16be`/`utf-16le` read as UTF-8), the referring document's encoding,
  UTF-8. It returns the text (BOM removed, borrowed when the input is valid
  UTF-8), the `Encoding` used, `had_bom`, and `lossless`: whether every
  byte decoded. UTF-8, UTF-16BE/LE and all 28 single-byte encodings decode,
  from tables generated from the WHATWG index files; a multi-byte legacy
  encoding or `replacement` is `DecodeError::Unsupported`, with the label as
  written and where it came from. `encode_stylesheet` writes text back in
  the same encoding, so a lossless decode round-trips byte for byte.
  `charset_rule` reads the declaration off the raw bytes, label as written,
  even when decoding fails. `Encoding::for_label` is the standard's "get an
  encoding", all 228 labels.
- **References** (`references` module). `url_references(sheet)` lists every
  URL in source order, at any depth: the value as CSS reads it, the span of
  the whole construct, its form (`url()` token or function, `src()`, a bare
  string where one is a URL: `@import`, `@namespace`, `image-set()`, or a
  bad-url token with its text) and its context (`@import`, `@namespace`, a
  declaration's property and the at-rule holding a descriptor, a prelude).
  `block_url_references` does the same for a `style` attribute.
  `selector_references(sheet)` lists every type, class, id and attribute
  selector in every style rule, nested and conditional ones and pseudo-class
  arguments included, escapes resolved, each with its span, its rule, and
  whether it is at the top level, inside an argument, or in a rule a browser
  drops (`#09 { }`).
- **Value checking** (`values` module). `check_value(property, value)` and
  `check_declaration` answer `Valid`, `Invalid` or `Unknown` with an
  `UnknownValue` reason, against mdn-data's grammars (`MDN_DATA_VERSION`,
  2.37.2) read in CSS Values 4's value definition syntax, with the base
  types, units and math functions read natively and omitted commas handled
  as §2.6 says. Invalid only when even a lenient match fails (undefined
  types and unknown functions fit anything); `var()`/`env()`/`attr()`,
  bad-url tokens, empty values, vendor-prefixed properties and values,
  properties outside the `UnknownProperty` table and
  `display: oeb-page-head`/`oeb-page-foot` are Unknown. CSS-wide keywords
  fit everything. Bounded by 1,024 steps per component value, at most
  `MAX_VALUE_STEPS`; past it, Unknown. Shelf: 88,442 style-rule
  declarations in 26 ms, 444 Invalid in 62 books; each of the 206
  distinct invalid values is rejected by Firefox 158's `CSS.supports` too.
- **`DiagnosticKind::InvalidValue`**: `validate_*` reports a property
  declaration whose value `check_declaration` finds certainly invalid, in
  style rules (any depth) and `style` attributes, not in descriptors. The
  span covers the value's bytes exactly, `name` is the property; one per
  declaration. A new variant, so an exhaustive `match` must take it.
- **`declaration_removal_span(source, span)`**: what to delete to remove a
  declaration, its `;`, and the whitespace up to the next token.
- **`MediaQueryList::always_holds`**: an empty list, `all` or `only all`.
  `@media all` and `@media {…}` are no longer conditions in the cascade.

### Removed

- **`type_selector_names`**: `selector_references` gives the same names
  (`top_level` and `in_argument` tell where they stand), with classes, ids
  and attributes besides.

### Changed

- **The cascade drops an invalid declaration**, as a browser does:
  `width: banana` no longer sets `width`. An Unknown value still counts. On
  epublift's 39 books no answer changes.
- **Value verdicts are remembered** per thread (at most 8,192, keyed by the
  property and what matching reads of the value), and the cached path
  allocates nothing on a hit. Shelf: validate 51 → 7 ms a pass, cascade
  build 56 → 12 ms, 64,404 `style` attributes 68 → 25 ms; verdicts
  identical.
- **The cascade tries only the rules an element can match**, found by the
  id, class or name its selectors' subject requires, as browsers do.
  `Element::each_class` (default: the `class` attribute) names the classes;
  an implementation that overrides `has_class` overrides it too. Shelf:
  `style_for` on 2.2 million elements 2.32 → 0.37 s, every candidate list
  identical.
- **Matching has a step budget** (`MAX_MATCH_STEPS`, 4096 compounds tried
  per call, arguments included); past it the answer is `Unknown`. Nested
  `:is()` with descendant combinators, which a resolved `&` produces,
  otherwise multiplies the work by the tree's depth per level: 255 nested
  rules took 15 s on one element, unbounded with `& &`. On the 562-book
  shelf (2.2 million elements) no answer changes.

## [0.13.0] - 2026-10-18

One selector parser, which builds a tree with specificity, and selector
matching against the caller's own tree. A selector list is now a
`SelectorList` of spanned nodes, `matches` answers three-valued (`Yes`, `No`,
`Unknown`) through the `Element` trait, and the preludes of `@namespace`,
`@import`, `@layer` and `@media` are read as structure. This is a breaking
release: `validate_selector_list` and `validate_relative_selector_list` are
replaced by `parse_selector_list` and `parse_relative_selector_list`, and the
new `SyntaxErrorKind::InvalidSelectorStructure` breaks any exhaustive `match`
on `SyntaxErrorKind`.

### Changed

- **One selector parser, which builds a tree.** `parse_selector_list` and
  `parse_relative_selector_list` replace `validate_selector_list` and
  `validate_relative_selector_list`: they return a `SelectorList`
  (`ComplexSelector` → `CompoundSelector` → `SimpleSelector`, a span on every
  node) or the `SyntaxError`s, still at most one per comma-separated
  selector. `type_selector_names` is read from the same tree.
- **Arguments with a fixed grammar are now checked**: `:not()` and `:has()`
  (selector lists), `:nth-child()` and its family (`An+B`, and `of S`).
  `:is()` and `:where()` are forgiving, as the spec says: a bad argument is
  dropped, not reported. Other pseudo-classes and pseudo-elements, known or
  not, are still accepted with their arguments unread.
- **Newly reported as `InvalidSelector`**, a token with no place in any
  selector that 0.12 let through: a second flag after an attribute value
  (`[a=x i s]`), a stray token inside `:not()`, `:has()` or
  `:nth-child(… of …)` (`:not(. a)`), and an empty `:not()`. epubcheck
  reports these too.
- **New `SyntaxErrorKind::InvalidSelectorStructure`** for valid selector
  pieces put together in a way Selectors does not allow: an id that is not
  an identifier (`#1a`), a type or universal selector after another simple
  selector (`[x]p`; `&div` stays valid), anything but a pseudo-class or
  pseudo-element after a pseudo-element (`p::before.x`), a pseudo-element
  before the last compound (`p::before span`), an `An+B` that does not
  parse (`:nth-child(foo)`), an empty `:has()`, at any depth.
  Browsers drop such a rule; epubcheck 5.4.0 accepts it, so a caller can map
  it apart. A selector with both kinds reports the `InvalidSelector`, so the
  cap of one error per comma-separated selector stays. Breaking for an
  exhaustive `match` on `SyntaxErrorKind`. No stylesheet on the 878-sheet
  shelf changed.

### Added

- **`Specificity`**, ordered as the cascade compares it, on `SelectorList`,
  `ComplexSelector` and `SimpleSelector`. `:is()`, `:not()` and `:has()`
  take their most specific argument, `:where()` is zero, and
  `:nth-child(… of S)` adds S to its own class. `&` counts as zero, since its
  value is the parent rule's.
- **`AnB`** (CSS Syntax §7), with `matches(index)`.
- **`MAX_SELECTOR_DEPTH`** (32): selector arguments deeper than this come
  back as `PseudoClass::Other`, unread, so that `:is(:is(…))` at the
  parser's nesting limit cannot overflow the stack.
- **Selector matching** (`matching` module). The caller describes its tree
  through the `Element` trait — parent, previous and next sibling element,
  whether it has children, local name, namespace URI, attributes, and
  whether the document is HTML (names compare case-insensitively) or XML
  (they do not). `SelectorList::matches` and `ComplexSelector::matches`
  answer `Match::Yes`, `No` or `Unknown`; Unknown stands for what a static
  tree cannot settle (`:hover`, `:has()`, `&`, a relative
  selector's leading combinator, a dropped `:is()` argument) and propagates
  as three-valued logic. The answer is about the element itself: a
  selector ending in a pseudo-element (`img::before`) answers No, since it
  styles a generated box, not the element. `Namespaces` carries the `@namespace` prefixes;
  an undeclared prefix matches nothing, as in a browser.
- **Structured at-rule preludes** (`at_rule` module): `parse_namespace_rule`,
  `parse_import_rule` (url, `layer`/`layer(name)`, `supports(…)`, media
  queries), `parse_layer_rule` (statement, named block, anonymous block)
  and `parse_media_query_list` (`[not|only]? type [and condition]?` or a
  condition alone; a rejected query becomes `MediaQuery::Invalid`, which
  never holds, and the rest of the list stands). Conditions are kept as
  written, not evaluated. Each returns `None` for a prelude its grammar
  rejects; none reports a `SyntaxError`. `Namespaces::from_stylesheet`
  reads the `@namespace` rules in their proper place at the head of a
  sheet and ignores later ones, as a browser does.

## [0.12.0] - 2026-10-02

CSS Syntax Level 3 as of the **1 October 2026 Candidate Recommendation
Draft**, and one parse tree instead of two. This is a breaking release: the
per-level entry points are gone, and a nested rule in a style rule's block is
now a rule rather than an error.

### Changed

- **One call parses everything.** `parse_stylesheet(css)` returns the whole
  tree and every `SyntaxError` in it, sorted by position; `parse_block_contents(css)`
  does the same for a `style="…"` attribute. Every node carries its span, as
  the `spanned` tree did. Before, parsing stopped at each `{ … }` and a caller
  descended one level per call, because the 2021 text left a block's meaning
  to each at-rule's own spec. The 2026 CRD reads *every* rule's block with the
  same §5.5.5 "consume a block's contents", so that reason is gone.
- **A block is a list of `BlockItem`s** — `Declaration` or `Rule` — in source
  order. The spec groups consecutive declarations; the flat list loses
  nothing and is the order a validator reports in. `QualifiedRule::block` and
  `AtRule::block` are `Spanned<Vec<BlockItem>>` (alias `Block`).
- **Each block item is a declaration or a nested rule, decided as §5.5.5
  says.** What that changes, from 0.11:

  | input | 0.11 | 0.12 |
  |---|---|---|
  | `p { color: red; a { color: blue } }` | `MalformedDeclaration` at `a` | a nested rule, no error |
  | `p { . a { } }` | `MalformedDeclaration` | a nested rule + `InvalidSelector` |
  | `p { a { } color: red; }` | one malformed declaration up to `;` | a rule, then a declaration |
  | `@media x { color: red }` | `UnterminatedRule` | a declaration, no error |
  | a rule inside `@font-face { … }` | skipped in silence | a rule, visible |
  | `p { color: red {} }` | a declaration | a rule + `InvalidSelector` (§5.5.6: a `{}` block may only be a whole value) |
  | `@media print { p { } i` (trailing fragment) | `UnterminatedRule` | `MalformedDeclaration` |
  | `--foo:hover { … }` at top level | a qualified rule | dropped, reported as `DroppedCustomPropertyRule` |

  `color red;` and `1px: red;` are still one `MalformedDeclaration` /
  `UnexpectedToken` each. Which kinds can occur at the top level and which
  inside a block is now a table on `SyntaxErrorKind`.
- **`!important` follows the spec's rule** everywhere: the last two
  non-whitespace values, stripped from the value. The value-based path used
  to accept any `!` and any `important`, and kept both in the value.
- **The at-rule table no longer decides how a block is parsed**, only whether
  nested preludes are checked as selectors (`@media`, `@supports`,
  `@container`, `@layer`, `@scope`, `@document`, `@starting-style`; not
  `@keyframes`, not at-rules this crate does not know).
- **Non-ASCII ident code points are the CRD's narrower set**
  (w3c/csswg-drafts#7129): letters of every script still are, but U+00A0
  NO-BREAK SPACE, the other Unicode spaces and the C1 controls now tokenize
  as delims. No stylesheet on the 852-sheet test shelf changed.
- **`validate` walks the tree** instead of re-parsing `@media` bodies, and
  so reaches declarations it could not before: in nested style rules, in
  `@keyframes` blocks, directly inside a conditional group rule, and in a
  `style` attribute's nested rules.
- **`serialize` writes the tree.** `serialize_declaration_list` is now
  `serialize_block_contents`.

### Added

- **`Token::BadUrl` carries its raw text**, from `url(` to the `)` that ended
  recovery, so a caller can quote it without re-tokenizing.
- **`Token::UnicodeRange { start, end }`.** §5.5.6 re-reads the value of a
  `unicode-range` declaration with unicode ranges allowed, so
  `U+0-7F, U+4??` comes back as two ranges instead of an ident, numbers and
  dimensions. Nowhere else: `u+a { }` is still a selector.
- **`SyntaxErrorKind::DroppedCustomPropertyRule`** for a top-level rule that
  starts like a custom property. §5.5.3 drops it without naming a parse
  error; it is reported so the dropped content leaves a trace. The span
  covers the whole construct.
- **`validate_relative_selector_list`.** A style rule nested in a style
  rule has a relative selector list for a prelude (CSS Nesting §2.1), so
  `p { > a { } }` is valid and is not reported; `> a { }` at the top level
  still is.
- `validate_parsed_stylesheet` and `validate_parsed_block`, for a caller that
  already holds the tree; `Rule::prelude`, `Rule::block` and
  `BlockItem::span`.

### Removed

- The position-less `Parser` and its types (`styloria::Stylesheet` and
  friends at the crate root are now the spanned ones), the `spanned`
  module, `parse_rule_list`, `parse_declaration_list_from_values`,
  `parse_at_rule_block`, `BlockContents`, `DeclarationListItem`,
  `parse_declaration_list(_with_errors)` and `parse_stylesheet_with_errors`.
  `SPAN_PROTOTYPE.md`, which described the two-tree design.

### Fixed

- **`validate_stylesheet` was quadratic in `@media` nesting**, and then
  overflowed the stack: it re-parsed each conditional group rule's body
  from text, one level at a time. 100,000 nested `@media` ran for minutes and
  then aborted the process. It is now one walk over the tree; the same input
  parses and validates in about 10 ms.
- **A backslash at the end of input is an escape** (U+FFFD), per §4.3.8,
  which only disqualifies a newline (WPT `escaped-eof.html`). It was a delim.
- **A NUL is U+FFFD**, an ident code point (§3.3), inside names and strings
  as well as escapes. It was a delim.
- The serializer escapes a newline in a `url()` value by code point (a
  backslash-newline is not an escape), escapes non-ASCII code points that are
  not ident code points, and writes a bad string so it re-reads as one
  rather than swallowing what follows.

### Performance

The input is tokenized once and every bracket paired with its closer in the
same pass, so "try a declaration, then re-read as a rule" is decided by
looking at one level of tokens and building the item once — linear however
deeply the input nests. Property names are looked up in a hash table built
at compile time rather than by binary search over a lower-cased copy.

On the 852 stylesheets of the test shelf, `parse_stylesheet` plus
`validate_stylesheet` went from 125 ms to 50 ms per pass, with the same 34
errors at the same positions; validating the tree already parsed
(`validate_parsed_stylesheet`) brings it to 21 ms. Parsing alone runs at
about 130 MB/s. Peak memory on the 3–4.5 MB hostile inputs measured is below
0.11's.

## [0.11.0] - 2026-08-18

### Added

- **`parse_at_rule_block`** — read an at-rule's `{ … }` block as whatever
  that at-rule holds, returning `BlockContents::Declarations` or
  `BlockContents::Rules` ([#4](https://github.com/veripublica/styloria/issues/4)).

  0.10.0 gave a caller both readings of a block; it did not say **which** one
  a given at-rule wants, so a consumer kept that table itself. That table is
  a fact about CSS, not about the consumer, and the copy in epubveri was
  incomplete in the way such a copy always becomes: it knew the
  conditional-group rules and not `@keyframes`, so a keyframe block was read
  as declarations and `0% { opacity: 0 }` came back as one malformed
  declaration — an error on valid CSS, measured against epubcheck, which
  reports nothing there. `@-webkit-keyframes`, `@starting-style` and any
  unregistered at-rule holding rules failed the same way.

  Three readings, and the middle one is why the table cannot live in a
  caller's list of names:

  - **Rules with selectors** — `@media`, `@supports`, `@container`,
    `@layer`, `@scope`, `@document`, `@starting-style`. Preludes go through
    `validate_selector_list` as before.
  - **Rules whose preludes are not selectors** — `@keyframes`. A keyframe
    selector (`from`, `to`, `0%`) is correct under CSS Animations 1 §3 and
    malformed under Selectors 4, so simply adding `keyframes` to a grouping
    list turns one invented error into two. Preludes come back unexamined;
    this crate carries no keyframe-selector grammar, and inventing one would
    be a restrictive check nobody asked for.
  - **Declarations** — everything else, including at-rules this crate has
    never heard of. There a chunk shaped like a nested rule is skipped in
    silence rather than blamed, which is the direction the unknown case has
    to fail in: CSS keeps gaining at-rules, so the table is permanently one
    release behind the language, and its ignorance must not become an error
    on a valid stylesheet. A malformed *declaration* is still reported —
    that is malformed whatever the block turns out to hold.

  A vendor prefix is stripped before the lookup, which is what carries
  `@-webkit-keyframes` and `@-moz-document`.

  This does not take back the deferral `parse_rule_list` and
  `parse_declaration_list_from_values` were built on. **When** to descend
  into a block is still entirely the caller's decision, and
  `parse_stylesheet_with_errors` still reports about rules and says nothing
  about what is inside them. What moved here is **what** a block holds.

### Fixed

- **An at-rule in a declaration list is returned rather than dropped.**
  `parse_declaration_list_from_values` skipped an `@…` chunk in silence while
  the text-based `parse_declaration_list_with_errors` returned it as a
  `DeclarationListItem::AtRule`. Neither is a parse error — §5.4.2 consumes
  an at-rule in a declaration list quite happily — but a caller that wants to
  judge whether one is *misplaced* (a nested at-rule in a style rule's block
  is CSS Nesting, which the CSS Snapshot puts outside the official definition
  of CSS) could not see the construct at all, and a validator built on this
  had a false negative it could not have found from here.

  The "both entry points agree" test could not see it either: its ten inputs
  were all declarations. It now compares the returned items and not only the
  error kinds, over at-rule inputs as well — checked by re-dropping them and
  watching it fail.

### Changed

- **The docs now say which entry point reports what.** `MalformedDeclaration`
  was documented as though it were a property of the CSS rather than of the
  call you made — it cannot come from `parse_stylesheet_with_errors`, which
  does not descend into blocks. That silence is what #4 was opened about, and
  it cost a consumer a hand-rolled declaration walk. The `spanned` module
  header now carries the table of which entry point to reach for given what
  you hold.

## [0.10.0] - 2026-08-17

### Added

- **`parse_declaration_list_from_values`** — read already-parsed component
  values as a declaration list, returning the declarations and their
  `SyntaxError`s ([#4](https://github.com/veripublica/styloria/issues/4)).

  The twin of `parse_rule_list`, and needed for the same reason. A `{ … }`
  block holds either rules or declarations; CSS Syntax Level 3 does not say
  which, and only the caller knows. `parse_rule_list` already offered that
  interpretation for component values — the declaration side accepted source
  text only, which a caller holding a block no longer has. So the one
  remaining way to read a block as declarations was to write the walk
  yourself, and a consumer did: "is this a well-formed declaration" had ended
  up outside the CSS crate purely because of that asymmetry.

  Input is component values rather than text for the same reason
  `parse_rule_list` takes them: **spans stay absolute**, so a caller can point
  at a line and column in the original stylesheet rather than into a
  re-tokenized fragment.

  An empty chunk (`{;}`, `a;;b`) is not an error — §5.4.4 discards a stray
  `<semicolon-token>`, so it is valid CSS and this stays silent about it.

### Fixed

- **A malformed declaration is one error, not one per token.** §5.4.2 says a
  parse error in a declaration list discards component values up to the next
  `<semicolon-token>` or EOF. The ident branch did that; the fallback branch
  discarded a single component value and looped, so `1px: red` produced
  `UnexpectedToken` twice and then `MalformedDeclaration` — three errors for
  one broken declaration, which a consumer mapping every kind to one message
  id reports three times. Recovery still resumes at the next declaration:
  `1px: red; color: blue` is one error and one declaration.

  Same shape as the selector fix in 0.9.1 (#3), arriving by a different
  route. Both entry points are now asserted to agree over a set of inputs, so
  the text-based and value-based paths cannot drift.

## [0.9.1] - 2026-08-17

### Fixed

- **A broken selector is reported once, not once per bad token**
  ([#3](https://github.com/veripublica/styloria/issues/3)).
  `validate_selector_list` pushed a `SyntaxError` for every component value it
  could not accept, so a badly broken prelude became a pile rather than a
  finding. A stylesheet beginning with a stray declaration is the shape that
  exposed it: per CSS Syntax the whole of `text-indent:1.5em;\n@page` becomes
  one qualified rule's prelude, and the walk blamed the `:`, the `1.5em`, the
  `;` and the `@page` of the *next* rule — four errors for one mistake, the
  last of them pointing at well-formed CSS.

  The reporting unit is now the **comma-separated selector**, which is neither
  of the two wrong answers. Per token is the pile above; per prelude would
  lose the case that motivates the check at all, since
  `. h-100, . y-100 { }` really is two independently broken selectors and a
  caller fixing them needs both named. That case still reports two.

  This is not "stop at the first error": each part is still walked in full,
  because `validate_complex` recurses into attribute selectors and the walk is
  what finds them. Only the reporting is capped, and a test pins the
  difference — two malformed attribute selectors in two parts stay two errors.

  No API change. Callers that count `SyntaxErrorKind::InvalidSelector` will
  see fewer of them on malformed input and no change on valid input; measured
  downstream against a 336-book corpus with epubcheck as the oracle, exactly
  one book moves, from 4 findings to epubcheck's own 1.

## [0.9.0] - 2026-08-09

### Added

- **`parse_rule_list`** — read already-parsed component values as a rule list,
  returning the rules and their `SyntaxError`s. For the body of a
  conditional-group at-rule (`@media`, `@supports`, `@container`, `@layer`),
  which holds *rules* where an `@font-face` or `@page` body holds
  *declarations*.

  Preludes go through `validate_selector_list`, exactly as they do for a
  top-level rule. Before this, a malformed selector was reported at the top
  level and **silently accepted one `@media` deep** — CSS Syntax §5.4.2 hands
  an at-rule's block on as a simple block, and nothing inside it was ever
  re-entered as a rule, so the selector check was never reached (issue #2).

  It takes component values rather than source text so that spans stay
  **absolute**: errors point into the original stylesheet, not into a
  re-tokenized fragment.

  The crate still carries no per-at-rule knowledge — CSS Syntax does not say
  which at-rules hold rule lists and which hold declarations, so the caller
  decides *when* to call this. What the caller no longer has to reimplement is
  where each nested rule's prelude ends.

## [0.8.0] - 2026-08-04

### Added

- **`type_selector_names`** — every element name written bare at the head of a
  compound selector in a qualified rule's prelude, with its span. `h4.note em`
  yields `h4` and `em`; classes, ids, attributes, pseudos and `*` yield
  nothing, and a namespace-qualified `svg|circle` yields the local name.

  It reports what a selector *names*, not whether the name is a real element —
  that needs a vocabulary this crate does not have. It exists so a consumer can
  lint for a type selector that can match nothing: `h4a` is valid CSS and a
  typo for `h4` or `.h4a`, and is otherwise invisible.

## [0.7.1] - 2026-08-03

**No library changes** — the parser, the API and the output are identical to
0.7.0. A patch, so consumers on `0.7` pick it up (or ignore it) without
touching their manifests.

### Internal

- The release guard reads the manifest version with **jq** instead of an
  inline `python3` one-liner, removing the last interpreter the release path
  depended on. `cargo metadata` still supplies the JSON — it is cargo's own
  parse of the manifest, the same source `cargo publish` reads.

  `jq -e` is load-bearing rather than decoration: the python one-liner raised
  `StopIteration` if the package was missing, but a bare jq filter prints
  nothing and exits 0, which would compare the tag against an empty string
  and pass. With `-e` a filter that matches nothing exits 4, and `pipefail`
  carries that out of the pipe.

  Verified in both directions before release — a mismatched tag exits 1 with
  its `::error::` line, a missing package exits 4 — because this guard stands
  in front of an upload that can never be undone. Publishing is also the only
  way to exercise the changed guard in CI: `verify_only` checks out an
  existing tag, and every existing tag predates the change.

## [0.7.0] - 2026-08-03

A bound on parser recursion. Before this release a ~1.2 KB stylesheet could
abort the host process.

### Fixed

- **Deeply nested CSS no longer overflows the stack.** "Consume a component
  value" and "consume a simple block" are mutually recursive in CSS Syntax
  Level 3, and nothing bounded the descent, so nesting cost one stack frame
  per level. Four shapes reach it — `a{color:((((…))))}`,
  `@media all{@media all{…}}`, `rgb(rgb(rgb(…)))` and `:is(:is(:is(…)))` —
  and on 0.6.1 all four abort between 10,000 and 20,000 deep on an 8 MiB
  main thread, proportionally sooner on a 2 MiB worker thread. In Rust a
  stack overflow is `SIGABRT`, not a catchable panic, so no caller could
  defend against this downstream; the bound has to live here.

  Both parsers are bounded — the plain one and `spanned` — since a consumer
  may use either, and fixing one would have left the other open.

### Added

- **`MAX_NESTING_DEPTH`** (256), the new limit, public so consumers can
  reason about it. Sized from data rather than taste: across a 65-book EPUB
  shelf the deepest stylesheet nests **2** (median 2, p95 2), CSS getting
  deep only through `@media`-wrapped rules and nested functions. That leaves
  the limit ~128x above real-world CSS and far below the crash.

- **`SyntaxErrorKind::NestingTooDeep`**, reported by `spanned` when the
  limit is reached. Unlike the other variants this is not a defect in the
  CSS — it says the parser declined to descend and the content below that
  point went unparsed. Reporting it rather than truncating silently is the
  point: a caller cannot otherwise tell a refused stylesheet from a shallow
  one.

  Past the limit the parser stops descending but keeps consuming, so the
  token stream stays balanced and the rest of the stylesheet still parses
  normally.

### Breaking

- `SyntaxErrorKind` gained a variant, so an exhaustive `match` on it needs a
  new arm. That compile error is intended — it is how a consumer finds out
  there is a new condition to classify.

## [0.6.1] - 2026-07-26

**No library changes** — the parser, the API and the output are identical to
0.6.0. This release exists to exercise the new automated pipeline end to end,
and is a patch so that consumers on `0.6` pick it up (or ignore it) without
touching their manifests.

### Internal

- Releases now publish to crates.io from CI, authenticated by **trusted
  publishing (OIDC)**: a `v*` tag creates the GitHub Release *and* uploads the
  crate, with no stored registry token and nothing typed by hand. Guarded by
  tag/manifest version agreement, a no-op skip when the version is already
  published, and the test suite against the tagged commit.
- First CI workflow: `cargo fmt --check`, clippy with `-D warnings`, the
  tests, and a `wasm32-unknown-unknown` build on every push and PR. The wasm
  build is there for downstream consumers that ship WebAssembly — it catches
  a wasm-incompatible change on the commit that causes it.

## [0.6.0] - 2026-07-26

### Added

- **`SyntaxErrorKind::InvalidUnicodeRange`** — a `U+…` unicode-range with more
  than six hex digits in a run, which is more than any code point needs
  (`U+10FFFF` is the maximum), so malformed under any reading. This mirrors
  what epubcheck's CSS scanner reports as `SCANNER_ILLEGAL_URANGE`, and its
  rule really is only that: nothing checks range ordering, whether `?` only
  trails, or whether the endpoints make sense.

  Detection is anchored on the `u` **token**, so a `U+00000000` inside a
  string or a comment cannot be mistaken for a range — scanning the source
  text directly would report both. The character run is then counted in the
  source, because it does not survive tokenization: CSS Syntax Level 3 dropped
  the unicode-range token, so `U+0-7F` arrives as an ident, a number, a delim
  and a dimension.

### Breaking

- `SyntaxErrorKind` gained a variant, so an exhaustive `match` on it needs a
  new arm. (Pre-1.0: breaking changes land as minor bumps.)

## [0.5.0] - 2026-07-25

Selector-list validation. CSS Syntax Level 3 hands a qualified rule's prelude
on without looking at it, so `a > > b { }` parses as happily as valid CSS —
correct per that spec, and useless to a tool reporting malformed CSS.

### Added

- **`selector::validate_selector_list(prelude) -> Vec<SyntaxError>`** (also
  re-exported at the crate root), and the new
  **`SyntaxErrorKind::InvalidSelector`** it reports. `parse_stylesheet_with_errors`
  and `syntax_errors` now run it on every qualified rule, so existing callers
  pick the new errors up with no code change.

  The check is **syntactic only** — it never asks whether an element,
  pseudo-class or attribute *name* is real, so `dvi:hovr[hrefff]` passes. It
  reports the shapes a selector list cannot have: a combinator with nothing on
  one side (`> p`, `a > > b`), an empty side of a comma, `.`/`|`/`:` with no
  name after it, a malformed attribute selector (`[]`, `[=x]`, `[href=]`), and
  tokens that cannot start a simple selector.

  **Deliberately permissive in two named places**, because a false positive
  here lands on somebody's real stylesheet: functional pseudo arguments are
  not inspected at all (`:not()`, `:is()`, `:has()`, `:nth-child()` carry
  grammars of their own that keep growing), and anything merely newer than
  this code is accepted — `&` nesting, `::part()`, an unrecognised pseudo
  name. Only shapes no version of Selectors can produce are reported.

### Fixed

- **A leading UTF-8 BOM (`U+FEFF`) is no longer tokenized as content.** CSS
  Syntax §3.2 consumes it while determining the encoding, but a caller that
  decoded the bytes itself (the common `from_utf8_lossy` case) hands it
  straight through. Left in place it became a delim, which turned a following
  `@charset` into a qualified rule's prelude and cascaded errors through the
  rest of the stylesheet. Latent before this release; surfaced by the new
  selector check on a real-world fixture.

### Breaking

- `SyntaxErrorKind` gained the `InvalidSelector` variant, so an exhaustive
  `match` on it needs a new arm. (Pre-1.0: breaking changes land as minor
  bumps.)

## [0.4.0] - 2026-07-24

Syntax-error reporting: the parser recovers from malformed CSS per the CSS
Syntax spec, and can now hand back *what* it recovered from and *where* —
previously discarded silently. Additive; the tree and existing types are
unchanged.

### Added

- **`spanned::parse_stylesheet_with_errors(css) -> (Stylesheet, Vec<SyntaxError>)`**
  and **`spanned::parse_declaration_list_with_errors(css)`**, plus the
  convenience **`spanned::syntax_errors(css) -> Vec<SyntaxError>`**. The plain
  `parse_stylesheet` / `parse_declaration_list` are unchanged (they now discard
  the collected errors).
- **`SyntaxError { span, kind }`** and **`SyntaxErrorKind`** (`BadString`,
  `BadUrl`, `MalformedDeclaration`, `UnterminatedRule`, `UnterminatedBlock`,
  `UnexpectedToken`), re-exported at the crate root. A syntax error is purely
  positional (span + reason, no name), distinct from a semantic `Diagnostic`.

### Changed

- A malformed declaration in a declaration list (`name` with no `:`) now
  discards up to the next `;`/EOF per CSS Syntax §5.4.2, instead of letting its
  leftover tokens be re-parsed as a second spurious declaration. The item list
  is unchanged (a failed declaration yields no item); only the (new) error
  reporting is affected.
- Moved to Rust **edition 2024** (`rust-version = 1.88`), matching the sibling
  crates. No API or behavior change.

## [0.3.0] - 2026-07-18

A **validation** layer on top of the property-agnostic parser: it knows the
CSS vocabulary and reports names CSS does not define, each pinned to the exact
span a tool can underline. The parser and existing types are unchanged — this
is purely additive.

### Added

- **`validate_stylesheet(css) -> Vec<Diagnostic>`.** Checks each declaration's
  *name*. In style rules the name must be a known CSS property; the check
  descends into conditional group rules (`@media`, `@supports`, `@container`,
  `@layer { … }`, `@scope`) to reach nested rules.
- **Descriptor at-rules are checked against their own vocabularies** —
  `@font-face`, `@counter-style`, `@property`, `@font-palette-values`,
  `@view-transition`. `@page` is validated against the union of its page
  descriptors and ordinary properties, which it legally mixes. At-rules with no
  descriptor list (`@keyframes`, `@font-feature-values`) are left alone.
- **`validate_declaration_list(css) -> Vec<Diagnostic>`** for the contents of
  an inline `style="…"` attribute (a bare declaration list, not a stylesheet).
- **`Diagnostic { span, kind, name }`** with
  **`DiagnosticKind::{ UnknownProperty, UnknownDescriptor { at_rule } }`**.

### Notes

- The known-property table is the union of two authoritative machine-readable
  registries — the W3C "all properties" index and MDN's `css/properties.json`
  (which supplies legacy aliases like `word-wrap` and SVG properties the W3C
  index omits). Descriptor sets come from MDN's `css/at-rules.json`. Both are
  regenerated from source, not hand-maintained.
- Exemptions err toward silence: any leading-dash name (custom `--*` and vendor
  `-webkit-`/`-moz-`/…) is exempt, and lookups are ASCII case-insensitive.
  Failing to flag an unknown name is safe; flagging a real one is not.

## [0.2.0] - 2026-07-04

### Added

- An optional, fully additive **source-span** layer: the tokenizer emits byte
  ranges, and the `spanned` parser threads them up through the stylesheet
  model so a consumer can report the exact `line:column` of anything it finds.
  See the `span` / `spanned` modules and `SPAN_PROTOTYPE.md`. The existing
  position-less parser and types are unchanged.

## [0.1.0] - 2026-07-04

### Added

- Initial release: a pure-Rust [CSS Syntax Level 3](https://www.w3.org/TR/css-syntax-3/)
  **tokenizer**, **parser** (into a structural stylesheet model of rules,
  qualified rules, at-rules, declarations, and component values), and
  **serializer**. Property-agnostic by design — no C dependencies.
