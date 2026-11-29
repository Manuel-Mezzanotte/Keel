//! The values of the file's declarations, read with cssparser.
//!
//! A shorthand becomes the fields it sets: `padding: 4px 8px` is four
//! paddings, `border-bottom: 2px solid #5b8cff` a width and a colour. GPUI
//! draws one border colour for the four sides, so a piece has one.

use std::sync::Arc;

use cssparser::{Parser, Token};

use crate::names::{PaletteColor, Property};

/// A colour as GPUI takes it: red, green, blue and alpha, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

/// A colour of the file: written out, or a colour of the palette, which
/// stays the theme's until the moment it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Rgba(Rgba),
    Palette(PaletteColor),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeight {
    /// Times the font's size, as `1.5`.
    Times(f32),
    Points(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transform {
    None,
    Uppercase,
    Lowercase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// What Keel keeps of a declaration: one slot each, the longhands of the
/// shorthands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Color,
    Background,
    BorderColor,
    BorderTop,
    BorderRight,
    BorderBottom,
    BorderLeft,
    BorderRadius,
    Shadow,
    Opacity,
    Height,
    MinHeight,
    MaxHeight,
    Width,
    MinWidth,
    MaxWidth,
    PaddingTop,
    PaddingRight,
    PaddingBottom,
    PaddingLeft,
    Gap,
    FontFamily,
    FontSize,
    FontWeight,
    FontStyle,
    LineHeight,
    TextTransform,
    Display,
    Floating,
    Side,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Color(Color),
    /// Points: widths, sizes, spaces, corners.
    Length(f32),
    /// The shadows, none for `none`.
    Shadows(Arc<[Shadow]>),
    /// From 0 to 1.
    Opacity(f32),
    /// The families, the first one wanted most.
    Families(Arc<[Arc<str>]>),
    Weight(u16),
    Italic(bool),
    LineHeight(LineHeight),
    Transform(Transform),
    /// `display`: false for `none`.
    Shown(bool),
    Floating(bool),
    Side(Side),
}

/// What a value should have been, for the problem that says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expected {
    /// `#5b8cff`, `rgb(…)`, `hsl(…)`, a colour's name, `var(--accent)`.
    Color,
    /// A length in px.
    Length,
    /// One to four lengths in px.
    Lengths,
    /// A width, `solid` or `none`, and a colour.
    Border,
    /// `none`, or offsets, blur, spread and a colour.
    Shadow,
    /// A number from 0 to 1, or a percentage.
    Opacity,
    /// Font names, as `"JetBrains Mono", Menlo`.
    Family,
    /// `normal`, `bold`, or 100 to 900.
    Weight,
    /// `normal` or `italic`.
    FontStyle,
    /// A number, as 1.5, or a length in px.
    LineHeight,
    /// `none`, `uppercase` or `lowercase`.
    Transform,
    /// `none`, to hide the piece.
    Display,
    /// `on` or `off`.
    Switch,
    /// `left` or `right`.
    Side,
}

type Fields = Vec<(Field, Value)>;

/// Reads the value of `property`, which must take all of `input`, into
/// the fields it sets. `Err` says what was expected.
pub fn parse(property: Property, input: &mut Parser) -> Result<Fields, Expected> {
    let (fields, expected) = match property {
        Property::Color => (
            one(Field::Color, color(input).map(Value::Color)),
            Expected::Color,
        ),
        Property::Background => (
            one(Field::Background, background(input).map(Value::Color)),
            Expected::Color,
        ),
        Property::BorderColor => (
            one(Field::BorderColor, color(input).map(Value::Color)),
            Expected::Color,
        ),
        Property::Border => (
            border(
                input,
                &[
                    Field::BorderTop,
                    Field::BorderRight,
                    Field::BorderBottom,
                    Field::BorderLeft,
                ],
            ),
            Expected::Border,
        ),
        Property::BorderTop => (border(input, &[Field::BorderTop]), Expected::Border),
        Property::BorderRight => (border(input, &[Field::BorderRight]), Expected::Border),
        Property::BorderBottom => (border(input, &[Field::BorderBottom]), Expected::Border),
        Property::BorderLeft => (border(input, &[Field::BorderLeft]), Expected::Border),
        Property::BorderWidth => (
            edges(
                input,
                [
                    Field::BorderTop,
                    Field::BorderRight,
                    Field::BorderBottom,
                    Field::BorderLeft,
                ],
            ),
            Expected::Lengths,
        ),
        Property::BorderRadius => (length_field(Field::BorderRadius, input), Expected::Length),
        Property::BoxShadow => (
            one(Field::Shadow, shadows(input).map(Value::Shadows)),
            Expected::Shadow,
        ),
        Property::Opacity => (
            one(Field::Opacity, opacity(input).map(Value::Opacity)),
            Expected::Opacity,
        ),
        Property::Height => (length_field(Field::Height, input), Expected::Length),
        Property::MinHeight => (length_field(Field::MinHeight, input), Expected::Length),
        Property::MaxHeight => (length_field(Field::MaxHeight, input), Expected::Length),
        Property::Width => (length_field(Field::Width, input), Expected::Length),
        Property::MinWidth => (length_field(Field::MinWidth, input), Expected::Length),
        Property::MaxWidth => (length_field(Field::MaxWidth, input), Expected::Length),
        Property::Padding => (
            edges(
                input,
                [
                    Field::PaddingTop,
                    Field::PaddingRight,
                    Field::PaddingBottom,
                    Field::PaddingLeft,
                ],
            ),
            Expected::Lengths,
        ),
        Property::PaddingTop => (length_field(Field::PaddingTop, input), Expected::Length),
        Property::PaddingRight => (length_field(Field::PaddingRight, input), Expected::Length),
        Property::PaddingBottom => (length_field(Field::PaddingBottom, input), Expected::Length),
        Property::PaddingLeft => (length_field(Field::PaddingLeft, input), Expected::Length),
        Property::Gap => (length_field(Field::Gap, input), Expected::Length),
        Property::FontFamily => (
            one(Field::FontFamily, families(input).map(Value::Families)),
            Expected::Family,
        ),
        Property::FontSize => (length_field(Field::FontSize, input), Expected::Length),
        Property::FontWeight => (
            one(Field::FontWeight, weight(input).map(Value::Weight)),
            Expected::Weight,
        ),
        Property::FontStyle => (
            one(Field::FontStyle, italic(input).map(Value::Italic)),
            Expected::FontStyle,
        ),
        Property::LineHeight => (
            one(Field::LineHeight, line_height(input).map(Value::LineHeight)),
            Expected::LineHeight,
        ),
        Property::TextTransform => (
            one(Field::TextTransform, transform(input).map(Value::Transform)),
            Expected::Transform,
        ),
        Property::Display => (
            one(Field::Display, display(input).map(Value::Shown)),
            Expected::Display,
        ),
        Property::Floating => (
            one(Field::Floating, switch(input).map(Value::Floating)),
            Expected::Switch,
        ),
        Property::Side => (
            one(Field::Side, side(input).map(Value::Side)),
            Expected::Side,
        ),
    };
    match fields {
        Ok(fields) if input.is_exhausted() => Ok(fields),
        _ => Err(expected),
    }
}

fn one(field: Field, value: Result<Value, ()>) -> Result<Fields, ()> {
    value.map(|value| vec![(field, value)])
}

fn length_field(field: Field, input: &mut Parser) -> Result<Fields, ()> {
    one(field, size(input).map(Value::Length))
}

/// A length in px (`pt` is the same point), or a bare 0.
fn length(input: &mut Parser) -> Result<f32, ()> {
    match input.next().map_err(|_| ())?.clone() {
        Token::Dimension { value, unit, .. }
            if unit.eq_ignore_ascii_case("px") || unit.eq_ignore_ascii_case("pt") =>
        {
            Ok(value)
        }
        Token::Number { value: 0., .. } => Ok(0.),
        _ => Err(()),
    }
}

/// A length that cannot be below nothing.
fn size(input: &mut Parser) -> Result<f32, ()> {
    length(input).and_then(|value| if value >= 0. { Ok(value) } else { Err(()) })
}

/// One to four sizes, in CSS's order: top, right, bottom, left.
fn edges(input: &mut Parser, fields: [Field; 4]) -> Result<Fields, ()> {
    let mut sizes = vec![size(input)?];
    while sizes.len() < 4 {
        match input.try_parse(size) {
            Ok(value) => sizes.push(value),
            Err(()) => break,
        }
    }
    let [top, right, bottom, left] = match sizes[..] {
        [all] => [all; 4],
        [vertical, horizontal] => [vertical, horizontal, vertical, horizontal],
        [top, horizontal, bottom] => [top, horizontal, bottom, horizontal],
        [top, right, bottom, left] => [top, right, bottom, left],
        _ => return Err(()),
    };
    Ok(fields
        .into_iter()
        .zip([top, right, bottom, left])
        .map(|(field, value)| (field, Value::Length(value)))
        .collect())
}

/// A colour: written as CSS writes it, or `var(--accent)` for a colour of
/// the palette.
pub fn color(input: &mut Parser) -> Result<Color, ()> {
    if let Ok(palette) = input.try_parse(palette_color) {
        return Ok(Color::Palette(palette));
    }
    let parsed = cssparser_color::Color::parse(input).map_err(|_| ())?;
    let rgba = match parsed {
        cssparser_color::Color::Rgba(rgba) => Rgba {
            red: f32::from(rgba.red) / 255.,
            green: f32::from(rgba.green) / 255.,
            blue: f32::from(rgba.blue) / 255.,
            alpha: rgba.alpha,
        },
        cssparser_color::Color::Hsl(hsl) => {
            let (red, green, blue) = cssparser_color::hsl_to_rgb(
                hsl.hue.unwrap_or(0.) / 360.,
                hsl.saturation.unwrap_or(0.),
                hsl.lightness.unwrap_or(0.),
            );
            Rgba {
                red,
                green,
                blue,
                alpha: hsl.alpha.unwrap_or(1.),
            }
        }
        cssparser_color::Color::Hwb(hwb) => {
            let (red, green, blue) = cssparser_color::hwb_to_rgb(
                hwb.hue.unwrap_or(0.) / 360.,
                hwb.whiteness.unwrap_or(0.),
                hwb.blackness.unwrap_or(0.),
            );
            Rgba {
                red,
                green,
                blue,
                alpha: hwb.alpha.unwrap_or(1.),
            }
        }
        // `currentcolor`, and the colour spaces beyond sRGB.
        _ => return Err(()),
    };
    Ok(Color::Rgba(rgba))
}

/// `var(--accent)`: a colour of the palette.
fn palette_color(input: &mut Parser) -> Result<PaletteColor, cssparser::ParseError<()>> {
    input.expect_function_matching("var")?;
    input.parse_nested_block(|input| {
        let name = input.expect_ident()?.clone();
        let palette =
            PaletteColor::from_name(&name).ok_or_else(|| cssparser::ParseError::custom(()))?;
        input.expect_exhausted()?;
        Ok(palette)
    })
}

/// A background: a colour, or `none`, which takes it away.
fn background(input: &mut Parser) -> Result<Color, ()> {
    if input
        .try_parse(|input| input.expect_ident_matching("none"))
        .is_ok()
    {
        return Ok(Color::Rgba(Rgba {
            red: 0.,
            green: 0.,
            blue: 0.,
            alpha: 0.,
        }));
    }
    color(input)
}

/// A border: `none`, or a width, a style and a colour in any order. The
/// width alone keeps the colour; `solid` alone is one point.
fn border(input: &mut Parser, sides: &[Field]) -> Result<Fields, ()> {
    let mut width = None;
    let mut style = None;
    let mut paint = None;
    for _ in 0..3 {
        if input.is_exhausted() {
            break;
        }
        if width.is_none()
            && let Ok(value) = input.try_parse(size)
        {
            width = Some(value);
            continue;
        }
        if style.is_none()
            && let Ok(solid) = input.try_parse(|input| {
                let ident = input.expect_ident().map_err(|_| ())?.clone();
                match ident.to_ascii_lowercase().as_str() {
                    "solid" => Ok(true),
                    "none" | "hidden" => Ok(false),
                    _ => Err(()),
                }
            })
        {
            style = Some(solid);
            continue;
        }
        if paint.is_none()
            && let Ok(value) = input.try_parse(color)
        {
            paint = Some(value);
            continue;
        }
        return Err(());
    }
    if width.is_none() && style.is_none() && paint.is_none() {
        return Err(());
    }
    let width = match style {
        Some(false) => 0.,
        _ => width.unwrap_or(1.),
    };
    let mut fields: Fields = sides
        .iter()
        .map(|side| (*side, Value::Length(width)))
        .collect();
    if let Some(paint) = paint {
        fields.push((Field::BorderColor, Value::Color(paint)));
    }
    Ok(fields)
}

/// `none`, or shadows separated by commas: x, y, then blur and spread if
/// given, and a colour before or after.
fn shadows(input: &mut Parser) -> Result<Arc<[Shadow]>, ()> {
    if input
        .try_parse(|input| input.expect_ident_matching("none"))
        .is_ok()
    {
        return Ok(Arc::from([]));
    }
    let list = input
        .parse_comma_separated(|input| {
            shadow(input).map_err(|()| cssparser::ParseError::<()>::custom(()))
        })
        .map_err(|_| ())?;
    Ok(Arc::from(list))
}

fn shadow(input: &mut Parser) -> Result<Shadow, ()> {
    let mut paint = input.try_parse(color).ok();
    let x = length(input)?;
    let y = length(input)?;
    let blur = input.try_parse(size).unwrap_or(0.);
    let spread = input.try_parse(length).unwrap_or(0.);
    if paint.is_none() {
        paint = input.try_parse(color).ok();
    }
    Ok(Shadow {
        x,
        y,
        blur,
        spread,
        // CSS's default is the text's colour; a shadow is darkness here.
        color: paint.unwrap_or(Color::Rgba(Rgba {
            red: 0.,
            green: 0.,
            blue: 0.,
            alpha: 0.35,
        })),
    })
}

fn opacity(input: &mut Parser) -> Result<f32, ()> {
    let value = match input.next().map_err(|_| ())? {
        Token::Number { value, .. } => *value,
        Token::Percentage { unit_value, .. } => *unit_value,
        _ => return Err(()),
    };
    if (0. ..=1.).contains(&value) {
        Ok(value)
    } else {
        Err(())
    }
}

/// Font names separated by commas: quoted, or words, as `SF Mono`.
fn families(input: &mut Parser) -> Result<Arc<[Arc<str>]>, ()> {
    let list = input
        .parse_comma_separated(|input| {
            if let Ok(quoted) = input.try_parse(|input| input.expect_string_cloned()) {
                return Ok(Arc::<str>::from(quoted.as_ref()));
            }
            let mut words = vec![input.expect_ident_cloned()?.to_string()];
            while let Ok(word) = input.try_parse(|input| input.expect_ident_cloned()) {
                words.push(word.to_string());
            }
            Ok::<_, cssparser::ParseError<()>>(Arc::<str>::from(words.join(" ")))
        })
        .map_err(|_| ())?;
    Ok(Arc::from(list))
}

fn weight(input: &mut Parser) -> Result<u16, ()> {
    match input.next().map_err(|_| ())?.clone() {
        Token::Number {
            int_value: Some(value),
            ..
        } if (1..=1000).contains(&value) => Ok(value as u16),
        Token::Ident(name) => match name.to_ascii_lowercase().as_str() {
            "normal" => Ok(400),
            "bold" => Ok(700),
            _ => Err(()),
        },
        _ => Err(()),
    }
}

fn italic(input: &mut Parser) -> Result<bool, ()> {
    let name = input.expect_ident().map_err(|_| ())?;
    match name.to_ascii_lowercase().as_str() {
        "normal" => Ok(false),
        "italic" | "oblique" => Ok(true),
        _ => Err(()),
    }
}

fn line_height(input: &mut Parser) -> Result<LineHeight, ()> {
    if input
        .try_parse(|input| input.expect_ident_matching("normal"))
        .is_ok()
    {
        return Ok(LineHeight::Times(1.3));
    }
    if let Ok(points) = input.try_parse(size) {
        return Ok(LineHeight::Points(points));
    }
    match input.next().map_err(|_| ())? {
        Token::Number { value, .. } if *value > 0. => Ok(LineHeight::Times(*value)),
        _ => Err(()),
    }
}

fn transform(input: &mut Parser) -> Result<Transform, ()> {
    let name = input.expect_ident().map_err(|_| ())?;
    match name.to_ascii_lowercase().as_str() {
        "none" => Ok(Transform::None),
        "uppercase" => Ok(Transform::Uppercase),
        "lowercase" => Ok(Transform::Lowercase),
        _ => Err(()),
    }
}

/// `none` hides; the values that show something keep the piece.
fn display(input: &mut Parser) -> Result<bool, ()> {
    let name = input.expect_ident().map_err(|_| ())?;
    match name.to_ascii_lowercase().as_str() {
        "none" => Ok(false),
        "block" | "flex" | "initial" | "unset" | "revert" => Ok(true),
        _ => Err(()),
    }
}

fn switch(input: &mut Parser) -> Result<bool, ()> {
    let name = input.expect_ident().map_err(|_| ())?;
    match name.to_ascii_lowercase().as_str() {
        "on" | "yes" | "true" => Ok(true),
        "off" | "no" | "false" | "none" => Ok(false),
        _ => Err(()),
    }
}

fn side(input: &mut Parser) -> Result<Side, ()> {
    let name = input.expect_ident().map_err(|_| ())?;
    match name.to_ascii_lowercase().as_str() {
        "left" => Ok(Side::Left),
        "right" => Ok(Side::Right),
        _ => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(property: Property, text: &str) -> Result<Fields, Expected> {
        parse(property, &mut Parser::new(text))
    }

    fn rgba(red: u8, green: u8, blue: u8, alpha: f32) -> Value {
        Value::Color(Color::Rgba(Rgba {
            red: f32::from(red) / 255.,
            green: f32::from(green) / 255.,
            blue: f32::from(blue) / 255.,
            alpha,
        }))
    }

    #[test]
    fn colours_come_in_every_way_css_writes_them() {
        let expected = vec![(Field::Color, rgba(0x5b, 0x8c, 0xff, 1.))];
        for text in ["#5b8cff", "#5B8CFF", "rgb(91, 140, 255)", "rgb(91 140 255)"] {
            assert_eq!(read(Property::Color, text), Ok(expected.clone()), "{text}");
        }
        assert_eq!(
            read(Property::Color, "rgba(0, 0, 0, 0.5)"),
            Ok(vec![(Field::Color, rgba(0, 0, 0, 0.5))])
        );
        assert_eq!(
            read(Property::Color, "white"),
            Ok(vec![(Field::Color, rgba(255, 255, 255, 1.))])
        );
        let Ok(fields) = read(Property::Color, "hsl(120 100% 50%)") else {
            panic!()
        };
        assert_eq!(
            fields,
            vec![(
                Field::Color,
                Value::Color(Color::Rgba(Rgba {
                    red: 0.,
                    green: 1.,
                    blue: 0.,
                    alpha: 1.
                }))
            )]
        );
        assert_eq!(
            read(Property::Color, "var(--accent)"),
            Ok(vec![(
                Field::Color,
                Value::Color(Color::Palette(PaletteColor::Accent))
            )])
        );
        assert_eq!(
            read(Property::Color, "var(--nothing)"),
            Err(Expected::Color)
        );
        assert_eq!(read(Property::Color, "blu"), Err(Expected::Color));
        assert_eq!(read(Property::Color, "#5b8cff #fff"), Err(Expected::Color));
        assert_eq!(read(Property::Color, "currentcolor"), Err(Expected::Color));
        assert_eq!(
            read(Property::Background, "none"),
            Ok(vec![(Field::Background, rgba(0, 0, 0, 0.))])
        );
    }

    #[test]
    fn lengths_are_points() {
        assert_eq!(
            read(Property::Height, "28px"),
            Ok(vec![(Field::Height, Value::Length(28.))])
        );
        assert_eq!(
            read(Property::Height, "28pt"),
            Ok(vec![(Field::Height, Value::Length(28.))])
        );
        assert_eq!(
            read(Property::BorderRadius, "0"),
            Ok(vec![(Field::BorderRadius, Value::Length(0.))])
        );
        assert_eq!(read(Property::Height, "28"), Err(Expected::Length));
        assert_eq!(read(Property::Height, "2em"), Err(Expected::Length));
        assert_eq!(read(Property::Height, "-4px"), Err(Expected::Length));
        let padding = |text| {
            read(Property::Padding, text).map(|fields| {
                fields
                    .into_iter()
                    .map(|(_, value)| match value {
                        Value::Length(value) => value,
                        _ => panic!(),
                    })
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(padding("4px"), Ok(vec![4., 4., 4., 4.]));
        assert_eq!(padding("4px 8px"), Ok(vec![4., 8., 4., 8.]));
        assert_eq!(padding("1px 2px 3px"), Ok(vec![1., 2., 3., 2.]));
        assert_eq!(padding("1px 2px 3px 4px"), Ok(vec![1., 2., 3., 4.]));
        assert_eq!(padding("1px 2px 3px 4px 5px"), Err(Expected::Lengths));
    }

    #[test]
    fn a_border_is_a_width_a_style_and_a_colour() {
        assert_eq!(
            read(Property::BorderBottom, "2px solid #5b8cff"),
            Ok(vec![
                (Field::BorderBottom, Value::Length(2.)),
                (Field::BorderColor, rgba(0x5b, 0x8c, 0xff, 1.)),
            ])
        );
        // In any order, and `solid` alone is a point.
        assert_eq!(
            read(Property::BorderBottom, "var(--accent) solid"),
            Ok(vec![
                (Field::BorderBottom, Value::Length(1.)),
                (
                    Field::BorderColor,
                    Value::Color(Color::Palette(PaletteColor::Accent))
                ),
            ])
        );
        let Ok(none) = read(Property::Border, "none") else {
            panic!()
        };
        assert_eq!(none.len(), 4);
        assert!(none.iter().all(|(_, value)| *value == Value::Length(0.)));
        assert_eq!(
            read(Property::Border, "2px dotted red"),
            Err(Expected::Border)
        );
        assert_eq!(read(Property::Border, ""), Err(Expected::Border));
    }

    #[test]
    fn shadows_and_the_rest() {
        assert_eq!(
            read(Property::BoxShadow, "none"),
            Ok(vec![(Field::Shadow, Value::Shadows(Arc::from([])))])
        );
        let Ok(fields) = read(
            Property::BoxShadow,
            "0 8px 24px rgba(0, 0, 0, 0.4), 0 0 0 1px #fff",
        ) else {
            panic!()
        };
        let [(Field::Shadow, Value::Shadows(list))] = &fields[..] else {
            panic!()
        };
        assert_eq!(list.len(), 2);
        assert_eq!(
            (list[0].x, list[0].y, list[0].blur, list[0].spread),
            (0., 8., 24., 0.)
        );
        assert_eq!(list[1].spread, 1.);
        assert_eq!(
            read(Property::BoxShadow, "inset 0 1px red"),
            Err(Expected::Shadow)
        );
        assert_eq!(
            read(Property::Opacity, "50%"),
            Ok(vec![(Field::Opacity, Value::Opacity(0.5))])
        );
        assert_eq!(read(Property::Opacity, "2"), Err(Expected::Opacity));
        assert_eq!(
            read(
                Property::FontFamily,
                "\"JetBrains Mono\", SF Mono, monospace"
            ),
            Ok(vec![(
                Field::FontFamily,
                Value::Families(Arc::from([
                    Arc::from("JetBrains Mono"),
                    Arc::from("SF Mono"),
                    Arc::from("monospace"),
                ]))
            )])
        );
        assert_eq!(
            read(Property::FontWeight, "bold"),
            Ok(vec![(Field::FontWeight, Value::Weight(700))])
        );
        assert_eq!(
            read(Property::FontWeight, "600"),
            Ok(vec![(Field::FontWeight, Value::Weight(600))])
        );
        assert_eq!(
            read(Property::LineHeight, "1.5"),
            Ok(vec![(
                Field::LineHeight,
                Value::LineHeight(LineHeight::Times(1.5))
            )])
        );
        assert_eq!(
            read(Property::LineHeight, "20px"),
            Ok(vec![(
                Field::LineHeight,
                Value::LineHeight(LineHeight::Points(20.))
            )])
        );
        assert_eq!(
            read(Property::Display, "none"),
            Ok(vec![(Field::Display, Value::Shown(false))])
        );
        assert_eq!(
            read(Property::Floating, "off"),
            Ok(vec![(Field::Floating, Value::Floating(false))])
        );
        assert_eq!(
            read(Property::Side, "right"),
            Ok(vec![(Field::Side, Value::Side(Side::Right))])
        );
        assert_eq!(read(Property::Side, "top"), Err(Expected::Side));
    }
}
