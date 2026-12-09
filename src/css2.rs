//! What in a stylesheet is outside CSS2 (REC-CSS2-19980512).
//!
//! CSS2 §3.1: "A valid CSS2 style sheet must be written according to the
//! grammar of CSS2. Furthermore, it must contain only at-rules, property
//! names, and property values defined in this specification." The grammar is
//! Appendix D; the property names and values are Appendices F and G. The
//! 2003 errata's Known Errors are applied: `_` is an identifier character,
//! `transparent` is a border colour, `0` is an angle, a time and a frequency,
//! and a shorthand takes `inherit` only alone.
//!
//! [`css2_departures`] lists each construct a stylesheet holds outside that,
//! with its kind ([`Css2DepartureKind`]) and span, in source order.
//! [`css2_block_departures`] does the same for a `style="…"` attribute, and
//! [`css2_declaration_departures`] for one declaration.
//!
//! ```
//! use styloria::{Css2DepartureKind, PropertyDeparture, css2_departures, parse_stylesheet};
//!
//! let css = "p { -webkit-hyphens: auto; width: 1rem; margin: 1em }";
//! let (sheet, _) = parse_stylesheet(css);
//! let kinds: Vec<_> = css2_departures(&sheet).into_iter().map(|d| d.kind).collect();
//! assert_eq!(
//!     kinds,
//!     [
//!         Css2DepartureKind::Property {
//!             name: "-webkit-hyphens".into(),
//!             why: PropertyDeparture::VendorPrefixed { prefix: "-webkit-".into() },
//!         },
//!         Css2DepartureKind::Value { property: "width".into() },
//!     ]
//! );
//! ```
//!
//! **Readings.** Where the grammar takes any identifier, the name is not
//! judged: a pseudo-class or pseudo-element written with one colon
//! (`:last-child`, `:marker`), and a media type (`@media amzn-kf8`). §3.1's
//! second sentence names at-rules, properties and values, not those. §5.12's
//! "pseudo-elements only at the end of a selector" is a semantic rule, left
//! out for the same reason. What the tree holds is what is checked: a rule
//! or declaration the parser dropped is a [`SyntaxError`](crate::SyntaxError)
//! instead.
//!
//! **Scope.** Each finding is one construct. A finding on a rule covers the
//! rule, and nothing inside it is checked again: an `@supports` block is one
//! finding, not one per declaration in it. A declaration whose name is out
//! is not checked for its value.

use crate::parser::{
    AtRule, Block, BlockItem, BlockKind, ComponentValue, Declaration, QualifiedRule, Rule,
    Stylesheet,
};
use crate::span::{Span, Spanned};
use crate::token::Token;
use crate::values::{css2_value_fits, is_css2_key};

type Values<'a> = [Spanned<ComponentValue<'a>>];

/// One construct outside CSS2, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Css2Departure {
    pub kind: Css2DepartureKind,
    /// What the kind names: a whole rule, a declaration, a property name, a
    /// value, a media query or a piece of a selector.
    pub span: Span,
}

/// What is outside CSS2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Css2DepartureKind {
    /// An at-rule CSS2 does not have: CSS2's stylesheet has `@charset`,
    /// `@import`, `@media`, `@page` and `@font-face` only. `name` is as
    /// written, without the `@`; the span covers the rule.
    AtRule { name: String },
    /// One of CSS2's at-rules where its grammar has no place for it:
    /// `@charset` anywhere but first, `@import` after a rule set, `@media`,
    /// `@page` or `@font-face`, or any at-rule inside another rule. The span
    /// covers the rule.
    MisplacedAtRule { name: String },
    /// An at-rule's prelude outside CSS2's grammar: `@charset` without one
    /// string, `@page` with more than a name and one `:pseudo`, `@font-face`
    /// with any, `@media` with none. The span covers the prelude.
    AtRulePrelude { name: String },
    /// `@namespace`, which CSS2 does not have. `prefix` is `None` for a
    /// default namespace. `used` says whether a type or attribute selector in
    /// the stylesheet carries the prefix; a default namespace changes what
    /// every type selector matches, so it is always used. The span covers the
    /// rule.
    Namespace { prefix: Option<String>, used: bool },
    /// A media query where CSS2 takes a media type alone, in `@media` or
    /// `@import`: `screen and (max-width: 600px)`, `only screen`, `not
    /// print`. The span covers that query.
    MediaQuery,
    /// A style rule inside a style rule, `@page` or `@font-face`. The span
    /// covers the inner rule.
    NestedRule,
    /// A declaration directly in `@media`, whose block holds rule sets only.
    /// The span covers the declaration.
    MisplacedDeclaration,
    /// A property CSS2 does not define, or in `@font-face` a descriptor. The
    /// span covers the name.
    Property {
        name: String,
        why: PropertyDeparture,
    },
    /// A value outside CSS2's grammar for its property (or `@font-face`
    /// descriptor): `1rem`, `calc()`, `#rrggbbaa`, `initial`, … In `@page`,
    /// also an `em` or `ex` length (§13.2.1: "the page context has no notion
    /// of fonts"). `property` is lowercase. The span covers the value.
    Value { property: String },
    /// A piece of a selector outside Appendix D's `selector`. The span covers
    /// that piece.
    Selector(SelectorDeparture),
}

/// Why a property name is outside CSS2. All three are: D.2's identifiers
/// do not start with `-`, so a vendor-prefixed name is outside its grammar as
/// well. The split tells them apart for whoever reports or repairs them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyDeparture {
    /// CSS 2.1 §4.1.2.1's shape: `-` or `_`, a vendor name, `-` or `_`, a
    /// name. `prefix` is lowercase, with both separators: `-webkit-`,
    /// `-epub-`.
    VendorPrefixed { prefix: String },
    /// A custom property (`--name`).
    Custom,
    /// A name no CSS2 table has: newer CSS (`hyphens`, `border-radius`) or
    /// no CSS at all (`mso-bidi-font-size`, `adobe-hyphenate`).
    Undefined,
}

/// Which piece of a selector is outside Appendix D.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectorDeparture {
    /// `::`: CSS2 writes a pseudo-element with one colon.
    PseudoElement,
    /// A combinator other than whitespace, `>` and `+`: `~`, `||`.
    Combinator,
    /// An attribute operator other than `=`, `~=` and `|=`: `^=`, `$=`, `*=`.
    AttributeOperator,
    /// An attribute selector's case flag (`i`, `s`).
    AttributeFlag,
    /// An attribute value that is neither an identifier nor a string:
    /// `[colspan=2]`.
    AttributeValue,
    /// A namespace prefix or bar: `svg|circle`, `*|p`, `[xlink|href]`.
    Namespace,
    /// A functional pseudo-class whose argument is not one identifier:
    /// `:not(.a)`, `:nth-child(2n)`. `:lang(en)` is CSS2's.
    FunctionalPseudoClass,
    /// The nesting selector `&`.
    Nesting,
    /// A name that is not a CSS2 identifier because it starts with `-`:
    /// `:-webkit-autofill`, `.-x`.
    Identifier,
    /// Anything else the production does not take: an empty selector in a
    /// list, a leading or trailing combinator, a stray token. The rest of
    /// that selector is not checked.
    Other,
}

/// Every construct in `sheet` outside CSS2, in source order.
pub fn css2_departures(sheet: &Stylesheet<'_>) -> Vec<Css2Departure> {
    let mut w = Walker {
        out: Vec::new(),
        sheet: Some(sheet),
    };
    let mut body_started = false;
    for (i, rule) in sheet.rules.iter().enumerate() {
        match &rule.node {
            Rule::Qualified(q) => {
                body_started = true;
                w.style_rule(q);
            }
            Rule::At(at) => {
                let name = at.name.to_ascii_lowercase();
                let in_place = match name.as_str() {
                    "charset" => i == 0,
                    "import" => !body_started,
                    "media" | "page" | "font-face" => {
                        body_started = true;
                        true
                    }
                    _ => true,
                };
                if in_place {
                    w.top_at_rule(at, &name, rule.span);
                } else {
                    w.push(misplaced(at), rule.span);
                }
            }
        }
    }
    w.finish()
}

/// Every construct in a declaration block outside CSS2, as in a `style="…"`
/// attribute: the declarations of a rule set, and no rules.
pub fn css2_block_departures(items: &[BlockItem<'_>]) -> Vec<Css2Departure> {
    let mut w = Walker {
        out: Vec::new(),
        sheet: None,
    };
    w.style_block(items);
    w.finish()
}

/// What in one declaration of a rule set is outside CSS2: its property name,
/// or else its value. For a declaration in `@font-face` or `@page`, use
/// [`css2_departures`].
pub fn css2_declaration_departures(d: &Spanned<Declaration<'_>>) -> Vec<Css2Departure> {
    let mut w = Walker {
        out: Vec::new(),
        sheet: None,
    };
    w.declaration(d, Context::Style);
    w.finish()
}

/// Where a declaration stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Context {
    Style,
    Page,
    FontFace,
}

struct Walker<'s, 'a> {
    out: Vec<Css2Departure>,
    /// For `@namespace`'s `used`.
    sheet: Option<&'s Stylesheet<'a>>,
}

impl Walker<'_, '_> {
    fn push(&mut self, kind: Css2DepartureKind, span: Span) {
        self.out.push(Css2Departure { kind, span });
    }

    fn finish(mut self) -> Vec<Css2Departure> {
        self.out.sort_by_key(|d| d.span.start);
        self.out
    }

    /// An at-rule at the top level, in a place CSS2 allows it if it is one
    /// of CSS2's.
    fn top_at_rule(&mut self, at: &AtRule<'_>, name: &str, span: Span) {
        match name {
            "charset" => {
                if !matches!(
                    significant(&at.prelude).as_slice(),
                    [ComponentValue::Token(Token::String(_))]
                ) || at.block.is_some()
                {
                    self.prelude(at);
                }
            }
            "import" => {
                let v = &at.prelude;
                let start = v.iter().position(|cv| !is_ws(&cv.node));
                match start.map(|i| (i, &v[i].node)) {
                    Some((i, first)) if is_url(first) => self.media_list(&v[i + 1..], false),
                    _ => self.prelude(at),
                }
            }
            "media" => {
                if significant(&at.prelude).is_empty() {
                    self.prelude(at);
                } else {
                    self.media_list(&at.prelude, true);
                }
                if let Some(b) = &at.block {
                    self.media_block(b);
                }
            }
            "page" => {
                if !is_page_prelude(&at.prelude) {
                    self.prelude(at);
                }
                if let Some(b) = &at.block {
                    self.declaration_block(b, Context::Page);
                }
            }
            "font-face" => {
                if !significant(&at.prelude).is_empty() {
                    self.prelude(at);
                }
                if let Some(b) = &at.block {
                    self.declaration_block(b, Context::FontFace);
                }
            }
            "namespace" => {
                let prefix = crate::at_rule::parse_namespace_rule(&at.prelude)
                    .and_then(|n| n.prefix)
                    .map(|p| p.into_owned());
                let used = match (&prefix, self.sheet) {
                    (Some(p), Some(sheet)) => prefix_used(sheet, p),
                    _ => true,
                };
                self.push(Css2DepartureKind::Namespace { prefix, used }, span);
            }
            _ => self.push(
                Css2DepartureKind::AtRule {
                    name: at.name.to_string(),
                },
                span,
            ),
        }
    }

    fn prelude(&mut self, at: &AtRule<'_>) {
        let span = trimmed_span(&at.prelude).unwrap_or(at.name_span);
        self.push(
            Css2DepartureKind::AtRulePrelude {
                name: at.name.to_string(),
            },
            span,
        );
    }

    /// D.1's `medium [ ',' S* medium ]*`, each `medium` one IDENT. In
    /// `@import` the list may be empty.
    fn media_list(&mut self, values: &Values<'_>, required: bool) {
        if !required && values.iter().all(|cv| is_ws(&cv.node)) {
            return;
        }
        for part in values.split(|cv| matches!(cv.node, ComponentValue::Token(Token::Comma))) {
            let ok = matches!(
                significant(part).as_slice(),
                [ComponentValue::Token(Token::Ident(w))] if !w.starts_with('-')
            );
            if !ok {
                let span = trimmed_span(part).unwrap_or_else(|| span_of(values));
                self.push(Css2DepartureKind::MediaQuery, span);
            }
        }
    }

    /// `@media`'s block: `ruleset*`.
    fn media_block(&mut self, b: &Block<'_>) {
        for item in &b.node {
            match item {
                BlockItem::Declaration(d) => {
                    self.push(Css2DepartureKind::MisplacedDeclaration, d.span)
                }
                BlockItem::Rule(r) => match &r.node {
                    Rule::Qualified(q) => self.style_rule(q),
                    Rule::At(at) => self.push(misplaced(at), r.span),
                },
            }
        }
    }

    fn style_rule(&mut self, q: &QualifiedRule<'_>) {
        self.selector_list(&q.prelude);
        self.style_block(&q.block.node);
    }

    /// A rule set's block: declarations only.
    fn style_block(&mut self, items: &[BlockItem<'_>]) {
        for item in items {
            match item {
                BlockItem::Declaration(d) => self.declaration(d, Context::Style),
                BlockItem::Rule(r) => self.nested(r),
            }
        }
    }

    /// `@page`'s and `@font-face`'s block: declarations only.
    fn declaration_block(&mut self, b: &Block<'_>, cx: Context) {
        for item in &b.node {
            match item {
                BlockItem::Declaration(d) => self.declaration(d, cx),
                BlockItem::Rule(r) => self.nested(r),
            }
        }
    }

    /// A rule where only declarations belong.
    fn nested(&mut self, r: &Spanned<Rule<'_>>) {
        let kind = match &r.node {
            Rule::Qualified(_) => Css2DepartureKind::NestedRule,
            Rule::At(at) => misplaced(at),
        };
        self.push(kind, r.span);
    }

    fn declaration(&mut self, d: &Spanned<Declaration<'_>>, cx: Context) {
        let name = d.node.name.to_ascii_lowercase();
        let key = match cx {
            Context::FontFace => format!("@font-face/{name}"),
            Context::Style | Context::Page => name.clone(),
        };
        if !is_css2_key(&key) {
            let why = if name.starts_with("--") {
                PropertyDeparture::Custom
            } else if let Some(prefix) = vendor_prefix(&name) {
                PropertyDeparture::VendorPrefixed { prefix }
            } else {
                PropertyDeparture::Undefined
            };
            self.push(
                Css2DepartureKind::Property {
                    name: d.node.name.to_string(),
                    why,
                },
                d.node.name_span,
            );
            return;
        }
        let value = &d.node.value;
        let fits = css2_value_fits(&key, value) != Some(false)
            && !(cx == Context::Page && has_font_relative(value));
        if !fits {
            let span = trimmed_span(value).unwrap_or(d.node.name_span);
            self.push(Css2DepartureKind::Value { property: name }, span);
        }
    }

    fn sel(&mut self, kind: SelectorDeparture, span: Span) {
        self.push(Css2DepartureKind::Selector(kind), span);
    }

    /// D.1's `selector [ ',' S* selector ]*`.
    fn selector_list(&mut self, prelude: &Values<'_>) {
        let mut start = 0;
        for (i, cv) in prelude.iter().enumerate() {
            if matches!(cv.node, ComponentValue::Token(Token::Comma)) {
                self.selector(&prelude[start..i], cv.span);
                start = i + 1;
            }
        }
        let end = prelude.last().map_or(Span::new(0, 0), |cv| cv.span);
        self.selector(&prelude[start..], end);
    }

    /// One complex selector: `simple_selector [ combinator simple_selector
    /// ]*`, where `combinator` is `+`, `>` or whitespace. `near` places an
    /// empty one.
    fn selector(&mut self, part: &Values<'_>, near: Span) {
        let v = trim(part);
        if v.is_empty() {
            self.sel(SelectorDeparture::Other, near);
            return;
        }
        // Whether a compound came before, whether the current one has a
        // piece yet, and an explicit combinator that waits for a compound.
        let mut have_left = false;
        let mut in_compound = false;
        let mut pending: Option<Span> = None;
        // Past a piece the production does not take, the rest cannot be
        // read as a selector: one finding is enough.
        let before = self.out.len();
        let unreadable = |out: &[Css2Departure]| {
            out[before..]
                .iter()
                .any(|d| d.kind == Css2DepartureKind::Selector(SelectorDeparture::Other))
        };
        let mut i = 0;
        while i < v.len() && !unreadable(&self.out) {
            let cv = &v[i];
            let column = matches!(
                (&cv.node, v.get(i + 1).map(|n| &n.node)),
                (
                    ComponentValue::Token(Token::Delim('|')),
                    Some(ComponentValue::Token(Token::Delim('|')))
                )
            );
            let combinator = column
                || matches!(
                    cv.node,
                    ComponentValue::Token(Token::Delim('>' | '+' | '~'))
                );
            match &cv.node {
                ComponentValue::Token(Token::Whitespace) => {
                    in_compound = false;
                    i += 1;
                }
                _ if combinator => {
                    let mut span = cv.span;
                    if column {
                        span = span.to(v[i + 1].span);
                        i += 1;
                    }
                    if column || matches!(cv.node, ComponentValue::Token(Token::Delim('~'))) {
                        self.sel(SelectorDeparture::Combinator, span);
                    }
                    if !have_left || pending.is_some() {
                        self.sel(SelectorDeparture::Other, span);
                    }
                    pending = Some(span);
                    in_compound = false;
                    i += 1;
                }
                _ => {
                    i = self.simple_piece(v, i, in_compound);
                    have_left = true;
                    in_compound = true;
                    pending = None;
                }
            }
        }
        if let Some(span) = pending
            && !unreadable(&self.out)
        {
            self.sel(SelectorDeparture::Other, span);
        }
    }

    /// One piece of a simple selector at `v[i]`: an element name, `#id`,
    /// `.class`, `[attr]` or `:pseudo`. Returns the index after it.
    fn simple_piece(&mut self, v: &Values<'_>, i: usize, in_compound: bool) -> usize {
        let cv = &v[i];
        let next = v.get(i + 1).map(|n| &n.node);
        let bar_next = matches!(next, Some(ComponentValue::Token(Token::Delim('|'))));
        match &cv.node {
            // `ns|E`, `*|E`, `|E`: CSS2's element_name has no namespace.
            ComponentValue::Token(Token::Ident(_) | Token::Delim('*')) if bar_next => {
                let end = namespaced_end(v, i + 1);
                self.sel(SelectorDeparture::Namespace, cv.span.to(v[end - 1].span));
                end
            }
            ComponentValue::Token(Token::Delim('|')) => {
                let end = namespaced_end(v, i);
                self.sel(SelectorDeparture::Namespace, cv.span.to(v[end - 1].span));
                end
            }
            ComponentValue::Token(Token::Ident(w)) => {
                if in_compound {
                    self.sel(SelectorDeparture::Other, cv.span);
                } else if w.starts_with('-') {
                    self.sel(SelectorDeparture::Identifier, cv.span);
                }
                i + 1
            }
            ComponentValue::Token(Token::Delim('*')) => {
                if in_compound {
                    self.sel(SelectorDeparture::Other, cv.span);
                }
                i + 1
            }
            ComponentValue::Token(Token::Hash { .. }) => i + 1,
            ComponentValue::Token(Token::Delim('.')) => match next {
                Some(ComponentValue::Token(Token::Ident(w))) => {
                    if w.starts_with('-') {
                        self.sel(SelectorDeparture::Identifier, cv.span.to(v[i + 1].span));
                    }
                    i + 2
                }
                _ => {
                    self.sel(SelectorDeparture::Other, cv.span);
                    i + 1
                }
            },
            ComponentValue::Token(Token::Delim('&')) => {
                self.sel(SelectorDeparture::Nesting, cv.span);
                i + 1
            }
            ComponentValue::Block(b) if b.kind == BlockKind::Square => {
                self.attribute(&b.values, cv.span);
                i + 1
            }
            ComponentValue::Token(Token::Colon) => self.pseudo(v, i),
            _ => {
                self.sel(SelectorDeparture::Other, cv.span);
                i + 1
            }
        }
    }

    /// D.1's `pseudo : ':' [ IDENT | FUNCTION S* IDENT S* ')' ]`, at the
    /// colon `v[i]`.
    fn pseudo(&mut self, v: &Values<'_>, i: usize) -> usize {
        let colon = v[i].span;
        match v.get(i + 1).map(|n| (&n.node, n.span)) {
            Some((ComponentValue::Token(Token::Colon), _)) => {
                // `::name` or `::name(…)`.
                let end = match v.get(i + 2).map(|n| &n.node) {
                    Some(ComponentValue::Token(Token::Ident(_)))
                    | Some(ComponentValue::Function { .. }) => i + 3,
                    _ => i + 2,
                };
                self.sel(SelectorDeparture::PseudoElement, colon.to(v[end - 1].span));
                end
            }
            Some((ComponentValue::Token(Token::Ident(w)), span)) => {
                if w.starts_with('-') {
                    self.sel(SelectorDeparture::Identifier, colon.to(span));
                }
                i + 2
            }
            Some((ComponentValue::Function { name, args }, span)) => {
                let one_ident = matches!(
                    significant(args).as_slice(),
                    [ComponentValue::Token(Token::Ident(w))] if !w.starts_with('-')
                );
                if name.starts_with('-') {
                    self.sel(SelectorDeparture::Identifier, colon.to(span));
                } else if !one_ident {
                    self.sel(SelectorDeparture::FunctionalPseudoClass, colon.to(span));
                }
                i + 2
            }
            _ => {
                self.sel(SelectorDeparture::Other, colon);
                i + 1
            }
        }
    }

    /// D.1's `attrib : '[' S* IDENT S* [ [ '=' | INCLUDES | DASHMATCH ] S* [
    /// IDENT | STRING ] S* ]? ']'`.
    fn attribute(&mut self, inner: &Values<'_>, whole: Span) {
        let v: Vec<&Spanned<ComponentValue<'_>>> =
            inner.iter().filter(|cv| !is_ws(&cv.node)).collect();
        let delim = |k: usize| match v.get(k).map(|n| &n.node) {
            Some(ComponentValue::Token(Token::Delim(c))) => Some(*c),
            _ => None,
        };
        let ident = |k: usize| match v.get(k).map(|n| &n.node) {
            Some(ComponentValue::Token(Token::Ident(w))) => Some(w.as_ref()),
            _ => None,
        };
        let through = |a: usize, b: usize| v[a].span.to(v.get(b).map_or(v[a].span, |n| n.span));
        // The name: `a`, or with a namespace `ns|a`, `*|a`, `|a`. A `|`
        // before `=` is `|=`.
        let bar = |k: usize| delim(k) == Some('|') && delim(k + 1) != Some('=');
        let mut k = if ident(0).is_some() && bar(1) || delim(0) == Some('*') && bar(1) {
            self.sel(SelectorDeparture::Namespace, through(0, 2));
            3
        } else if bar(0) {
            self.sel(SelectorDeparture::Namespace, through(0, 1));
            2
        } else if let Some(w) = ident(0) {
            if w.starts_with('-') {
                self.sel(SelectorDeparture::Identifier, v[0].span);
            }
            1
        } else {
            self.sel(SelectorDeparture::Other, whole);
            return;
        };
        if k >= v.len() {
            return;
        }
        // The operator.
        match (delim(k), delim(k + 1)) {
            (Some('='), _) => k += 1,
            (Some('~' | '|'), Some('=')) => k += 2,
            (Some('^' | '$' | '*'), Some('=')) => {
                self.sel(SelectorDeparture::AttributeOperator, through(k, k + 1));
                k += 2;
            }
            _ => {
                self.sel(SelectorDeparture::Other, whole);
                return;
            }
        }
        // The value.
        match v.get(k).map(|n| &n.node) {
            Some(ComponentValue::Token(Token::String(_))) => {}
            Some(ComponentValue::Token(Token::Ident(w))) if !w.starts_with('-') => {}
            Some(_) => self.sel(SelectorDeparture::AttributeValue, v[k].span),
            None => {
                self.sel(SelectorDeparture::Other, whole);
                return;
            }
        }
        k += 1;
        // A case flag, or anything else.
        if k + 1 == v.len() && ident(k).is_some() {
            self.sel(SelectorDeparture::AttributeFlag, v[k].span);
        } else if k < v.len() {
            self.sel(SelectorDeparture::Other, through(k, v.len() - 1));
        }
    }
}

/// The finding for a rule written where CSS2 has no place for it.
fn misplaced(at: &AtRule<'_>) -> Css2DepartureKind {
    let name = at.name.to_string();
    let css2 = ["charset", "import", "media", "page", "font-face"]
        .iter()
        .any(|n| at.name.eq_ignore_ascii_case(n));
    if css2 {
        Css2DepartureKind::MisplacedAtRule { name }
    } else {
        Css2DepartureKind::AtRule { name }
    }
}

/// The index after a namespaced name whose bar is at `bar`: `|E`, `|*`.
fn namespaced_end(v: &Values<'_>, bar: usize) -> usize {
    match v.get(bar + 1).map(|n| &n.node) {
        Some(ComponentValue::Token(Token::Ident(_) | Token::Delim('*'))) => bar + 2,
        _ => bar + 1,
    }
}

/// D.1's `page` prelude: `IDENT? pseudo_page?`, the pseudo-page `':' IDENT`
/// written with no space before it.
fn is_page_prelude(prelude: &Values<'_>) -> bool {
    let v = trim(prelude);
    let ident = |cv: &ComponentValue<'_>| matches!(cv, ComponentValue::Token(Token::Ident(w)) if !w.starts_with('-'));
    match v {
        [] => true,
        [a] => ident(&a.node),
        [c, b] => matches!(c.node, ComponentValue::Token(Token::Colon)) && ident(&b.node),
        [a, c, b] => {
            ident(&a.node)
                && matches!(c.node, ComponentValue::Token(Token::Colon))
                && ident(&b.node)
        }
        _ => false,
    }
}

/// Whether a type or attribute selector anywhere in `sheet` carries `prefix`.
/// Prefixes are case-sensitive (CSS Namespaces 3).
fn prefix_used(sheet: &Stylesheet<'_>, prefix: &str) -> bool {
    fn values(v: &Values<'_>, prefix: &str) -> bool {
        v.iter().enumerate().any(|(i, cv)| match &cv.node {
            ComponentValue::Token(Token::Ident(w)) => {
                w == prefix
                    && matches!(
                        v.get(i + 1).map(|n| &n.node),
                        Some(ComponentValue::Token(Token::Delim('|')))
                    )
                    && !matches!(
                        v.get(i + 2).map(|n| &n.node),
                        Some(ComponentValue::Token(Token::Delim('=')))
                    )
            }
            ComponentValue::Function { args, .. } => values(args, prefix),
            ComponentValue::Block(b) => values(&b.values, prefix),
            ComponentValue::Token(_) => false,
        })
    }
    fn rule(r: &Rule<'_>, prefix: &str) -> bool {
        matches!(r, Rule::Qualified(q) if values(&q.prelude, prefix))
            || r.block().is_some_and(|b| {
                b.node
                    .iter()
                    .any(|item| matches!(item, BlockItem::Rule(r) if rule(&r.node, prefix)))
            })
    }
    sheet.rules.iter().any(|r| rule(&r.node, prefix))
}

/// CSS 2.1 §4.1.2.1's vendor-specific shape: `-` or `_`, an identifier, `-`
/// or `_`, a name. Returns the prefix with both separators, lowercase.
fn vendor_prefix(name: &str) -> Option<String> {
    let mut chars = name.char_indices();
    let (_, first) = chars.next()?;
    if !matches!(first, '-' | '_') {
        return None;
    }
    let (end, _) = chars.find(|&(i, c)| i > 1 && matches!(c, '-' | '_'))?;
    (end + 1 < name.len()).then(|| name[..=end].to_ascii_lowercase())
}

/// An `em` or `ex` length anywhere in the value.
fn has_font_relative(v: &Values<'_>) -> bool {
    v.iter().any(|cv| match &cv.node {
        ComponentValue::Token(Token::Dimension { unit, .. }) => {
            unit.eq_ignore_ascii_case("em") || unit.eq_ignore_ascii_case("ex")
        }
        ComponentValue::Function { args, .. } => has_font_relative(args),
        ComponentValue::Block(b) => has_font_relative(&b.values),
        ComponentValue::Token(_) => false,
    })
}

fn is_url(cv: &ComponentValue<'_>) -> bool {
    match cv {
        ComponentValue::Token(Token::Url(_) | Token::String(_)) => true,
        ComponentValue::Function { name, args } => {
            name.eq_ignore_ascii_case("url")
                && matches!(
                    significant(args).as_slice(),
                    [ComponentValue::Token(Token::String(_))]
                )
        }
        _ => false,
    }
}

fn is_ws(cv: &ComponentValue<'_>) -> bool {
    matches!(cv, ComponentValue::Token(Token::Whitespace))
}

fn significant<'v, 'a>(v: &'v Values<'a>) -> Vec<&'v ComponentValue<'a>> {
    v.iter()
        .map(|cv| &cv.node)
        .filter(|cv| !is_ws(cv))
        .collect()
}

fn trim<'v, 'a>(v: &'v Values<'a>) -> &'v Values<'a> {
    let start = v.iter().position(|cv| !is_ws(&cv.node)).unwrap_or(v.len());
    let end = v
        .iter()
        .rposition(|cv| !is_ws(&cv.node))
        .map_or(start, |e| e + 1);
    &v[start..end]
}

fn trimmed_span(v: &Values<'_>) -> Option<Span> {
    let t = trim(v);
    Some(t.first()?.span.to(t.last()?.span))
}

fn span_of(v: &Values<'_>) -> Span {
    match (v.first(), v.last()) {
        (Some(a), Some(b)) => a.span.to(b.span),
        _ => Span::new(0, 0),
    }
}

#[cfg(test)]
mod tests;
