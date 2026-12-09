use super::*;
use crate::parser::{parse_block_contents, parse_stylesheet};

use Css2DepartureKind as K;
use SelectorDeparture as S;

/// Each finding with the text its span covers.
fn got(css: &str) -> Vec<(Css2DepartureKind, String)> {
    let (sheet, _) = parse_stylesheet(css);
    css2_departures(&sheet)
        .into_iter()
        .map(|d| (d.kind, d.span.slice(css).to_string()))
        .collect()
}

fn one(css: &str) -> (Css2DepartureKind, String) {
    let g = got(css);
    assert_eq!(g.len(), 1, "{css}: {g:?}");
    g.into_iter().next().unwrap()
}

fn selector(css: &str) -> Vec<(SelectorDeparture, String)> {
    got(css)
        .into_iter()
        .map(|(k, s)| match k {
            K::Selector(s2) => (s2, s),
            other => panic!("{css}: {other:?}"),
        })
        .collect()
}

fn value(property: &str) -> Css2DepartureKind {
    K::Value {
        property: property.into(),
    }
}

fn property(name: &str, why: PropertyDeparture) -> Css2DepartureKind {
    K::Property {
        name: name.into(),
        why,
    }
}

#[test]
fn a_css2_stylesheet_has_none() {
    let css = r#"@charset "utf-8";
@import url(a.css) print, screen;
@import "b.css";
p:first-child > a:link + em, h1 .c#d[title~="x"][lang|=en][href], *.x, * { color: red }
q:lang(en):before { content: open-quote counter(c, upper-roman) }
._idGenParaOverride-1 { text-indent: 0 }
#1abc { color: red }
.x {
  font: italic bold 12px/1.5 Georgia, "Times New Roman", serif;
  font-family: Arial Narrow, sans-serif;
  border: 1px solid transparent;
  border-top-color: transparent;
  background: url(x.png) no-repeat 0 0;
  margin: -1em +2px 0 auto;
  color: #abc; color: #AABBCC; color: rgb(10%, 0%, 0%); color: rgb(255, 0, 0);
  azimuth: 0; pause: 0; pitch: 0;
  clip: rect(1px, 2px, 3px, auto);
  line-height: 1.5;
  width: 50% ! important;
  display: compact;
  text-shadow: 1px 1px red, 2px 2px;
  list-style: square inside;
  font-weight: 700;
  quotes: "«" "»";
  ;
}
@media print { p { page-break-after: always } }
@media amzn-kf8, aural { p { volume: loud } }
@page { size: 8.5in 11in; margin: 2cm; marks: crop cross }
@page :first { margin-top: 3cm }
@page wide:left { size: landscape }
@font-face {
  font-family: "A", serif;
  src: url(a.ttf) format("truetype"), local("A Regular");
  font-weight: 400, 700;
  font-style: all;
  unicode-range: U+0-7F;
  panose-1: 2 0 5 3 0 0 0 2 0 4;
}
"#;
    assert_eq!(got(css), []);
}

#[test]
fn at_rules_outside_css2() {
    for (css, name) in [
        ("@supports (display: grid) { p { color: red } }", "supports"),
        ("@keyframes k { from { color: red } }", "keyframes"),
        ("@layer base;", "layer"),
        ("@MEDIA2 print { }", "MEDIA2"),
    ] {
        assert_eq!(one(css), (K::AtRule { name: name.into() }, css.into()));
    }
    // Nothing inside is checked again.
    assert_eq!(got("@supports (x: y) { p { hyphens: auto } }").len(), 1);
}

#[test]
fn misplaced_at_rules() {
    let m = |n: &str| K::MisplacedAtRule { name: n.into() };
    assert_eq!(
        got("p { color: red } @import url(a.css); @charset \"utf-8\";"),
        [
            (m("import"), "@import url(a.css);".into()),
            (m("charset"), "@charset \"utf-8\";".into()),
        ]
    );
    // @import may follow @charset, another @import, and what CSS2 lacks.
    assert_eq!(got("@charset \"x\"; @import \"a\"; @import \"b\";"), []);
    assert_eq!(
        got("@media print { @media screen { p { color: red } } @page { margin: 0 } }"),
        [
            (m("media"), "@media screen { p { color: red } }".into()),
            (m("page"), "@page { margin: 0 }".into()),
        ]
    );
    assert_eq!(
        one("@page { @top-left { content: 'x' } }"),
        (
            K::AtRule {
                name: "top-left".into()
            },
            "@top-left { content: 'x' }".into()
        )
    );
    assert_eq!(one("p { @media print { color: red } }").0, m("media"));
}

#[test]
fn nesting_and_misplaced_declarations() {
    assert_eq!(
        got("div { color: red; p { color: blue } }"),
        [(K::NestedRule, "p { color: blue }".into())]
    );
    assert_eq!(
        got("@font-face { p { color: red } }"),
        [(K::NestedRule, "p { color: red }".into())]
    );
    assert_eq!(
        got("@media print { color: red; p { color: blue } }"),
        [(K::MisplacedDeclaration, "color: red".into())]
    );
}

#[test]
fn namespace_says_whether_it_is_used() {
    let ns = |p: Option<&str>, used| K::Namespace {
        prefix: p.map(Into::into),
        used,
    };
    // calibre's.
    let css = "@namespace h \"http://www.w3.org/1999/xhtml\";\np { color: red }";
    assert_eq!(
        got(css),
        [(
            ns(Some("h"), false),
            "@namespace h \"http://www.w3.org/1999/xhtml\";".into()
        )]
    );
    // Used in a type selector, an attribute selector, a nested place; a
    // `|=` is not a use; the prefix is case-sensitive.
    for (css, used) in [
        ("@namespace svg url(x); svg|circle { color: red }", true),
        ("@namespace x url(y); [x|href] { color: red }", true),
        (
            "@namespace x url(y); @media print { p:not(x|a) { color: red } }",
            true,
        ),
        ("@namespace x url(y); [x|=en] { color: red }", false),
        ("@namespace X url(y); x|p { color: red }", false),
    ] {
        let g = got(css);
        assert!(
            matches!(&g[0].0, K::Namespace { used: u, .. } if *u == used),
            "{css}: {g:?}"
        );
    }
    // A default namespace is always used.
    assert_eq!(
        one("@namespace url(http://www.w3.org/1999/xhtml);").0,
        ns(None, true)
    );
}

#[test]
fn media_queries_and_preludes() {
    assert_eq!(
        got("@media screen and (max-width: 600px), print { p { color: red } }"),
        [(K::MediaQuery, "screen and (max-width: 600px)".into())]
    );
    assert_eq!(
        got("@import url(a.css) only screen;"),
        [(K::MediaQuery, "only screen".into())]
    );
    assert_eq!(
        got("@media not print, (min-width: 1px) { }"),
        [
            (K::MediaQuery, "not print".into()),
            (K::MediaQuery, "(min-width: 1px)".into()),
        ]
    );
    let prelude = |n: &str| K::AtRulePrelude { name: n.into() };
    assert_eq!(
        got("@page :first, :left { margin: 0 }"),
        [(prelude("page"), ":first, :left".into())]
    );
    assert_eq!(
        got("@page : first { }"),
        [(prelude("page"), ": first".into())]
    );
    assert_eq!(
        got("@font-face x { }"),
        [(prelude("font-face"), "x".into())]
    );
    assert_eq!(got("@media { }").len(), 1);
    assert_eq!(got("@import a.css;"), [(prelude("import"), "a.css".into())]);
    assert_eq!(
        got("@charset utf-8;"),
        [(prelude("charset"), "utf-8".into())]
    );
}

#[test]
fn property_names() {
    use PropertyDeparture::*;
    let vendor = |p: &str| VendorPrefixed { prefix: p.into() };
    for (css, name, why) in [
        ("p { hyphens: auto }", "hyphens", Undefined),
        (
            "p { -webkit-hyphens: auto }",
            "-webkit-hyphens",
            vendor("-webkit-"),
        ),
        (
            "p { -EPUB-hyphens: auto }",
            "-EPUB-hyphens",
            vendor("-epub-"),
        ),
        ("p { _moz_x: 1 }", "_moz_x", vendor("_moz_")),
        ("p { adobe-hyphenate: none }", "adobe-hyphenate", Undefined),
        (
            "p { mso-bidi-font-size: 1pt }",
            "mso-bidi-font-size",
            Undefined,
        ),
        ("p { -x: 1 }", "-x", Undefined),
        ("p { --x: 1 }", "--x", Custom),
        (
            "@font-face { font-display: swap }",
            "font-display",
            Undefined,
        ),
        ("@page { orphans2: 1 }", "orphans2", Undefined),
    ] {
        assert_eq!(one(css), (property(name, why), name.into()), "{css}");
    }
}

#[test]
fn values() {
    for (css, prop, v) in [
        ("p { width: 1rem }", "width", "1rem"),
        ("p { width: 2vh }", "width", "2vh"),
        ("p { width: calc(1px + 2px) }", "width", "calc(1px + 2px)"),
        ("p { width: 1e1px }", "width", "1e1px"),
        ("p { line-height: 1E1 }", "line-height", "1E1"),
        ("p { color: #aabbccdd }", "color", "#aabbccdd"),
        ("p { color: #abcd }", "color", "#abcd"),
        ("p { color: rgba(0, 0, 0, 0) }", "color", "rgba(0, 0, 0, 0)"),
        ("p { margin: initial }", "margin", "initial"),
        ("p { color: unset }", "color", "unset"),
        ("p { display: -webkit-box }", "display", "-webkit-box"),
        ("p { display: flex }", "display", "flex"),
        ("p { azimuth: 1turn }", "azimuth", "1turn"),
        (
            "p { background-image: src(a.png) }",
            "background-image",
            "src(a.png)",
        ),
        ("p { counter-reset: -x }", "counter-reset", "-x"),
        ("p { border: inherit red }", "border", "inherit red"),
        ("p { border: solid dotted }", "border", "solid dotted"),
        ("p { font-weight: 450 }", "font-weight", "450"),
        ("p { COLOR: }", "color", "COLOR"),
        ("@page { margin: 1em }", "margin", "1em"),
        ("@page { size: 10ex 5cm }", "size", "10ex 5cm"),
        (
            "@font-face { font-weight: 100 900 }",
            "font-weight",
            "100 900",
        ),
        (
            "@font-face { src: url(a) format(woff) }",
            "src",
            "url(a) format(woff)",
        ),
    ] {
        assert_eq!(one(css), (value(prop), v.into()), "{css}");
    }
}

#[test]
fn selectors() {
    for (css, kind, piece) in [
        ("p::before { }", S::PseudoElement, "::before"),
        ("::selection { }", S::PseudoElement, "::selection"),
        ("a ~ b { }", S::Combinator, "~"),
        ("a || b { }", S::Combinator, "||"),
        ("[a^=\"x\"] { }", S::AttributeOperator, "^="),
        ("[a $= x] { }", S::AttributeOperator, "$="),
        ("[a*=x] { }", S::AttributeOperator, "*="),
        ("[a=\"x\" i] { }", S::AttributeFlag, "i"),
        ("[colspan=2] { }", S::AttributeValue, "2"),
        ("svg|circle { }", S::Namespace, "svg|circle"),
        ("*|p { }", S::Namespace, "*|p"),
        ("|p { }", S::Namespace, "|p"),
        ("[xlink|href] { }", S::Namespace, "xlink|href"),
        ("[*|href] { }", S::Namespace, "*|href"),
        (":not(.a) { }", S::FunctionalPseudoClass, ":not(.a)"),
        (
            "li:nth-child(2n) { }",
            S::FunctionalPseudoClass,
            ":nth-child(2n)",
        ),
        (
            ":lang(en, fr) { }",
            S::FunctionalPseudoClass,
            ":lang(en, fr)",
        ),
        ("& p { }", S::Nesting, "&"),
        (
            "input:-webkit-autofill { }",
            S::Identifier,
            ":-webkit-autofill",
        ),
        (".-x { }", S::Identifier, ".-x"),
        ("> p { }", S::Other, ">"),
        ("a > > b { }", S::Other, ">"),
        ("a, , b { }", S::Other, ","),
        ("a + { }", S::Other, "+"),
    ] {
        assert_eq!(selector(css), [(kind, piece.into())], "{css}");
    }
    // The grammar takes any name after one colon.
    for css in [
        "p:last-child { }",
        "p:marker { }",
        "p:selection { }",
        "a:hover:focus { }",
        "a:lang(en) { }",
        "a:LANG( en ) { }",
        "p:first-line { }",
        "a  >  b+c { }",
        // FUNCTION S* IDENT S* ')' takes any function with one identifier.
        "p:not(p) { }",
        "li:nth-child(odd) { }",
    ] {
        assert_eq!(got(css), [], "{css}");
    }
    // Unreadable past the first stray piece: one finding, and the next
    // selector in the list is read again.
    assert_eq!(
        selector("text-indent:1.5em; p::x, a ~ b { }"),
        [(S::Other, ":".into()), (S::Combinator, "~".into())]
    );
    assert_eq!(selector("v\\:* { }"), [(S::Other, "*".into())]);
    // Several in one list, in source order.
    assert_eq!(
        selector("p::after, a ~ b, :not(.p) { }"),
        [
            (S::PseudoElement, "::after".into()),
            (S::Combinator, "~".into()),
            (S::FunctionalPseudoClass, ":not(.p)".into()),
        ]
    );
}

#[test]
fn a_style_attribute_and_one_declaration() {
    let css = "color: red; -moz-x: 1; width: 2rem; p { color: red }";
    let (items, _) = parse_block_contents(css);
    let got: Vec<_> = css2_block_departures(&items)
        .into_iter()
        .map(|d| (d.kind, d.span.slice(css).to_string()))
        .collect();
    assert_eq!(
        got,
        [
            (
                property(
                    "-moz-x",
                    PropertyDeparture::VendorPrefixed {
                        prefix: "-moz-".into()
                    }
                ),
                "-moz-x".into()
            ),
            (value("width"), "2rem".into()),
            (K::NestedRule, "p { color: red }".into()),
        ]
    );
    let BlockItem::Declaration(d) = &items[2] else {
        panic!()
    };
    assert_eq!(
        css2_declaration_departures(d)
            .into_iter()
            .map(|d| d.kind)
            .collect::<Vec<_>>(),
        [value("width")]
    );
}

#[test]
fn vendor_prefix_shape() {
    assert_eq!(
        vendor_prefix("-webkit-hyphens").as_deref(),
        Some("-webkit-")
    );
    assert_eq!(vendor_prefix("-ms-"), None);
    assert_eq!(vendor_prefix("-x"), None);
    assert_eq!(vendor_prefix("--x"), None);
    assert_eq!(vendor_prefix("webkit-x"), None);
    assert_eq!(vendor_prefix("_ms-x").as_deref(), Some("_ms-"));
}
