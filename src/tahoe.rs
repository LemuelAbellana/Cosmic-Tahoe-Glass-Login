// SPDX-License-Identifier: GPL-3.0-only

//! macOS-inspired styling and layout shared by the lock screen and the login screen.

use cosmic::iced::{self, Alignment, Background, Border, Color, Length};
use cosmic::widget;
use cosmic::{Element, theme};
use std::borrow::Cow;

pub const FG: Color = Color::WHITE;
pub const FG_DIM: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 0.72,
};
pub const PILL_W: f32 = 260.0;
pub const PILL_H: f32 = 36.0;

fn white(a: f32) -> Color {
    Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a,
    }
}

/// Text that stays centered when it wraps.
pub fn centered<'a>(text: impl Into<Cow<'a, str>> + 'a) -> widget::Text<'a, cosmic::Theme> {
    widget::text(text)
        .width(Length::Fill)
        .align_x(Alignment::Center)
}

/// Makes text and icons white in light themes too, since the wallpaper is right behind them. High
/// contrast mode puts a dark backing in between.
fn on_wallpaper<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
) -> widget::Container<'a, M, cosmic::Theme> {
    widget::container(content).class(theme::Container::custom(|theme| widget::container::Style {
        icon_color: Some(FG),
        text_color: Some(FG),
        background: theme
            .cosmic()
            .is_high_contrast
            .then_some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.9))),
        ..Default::default()
    }))
}

fn glass_button_style(bg: f32, focused: bool) -> widget::button::Style {
    widget::button::Style {
        background: Some(Background::Color(white(bg))),
        border_radius: 999.0.into(),
        border_width: 1.0,
        border_color: white(0.22),
        outline_width: if focused { 2.0 } else { 0.0 },
        outline_color: FG,
        icon_color: Some(FG),
        text_color: Some(FG),
        ..widget::button::Style::new()
    }
}

/// Translucent style of the round power buttons.
pub fn glass_button() -> theme::Button {
    theme::Button::Custom {
        active: Box::new(|focused, _| glass_button_style(0.16, focused)),
        disabled: Box::new(|_| glass_button_style(0.08, false)),
        hovered: Box::new(|focused, _| glass_button_style(0.28, focused)),
        pressed: Box::new(|focused, _| glass_button_style(0.36, focused)),
    }
}

/// Style of the top bar buttons, which only get a background on hover.
pub fn flat_button() -> theme::Button {
    theme::Button::Custom {
        active: Box::new(|focused, _| glass_button_style(0.0, focused)),
        disabled: Box::new(|_| glass_button_style(0.0, false)),
        hovered: Box::new(|focused, _| glass_button_style(0.16, focused)),
        pressed: Box::new(|focused, _| glass_button_style(0.24, focused)),
    }
}

fn pill_appearance(bg: f32, border: f32) -> widget::text_input::Appearance {
    widget::text_input::Appearance {
        background: Background::Color(white(bg)),
        border_radius: (PILL_H / 2.0).into(),
        border_offset: None,
        border_width: 1.0,
        border_color: white(border),
        label_color: FG,
        placeholder_color: FG_DIM,
        selected_text_color: Color::BLACK,
        selected_fill: white(0.85),
        icon_color: Some(FG),
        text_color: Some(FG),
    }
}

/// Style of the username and password fields. The blur behind them comes from
/// `Common::blur_behind`.
pub fn pill_input() -> theme::TextInput {
    theme::TextInput::Custom {
        active: Box::new(|_| pill_appearance(0.18, 0.28)),
        error: Box::new(|_| widget::text_input::Appearance {
            border_color: Color::from_rgb(1.0, 0.45, 0.45),
            ..pill_appearance(0.18, 0.28)
        }),
        hovered: Box::new(|_| pill_appearance(0.22, 0.34)),
        focused: Box::new(|_| pill_appearance(0.24, 0.50)),
        disabled: Box::new(|_| pill_appearance(0.10, 0.18)),
    }
}

/// Circular avatar with a thin light ring.
pub fn avatar<'a, M: 'static>(
    icon: Option<&'a widget::image::Handle>,
    size: f32,
) -> Element<'a, M> {
    let inner: Element<'a, M> = match icon {
        Some(h) => widget::image(h)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .content_fit(iced::ContentFit::Cover)
            .border_radius(size / 2.0)
            .into(),
        None => widget::icon::from_name("avatar-default-symbolic")
            .size((size * 0.6) as u16)
            .into(),
    };
    widget::container(inner)
        .width(Length::Fixed(size + 6.0))
        .height(Length::Fixed(size + 6.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .class(theme::Container::custom(move |_| {
            widget::container::Style {
                icon_color: Some(FG),
                background: Some(Background::Color(white(0.30))),
                border: Border {
                    radius: ((size + 6.0) / 2.0).into(),
                    width: 1.0,
                    color: white(0.45),
                },
                ..Default::default()
            }
        }))
        .into()
}

/// Lays out a whole screen: top bar, date and clock, then `bottom` near the lower edge.
///
/// Everything except the clock digits and the gaps needs about 450 px. Those two take 300 px at
/// full size and shrink on short outputs, so that the rest keeps its size and is not cut off.
pub fn page<'a, M: 'a>(
    height: f32,
    top_bar: impl Into<Element<'a, M>>,
    date: String,
    time: String,
    bottom: impl Into<Element<'a, M>>,
) -> widget::Container<'a, M, cosmic::Theme> {
    let scale = ((height - 450.0) / 300.0).clamp(0.2, 1.0);
    let clock = widget::column::with_capacity(2)
        .push(
            widget::text(date)
                .size(26.0)
                .font(cosmic::font::semibold())
                .class(theme::Text::Color(white(0.9))),
        )
        .push(
            widget::text(time)
                .size(150.0 * scale)
                .font(cosmic::font::semibold())
                .class(theme::Text::Color(white(0.88))),
        )
        .align_x(Alignment::Center);

    widget::container(
        widget::column::with_capacity(6)
            .align_x(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(on_wallpaper(top_bar))
            .push(widget::space::vertical().height(Length::Fixed(36.0 * scale)))
            .push(on_wallpaper(clock))
            .push(widget::space::vertical().height(Length::Fill))
            .push(on_wallpaper(bottom))
            .push(widget::space::vertical().height(Length::Fixed(56.0 * scale))),
    )
    .width(Length::Fill)
    .height(Length::Fill)
}

/// Round button with a label below it.
pub fn power_button<'a, M: Clone + 'static>(
    icon: &'static str,
    label: String,
    msg: M,
) -> Element<'a, M> {
    widget::column::with_capacity(2)
        .push(
            widget::button::custom(widget::icon::from_name(icon).size(18))
                .padding(11.0)
                .class(glass_button())
                .on_press(msg),
        )
        .push(
            widget::text(label)
                .size(13.0)
                .class(theme::Text::Color(FG_DIM)),
        )
        .spacing(8.0)
        .align_x(Alignment::Center)
        .width(Length::Fixed(96.0))
        .into()
}
