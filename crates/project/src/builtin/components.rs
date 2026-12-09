//! Built-in component presets (timers, labels, panels, decorations).

use wordpop_core::component::ComponentCategory;
use wordpop_core::{Color, ComponentDef, Element, Fill, FontSpec, ShapeKind, Stroke, TimerPreset, Transform};

use super::kit::*;

const NAVY: Color = Color::hex(0x1B2A4A);
const TEAL: Color = Color::hex(0x149C94);
const YELLOW: Color = Color::hex(0xF4C430);
const TRACK: Color = Color::hex(0xE9E4D8);

fn def(id: &str, name: &str, category: ComponentCategory, elements: Vec<Element>) -> ComponentDef {
    ComponentDef { id: format!("builtin.{id}"), name: name.to_owned(), category, builtin: true, elements }
}

fn timer_component(id: &str, preset: TimerPreset, t: Transform) -> ComponentDef {
    let mut st = timer_style(TEAL, TRACK, NAVY, &FontSpec::new("Poppins", 700));
    match preset {
        TimerPreset::MinimalCircle => st.thickness = 6.0,
        TimerPreset::BigNumber => {
            st.background = Some(Fill::solid(YELLOW));
            st.font_scale = 0.6;
        }
        TimerPreset::ProgressBar => st.font_scale = 0.62,
        TimerPreset::Digital => {
            st.background = Some(Fill::solid(NAVY));
            st.text_color = Color::WHITE;
            st.font_scale = 0.62;
        }
        TimerPreset::Segmented => st.segments = 10,
        TimerPreset::ProgressRing => st.background = Some(Fill::solid(Color::WHITE)),
        TimerPreset::Radial => st.text_color = Color::WHITE,
    }
    def(id, preset.label(), ComponentCategory::Timer, vec![timer(preset.label(), t, preset, 3_000, st).with_animation(pop(0, 400))])
}

/// All built-in components, positioned for a 1080×1920 canvas.
#[must_use]
pub fn all() -> Vec<ComponentDef> {
    let heading = FontSpec::new("Poppins", 800);
    let body = FontSpec::new("Inter", 500);
    let ring = rect(400.0, 1500.0, 280.0, 280.0);
    let mut badge_style = style(&FontSpec::new("Poppins", 700), 30.0, NAVY);
    badge_style.letter_spacing = 4.0;

    vec![
        timer_component("timer.minimal-circle", TimerPreset::MinimalCircle, ring),
        timer_component("timer.progress-ring", TimerPreset::ProgressRing, ring),
        timer_component("timer.big-number", TimerPreset::BigNumber, ring),
        timer_component("timer.progress-bar", TimerPreset::ProgressBar, rect(140.0, 1640.0, 800.0, 56.0)),
        timer_component("timer.radial", TimerPreset::Radial, ring),
        timer_component("timer.digital", TimerPreset::Digital, rect(340.0, 1560.0, 400.0, 150.0)),
        timer_component("timer.segmented", TimerPreset::Segmented, ring),
        def("label.question", "Question Label", ComponentCategory::Label, vec![
            text("Question", "What is this called?", style(&heading, 84.0, NAVY), rect(90.0, 260.0, 900.0, 230.0)).with_animation(slide_up(0, 500, 40.0)).with_animation(fade_in(0, 400)),
        ]),
        def("label.word", "Answer Word", ComponentCategory::Label, vec![
            upper(text("Word", "{{word}}", style(&heading, 120.0, NAVY), rect(60.0, 1000.0, 960.0, 170.0))).with_animation(pop(0, 550)),
        ]),
        def("label.pronunciation", "Pronunciation", ComponentCategory::Label, vec![
            text("Pronunciation", "{{pronunciation}}", style(&body, 60.0, TEAL), rect(90.0, 1215.0, 900.0, 100.0)).with_animation(fade_in(0, 400)),
        ]),
        def("label.badge", "Pill Badge", ComponentCategory::Label, vec![
            panel_text("Badge", "QUIZ TIME", badge_style, rect(380.0, 150.0, 320.0, 76.0), Fill::solid(YELLOW), 38.0, 12.0).with_animation(pop(0, 450)),
        ]),
        def("panel.answer", "Answer Panel", ComponentCategory::Panel, vec![
            card("Answer panel", rect(90.0, 980.0, 900.0, 380.0), Color::WHITE, 48.0, Some(soft_shadow(NAVY))).with_animation(fade_in(0, 300)),
            upper(text("Word", "{{word}}", style(&heading, 110.0, NAVY), rect(120.0, 1010.0, 840.0, 170.0))).with_animation(pop(100, 500)),
            text("Pronunciation", "{{pronunciation}}", style(&body, 56.0, TEAL), rect(120.0, 1190.0, 840.0, 120.0)).with_animation(fade_in(300, 400)),
        ]),
        def("panel.definition", "Definition Panel", ComponentCategory::Panel, vec![
            panel_text("Definition", "{{definition}}", style(&body, 46.0, NAVY), rect(110.0, 1370.0, 860.0, 260.0), Fill::solid(Color::WHITE), 36.0, 40.0).with_animation(slide_up(0, 450, 40.0)).with_animation(fade_in(0, 400)),
        ]),
        def("panel.card", "Rounded Card", ComponentCategory::Panel, vec![
            card("Card", rect(110.0, 540.0, 860.0, 860.0), Color::WHITE, 56.0, Some(soft_shadow(NAVY))),
        ]),
        def("panel.text-background", "Text Background", ComponentCategory::Panel, vec![
            panel_text("Caption", "Your text", style(&FontSpec::new("Poppins", 700), 52.0, Color::WHITE), rect(190.0, 860.0, 700.0, 140.0), Fill::solid(NAVY), 28.0, 24.0),
        ]),
        def("decoration.circle", "Decorative Circle", ComponentCategory::Decoration, vec![opacity(circle("Circle", 760.0, -160.0, 460.0, YELLOW), 0.9)]),
        def("decoration.ring", "Outline Ring", ComponentCategory::Decoration, vec![
            shape("Ring", ShapeKind::Ellipse, rect(80.0, 1500.0, 260.0, 260.0), None, Some(Stroke { color: TEAL, width: 10.0 }), 0.0),
        ]),
        def("decoration.divider", "Divider", ComponentCategory::Decoration, vec![
            shape("Divider", ShapeKind::Rectangle, rect(390.0, 1178.0, 300.0, 14.0), Some(Fill::solid(YELLOW)), None, 7.0).with_animation(reveal(0, 350, wordpop_core::Direction::Right)),
        ]),
        def("decoration.shadow-card", "Shadow Card", ComponentCategory::Decoration, vec![
            card("Shadow card", rect(240.0, 760.0, 600.0, 400.0), Color::WHITE, 32.0, Some(soft_shadow(Color::BLACK))),
        ]),
        def("progress.dots", "Progress Dots", ComponentCategory::Progress, (0..5).map(|i| {
            let color = if i == 0 { TEAL } else { TRACK };
            circle("Dot", 400.0 + i as f32 * 60.0, 1840.0, 32.0, color)
        }).collect()),
    ]
}
