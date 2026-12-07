/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Specified values for the internal MathML presentation-attribute properties,
//! and the mapping from those attributes to declarations.
//!
//! MathML reads `form`, `lspace`, `rspace`, `accent`, `accentunder`, the
//! `mpadded` and `mspace` sizing attributes and `linethickness` while building
//! boxes, so they are presentational hints rather than DOM state.
//! <https://w3c.github.io/mathml-core/#dictionary-based-attributes>
//! <https://w3c.github.io/mathml-core/#underscripts-and-overscripts-munder-mover-munderover>
//! <https://w3c.github.io/mathml-core/#adjust-space-around-content-mpadded>
//! <https://w3c.github.io/mathml-core/#space-mspace>
//! <https://w3c.github.io/mathml-core/#fractions-mfrac>
//! <https://w3c.github.io/mathml-core/#the-displaystyle-and-scriptlevel-attributes>

use crate::LocalName;
use crate::derives::*;
use crate::parser::{Parse, ParserContext};
use crate::properties::PropertyDeclaration;
use crate::values::generics::math::{GenericMathLength, GenericMathLineThickness};
use crate::values::specified::{
    Integer, LengthPercentage, LengthPercentageOrAuto, MathDepth, MathStyle,
};
use cssparser::Parser;
use style_traits::ParseError;

/// A MathML length attribute value. A leading sign keeps it distinguishable
/// from an absolute value, since it is relative to the pseudo-unit it adjusts.
pub type MathLength = GenericMathLength<LengthPercentage>;

/// A MathML `linethickness` attribute value.
pub type MathLineThickness = GenericMathLineThickness<LengthPercentage>;

impl Parse for MathLength {
    fn parse(context: &ParserContext, input: &mut Parser) -> Result<Self, ParseError> {
        // Only the codegen of the `math-*` longhands needs this, and it has no syntax for the
        // relative form, so a `+2em` can never come from CSS. `math_length` reads the attributes.
        Ok(Self::Absolute(LengthPercentage::parse_non_negative(
            context, input,
        )?))
    }
}

impl Parse for MathLineThickness {
    fn parse(context: &ParserContext, input: &mut Parser) -> Result<Self, ParseError> {
        if let Ok(keyword) = input.try_parse(|input| {
            Ok(try_match_ident_ignore_ascii_case! { input,
                "thin" => MathLineThickness::Thin,
                "medium" => MathLineThickness::Medium,
                "thick" => MathLineThickness::Thick,
            })
        }) {
            return Ok(keyword);
        }
        Ok(Self::Length(LengthPercentage::parse(context, input)?))
    }
}

/// The `form` of an embellished operator, or `None` if the form is not
/// specified and must be inferred from the operator's position.
#[allow(missing_docs)]
#[derive(
    Clone,
    Copy,
    Debug,
    Deserialize,
    Eq,
    FromPrimitive,
    Hash,
    MallocSizeOf,
    Parse,
    PartialEq,
    Serialize,
    SpecifiedValueInfo,
    ToComputedValue,
    ToCss,
    ToResolvedValue,
    ToShmem,
    ToTyped,
)]
#[repr(u8)]
pub enum MathForm {
    None,
    Prefix,
    Infix,
    Postfix,
}

/// The value of a boolean MathML attribute. An invalid attribute means no
/// declaration at all, while `None` is the initial value of the longhands that
/// override the operator dictionary, where an absent attribute lets the
/// dictionary win. `accent` and `accentunder` never use `None`.
#[allow(missing_docs)]
#[derive(
    Clone,
    Copy,
    Debug,
    Deserialize,
    Eq,
    FromPrimitive,
    Hash,
    MallocSizeOf,
    Parse,
    PartialEq,
    Serialize,
    SpecifiedValueInfo,
    ToComputedValue,
    ToCss,
    ToResolvedValue,
    ToShmem,
    ToTyped,
)]
#[repr(u8)]
pub enum MathBoolean {
    None,
    False,
    True,
}

/// Returns the presentational-hint declaration for the MathML attribute
/// `attribute` with `value` on the element `element`, if the attribute is
/// valid there.
///
/// This is the only way to set these properties, since they are not exposed to
/// CSS: engines must call this from their presentational hint synthesis.
pub fn attribute_declaration(
    element: &LocalName,
    attribute: &LocalName,
    value: &str,
    context: &ParserContext,
) -> Option<PropertyDeclaration> {
    let value = value.trim_ascii();

    // `displaystyle` and `scriptlevel` apply to every MathML element.
    if *attribute == local_name!("displaystyle") {
        let style = if value.eq_ignore_ascii_case("true") {
            MathStyle::Normal
        } else if value.eq_ignore_ascii_case("false") {
            MathStyle::Compact
        } else {
            return None;
        };
        return Some(PropertyDeclaration::MathStyle(style));
    }
    if *attribute == local_name!("scriptlevel") {
        return Some(PropertyDeclaration::MathDepth(script_level(
            value, context,
        )?));
    }

    if *element == local_name!("mo") {
        if *attribute == local_name!("form") {
            return Some(PropertyDeclaration::MathForm(operator_form(value)?));
        }
        let is_lspace = *attribute == local_name!("lspace");
        if is_lspace || *attribute == local_name!("rspace") {
            let mut parser = Parser::new(value);
            let length = LengthPercentage::parse(context, &mut parser).ok()?;
            parser.expect_exhausted().ok()?;
            let length = LengthPercentageOrAuto::LengthPercentage(length);
            return Some(if is_lspace {
                PropertyDeclaration::MathLspace(length)
            } else {
                PropertyDeclaration::MathRspace(length)
            });
        }
        let declaration = match attribute.as_ref() {
            "stretchy" => Some(PropertyDeclaration::MathStretchy(boolean(value)?)),
            "symmetric" => Some(PropertyDeclaration::MathSymmetric(boolean(value)?)),
            "largeop" => Some(PropertyDeclaration::MathLargeop(boolean(value)?)),
            "movablelimits" => Some(PropertyDeclaration::MathMovablelimits(boolean(value)?)),
            "minsize" => Some(PropertyDeclaration::MathMinsize(stretch_size(
                value, context,
            )?)),
            "maxsize" => Some(PropertyDeclaration::MathMaxsize(stretch_size(
                value, context,
            )?)),
            _ => None,
        };
        return declaration;
    }

    if *element == local_name!("mpadded") {
        let declaration = match attribute.as_ref() {
            "width" => PropertyDeclaration::MathMpaddedWidth,
            "height" => PropertyDeclaration::MathMpaddedHeight,
            "depth" => PropertyDeclaration::MathMpaddedDepth,
            "voffset" => PropertyDeclaration::MathMpaddedVoffset,
            "lspace" => PropertyDeclaration::MathMpaddedLspace,
            "rspace" => PropertyDeclaration::MathMpaddedRspace,
            _ => return None,
        };
        return Some(declaration(math_length(value, context)?));
    }

    if *element == local_name!("mspace") {
        let declaration = match attribute.as_ref() {
            "width" => PropertyDeclaration::MathMspaceWidth,
            "height" => PropertyDeclaration::MathMspaceHeight,
            "depth" => PropertyDeclaration::MathMspaceDepth,
            _ => return None,
        };
        let length = LengthPercentageOrAuto::LengthPercentage(length_percentage(value, context)?);
        return Some(declaration(length));
    }

    if *element == local_name!("mfrac") {
        if *attribute != local_name!("linethickness") {
            return None;
        }
        return Some(PropertyDeclaration::MathLinethickness(line_thickness(
            value, context,
        )?));
    }

    let (accepts_accent, accepts_accent_under) = if *element == local_name!("mover") {
        (true, false)
    } else if *element == local_name!("munder") {
        (false, true)
    } else if *element == local_name!("munderover") {
        (true, true)
    } else {
        return None;
    };
    let value = boolean(value)?;
    if *attribute == local_name!("accent") && accepts_accent {
        Some(PropertyDeclaration::MathAccent(value))
    } else if *attribute == local_name!("accentunder") && accepts_accent_under {
        Some(PropertyDeclaration::MathAccentUnder(value))
    } else {
        None
    }
}

/// Parses the `scriptlevel` attribute value. A leading `+` or `-` makes the
/// level relative to the inherited one, while a bare integer is absolute.
/// The value must be `U`, `+U` or `-U` with `U` an unsigned integer.
fn script_level(value: &str, context: &ParserContext) -> Option<MathDepth> {
    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let mut parser = Parser::new(value);
    let level = Integer::parse(context, &mut parser).ok()?;
    if value.starts_with(['+', '-']) {
        Some(MathDepth::Add(level))
    } else {
        Some(MathDepth::Absolute(level))
    }
}

/// Parses a non-negative `<length-percentage>` attribute value.
fn length_percentage(value: &str, context: &ParserContext) -> Option<LengthPercentage> {
    let mut parser = Parser::new(value);
    let length = LengthPercentage::parse_non_negative(context, &mut parser).ok()?;
    parser.expect_exhausted().ok()?;
    Some(length)
}

/// Parses a MathML length attribute value. A leading `+` or `-` makes the
/// value relative to its pseudo-unit, and relative values may be negative.
fn math_length(value: &str, context: &ParserContext) -> Option<MathLength> {
    if value.starts_with('+') || value.starts_with('-') {
        let mut parser = Parser::new(value);
        let length = LengthPercentage::parse(context, &mut parser).ok()?;
        parser.expect_exhausted().ok()?;
        return Some(MathLength::Relative(length));
    }
    Some(MathLength::Absolute(length_percentage(value, context)?))
}

/// Parses the `linethickness` attribute value. A negative value is valid and means a zero
/// thickness, so it is not rejected as the other length attributes are.
/// <https://w3c.github.io/mathml-core/#fractions-mfrac>
fn line_thickness(value: &str, context: &ParserContext) -> Option<MathLineThickness> {
    if value.eq_ignore_ascii_case("thin") {
        return Some(MathLineThickness::Thin);
    }
    if value.eq_ignore_ascii_case("medium") {
        return Some(MathLineThickness::Medium);
    }
    if value.eq_ignore_ascii_case("thick") {
        return Some(MathLineThickness::Thick);
    }
    let mut parser = Parser::new(value);
    let length = LengthPercentage::parse(context, &mut parser).ok()?;
    parser.expect_exhausted().ok()?;
    Some(MathLineThickness::Length(length))
}

/// Parses the `minsize` and `maxsize` attribute values. A negative value is valid and clamped to
/// zero later, and a percentage is relative to the operator's unstretched size.
/// <https://w3c.github.io/mathml-core/#layout-of-operators>
fn stretch_size(value: &str, context: &ParserContext) -> Option<LengthPercentageOrAuto> {
    let mut parser = Parser::new(value);
    let length = LengthPercentage::parse(context, &mut parser).ok()?;
    parser.expect_exhausted().ok()?;
    Some(LengthPercentageOrAuto::LengthPercentage(length))
}

/// Parses the `form` attribute value, which is ASCII case-insensitive.
fn operator_form(value: &str) -> Option<MathForm> {
    Some(if value.eq_ignore_ascii_case("prefix") {
        MathForm::Prefix
    } else if value.eq_ignore_ascii_case("infix") {
        MathForm::Infix
    } else if value.eq_ignore_ascii_case("postfix") {
        MathForm::Postfix
    } else {
        return None;
    })
}

/// Parses a boolean attribute value, which is ASCII case-insensitive.
fn boolean(value: &str) -> Option<MathBoolean> {
    if value.eq_ignore_ascii_case("true") {
        Some(MathBoolean::True)
    } else if value.eq_ignore_ascii_case("false") {
        Some(MathBoolean::False)
    } else {
        None
    }
}
