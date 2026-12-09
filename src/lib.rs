//! styloria — a pure-Rust CSS parser and serializer, following CSS Syntax
//! Level 3 as of the 1 October 2026 Candidate Recommendation Draft
//! (<https://www.w3.org/TR/2026/CRD-css-syntax-3-20261001/>).
//!
//! [`parse_stylesheet`] returns the whole tree — rules, the declarations and
//! nested rules in their blocks, component values — with a byte [`Span`] on
//! every node, and every [`SyntaxError`] it recovered from.
//! [`parse_block_contents`] does the same for a `style="…"` attribute.
//!
//! On top of the tree:
//!
//! - [`decode`]: bytes to text in CSS Syntax's order, and back
//!   ([`decode_stylesheet`], [`encode_stylesheet`]).
//! - [`selector`] and [`matching`]: selector trees with specificity, matched
//!   three-valued against the caller's tree through [`Element`].
//! - [`cascade`]: which declarations could set a property on an element, and
//!   which decides ([`Cascade`]).
//! - [`cssom`]: which declarations the parsed stylesheet keeps
//!   ([`cssom_declarations`]).
//! - [`validate`] and [`values`]: unknown properties and descriptors, and
//!   values that cannot fit their grammar ([`validate_parsed_stylesheet`],
//!   [`check_value`], [`check_descriptor`]).
//! - [`css2`]: what a stylesheet holds outside CSS2 (REC-CSS2-19980512),
//!   which EPUB 2 cites ([`css2_departures`]).
//! - [`references`]: the URLs and selector names a stylesheet points at.
//! - [`at_rule`]: the preludes of `@namespace`, `@import`, `@layer`, `@media`.
//! - [`serialize`]: the tree back to CSS.

pub mod at_rule;
pub mod cascade;
#[cfg(feature = "legacy-cjk")]
mod cjk;
pub mod css2;
mod css2_syntaxes;
pub mod cssom;
pub mod decode;
mod descriptors;
mod encodings;
#[cfg(feature = "legacy-cjk")]
mod encodings_cjk;
mod known_properties;
pub mod matching;
mod narrowed;
pub mod parser;
pub mod properties;
mod pseudos;
pub mod references;
pub mod selector;
pub mod serialize;
mod shorthands;
pub mod span;
pub mod token;
pub mod tokenizer;
pub mod validate;
mod value_syntaxes;
pub mod values;

pub use at_rule::{
    ImportLayer, ImportRule, LayerName, LayerRule, MediaQualifier, MediaQuery, MediaQueryList,
    NamespaceRule, evaluate_supports, parse_import_rule, parse_layer_rule, parse_media_query_list,
    parse_namespace_rule,
};
pub use cascade::{
    Candidate, Cascade, ElementStyle, MAX_IMPORT_DEPTH, PropertyAnswer, Setter, Sheet,
    StyleComparer, StyleComparison, StyleDifference, UnknownReason, UnknownReasons,
};
pub use css2::{
    Css2Departure, Css2DepartureKind, PropertyDeparture, SelectorDeparture, css2_block_departures,
    css2_declaration_departures, css2_departures,
};
pub use cssom::{
    CssomDeclaration, DeclarationContext, DropReason, Kept, KeptUnknown, cssom_block_declarations,
    cssom_declarations,
};
pub use decode::{
    DecodeError, Decoded, EncodeError, Encoding, LabelSource, charset_rule, decode_stylesheet,
    encode_stylesheet,
};
pub use matching::{Element, HTML_NAMESPACE, MAX_MATCH_STEPS, Match, Namespaces};
pub use parser::{
    AtRule, Block, BlockItem, BlockKind, ComponentValue, Declaration, MAX_NESTING_DEPTH,
    QualifiedRule, Rule, SimpleBlock, Stylesheet, SyntaxError, SyntaxErrorKind,
    declaration_removal_span, parse_block_contents, parse_stylesheet, syntax_errors,
};
pub use properties::longhands;
pub use references::{
    SelectorReference, UrlContext, UrlForm, UrlReference, block_url_references,
    selector_references, url_references,
};
pub use selector::{
    AnB, AttributeCase, AttributeOperator, AttributeSelector, AttributeValue, Combinator,
    ComplexSelector, CompoundSelector, MAX_RESOLVED_SIMPLES, MAX_SELECTOR_DEPTH, Namespace,
    PseudoClass, PseudoElement, QualifiedName, SelectorList, SimpleSelector, Specificity,
    parse_relative_selector_list, parse_selector_list,
};
pub use serialize::{
    XmlSafeError, XmlSafeErrorKind, serialize_block_contents, serialize_stylesheet,
    serialize_stylesheet_for_xml,
};
pub use span::{Span, Spanned};
pub use token::{NumericType, Token};
pub use tokenizer::{SpannedTokens, Tokenizer};
pub use validate::{
    Diagnostic, DiagnosticKind, validate_declaration_list, validate_parsed_block,
    validate_parsed_stylesheet, validate_stylesheet,
};
pub use values::{
    MAX_VALUE_STEPS, MDN_DATA_VERSION, UnknownValue, ValidUnder, ValueCheck, check_declaration,
    check_descriptor, check_value, descriptor_valid_under, valid_under,
};
