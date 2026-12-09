use super::*;

fn check(decl: &str) -> ValueCheck {
    let css: &'static str = Box::leak(decl.to_string().into_boxed_str());
    let items = crate::parse_block_contents(css).0;
    match items.first() {
        Some(crate::BlockItem::Declaration(d)) => check_declaration(&d.node),
        other => panic!("{decl}: {other:?}"),
    }
}

#[track_caller]
fn all(want: ValueCheck, decls: &[&str]) {
    let wrong: Vec<_> = decls
        .iter()
        .map(|d| (d, check(d)))
        .filter(|(_, got)| *got != want)
        .collect();
    assert!(wrong.is_empty(), "want {want:?}, got {wrong:?}");
}

#[test]
fn valid_values() {
    all(
        ValueCheck::Valid,
        &[
            "width: 12px",
            "width: 0",
            "width: 50%",
            "width: auto",
            "width: calc(100% - 2em)",
            "width: fit-content(20em)",
            "color: red",
            "color: #fff",
            "color: #12345678",
            "color: rgb(1 2 3 / 50%)",
            "color: rgb(1, 2, 3)",
            "color: rgba(0,0,0,.5)",
            "color: currentColor",
            "margin: 1px 2px 3px 4px",
            "margin: 0 auto",
            "display: block",
            "display: inline flow-root",
            "display: none",
            "font: 12px serif",
            "font: italic bold 12px/1.5 \"Foo Bar\", Georgia, serif",
            "font-family: \"Times New Roman\", Times, serif",
            "background: url(a.png) no-repeat center / cover, #fff",
            "background: none",
            "background-image: url(\"a.png\")",
            "border: 1px solid black",
            "text-align: justify",
            "line-height: 1.4",
            "transform: rotate(45deg) translateX(10px)",
            "position: fixed",
            "font-variant: small-caps",
            "font-variant: normal",
            "font-variant: common-ligatures small-caps oldstyle-nums",
            "text-decoration: underline dotted red",
            "page-break-before: always",
            "width: inherit",
            "width: REVERT-LAYER",
            "--anything: { whatever [ ] }",
            "--anything:",
            "--x: a !important",
            "WIDTH: 1PX",
        ],
    );
}

/// A custom property's value is `<declaration-value>?` (CSS Syntax 3 §7.2):
/// a `)`, `]` or `}` that closes nothing, or a top-level `!`, does not fit.
#[test]
fn custom_property_values_outside_declaration_value() {
    all(
        ValueCheck::Invalid,
        &[
            "--anything: { whatever ] }",
            "--x: a)",
            "--x: a]",
            "--x: f(a ])",
            "--x: a ! b",
        ],
    );
}

#[test]
fn invalid_values() {
    // epubveri's probes, 2026-10-18: epubcheck is silent on every one.
    all(
        ValueCheck::Invalid,
        &[
            "width: banana",
            "color: 12px",
            "margin: 1px 2px 3px 4px 5px",
            "display: blokc",
            "font-size: -1em",
            "width: 12",
            "color: #12",
            "width: inherit 1px",
            "background: url(a.png) url(b.png)",
            "color: rgb(1, 2 3)",
        ],
    );
}

#[test]
fn unknown_values_say_why() {
    use UnknownValue::*;
    for (decl, why) in [
        ("width: var(--w)", Substitution),
        ("width: calc(var(--w) * 2)", Substitution),
        ("colr: red", UnknownProperty),
        ("-webkit-width: banana", PrefixedProperty),
        ("width: url(a b.png)", BadToken),
        ("width: ", Empty),
        ("display: oeb-page-head", OtherSpecification),
        ("display: OEB-PAGE-FOOT", OtherSpecification),
        ("writing-mode: tb-rl", OtherSpecification),
        ("outline-color: invert", OtherSpecification),
        ("outline: thin dotted invert", OtherSpecification),
        ("display: -webkit-box", PrefixedValue),
        ("width: -moz-available", PrefixedValue),
        ("width: some-future-function(1px)", Unread),
        ("font-size: -webkit-calc(1em)", Unread),
    ] {
        assert_eq!(check(decl), ValueCheck::Unknown(why), "{decl}");
    }
    // An `oeb-page-head` anywhere else is just an unknown keyword.
    assert_eq!(check("float: oeb-page-head"), ValueCheck::Invalid);
}

/// Values mdn-data's grammars lag behind, each against the specification
/// that defines it (epubveri's InvalidValue review, 2026-10-22).
#[test]
fn grammars_follow_the_specifications() {
    all(
        ValueCheck::Valid,
        &[
            // CSS Text 3 §6.1, §6.4.
            "text-align: justify-all",
            "text-justify: distribute",
            // CSS Images 3 §5.2.
            "image-rendering: optimizeSpeed",
            "image-rendering: optimizeQuality",
            // CSS Sizing 3 and 4.
            "width: stretch",
            "max-inline-size: stretch",
            "height: contain",
            "min-width: stretch(50%)",
            // CSS Values 5 §11.
            "width: calc-size(auto, size)",
            "height: calc-size(auto, round(up, size, 20px))",
            "height: calc-size(fit-content, (size + 1em) * 2)",
            "height: calc-size(any, 10px)",
            // MathML Core §4.1.
            "display: math",
            "display: block math",
            // CSS Shapes 1 §3.1 on CSS Images 4's <radial-size>.
            "shape-outside: circle(50%)",
            "shape-outside: circle(closest-side at 10% 20%)",
            // CSS Color 5 §4.
            "color: rgb(from red r g b)",
            "color: rgb(from red calc(r * 0.5) g b / alpha)",
            "color: hsl(from red h s calc(l + 10))",
            "color: oklch(from red l c h / 0.5)",
            "color: color(from red xyz x y z)",
            "color: color(from red --profile c m y k)",
            "color: alpha(from red / 0.5)",
        ],
    );
    all(
        ValueCheck::Invalid,
        &[
            "text-justify: inter-ideograph",
            "min-width: none",
            "max-width: auto",
            "height: calc-size(any, size / 2)",
            "height: calc-size(none, size)",
            "display: math flex",
            "shape-outside: circle(10px 20px)",
            "color: rgb(from red h g b)",
            "color: rgb(r g b)",
            "color: color(from red srgb x y z)",
        ],
    );
}

#[test]
fn important_belongs_to_the_declaration() {
    assert_eq!(check("width: 1px !important"), ValueCheck::Valid);
    assert_eq!(check("width: banana !important"), ValueCheck::Invalid);
}

#[test]
fn hostile_values_end_unknown_not_invalid() {
    // A value much too long for the step budget.
    let long = format!("font-family: {}", vec!["a"; 20_000].join(" "));
    let got = check(&long);
    assert!(
        matches!(
            got,
            ValueCheck::Valid | ValueCheck::Unknown(UnknownValue::TooComplex)
        ),
        "{got:?}"
    );
    let deep = format!("width: {}1px{}", "calc(".repeat(60), ")".repeat(60));
    assert_ne!(check(&deep), ValueCheck::Invalid);
}

#[test]
fn every_property_grammar_is_read() {
    let g = grammars();
    let unread: Vec<_> = g
        .properties
        .iter()
        .filter(|(_, n)| n.is_none())
        .map(|(p, _)| *p)
        .collect();
    assert!(unread.is_empty(), "{unread:?}");
}

fn descriptor(at_rule: &str, decl: &str) -> ValueCheck {
    let css: &'static str = Box::leak(decl.to_string().into_boxed_str());
    let items = crate::parse_block_contents(css).0;
    match items.first() {
        Some(crate::BlockItem::Declaration(d)) => {
            check_descriptor(at_rule, &d.node.name, &d.node.value)
        }
        other => panic!("{decl}: {other:?}"),
    }
}

#[test]
fn descriptor_values() {
    use ValueCheck::*;
    for (at, decl, want) in [
        ("font-face", "font-family: \"Foo Bar\"", Valid),
        ("font-face", "font-family: Foo Bar", Valid),
        ("font-face", "font-weight: 100 900", Valid),
        ("font-face", "font-weight: bolder", Invalid),
        ("font-face", "font-style: oblique 10deg 20deg", Valid),
        ("font-face", "font-display: swap", Valid),
        ("font-face", "font-display: fast", Invalid),
        (
            "font-face",
            "unicode-range: U+0000-00FF, U+0131, u+4??",
            Valid,
        ),
        ("font-face", "unicode-range: latin", Invalid),
        ("FONT-FACE", "FONT-STYLE: italic", Valid),
        ("counter-style", "system: fixed 3", Valid),
        ("counter-style", "symbols: \"*\" \"†\"", Valid),
        ("counter-style", "range: 1 10, 20 infinite", Valid),
        ("counter-style", "pad: 3 \"0\"", Valid),
        ("counter-style", "pad: -3 \"0\"", Invalid),
        ("page", "size: A4 landscape", Valid),
        ("page", "size: 10cm", Valid),
        ("page", "size: huge", Invalid),
        ("page", "margin: 1in 2in", Valid),
        ("page", "margin: banana", Invalid),
        ("property", "inherits: false", Valid),
        ("property", "inherits: maybe", Invalid),
        ("font-face", "font-weight: inherit", Invalid),
        ("font-face", "font-style: initial", Invalid),
        ("font-face", "font-display: unset", Invalid),
        ("font-face", "src: inherit", Invalid),
        ("counter-style", "system: inherit", Invalid),
        ("property", "inherits: inherit", Invalid),
        ("font-palette-values", "font-family: inherit", Invalid),
        ("view-transition", "navigation: revert", Invalid),
        ("page", "size: inherit", Valid),
        ("page", "margin: inherit", Valid),
        // A keyword is out as the whole family name, not as part of one.
        ("font-face", "font-family: serif", Invalid),
        ("font-face", "font-family: SANS-SERIF", Invalid),
        ("font-face", "font-family: system-ui", Invalid),
        ("font-face", "font-family: math", Invalid),
        ("font-face", "font-family: INHERIT", Invalid),
        ("font-face", "font-family: default", Invalid),
        ("font-face", "font-family: revert-rule", Invalid),
        ("font-face", "font-family: serif foo", Invalid),
        ("font-face", "font-family: 'sans-serif'", Valid),
        ("font-face", "font-family: Sans Serif", Valid),
        ("font-face", "font-family: foo serif", Valid),
        ("font-face", "font-family: inherit simple", Valid),
        ("font-face", "font-family: simple default", Valid),
        ("font-face", "font-family: caption", Valid),
        ("font-face", "font-family: ui-serif", Invalid),
        ("font-face", "font-family: UI-Rounded", Invalid),
        ("font-face", "font-family: ui-monospace foo", Invalid),
        ("font-face", "font-family: 'ui-serif'", Valid),
        ("font-face", "font-family: foo ui-serif", Valid),
        ("font-face", "font-family: ui-serifs", Valid),
        ("font-face", "font-family: 'Arial', sans-serif", Invalid),
        ("font-palette-values", "font-family: serif", Invalid),
        ("font-face", "src: local(serif)", Invalid),
        ("font-face", "src: local(inherit)", Invalid),
        ("font-face", "src: local('serif')", Valid),
        ("font-face", "src: local(inherit A)", Valid),
        ("font-face", "src: local(serif), url(a.ttf)", Valid),
        // CSS Fonts 4 §4.4, §4.5.
        ("font-face", "font-style: auto", Valid),
        ("font-face", "font-style: left", Valid),
        ("font-face", "font-weight: auto", Valid),
    ] {
        assert_eq!(descriptor(at, decl), want, "@{at} {decl}");
    }
    use UnknownValue::*;
    for (at, decl, why) in [
        ("font-face", "colour: red", UnknownProperty),
        ("font-face", "-webkit-src: x", PrefixedProperty),
        ("media", "width: 1px", UnknownProperty),
        ("font-face", "font-weight: var(--w)", Substitution),
    ] {
        assert_eq!(descriptor(at, decl), Unknown(why), "@{at} {decl}");
    }
}

#[test]
fn font_face_src_is_read_entry_by_entry() {
    use ValueCheck::*;
    for (decl, want) in [
        ("src: url(a.woff2) format(\"woff2\")", Valid),
        (
            "src: url(a.woff2) format(woff2), url(a.ttf) format(\"truetype\")",
            Valid,
        ),
        (
            "src: url(\"a.otf\") format(\"opentype\") tech(variations, color-COLRv1)",
            Valid,
        ),
        ("src: local(\"Foo Bar\"), local(Foo Bar), url(a.ttf)", Valid),
        (
            "src: url(a.eot?#iefix) format(\"embedded-opentype\"), url(a.woff) format(\"woff\", \"x\")",
            Valid,
        ),
        // One good entry is enough: a browser skips the rest.
        ("src: url(a.ttf) format(), url(b.ttf)", Valid),
        ("src: url(a.ttf) format(nope), local(12)", Invalid),
        ("src: 12px", Invalid),
        ("src: \"a.ttf\"", Invalid),
    ] {
        assert_eq!(descriptor("font-face", decl), want, "{decl}");
    }
    // Entry by entry stays linear: 20,000 entries, each read once.
    // Distinct entries, so the verdict cache cannot help.
    let entries: Vec<_> = (0..20_000)
        .map(|i| format!("url(a{i}) format(x y)"))
        .collect();
    let long = format!("src: {}", entries.join(", "));
    let start = std::time::Instant::now();
    assert_eq!(descriptor("font-face", &long), Invalid);
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
}

/// A code point the 2026 CRD took out of the ident code points is a delim
/// now; csswg-drafts#7129 is open, so a value that would fit with it as a
/// name code point is not certainly invalid.
#[test]
fn narrowed_ident_code_points_are_unknown() {
    use ValueCheck::*;
    let narrowed = Unknown(UnknownValue::NarrowedIdent);
    for (at, decl, want) in [
        ("counter-style", "symbols: ‣", narrowed),
        ("counter-style", "symbols: ◰ ◳ ◲ ◱", narrowed),
        ("counter-style", "additive-symbols: 6 ⚅, 5 ⚄", narrowed),
        ("counter-style", "symbols: ‣ \"*\"", narrowed),
        ("counter-style", "symbols: 12", Invalid),
    ] {
        assert_eq!(descriptor(at, decl), want, "@{at} {decl}");
    }
    all(
        narrowed,
        &[
            "list-style-type: ‣",
            "font-family: a\u{A0}b",
            "font-family: ‣b, serif",
            "animation-name: x‣",
        ],
    );
    // The old reading fails too.
    all(
        Invalid,
        &[
            "content: ‣",
            "width: 1‣",
            // `‣1` was one ident, `.5` a number.
            "width: ‣1.5",
            "list-style-type: a ‣",
            "color: #12‣",
        ],
    );
}

/// The family names of WPT's css/css-fonts/test_font_family_parsing.html and
/// font-family-invalid.html, as a property.
#[test]
fn family_names_follow_the_tests() {
    all(
        ValueCheck::Valid,
        &[
            "font-family: serif",
            "font-family: Serif",
            "font-family: arial, helvetica, sans-serif",
            "font-family: normal",
            "font-family: caption",
            "font-family: simple, default bongo",
            "font-family: simple, bongo initial",
            "font-family: simple inherit",
            "font-family: inherit simple",
            "font-family: unset simple",
            "font-family: \"inherit\", \"serif\"",
            "font: 12px simple inherit",
            "font-family: Sans Serif",
            "font-family: inherit",
            "font-family: revert-rule",
            "font-family: ui-serif, serif",
            "font: 12px ui-rounded",
        ],
    );
    all(
        ValueCheck::Invalid,
        &[
            "font-family: cursive serif",
            "font-family: serif foo",
            "font-family: foo, serif bar",
            "font: 12px serif foo",
            "font-family: ui-serif foo",
            "font-family: default",
            "font-family: default, simple",
            "font-family: simple, inherit",
            "font-family: FirstName, Initial, LastName",
            "font-family: FirstName, LastName, revert-rule",
            "font-family: Hawaii 5-0, sans-serif",
        ],
    );
}

/// Values in a specification's grammar are Valid whether or not an engine has
/// them yet; `text-align: justify-all` was the first.
#[test]
fn draft_values_are_valid() {
    all(
        ValueCheck::Valid,
        &[
            "font-style: left",
            "font-style: right",
            "font-style: oblique 10deg",
            "text-align: \".\"",
            "text-align: \".\" center",
            "text-align: right \",\"",
            "text-align: \"é\"",
            "text-align: justify-all",
            "color: revert-rule",
            "border-top-width: hairline",
            "border: hairline solid red",
            "column-gap: thin",
            "grid-row-gap: normal",
            "float: block-start",
            "clear: top",
            "overscroll-behavior: chain none",
            "text-justify: ruby no-compress",
            "text-justify: distribute",
            "vertical-align: first text-top",
            "vertical-align: -0.5em",
            "display: grid-lanes",
            "display: inline-grid-lanes",
            "fill: child",
            "stroke: child(2)",
            "d: \"M0 0\"",
            "letter-spacing: 1%",
            "word-spacing: 1%",
            "tab-size: 1.5",
        ],
    );
    all(
        ValueCheck::Invalid,
        &[
            "text-align: \"ab\"",
            "text-align: \"\"",
            "text-align: axis",
            "text-align: \".\" justify",
            "font-style: bold",
            "float: center",
            "text-justify: inter-ideograph",
            "column-width: 10%",
            "width: 150",
            "quotes: bikeshed-this",
        ],
    );
}

/// CSS Sizing 3 §3.4's additions to `column-width` are dropped
/// (w3c/csswg-drafts#14574, resolved 2026-10-26): Multicol 2's grammar is
/// `auto | <length [0,∞]>`.
#[test]
fn column_width_takes_no_sizing_keywords() {
    for decl in [
        "column-width: min-content",
        "column-width: stretch",
        "columns: fit-content",
        "columns: max-content 2",
    ] {
        assert!(
            matches!(check(decl), ValueCheck::Invalid),
            "{decl}: {:?}",
            check(decl)
        );
    }
    for decl in [
        "column-width: auto",
        "column-width: 12em",
        "columns: 12em 2",
    ] {
        assert!(
            matches!(check(decl), ValueCheck::Valid),
            "{decl}: {:?}",
            check(decl)
        );
    }
}

fn decl_value(decl: &'static str) -> crate::parser::Declaration<'static> {
    match crate::parse_block_contents(decl).0.into_iter().next() {
        Some(crate::BlockItem::Declaration(d)) => d.node,
        other => panic!("{decl}: {other:?}"),
    }
}

fn property_under(decl: &str) -> Option<ValidUnder> {
    let d = decl_value(Box::leak(decl.to_string().into_boxed_str()));
    valid_under(&d.name, &d.value)
}

fn descriptor_under(at_rule: &str, decl: &str) -> Option<ValidUnder> {
    let d = decl_value(Box::leak(decl.to_string().into_boxed_str()));
    descriptor_valid_under(at_rule, &d.name, &d.value)
}

/// CSS2 §15.3.2's descriptors take lists and `all`; today's take one value.
#[test]
fn css2_font_descriptors() {
    for decl in [
        "font-family: 'Arial', sans-serif",
        "font-family: Arial, Helvetica",
        "font-family: serif",
        "font-weight: all",
        "font-weight: 400, 700",
        "font-style: all",
        "font-style: normal, italic",
        "FONT-STYLE: Oblique, Normal",
    ] {
        assert_eq!(
            descriptor_under("font-face", decl),
            Some(ValidUnder::Css2),
            "{decl}"
        );
    }
    for decl in [
        // No grammar in any version.
        "font-family: \"Berkeley\" sans-serif",
        "font-family: 'a',",
        "font-family: ,a",
        "font-weight: 450, 700",
        // A descriptor never took `inherit`, not even in CSS2.
        "font-family: inherit",
        "font-family: a, inherit",
        "font-weight: inherit",
        // Valid today, so there is nothing to explain.
        "font-family: Gentium",
        "font-weight: bold",
    ] {
        assert_eq!(descriptor_under("font-face", decl), None, "{decl}");
    }
    assert_eq!(descriptor_under("counter-style", "system: banana"), None);
}

#[test]
fn css2_properties() {
    for decl in [
        "text-align: \"ab\"",
        "display: compact",
        "display: marker",
        "font-stretch: wider",
    ] {
        assert_eq!(property_under(decl), Some(ValidUnder::Css2), "{decl}");
    }
    for decl in [
        "text-align: axis",
        "font-style: bold",
        "float: center",
        "text-justify: inter-ideograph",
        "font-family: \"Berkeley\" sans-serif, serif",
        "color: 12px",
        "colr: red",
    ] {
        assert_eq!(property_under(decl), None, "{decl}");
    }
}

/// CSS Values 4 Appendix C.
#[test]
fn quirky_lengths() {
    for decl in [
        "width: 150",
        "WIDTH: 150",
        "height: 1.5",
        "font-size: .8",
        "margin: 1 2px",
        "margin-top: -5",
        "padding: 1 2 3 4",
        "text-indent: 20",
        "border-width: 1 2",
        "border-spacing: 2",
        "vertical-align: 5",
        "background-position: 1 2",
    ] {
        assert_eq!(property_under(decl), Some(ValidUnder::QuirksMode), "{decl}");
    }
    for decl in [
        // Not on the list.
        "border-collapse: 0",
        "background: 1 2",
        "border: 1 solid red",
        "border-top: 1 solid red",
        "font: 12 serif",
        "column-width: 10",
        "max-inline-size: 10",
        // Not inside a function.
        "width: calc(150)",
        "width: calc(150 + 1px)",
        // A quirky length is still a length.
        "width: -5",
        "width: 1 2",
        "width: banana",
        // Unknown, not Invalid: `<shape>`'s pieces are not read.
        "clip: rect(1 2 3 4)",
        // Valid today.
        "width: 0",
        "width: 150px",
        "line-height: 1.5",
    ] {
        assert_eq!(property_under(decl), None, "{decl}");
    }
    // Appendix C is about properties; a descriptor is never quirky.
    assert_eq!(descriptor_under("font-face", "font-weight: 1 2"), None);
    assert_eq!(descriptor_under("view-transition", "navigation: 1"), None);
}

/// Every CSS2 row must read, and every type in it must be defined or a base
/// type: [`fits_css2`] counts only the strict match.
#[test]
fn every_css2_grammar_is_complete() {
    fn walk(node: &Node, g: &Grammars, at: &str) {
        match node {
            Node::Keyword(_) | Node::Literal(_) => {}
            Node::Type { name, .. } => assert!(
                is_base_type(name) || matches!(g.types.get(name.as_str()), Some(Some(_))),
                "{at}: <{name}>"
            ),
            Node::Property(p) => assert!(
                matches!(g.properties.get(p.as_str()), Some(Some(_))),
                "{at}: <'{p}'>"
            ),
            Node::Function(_, n)
            | Node::SquareBlock(n)
            | Node::ParenBlock(n)
            | Node::NonEmpty(n) => {
                walk(n, g, at);
            }
            Node::Repeat { node, .. } => walk(node, g, at),
            Node::Seq(v) | Node::AllOf(v) | Node::AnyOf(v) | Node::OneOf(v) => {
                for n in v {
                    walk(n, g, at);
                }
            }
        }
    }
    let g = css2_grammars();
    for (name, node) in g.properties.iter().chain(g.types.iter()) {
        let node = node
            .as_ref()
            .unwrap_or_else(|| panic!("{name} does not read"));
        walk(node, g, name);
    }
}

/// CSS2's base types are its own (D.2, §4.3, with the errata): no newer unit,
/// math function, exponent or 4- and 8-digit colour.
#[test]
fn css2_reads_its_own_base_types() {
    for decl in [
        "marker-offset: 1px",
        "marker-offset: 0",
        "marker-offset: -1.5em",
    ] {
        assert_eq!(property_under(decl), Some(ValidUnder::Css2), "{decl}");
    }
    for decl in [
        "marker-offset: 1rem",
        "marker-offset: 1Q",
        "marker-offset: calc(1px)",
        "marker-offset: 1e1px",
        "marker-offset: 1px 2px",
    ] {
        assert_eq!(property_under(decl), None, "{decl}");
    }
}
