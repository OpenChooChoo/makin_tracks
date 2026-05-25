use yakui::{
    use_state,
    widgets::{Button, ColoredBox, List, Pad, Scrollable, Slider, Text, TextBox},
    Color, CrossAxisAlignment, MainAxisAlignment, MainAxisSize,
};

pub const SIDEBAR_WIDTH: f32 = 256.0;
const SIDEBAR_PADDING: f32 = 8.0;
static mut EDITOR_DIRTY: bool = false;

pub fn get_dirty() -> bool {
    unsafe { EDITOR_DIRTY }
}

pub fn set_dirty() {
    unsafe {
        EDITOR_DIRTY = true;
    }
}

pub fn set_clean() {
    unsafe {
        EDITOR_DIRTY = false;
    }
}

use crate::editor_state::EditorState;

pub fn do_gui(editor_state: &mut EditorState) {
    let viewport_size = editor_state.viewport_extent;
    let column = List::column();
    column.show(|| {
        let row = List::row();
        row.show(|| {
            left_sidebar(editor_state);
            yakui::widgets::Image::new(editor_state.viewport_texture, viewport_size).show();
        });
    });
}

fn left_sidebar(editor_state: &mut EditorState) {
    let size = yakui::Vec2::new(SIDEBAR_WIDTH, editor_state.viewport_extent.y);
    ColoredBox::container(Color::GRAY).show_children(|| {
        yakui::constrained(yakui::Constraints::tight(size), || {
            Scrollable::vertical().show(|| {
                List::column()
                    .item_spacing(8.0)
                    .main_axis_alignment(MainAxisAlignment::Start)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .show(|| {
                        scene_settings(editor_state);
                        track_spec(editor_state);
                        track_routes(editor_state);
                    });
            });
        });
    });
}

fn scene_settings(editor_state: &mut EditorState) {
    sidebar_header("Scene Settings");
    Pad::all(SIDEBAR_PADDING).show(|| {
        List::column().item_spacing(SIDEBAR_PADDING).show(|| {
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(4.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.sun_azimuth_degrees,
                        "Sun Azimuth",
                        -180.0,
                        180.0,
                    ));
                    f32_edit(F32EditProps::new(
                        &mut editor_state.sun_elevation_degrees,
                        "Sun Elevation",
                        0.0,
                        90.0,
                    ));
                });
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(4.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.render_settings.lighting_params.sun_intensity,
                        "Sun Intensity",
                        0.0,
                        8.0,
                    ));
                });
            debug_mode_edit(&mut editor_state.render_settings.debug_mode);
        });
    });
}

fn debug_mode_edit(debug_mode: &mut u32) {
    const VALUES: [&str; 10] = [
        "Lit",
        "Base Colour",
        "Local Normal",
        "World Normal",
        "Window Sun Mask",
        "Window Sky Fill",
        "Sunlit Floor Bounce",
        "Contact Cavity Shadow",
        "Cavity Bias",
        "Track Shadow",
    ];
    List::column().item_spacing(4.0).show(|| {
        let header = Text::new(12.0, "Debug Mode");
        header.show();

        let label = Text::new(12.0, VALUES[*debug_mode as usize]);
        label.show();

        Slider::new(*debug_mode as _, 0.0, VALUES.len() as f64 - 1.0)
            .show()
            .value
            .map(|new_value| {
                *debug_mode = new_value as u32;
                set_dirty();
            });
    });
}

fn track_spec(editor_state: &mut EditorState) {
    sidebar_header("Track Spec");
    Pad::all(SIDEBAR_PADDING).show(|| {
        List::column().item_spacing(8.0).show(|| {
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(8.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.track_gauge,
                        "Gauge (mm)",
                        600.0,
                        1800.0,
                    ));
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.rail_width,
                        "Rail Width (mm)",
                        20.0,
                        200.0,
                    ));
                });
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(8.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.rail_height,
                        "Rail Height (mm)",
                        50.0,
                        250.0,
                    ));
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.sleeper_length,
                        "Sleeper Length (mm)",
                        1200.0,
                        4000.0,
                    ));
                });
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(8.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.sleeper_width,
                        "Sleeper Width (mm)",
                        100.0,
                        500.0,
                    ));
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.sleeper_height,
                        "Sleeper Height (mm)",
                        50.0,
                        400.0,
                    ));
                });
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(8.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.sleeper_spacing,
                        "Sleeper Spacing (mm)",
                        300.0,
                        1200.0,
                    ));
                });
        });
    });
}

fn track_routes(editor_state: &mut EditorState) {
    sidebar_header("Track Routes");
    Pad::all(SIDEBAR_PADDING).show(|| {
        List::column().item_spacing(8.0).show(|| {
            for track in &mut editor_state.tracks {
                Text::new(14.0, track.name.clone()).show();
                Text::new(
                    11.0,
                    format!("{} control points", track.control_points.len()),
                )
                .show();

                List::row()
                    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                    .main_axis_size(MainAxisSize::Max)
                    .item_spacing(8.0)
                    .show(|| {
                        f32_edit(F32EditProps::new(
                            &mut track.lateral_offset_meters,
                            "Offset (m)",
                            -10.0,
                            10.0,
                        ));
                        u32_edit(&mut track.segments_per_curve, "Segments", 1, 128);
                    });

                for (index, point) in track.control_points.iter_mut().enumerate() {
                    Text::new(11.0, format!("Point {index}")).show();
                    List::row()
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .main_axis_size(MainAxisSize::Max)
                        .item_spacing(8.0)
                        .show(|| {
                            f32_edit(F32EditProps::new(&mut point.lng, "Lng", -180.0, 180.0));
                            f32_edit(F32EditProps::new(&mut point.lat, "Lat", -90.0, 90.0));
                        });
                }

                List::row().item_spacing(8.0).show(|| {
                    button("Add Point", || {
                        let point = track.control_points.last().copied().unwrap_or_default();
                        track.control_points.push(point);
                        set_dirty();
                    });

                    button("Remove Last", || {
                        if track.control_points.len() > 2 {
                            track.control_points.pop();
                            set_dirty();
                        }
                    });
                });
            }
        });
    });
}

fn u32_edit(value: &mut u32, label: impl Into<String>, min: u32, max: u32) {
    List::column().item_spacing(4.0).show(|| {
        let label = Text::new(12.0, label.into());
        label.show();

        let display = Text::new(12.0, value.to_string());
        display.show();

        Slider::new(*value as _, min as _, max as _)
            .show()
            .value
            .map(|new_value| {
                *value = (new_value as u32).clamp(min, max);
                set_dirty();
            });
    });
}

fn button(arg: impl Into<String>, mut on_click: impl FnMut()) {
    let button = Button::styled(arg.into());
    if button.show().clicked {
        on_click();
    }
}

fn sidebar_header(text: impl Into<String>) {
    Pad::all(SIDEBAR_PADDING).show(|| {
        let text = Text::new(20.0, text.into());
        text.show();
    });
    ColoredBox::sized(Color::WHITE, [SIDEBAR_WIDTH, 4.0].into()).show();
}

#[derive(Debug)]
pub struct F32EditProps<'a> {
    value: &'a mut f32,
    label: String,
    min: f32,
    max: f32,
}

impl<'a> F32EditProps<'a> {
    pub fn new(value: &'a mut f32, label: impl Into<String>, min: f32, max: f32) -> Self {
        Self {
            value,
            label: label.into(),
            min,
            max,
        }
    }
}

fn f32_edit(
    F32EditProps {
        value,
        label,
        min,
        max,
    }: F32EditProps,
) {
    List::column().item_spacing(4.0).show(|| {
        let label = Text::new(12.0, label);
        label.show();

        let formatted = format!("{:.2}", *value);
        let text = use_state(|| formatted);

        // HACK
        if get_dirty() {
            text.set(format!("{:.2}", *value));
        }

        let mut my_box = TextBox::new(text.borrow().as_str());
        my_box.style.font_size = 10.0;
        my_box.padding = Pad::balanced(32.0, 8.0);
        my_box.placeholder = "0.0".into();

        let response = my_box.show().into_inner();

        if let Some(new_text) = response.text {
            text.set(new_text);
        }

        if response.activated || response.lost_focus {
            *value = text.borrow().parse::<f32>().unwrap_or(*value);
            set_dirty();
        }

        Slider::new(*value as _, min as _, max as _)
            .show()
            .value
            .map(|new_value| {
                *value = new_value as f32;
                text.set(format!("{:.2}", *value));
                set_dirty();
            });
    });
}
