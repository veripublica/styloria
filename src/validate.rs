//! Semantic validation on top of the property-agnostic parser.
//!
//! The parser ([`crate::parser`]) is deliberately property-blind: it will
//! happily build a declaration named `font-eight`, because *syntactically*
//! it is a perfectly good declaration. This layer adds the vocabulary — it
//! knows which property names CSS actually defines — and reports the ones it
//! does not recognise, each pinned to the exact `name_span` a tool can
//! underline.
//!
//! # Scope
//!
//! Declarations in style rules (`selector { … }`) are checked against the set
//! of CSS properties, at any depth: inside conditional group rules (`@media`,
//! `@supports`, `@container`, `@layer`, `@scope`, …), nested in other style
//! rules, and in `@keyframes` blocks. A declaration directly inside a
//! conditional group rule is a property too (CSS Nesting's nested
//! declarations), and is checked as one.
//!
//! **Descriptor at-rules** are checked too, each against its own vocabulary:
//! `@font-face`, `@counter-style`, `@property`, `@font-palette-values`,
//! `@view-transition`. `@page` is special — it mixes its page descriptors with
//! ordinary properties, so it is checked against the union of both. A known
//! at-rule this crate has no vocabulary for (`@font-feature-values`) is left
//! alone, and so is everything inside it.
//!
//! **At-rules.** One no specification defines is an
//! [`UnknownAtRule`](DiagnosticKind::UnknownAtRule), and its body is left
//! alone. An `@import` or `@namespace` out of the order CSS Cascade and CSS
//! Namespaces require is a [`MisplacedAtRule`](DiagnosticKind::MisplacedAtRule).
//!
//! For the contents of an inline `style="…"` attribute use
//! [`validate_declaration_list`], which checks against the property
//! vocabulary.
//!
//! **Values.** A declaration whose value cannot fit its grammar is an
//! [`InvalidValue`](DiagnosticKind::InvalidValue): a property's judged by
//! [`check_declaration`], a descriptor's by [`check_descriptor`] against
//! its at-rule's grammar. Only a certain
//! [`Invalid`](crate::ValueCheck::Invalid), never an Unknown one.
//!
//! The guiding rule is asymmetric on purpose: **failing to flag an unknown
//! name is safe; flagging a real one is not.** So every exemption below errs
//! toward silence.

use crate::at_rule::{
    MediaQuery, Placement, is_known_at_rule, is_known_media_feature, media_feature_names,
    parse_import_rule, parse_media_query_list, placements,
};
use crate::descriptors::descriptors_for;
use crate::known_properties::is_known_property;
use crate::parser::{self, BlockItem, Rule, Stylesheet};
use crate::span::{Span, Spanned};
use crate::values::{
    ValidUnder, ValueCheck, check_declaration, check_descriptor, rejected_descriptor_valid_under,
    rejected_property_valid_under,
};

/// One validation finding, located by the source [`Span`] it concerns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// The span to underline — for an unknown property, the property name.
    pub span: Span,
    pub kind: DiagnosticKind,
    /// The offending text as the author wrote it (original case preserved).
    pub name: String,
}

/// What a [`Diagnostic`] reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticKind {
    /// A declaration in a style rule whose property name CSS does not define,
    /// and which is neither custom (`--*`) nor vendor-prefixed (`-webkit-…`).
    UnknownProperty {
        /// Where the declaration would be valid after all, if anywhere: both
        /// the name and the value have to fit. `marker-offset: 1px` is
        /// [`ValidUnder::Css2`]; `colr: red` is `None`.
        valid_under: Option<ValidUnder>,
    },
    /// A declaration in an at-rule whose name that at-rule does not define as
    /// a descriptor. `at_rule` is the canonical at-rule name without the `@`
    /// (e.g. `"font-face"`).
    UnknownDescriptor {
        at_rule: &'static str,
        /// Where the declaration would be valid after all, if anywhere: both
        /// the name and the value have to fit. `@font-face { font-variant:
        /// small-caps }` is [`ValidUnder::Css2`]; `font-variant: banana` is
        /// `None`.
        valid_under: Option<ValidUnder>,
    },
    /// A declaration whose value cannot fit its property's or descriptor's
    /// grammar, so a browser drops it. The span covers the value's bytes
    /// exactly (without `!important`), so slicing the source with it gives
    /// the value as written; `name` is the property or descriptor.
    InvalidValue {
        /// The at-rule whose declaration this is, canonical and without the
        /// `@` (`"font-face"`); `None` in a style rule. `@page` also takes
        /// properties, and those say `"page"` too.
        at_rule: Option<&'static str>,
        /// Where the value would be valid after all, if anywhere.
        valid_under: Option<ValidUnder>,
    },
    /// An at-rule no CSS specification defines, so a browser ignores it and
    /// everything in its block: `@medai`, `@fontface`. Vendor-prefixed names
    /// (`@-moz-document`) are not reported. The span is the at-keyword;
    /// `name` is the name without the `@`.
    UnknownAtRule,
    /// An `@import` after any other valid rule but `@charset` and `@layer`
    /// statements (CSS Cascade 5), or an `@namespace` after one other than
    /// `@import` (CSS Namespaces), or either inside a block. A browser
    /// ignores it. Rules a browser drops (unknown at-rules, style rules with
    /// an invalid selector) do not count. The span is the at-keyword.
    MisplacedAtRule,
    /// A media feature no specification defines, in an `@media` or
    /// `@import` media query: `(min-widht: 600px)`, `(min-orientation:
    /// portrait)`. Media Queries 4 evaluates it as unknown, so the query
    /// never holds. Vendor-prefixed features are not reported, and neither
    /// are media types. The span is the feature's name.
    UnknownMediaFeature,
    /// A declaration marked `!important` inside a keyframe of `@keyframes`:
    /// CSS Animations 1 has it ignored, value and all. The span is the whole
    /// declaration; `name` is the property.
    ImportantInKeyframe,
}

/// The vocabulary a declaration's name is checked against — which set of
/// names is valid, and which [`DiagnosticKind`] an unknown one produces.
enum Vocab {
    /// A style rule: the name must be a known CSS property.
    Property,
    /// An at-rule: the name must be one of `names`. `at_rule` is the canonical
    /// name for the diagnostic. `allow_properties` is set only for `@page`,
    /// which also accepts ordinary properties alongside its descriptors.
    Descriptor {
        at_rule: &'static str,
        names: &'static [&'static str],
        allow_properties: bool,
    },
}

/// Validate a stylesheet's declarations, returning every finding in source
/// order. Parses `css` with [`parse_stylesheet`](crate::parse_stylesheet);
/// a caller that already holds the tree uses [`validate_parsed_stylesheet`]
/// instead and saves the second parse.
pub fn validate_stylesheet(css: &str) -> Vec<Diagnostic> {
    validate_parsed_stylesheet(&parser::parse_stylesheet(css).0)
}

/// [`validate_stylesheet`] over a tree that is already parsed.
pub fn validate_parsed_stylesheet(sheet: &Stylesheet<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (rule, place) in sheet.rules.iter().zip(placements(sheet)) {
        if place == Placement::Misplaced
            && let Rule::At(at) = &rule.node
        {
            report_at_rule(at, DiagnosticKind::MisplacedAtRule, &mut out);
        }
        check_rule(rule, false, &mut out);
    }
    out
}

/// Validate the contents of an inline `style="…"` attribute — read with
/// [`parse_block_contents`](crate::parse_block_contents) — against the CSS
/// property vocabulary. Each finding's span indexes directly into `css`.
pub fn validate_declaration_list(css: &str) -> Vec<Diagnostic> {
    validate_parsed_block(&parser::parse_block_contents(css).0)
}

/// [`validate_declaration_list`] over block items that are already parsed.
pub fn validate_parsed_block(items: &[BlockItem<'_>]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    check_items(items, &Vocab::Property, &mut out);
    out
}

fn report_at_rule(at: &parser::AtRule<'_>, kind: DiagnosticKind, out: &mut Vec<Diagnostic>) {
    out.push(Diagnostic {
        span: at.name_span,
        kind,
        name: at.name.to_string(),
    });
}

fn check_media_features(
    condition: &[Spanned<parser::ComponentValue<'_>>],
    out: &mut Vec<Diagnostic>,
) {
    for name in media_feature_names(condition) {
        if let parser::ComponentValue::Token(crate::Token::Ident(n)) = &name.node
            && !is_known_media_feature(n)
        {
            out.push(Diagnostic {
                span: name.span,
                kind: DiagnosticKind::UnknownMediaFeature,
                name: n.to_string(),
            });
        }
    }
}

fn check_rule(rule: &Spanned<Rule<'_>>, nested: bool, out: &mut Vec<Diagnostic>) {
    match &rule.node {
        Rule::Qualified(q) => check_items(&q.block.node, &Vocab::Property, out),
        Rule::At(at) => {
            // A vendor-prefixed name is exempt, as for properties.
            if !at.name.starts_with('-') && !is_known_at_rule(&at.name) {
                report_at_rule(at, DiagnosticKind::UnknownAtRule, out);
                return;
            }
            let is = |n: &str| at.name.eq_ignore_ascii_case(n);
            if nested && (is("import") || is("namespace")) {
                report_at_rule(at, DiagnosticKind::MisplacedAtRule, out);
            }
            let media = if is("media") {
                Some(parse_media_query_list(&at.prelude))
            } else if is("import") {
                parse_import_rule(&at.prelude).map(|r| r.media)
            } else {
                None
            };
            for query in media.iter().flat_map(|m| &m.queries) {
                if let MediaQuery::Query {
                    condition: Some(c), ..
                } = &query.node
                {
                    check_media_features(c, out);
                }
            }
            let Some(block) = &at.block else { return };
            let bare = parser::unprefixed(&at.name).to_ascii_lowercase();
            if let Some((at_rule, names)) = descriptors_for(&bare) {
                // A descriptor at-rule (@font-face, @counter-style, …): its
                // declarations against that at-rule's own vocabulary.
                let vocab = Vocab::Descriptor {
                    at_rule,
                    names,
                    allow_properties: at_rule == "page",
                };
                check_items(&block.node, &vocab, out);
            } else if parser::holds_style_rules(&bare) || bare == "keyframes" {
                check_items(&block.node, &Vocab::Property, out);
                if bare == "keyframes" {
                    check_keyframe_importance(&block.node, out);
                }
            }
            // Any other at-rule's body means something this crate does not
            // know — left alone.
        }
    }
}

/// A declaration marked `!important` in a keyframe is ignored (CSS
/// Animations 1, "Keyframes").
fn check_keyframe_importance(items: &[BlockItem<'_>], out: &mut Vec<Diagnostic>) {
    for item in items {
        let BlockItem::Rule(r) = item else { continue };
        let Rule::Qualified(keyframe) = &r.node else {
            continue;
        };
        for d in &keyframe.block.node {
            if let BlockItem::Declaration(d) = d
                && d.node.important
            {
                out.push(Diagnostic {
                    span: d.span,
                    kind: DiagnosticKind::ImportantInKeyframe,
                    name: d.node.name.to_string(),
                });
            }
        }
    }
}

fn check_items(items: &[BlockItem<'_>], vocab: &Vocab, out: &mut Vec<Diagnostic>) {
    for item in items {
        match item {
            BlockItem::Declaration(d) => {
                check_name(&d.node, vocab, out);
                check_value(&d.node, vocab, out);
            }
            BlockItem::Rule(r) => check_rule(r, true, out),
        }
    }
}

/// Report a declaration whose value is certainly invalid: a property's
/// against its grammar, a descriptor's against its at-rule's.
fn check_value(d: &parser::Declaration<'_>, vocab: &Vocab, out: &mut Vec<Diagnostic>) {
    let verdict = match vocab {
        Vocab::Property => check_declaration(d),
        Vocab::Descriptor { at_rule, .. } => check_descriptor(at_rule, &d.name, &d.value),
    };
    if verdict != ValueCheck::Invalid {
        return;
    }
    let (Some(first), Some(last)) = (d.value.first(), d.value.last()) else {
        return;
    };
    let (at_rule, valid_under) = match vocab {
        Vocab::Property => (None, rejected_property_valid_under(&d.name, &d.value)),
        Vocab::Descriptor { at_rule, .. } => (
            Some(*at_rule),
            rejected_descriptor_valid_under(at_rule, &d.name, &d.value),
        ),
    };
    out.push(Diagnostic {
        span: Span::new(first.span.start, last.span.end),
        kind: DiagnosticKind::InvalidValue {
            at_rule,
            valid_under,
        },
        name: d.name.to_string(),
    });
}

/// Report the declaration's name as unknown unless it is valid in `vocab` or
/// exempt. Names are ASCII case-insensitive, so the lookup is done in lower case.
fn check_name(d: &parser::Declaration<'_>, vocab: &Vocab, out: &mut Vec<Diagnostic>) {
    let name: &str = &d.name;
    // Any leading-dash name is exempt: `--*` is an author-defined custom
    // property, and `-webkit-`/`-moz-`/etc. are vendor extensions outside the
    // standard registry. No standard property or descriptor starts with a
    // dash, so this exemption can never hide a typo of a real name.
    if name.starts_with('-') {
        return;
    }
    let is_property = || is_known_property(name);
    let kind = match vocab {
        Vocab::Property => (!is_property()).then(|| DiagnosticKind::UnknownProperty {
            valid_under: rejected_property_valid_under(name, &d.value),
        }),
        Vocab::Descriptor {
            at_rule,
            names,
            allow_properties,
        } => {
            let ok = names.iter().any(|n| n.eq_ignore_ascii_case(name))
                || (*allow_properties && is_property());
            (!ok).then(|| DiagnosticKind::UnknownDescriptor {
                at_rule,
                valid_under: rejected_descriptor_valid_under(at_rule, name, &d.value),
            })
        }
    };
    if let Some(kind) = kind {
        out.push(Diagnostic {
            span: d.name_span,
            kind,
            name: name.to_string(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An unknown property with no older reading.
    const UNKNOWN_PROPERTY: DiagnosticKind = DiagnosticKind::UnknownProperty { valid_under: None };

    /// An invalid value in a style rule, with no older reading.
    const INVALID: DiagnosticKind = DiagnosticKind::InvalidValue {
        at_rule: None,
        valid_under: None,
    };

    fn unknown_names(css: &str) -> Vec<String> {
        validate_stylesheet(css)
            .into_iter()
            .map(|d| d.name)
            .collect()
    }

    #[test]
    fn known_property_is_clean() {
        assert!(validate_stylesheet("p { color: red }").is_empty());
    }

    #[test]
    fn misspelled_property_is_flagged() {
        // JSWolf's real case: `font-eight` for `font-weight`.
        let d = validate_stylesheet("p { font-eight: bold }");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].kind, UNKNOWN_PROPERTY);
        assert_eq!(d[0].name, "font-eight");
    }

    #[test]
    fn flagged_span_points_at_the_property_name() {
        let css = "p { font-eight: bold }";
        let d = validate_stylesheet(css);
        assert_eq!(d[0].span.slice(css), "font-eight");
    }

    #[test]
    fn custom_property_is_exempt() {
        assert!(validate_stylesheet("p { --my-color: red }").is_empty());
    }

    #[test]
    fn vendor_prefixed_is_exempt() {
        assert!(validate_stylesheet("p { -webkit-hyphens: auto; -moz-nonsense: 1 }").is_empty());
    }

    #[test]
    fn property_name_is_case_insensitive() {
        assert!(validate_stylesheet("p { COLOR: red; Background: blue }").is_empty());
    }

    #[test]
    fn value_idents_are_not_mistaken_for_properties() {
        // `bold` and `red` are values, not property names.
        assert!(validate_stylesheet("p { font-weight: bold; color: red }").is_empty());
    }

    #[test]
    fn multiple_declarations_each_checked() {
        let names = unknown_names("p { colr: red; font-weight: bold; bckground: blue }");
        assert_eq!(names, vec!["colr", "bckground"]);
    }

    #[test]
    fn missing_semicolon_does_not_invent_a_property() {
        // With no `;`, `red font-eight: bold` is all one value per §5.4.5;
        // `font-eight` is a value token here, not a property. The value is
        // then not a colour, which is what gets reported.
        let d = validate_stylesheet("p { color: red font-eight: bold }");
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].kind, d[0].name.as_str()), (INVALID, "color"));
    }

    #[test]
    fn valid_font_face_descriptors_are_clean() {
        let css = "@font-face { font-family: Foo; src: url(f.woff2); font-weight: 700 }";
        assert!(validate_stylesheet(css).is_empty());
    }

    #[test]
    fn unknown_font_face_descriptor_is_flagged() {
        // A property that is NOT a @font-face descriptor: `color` is a real
        // property but meaningless in @font-face.
        let css = "@font-face { font-family: Foo; color: red }";
        let d = validate_stylesheet(css);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].name, "color");
        assert_eq!(
            d[0].kind,
            DiagnosticKind::UnknownDescriptor {
                at_rule: "font-face",
                valid_under: None,
            }
        );
        assert_eq!(d[0].span.slice(css), "color");
    }

    #[test]
    fn misspelled_font_face_descriptor_is_flagged() {
        let d = validate_stylesheet("@font-face { font-familly: Foo }");
        assert_eq!(
            d.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(),
            ["font-familly"]
        );
    }

    #[test]
    fn page_accepts_both_descriptors_and_properties() {
        // `size`/`marks` are @page descriptors; `margin`/`color` are ordinary
        // properties @page also accepts — none should be flagged.
        let css = "@page { size: A4; marks: crop; margin: 1cm; color: black }";
        assert!(validate_stylesheet(css).is_empty());
    }

    #[test]
    fn page_flags_a_genuine_unknown() {
        let d = validate_stylesheet("@page { size: A4; bogus-thing: 1 }");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].name, "bogus-thing");
        assert_eq!(
            d[0].kind,
            DiagnosticKind::UnknownDescriptor {
                at_rule: "page",
                valid_under: None
            }
        );
    }

    #[test]
    fn property_at_rule_descriptors_are_checked() {
        assert!(
            validate_stylesheet("@property --x { syntax: \"<color>\"; inherits: false }")
                .is_empty()
        );
        let d = validate_stylesheet("@property --x { syntax: \"<color>\"; nonsense: 1 }");
        assert_eq!(
            d.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(),
            ["nonsense"]
        );
    }

    #[test]
    fn declaration_list_clean_when_all_known() {
        // The shape of an inline style="…" attribute: a bare declaration list.
        assert!(validate_declaration_list("color: red; font-weight: bold").is_empty());
    }

    #[test]
    fn declaration_list_flags_unknown_property() {
        let css = "color: red; font-eight: bold";
        let d = validate_declaration_list(css);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].name, "font-eight");
        assert_eq!(d[0].kind, UNKNOWN_PROPERTY);
        assert_eq!(d[0].span.slice(css), "font-eight");
    }

    #[test]
    fn declaration_list_exempts_custom_and_vendor() {
        assert!(validate_declaration_list("--x: 1; -webkit-hyphens: auto").is_empty());
    }

    #[test]
    fn declaration_list_ignores_important_and_empty() {
        assert!(validate_declaration_list("color: red !important").is_empty());
        assert!(validate_declaration_list("").is_empty());
        assert!(validate_declaration_list("   ;  ; ").is_empty());
    }

    #[test]
    fn keyframes_blocks_hold_properties() {
        // @keyframes holds keyframe blocks (from/to/percent), not descriptors,
        // and those blocks' declarations ARE properties.
        assert!(validate_stylesheet("@keyframes spin { from { color: red } }").is_empty());
        let d = validate_stylesheet("@-webkit-keyframes spin { 50% { colr: red } }");
        assert_eq!(
            d.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(),
            ["colr"]
        );
    }

    #[test]
    fn nested_style_rules_are_checked() {
        let css = "p { color: red; a:hover { colr: blue } & b { font-eight: 1 } }";
        let d = validate_stylesheet(css);
        assert_eq!(
            d.iter().map(|d| d.span.slice(css)).collect::<Vec<_>>(),
            ["colr", "font-eight"]
        );
    }

    #[test]
    fn an_unknown_at_rule_is_reported_and_its_body_left_alone() {
        let css = "@future { colr: red; p { bogus: 1 } }";
        let d = validate_stylesheet(css);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].kind, DiagnosticKind::UnknownAtRule);
        assert_eq!(
            (d[0].span.slice(css), d[0].name.as_str()),
            ("@future", "future")
        );
        // Known at-rules without a vocabulary here are still left alone.
        assert!(validate_stylesheet("@font-feature-values X { @swash { fancy: 1 } }").is_empty());
    }

    fn kinds(css: &str) -> Vec<(DiagnosticKind, String)> {
        validate_stylesheet(css)
            .into_iter()
            .map(|d| (d.kind, d.name))
            .collect()
    }

    #[test]
    fn unknown_at_rules() {
        use DiagnosticKind::UnknownAtRule as U;
        assert_eq!(
            kinds("@medai screen { p { color: red } }"),
            [(U, "medai".into())]
        );
        assert_eq!(
            kinds("@media screen { @fontface { src: x } }"),
            [(U, "fontface".into())]
        );
        assert_eq!(kinds("@MEDIA print { } @Font-Face { src: url(a) }"), []);
        // Vendor-prefixed names never; known nested ones in their place.
        assert_eq!(
            kinds("@-moz-document url(x) { } @-webkit-keyframes k { }"),
            []
        );
        assert_eq!(kinds("@page { @top-center { content: \"x\" } }"), []);
        assert_eq!(
            kinds("@charset \"utf-8\"; @viewport { width: device-width }"),
            []
        );
    }

    #[test]
    fn important_in_a_keyframe() {
        let css = "@keyframes k { from { color: red !important; width: 1px } 50% { top: 0 } }\
                   @-webkit-keyframes w { to { left: 0 ! IMPORTANT } } p { color: red !important }";
        let d = validate_stylesheet(css);
        let found: Vec<_> = d
            .iter()
            .filter(|d| d.kind == DiagnosticKind::ImportantInKeyframe)
            .map(|d| (d.name.as_str(), d.span.slice(css)))
            .collect();
        assert_eq!(
            found,
            [
                ("color", "color: red !important"),
                ("left", "left: 0 ! IMPORTANT")
            ]
        );
    }

    #[test]
    fn unknown_media_features() {
        use DiagnosticKind::UnknownMediaFeature as F;
        let f = |n: &str| (F, n.to_string());
        assert_eq!(kinds("@media (min-widht: 600px) { }"), [f("min-widht")]);
        assert_eq!(
            kinds("@media screen and (orientaton: portrait) { }"),
            [f("orientaton")]
        );
        assert_eq!(
            kinds("@media (min-orientation: portrait) { }"),
            [f("min-orientation")]
        );
        assert_eq!(
            kinds("@media not ((colr) or (width < 1px)) { }"),
            [f("colr")]
        );
        assert_eq!(kinds("@media (400px < widht <= 700px) { }"), [f("widht")]);
        assert_eq!(kinds("@import \"a.css\" (hoverr);"), [f("hoverr")]);
        let css = "@media print, (min-widht: 1px) { }";
        assert_eq!(validate_stylesheet(css)[0].span.slice(css), "min-widht");
        // Known, in every form; vendor-prefixed; media types are not checked.
        assert_eq!(
            kinds(
                "@media (min-width: 1px) and (MAX-HEIGHT: 2px), (color), (width >= 600px),\
                 (prefers-color-scheme: dark), (-webkit-min-device-pixel-ratio: 2),\
                 amzn-kf8, not tty and (hover) { }"
            ),
            []
        );
        // Not a feature test: left alone.
        assert_eq!(kinds("@media (foo bar baz) { } @media (a < b < c) { }"), []);
    }

    #[test]
    fn misplaced_imports_and_namespaces() {
        use DiagnosticKind::MisplacedAtRule as M;
        let m = |n: &str| (M, n.to_string());
        // In order: @charset, @layer statements, @import, @namespace.
        assert_eq!(
            kinds(
                "@charset \"x\"; @layer a; @import \"a.css\"; @charset \"y\"; @import \"b.css\"; @namespace svg \"u\"; @namespace \"d\"; p { }"
            ),
            []
        );
        assert_eq!(kinds("@layer a; @namespace \"u\"; p { }"), []);
        // An @layer statement after an @import or @namespace ends their
        // place (CSS Cascade 5, "Declaring a Layer Without Styles").
        assert_eq!(
            kinds("@import \"a.css\"; @layer x; @import \"b.css\";"),
            [m("import")]
        );
        assert_eq!(
            kinds("@import \"a.css\"; @layer x, y; @import \"b.css\";"),
            [m("import")]
        );
        assert_eq!(
            kinds("@namespace x \"u\"; @layer y; @namespace z \"v\";"),
            [m("namespace")]
        );
        assert_eq!(
            kinds("@import \"a.css\"; @layer x; @namespace z \"v\";"),
            [m("namespace")]
        );
        // Only one that counts: a dropped @import, or an invalid @layer
        // statement, moves nothing.
        assert_eq!(kinds("@import 5; @layer x; @import \"b.css\";"), []);
        assert_eq!(kinds("@import \"a.css\"; @layer 5; @import \"b.css\";"), []);
        assert_eq!(kinds("p { } @import \"a.css\";"), [m("import")]);
        assert_eq!(kinds("@namespace \"u\"; @import \"a.css\";"), [m("import")]);
        assert_eq!(kinds("@font-face { } @namespace \"u\";"), [m("namespace")]);
        assert_eq!(kinds("@media print { @import \"a.css\"; }"), [m("import")]);
        assert_eq!(kinds("p { @namespace \"u\"; }"), [m("namespace")]);
        // A rule a browser drops does not count, nor does one whose prefix
        // is not declared yet.
        assert_eq!(kinds(". bad { } @import \"a.css\";"), []);
        assert_eq!(kinds("svg|a { } @namespace svg \"u\";"), []);
        assert_eq!(
            kinds("@unknown; @import \"a.css\";"),
            [(DiagnosticKind::UnknownAtRule, "unknown".into())]
        );
        assert_eq!(kinds("@namespace 5; @import \"a.css\";"), []);
        // A misplaced @import does not move the order either.
        assert_eq!(
            kinds("p { } @import \"a.css\"; @import \"b.css\";"),
            [m("import"), m("import")]
        );
    }

    #[test]
    fn a_style_attribute_with_a_nested_rule_is_checked() {
        let css = "color: red; a { colr: blue }";
        let d = validate_declaration_list(css);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].span.slice(css), "colr");
    }

    #[test]
    fn declaration_inside_media_is_checked() {
        let css = "@media print { p { font-eight: bold } }";
        let d = validate_stylesheet(css);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].name, "font-eight");
        // the remapped span still points at the property in the original text
        assert_eq!(d[0].span.slice(css), "font-eight");
    }

    #[test]
    fn declaration_inside_supports_is_checked() {
        let css = "@supports (display: grid) { .g { colr: red } }";
        let d = validate_stylesheet(css);
        assert_eq!(
            d.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(),
            ["colr"]
        );
    }

    #[test]
    fn nested_conditional_groups_recurse() {
        let css = "@media screen { @supports (gap: 1px) { a { bckground: red } } }";
        let d = validate_stylesheet(css);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].name, "bckground");
        assert_eq!(d[0].span.slice(css), "bckground");
    }

    #[test]
    fn font_face_nested_in_media_is_descriptor_checked() {
        // Valid descriptors nested in a group rule stay clean...
        let ok = "@media print { @font-face { src: url(f.woff2) } p { color: red } }";
        assert!(validate_stylesheet(ok).is_empty());
        // ...and an invalid one is caught, with the right kind.
        let bad = "@media print { @font-face { srcc: url(f.woff2) } }";
        let d = validate_stylesheet(bad);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].name, "srcc");
        assert_eq!(
            d[0].kind,
            DiagnosticKind::UnknownDescriptor {
                at_rule: "font-face",
                valid_under: None,
            }
        );
        assert_eq!(d[0].span.slice(bad), "srcc");
    }

    #[test]
    fn multiple_rules_in_a_group_are_all_checked() {
        let css = "@media all { a { colr: red } b { font-weight: bold } c { bg: blue } }";
        let names: Vec<_> = validate_stylesheet(css)
            .into_iter()
            .map(|d| d.name)
            .collect();
        assert_eq!(names, vec!["colr", "bg"]);
    }

    #[test]
    fn an_invalid_value_is_reported_with_the_value_span() {
        let css = "p { width: banana !important; color: red; colr: 12px; width: var(--x) }\n\
                   @font-face { font-weight: 100 900 }\n\
                   @media print { q { font-style: bold } }";
        let d = validate_stylesheet(css);
        let got: Vec<_> = d
            .iter()
            .map(|d| (d.kind, d.name.as_str(), d.span.slice(css)))
            .collect();
        assert_eq!(
            got,
            [
                (INVALID, "width", "banana"),
                (UNKNOWN_PROPERTY, "colr", "colr"),
                (INVALID, "font-style", "bold"),
            ]
        );
        // The `style` attribute too.
        let d = validate_declaration_list("height: 102; width: 1px");
        assert_eq!(d.len(), 1);
        assert_eq!(
            d[0].kind,
            DiagnosticKind::InvalidValue {
                at_rule: None,
                valid_under: Some(ValidUnder::QuirksMode),
            }
        );
    }

    #[test]
    fn descriptors_are_checked_against_their_at_rule() {
        let css = "@font-face { font-weight: bolder; font-display: swap; src: url(a) format(woff2), 3 }\n\
                   @page { size: huge; margin: banana; marks: crop }\n\
                   @counter-style x { system: cyclic; pad: -1 \"0\" }";
        let got: Vec<_> = validate_stylesheet(css)
            .iter()
            .map(|d| (d.kind, d.name.clone(), d.span.slice(css).to_string()))
            .collect();
        let want = [
            ("font-face", "font-weight", "bolder"),
            ("page", "size", "huge"),
            ("page", "margin", "banana"),
            ("counter-style", "pad", "-1 \"0\""),
        ];
        assert_eq!(
            got,
            want.map(|(at, n, v)| (
                DiagnosticKind::InvalidValue {
                    at_rule: Some(at),
                    valid_under: None,
                },
                n.to_string(),
                v.to_string()
            ))
        );
    }

    #[test]
    fn an_unknown_descriptor_says_if_css2_had_it() {
        let got = |css: &str| match validate_stylesheet(css).as_slice() {
            [d] => match d.kind {
                DiagnosticKind::UnknownDescriptor {
                    at_rule,
                    valid_under,
                } => (at_rule, valid_under),
                other => panic!("{css}: {other:?}"),
            },
            other => panic!("{css}: {other:?}"),
        };
        let css2 = ("font-face", Some(ValidUnder::Css2));
        let none = ("font-face", None);
        // Name and value are both CSS2's, in any case.
        assert_eq!(got("@font-face { font-variant: small-caps }"), css2);
        assert_eq!(got("@font-face { FONT-VARIANT: normal, small-caps }"), css2);
        assert_eq!(got("@font-face { stemv: 80 }"), css2);
        assert_eq!(got("@font-face { panose-1: 1 2 3 4 5 6 7 8 9 0 }"), css2);
        assert_eq!(got("@media print { @font-face { ascent: 1 } }"), css2);
        // CSS2's name with a value it does not take, or no such name at all.
        assert_eq!(got("@font-face { font-variant: banana }"), none);
        assert_eq!(got("@font-face { color: red }"), none);
        assert_eq!(got("@font-face { font-familly: a }"), none);
        // @page: CSS2's marker-offset is a property nothing defines today.
        assert_eq!(
            got("@page { marker-offset: 1px }"),
            ("page", Some(ValidUnder::Css2))
        );
        assert_eq!(got("@page { banana: 1 }"), ("page", None));
        // Only CSS2 has @font-face and @page; quirks mode is for style rules.
        assert_eq!(
            got("@counter-style x { font-variant: normal }"),
            ("counter-style", None)
        );
    }

    #[test]
    fn an_unknown_property_says_if_css2_had_it() {
        let css2 = DiagnosticKind::UnknownProperty {
            valid_under: Some(ValidUnder::Css2),
        };
        let kinds =
            |css: &str| -> Vec<_> { validate_stylesheet(css).iter().map(|d| d.kind).collect() };
        assert_eq!(kinds("p { marker-offset: 1px }"), [css2]);
        assert_eq!(kinds("p { MARKER-OFFSET: auto }"), [css2]);
        assert_eq!(kinds("p { marks: crop cross }"), [css2]);
        assert_eq!(kinds("p { marker-offset: banana }"), [UNKNOWN_PROPERTY]);
        assert_eq!(kinds("p { marks: banana }"), [UNKNOWN_PROPERTY]);
        assert_eq!(kinds("p { colr: red }"), [UNKNOWN_PROPERTY]);
        let list: Vec<_> = validate_declaration_list("marker-offset: 1px")
            .iter()
            .map(|d| d.kind)
            .collect();
        assert_eq!(list, [css2]);
        // In a style rule `size` is CSS Sizing 4's now, so an old value of it
        // is an invalid value with that older reading.
        assert_eq!(
            kinds("p { size: landscape }"),
            [DiagnosticKind::InvalidValue {
                at_rule: None,
                valid_under: Some(ValidUnder::Css2),
            }]
        );
    }

    #[test]
    fn properties_the_specifications_add_to_mdn_are_known() {
        for css in [
            "animation-delay: 1s 2s, 3s",
            "animation-delay-start: -1s",
            "animation-delay-end: 1s, 2s",
            "animation-range-center: normal, 10%, source 5px, target",
            "color-interpolation: linearRGB",
            "copy-into: none",
            "copy-into: a element, b text",
            "event-trigger: none",
            "event-trigger: --a click() / keypress(\"k\")",
            "event-trigger-name: --a, --b",
            "event-trigger-source: none, dblclick() focusin()",
            "fit-tolerance: infinite",
            "flex-line-count: 2",
            "max-size: 10px none",
            "min-size: auto",
            "path-length: 10px",
            "pointer-timeline: --a x, none",
            "pointer-timeline-axis: block, y",
            "pointer-timeline-name: none, --a",
            "scroll-axis-lock: none",
            "shape-padding: 10%",
            "size: 10px 2em",
            "text-fit: grow per-line 50%",
            "timeline-trigger-range: normal / normal",
        ] {
            assert_eq!(validate_declaration_list(css), [], "{css}");
        }
        for css in [
            "animation-delay-end: -1s",
            "color-interpolation: banana",
            "event-trigger-source: banana",
            "fit-tolerance: -1px",
            "flex-line-count: 0",
            "path-length: -1px",
            "pointer-timeline-axis: diagonal",
            "scroll-axis-lock: auto none",
            "shape-padding: -1px",
            "size: 1px 2px 3px",
            "text-fit: 50%",
        ] {
            let d = validate_declaration_list(css);
            assert!(
                matches!(d.as_slice(), [d] if matches!(d.kind, DiagnosticKind::InvalidValue { .. })),
                "{css}: {d:?}"
            );
        }
    }

    #[test]
    fn descriptors_the_specifications_add_to_mdn_are_known() {
        for css in [
            "@font-face { font-width: 75% 125% }",
            "@font-face { font-width: auto }",
            "@font-face { font-named-instance: \"Bold\" }",
            "@font-face { font-language-override: \"TRK\" }",
            "@font-face { font-size: 8 12 }",
            "@font-face { superscript-position-override: from-font 80% }",
            "@font-face { subscript-position-override: normal }",
            "@font-face { superscript-size-override: 60% }",
            "@font-face { subscript-size-override: from-font }",
            "@font-face { ascent-override: 90% normal }",
            "@font-face { descent-override: 20% 30% }",
            "@font-face { line-gap-override: normal normal }",
            "@page { page-margin-safety: clamp }",
        ] {
            assert_eq!(validate_stylesheet(css), [], "{css}");
        }
        let invalid = |css: &str| match validate_stylesheet(css).as_slice() {
            [d] => match d.kind {
                DiagnosticKind::InvalidValue { valid_under, .. } => valid_under,
                other => panic!("{css}: {other:?}"),
            },
            other => panic!("{css}: {other:?}"),
        };
        // Known now, so a value goes by its grammar and may still be CSS2's.
        assert_eq!(
            invalid("@font-face { font-size: 12pt }"),
            Some(ValidUnder::Css2)
        );
        assert_eq!(
            invalid("@font-face { font-size: all }"),
            Some(ValidUnder::Css2)
        );
        assert_eq!(invalid("@font-face { font-size: 1 2 3 }"), None);
        assert_eq!(invalid("@font-face { subscript-size-override: -1% }"), None);
        assert_eq!(invalid("@page { page-margin-safety: 1 }"), None);
    }

    #[test]
    fn an_invalid_value_says_where_it_came_from_and_where_it_would_fit() {
        let css = "@font-face { font-family: Arial, sans-serif; font-weight: inherit }\n\
                   @font-face { font-family: \"Berkeley\" sans-serif }\n\
                   @page { size: inherit; margin: 1 }\n\
                   p { width: 150; font-family: \"a\" b; display: compact; border-collapse: 0 }\n\
                   @media print { q { height: 2 } }";
        let got: Vec<_> = validate_stylesheet(css)
            .iter()
            .map(|d| match d.kind {
                DiagnosticKind::InvalidValue {
                    at_rule,
                    valid_under,
                } => (d.name.clone(), at_rule, valid_under),
                other => panic!("{other:?}"),
            })
            .collect();
        let css2 = Some(ValidUnder::Css2);
        let quirks = Some(ValidUnder::QuirksMode);
        let want = [
            ("font-family", Some("font-face"), css2),
            ("font-weight", Some("font-face"), None),
            ("font-family", Some("font-face"), None),
            ("margin", Some("page"), None),
            ("width", None, quirks),
            ("font-family", None, None),
            ("display", None, css2),
            ("border-collapse", None, None),
            ("height", None, quirks),
        ];
        assert_eq!(got, want.map(|(n, a, u)| (n.to_string(), a, u)));
    }
}
