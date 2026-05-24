use glam;
use yakui::{
    Alignment, Color, CrossAxisAlignment, Dim2, MainAxisAlignment, MainAxisSize, Pivot,
    cosmic_text::{Attrs, AttrsOwned, Weight},
    reflow,
    style::TextStyle,
    use_state,
    widgets::{
        Button, ColoredBox, DynamicButtonStyle, Layer, List, Pad, Scrollable, Slider, Text, TextBox,
    },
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
            right_sidebar(editor_state);
        });
    });
}

// fn header(editor_state: &mut EditorState) {
//     let size = yakui::Vec2::new(editor_state.window_extent.x, HEADER_HEIGHT);
//     ColoredBox::container(Color::GRAY).show_children(|| {
//         yakui::constrained(yakui::Constraints::tight(size), || {
//             List::row()
//                 .main_axis_alignment(MainAxisAlignment::Center)
//                 .cross_axis_alignment(CrossAxisAlignment::Center)
//                 .show(|| {
//                     let text = Text::new(40.0, "makin' tracks");
//                     text.show();
//                 });
//         });
//     });
// }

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
                        shape_selector(editor_state);
                        track_spec(editor_state);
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

fn right_sidebar(editor_state: &mut EditorState) {
    let size = yakui::Vec2::new(SIDEBAR_WIDTH, editor_state.viewport_extent.y);
    ColoredBox::container(Color::GRAY).show_children(|| {
        yakui::constrained(yakui::Constraints::tight(size), || {
            Scrollable::vertical().show(|| {
                List::column()
                    .item_spacing(8.0)
                    .main_axis_alignment(MainAxisAlignment::Start)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .show(|| {
                        shape_settings(editor_state);
                    });
            });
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
                        &mut editor_state.track_common_spec.track_width,
                        "Track Width (mm)",
                        1.0,
                        100.0,
                    ));
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.track_height,
                        "Track Height (mm)",
                        1.0,
                        100.0,
                    ));
                });
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(8.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.groove_center_x,
                        "Groove Center X (mm)",
                        1.0,
                        100.0,
                    ));
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.groove_depth,
                        "Groove Depth (mm)",
                        1.0,
                        100.0,
                    ));
                });
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(8.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.track_edge_rounding,
                        "Track Edge Rounding (mm)",
                        1.0,
                        10.0,
                    ));
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.groove_edge_rounding,
                        "Groove Edge Rounding (mm)",
                        1.0,
                        10.0,
                    ));
                });
            List::row()
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .main_axis_size(MainAxisSize::Max)
                .item_spacing(8.0)
                .show(|| {
                    f32_edit(F32EditProps::new(
                        &mut editor_state.track_common_spec.groove_top_overlap,
                        "Groove Top Overlap (mm)",
                        1.0,
                        100.0,
                    ));
                });
        });
    });
}
fn shape_selector(editor_state: &mut EditorState) {
    sidebar_header("Shapes");
    Pad::all(SIDEBAR_PADDING).show(|| {
        List::column().item_spacing(SIDEBAR_PADDING).show(|| {
            shape_list(editor_state);
            // Create new track button
            button("Create New Shape", || {
                editor_state.shapes.push(SDFShape::default());
                editor_state.selected_shape = Some(editor_state.shapes.len() - 1);
                set_dirty();
            });
        });
    });
}

fn shape_list(editor_state: &mut EditorState) {
    // List of current tracks
    let mut selected_style = DynamicButtonStyle::default();
    selected_style.fill = Color::WHITE;
    selected_style.text.color = Color::BLACK;
    selected_style.text.font_size = 16.0;

    let mut unselected_style = DynamicButtonStyle::default();
    unselected_style.fill = Color::BLACK;
    unselected_style.text.color = Color::WHITE;
    unselected_style.text.font_size = 16.0;

    List::column().item_spacing(4.0).show(|| {
        for (index, shape) in editor_state.shapes.iter().enumerate() {
            List::row().show(|| {
                let style = if Some(index) == editor_state.selected_shape {
                    &selected_style
                } else {
                    &unselected_style
                };

                let button = Button::styled(shape.name.clone()).style(style.clone());
                if button.show().clicked {
                    editor_state.selected_shape = Some(index);
                    set_dirty();
                }
            });
        }
    });
}

fn button(arg: impl Into<String>, mut on_click: impl FnMut()) {
    let button = Button::styled(arg.into());
    if button.show().clicked {
        on_click();
    }
}

fn shape_settings(editor_state: &mut EditorState) {
    let Some(selected_shape_index) = editor_state.selected_shape else {
        return;
    };

    let Some(selected_shape) = editor_state.shapes.get_mut(selected_shape_index) else {
        return;
    };

    sidebar_header(format!("Shape settings"));

    Pad::all(SIDEBAR_PADDING).show(|| {
        List::column().item_spacing(SIDEBAR_PADDING).show(|| {
            let label = Text::new(12.0, "name");
            label.show();
            let mut text = Text::new(16.0, selected_shape.name.clone());
            text.style = TextStyle {
                font_size: 16.0,
                attrs: AttrsOwned::new(&Attrs::new().weight(Weight::EXTRA_BOLD)), // TODO (not working)
                ..Default::default()
            };
            text.show();

            vec3_edit(Vec3EditProps::new(
                &mut selected_shape.position,
                "Position (m)",
            ));

            shape_kind_selector(selected_shape);

            match &mut selected_shape.shape_kind {
                SDFShapeKind::StraightTrack(straight_track_spec) => {
                    List::row()
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .main_axis_size(MainAxisSize::Max)
                        .item_spacing(8.0)
                        .show(|| {
                            f32_edit(F32EditProps::new(
                                &mut straight_track_spec.track_length,
                                "Track Length (mm)",
                                50.0,
                                500.0,
                            ));
                        });
                }
                SDFShapeKind::CurvedTrack(curved_track_spec) => {
                    List::row()
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .main_axis_size(MainAxisSize::Max)
                        .item_spacing(8.0)
                        .show(|| {
                            f32_edit(F32EditProps::new(
                                &mut curved_track_spec.track_length,
                                "Track Length (mm)",
                                1.0,
                                100.,
                            ));
                            f32_edit(F32EditProps::new(
                                &mut curved_track_spec.curve_degrees,
                                "Track Curve (deg)",
                                1.0,
                                100.,
                            ));
                        });
                    List::row()
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .main_axis_size(MainAxisSize::Max)
                        .item_spacing(8.0)
                        .show(|| {
                            f32_edit(F32EditProps::new(
                                &mut curved_track_spec.collider_spacing,
                                "Collider Spacing (mm)",
                                1.0,
                                100.,
                            ));
                        });
                }
                SDFShapeKind::Floor { extent }
                | SDFShapeKind::Wall { extent }
                | SDFShapeKind::Ceiling { extent }
                | SDFShapeKind::SkirtingBoard { extent }
                | SDFShapeKind::WindowPane { extent }
                | SDFShapeKind::WindowFrame { extent }
                | SDFShapeKind::WindowSill { extent }
                | SDFShapeKind::Rug { extent }
                | SDFShapeKind::PlayBoard { extent } => {
                    vec3_edit(Vec3EditProps::new(extent, "Extent (m)"));
                }
            }
        });
    });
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

#[derive(Debug)]
pub struct Vec3EditProps<'a> {
    value: &'a mut glam::Vec3,
    label: String,
}

impl<'a> Vec3EditProps<'a> {
    pub fn new(value: &'a mut glam::Vec3, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
        }
    }
}

fn vec3_edit(Vec3EditProps { value, label }: Vec3EditProps) {
    List::column().item_spacing(4.0).show(|| {
        let label = Text::new(12.0, label);
        label.show();
        List::row().item_spacing(4.0).show(|| {
            dimension_edit(&mut value.x, Dimension::X);
            dimension_edit(&mut value.y, Dimension::Y);
            dimension_edit(&mut value.z, Dimension::Z);
        });
    });
}

enum Dimension {
    X,
    Y,
    Z,
}

impl Dimension {
    pub fn to_string(&self) -> String {
        match self {
            Dimension::X => "X",
            Dimension::Y => "Y",
            Dimension::Z => "Z",
        }
        .to_string()
    }
}

fn dimension_edit(value: &mut f32, dimension: Dimension) {
    List::column()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .item_spacing(4.0)
        .show(|| {
            let dimension_label = Text::new(12.0, dimension.to_string());
            dimension_label.show();

            let formatted = format!("{:.2}", value);
            let text = use_state(|| formatted);

            // HACK
            if get_dirty() {
                text.set(format!("{:.2}", value));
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
        });
}

fn shape_kind_selector(selected_shape: &mut SDFShape) {
    let open = use_state(|| false);
    let mut selected_style = DynamicButtonStyle::default();
    selected_style.fill = Color::WHITE;
    selected_style.text.color = Color::BLACK;

    List::column().item_spacing(1.0).show(|| {
        let label = Text::new(12.0, "Shape Kind");
        label.show();

        if Button::styled(selected_shape.kind())
            .style(selected_style)
            .show()
            .clicked
        {
            open.modify(|x| !x);
        }

        if open.get() {
            Pad::ZERO.show(|| {
                Layer::new().show(|| {
                    reflow(Alignment::BOTTOM_LEFT, Pivot::TOP_LEFT, Dim2::ZERO, || {
                        List::column().show(|| {
                            for kind in KIND_LIST {
                                if kind != selected_shape.kind() {
                                    button(kind, || {
                                        selected_shape.set_new_kind(kind);
                                        open.set(false);
                                        set_dirty();
                                    });
                                }
                            }
                        });
                    });
                });
            });
        }
    });
}

static KIND_LIST: [&'static str; 11] = [
    "StraightTrack",
    "CurvedTrack",
    "Floor",
    "Wall",
    "Ceiling",
    "SkirtingBoard",
    "WindowPane",
    "WindowFrame",
    "WindowSill",
    "Rug",
    "PlayBoard",
];
