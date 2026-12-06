use super::CanvasPinch;
use super::delete_fx::DeleteFxOverlayCamera;
use super::input::{self, GamepadState, PadButton};
use super::plugin::{CachedProject, HmiCameras};
use super::two_d::{DESIGN_SIZE, HmiNodeRoot, TwoDVisualIndex};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use camera::view_center_design;
use hmi_core::{
    CenterSnap, EditorCommand, Rect, ResizeCorner, Screen, UiNode, Widget2D, design_to_world,
    nearest_point_on_rect_boundary, point_in_rotated_rect, point_near_polyline, resize_rect,
    snap_rect_center, world_to_design,
};

const CENTER_SNAP_SCREEN_PX: f32 = 8.0;
const POINT_SNAP_SCREEN_PX: f32 = 10.0;
const PIPE_AXIS_SNAP_DEGREES: f32 = 7.0;
const PIPE_AXIS_SNAP_MIN_SCREEN_PX: f32 = 4.0;
const PIPE_HANDLE_SCREEN_PX: f32 = 9.0;
const DRAG_ACTIVATION_SCREEN_PX: f32 = 3.0;
const SNAP_FEEDBACK_COOLDOWN_SECS: f64 = 0.07;
const GAMEPAD_MOVE_SPEED: f32 = 520.0;
const GAMEPAD_PAN_SPEED: f32 = 720.0;

type TwoDCameraQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Camera,
        &'static GlobalTransform,
        &'static mut Transform,
        &'static mut Projection,
    ),
    (
        With<Camera2d>,
        Without<HmiNodeRoot>,
        Without<DeleteFxOverlayCamera>,
    ),
>;

type TwoDRootQuery<'w, 's> =
    Query<'w, 's, (Entity, &'static HmiNodeRoot, &'static mut Transform), Without<Camera2d>>;

type TwoDChildTransformQuery<'w, 's> =
    Query<'w, 's, &'static mut Transform, (Without<HmiNodeRoot>, Without<Camera2d>)>;

#[derive(Resource)]
pub struct TwoDCameraState {
    pub zoom: f32,
}

impl Default for TwoDCameraState {
    fn default() -> Self {
        Self { zoom: 1.0 }
    }
}

#[derive(Resource, Default)]
pub struct TwoDEditState {
    drag: Option<DragState>,
    drawing: Option<DrawingSession>,
    keyboard_snap: (Option<f32>, Option<f32>),
    keyboard_snap_until_s: f64,
}

#[derive(Default)]
pub struct CameraSync {
    reset_revision: u32,
    command_revision: u64,
}

#[derive(Debug, Clone)]
enum DragState {
    Move {
        start: [f32; 2],
        originals: Vec<(String, Rect)>,
        bounds_original: Rect,
        bounds_preview: Rect,
        activated: bool,
        snap: CenterSnap,
        last_snap: (Option<f32>, Option<f32>),
        last_feedback_s: f64,
        targets: CenterSnapTargets,
    },
    Resize {
        node_id: String,
        corner: ResizeCorner,
        start: [f32; 2],
        original: Rect,
        preview: Rect,
    },
    PipePoint {
        node_id: String,
        index: usize,
        start: [f32; 2],
        original: Box<UiNode>,
        preview: Box<UiNode>,
        activated: bool,
        snap: PointSnap,
        last_snap: PointSnapKey,
        last_feedback_s: f64,
        targets: CenterSnapTargets,
    },
    GamepadMove {
        screen_id: String,
        originals: Vec<(String, Rect)>,
        bounds_original: Rect,
        bounds_preview: Rect,
        snap: CenterSnap,
        last_snap: (Option<f32>, Option<f32>),
        last_feedback_s: f64,
        targets: CenterSnapTargets,
    },
    Marquee {
        start: [f32; 2],
        current: [f32; 2],
        additive: bool,
    },
    Pan {
        last_world: Vec2,
        start_world: Vec2,
        clear_on_click: bool,
    },
}

#[derive(Debug, Clone)]
enum DrawingSession {
    Pen {
        points: Vec<[f32; 2]>,
        cursor: [f32; 2],
        last_click_s: f64,
    },
    Rectangle {
        start: [f32; 2],
        current: [f32; 2],
    },
}

#[derive(Debug, Clone, PartialEq)]
struct PointSnap {
    point: [f32; 2],
    x: Option<f32>,
    y: Option<f32>,
    device_id: Option<String>,
    axis: PipeAxisSnap,
}

impl PointSnap {
    fn key(&self) -> PointSnapKey {
        PointSnapKey {
            center_x: self.x,
            center_y: self.y,
            device_id: self.device_id.clone(),
            axis: self.axis.clone(),
        }
    }

    fn engaged(&self) -> bool {
        self.x.is_some() || self.y.is_some() || self.device_id.is_some() || self.axis.engaged()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
struct PointSnapKey {
    center_x: Option<f32>,
    center_y: Option<f32>,
    device_id: Option<String>,
    axis: PipeAxisSnap,
}

impl PointSnapKey {
    fn engaged(&self) -> bool {
        self.center_x.is_some()
            || self.center_y.is_some()
            || self.device_id.is_some()
            || self.axis.engaged()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
struct PipeAxisSnap {
    horizontal_from: Option<[f32; 2]>,
    vertical_from: Option<[f32; 2]>,
}

impl PipeAxisSnap {
    fn engaged(&self) -> bool {
        self.horizontal_from.is_some() || self.vertical_from.is_some()
    }

    fn apply(&self, raw: [f32; 2]) -> [f32; 2] {
        [
            self.vertical_from.map_or(raw[0], |anchor| anchor[0]),
            self.horizontal_from.map_or(raw[1], |anchor| anchor[1]),
        ]
    }
}

#[derive(Debug, Clone, Default)]
struct CenterSnapTargets {
    x: Vec<f32>,
    y: Vec<f32>,
}

impl CenterSnapTargets {
    fn for_nodes(nodes: &[UiNode], moving_ids: &[String]) -> Self {
        let mut x = vec![DESIGN_SIZE[0] as f32 * 0.5];
        let mut y = vec![DESIGN_SIZE[1] as f32 * 0.5];
        for node in nodes
            .iter()
            .filter(|node| node.visible && !moving_ids.contains(&node.id))
        {
            x.push(node.rect.x + node.rect.width * 0.5);
            y.push(node.rect.y + node.rect.height * 0.5);
        }
        Self { x, y }
    }

    fn snap(&self, rect: Rect, zoom: f32) -> CenterSnap {
        let tolerance = CENTER_SNAP_SCREEN_PX / zoom.max(f32::EPSILON);
        snap_rect_center(
            rect,
            &self.x,
            &self.y,
            tolerance,
            Rect {
                x: 0.0,
                y: 0.0,
                width: DESIGN_SIZE[0] as f32,
                height: DESIGN_SIZE[1] as f32,
            },
        )
    }
}

mod camera;
mod commit;
mod drag;
mod gamepad;
mod geometry;
mod keyboard;
mod overlay;
mod pipe;
mod pointer;
mod preview;
mod snap;

pub use overlay::draw_two_d_overlay;
pub use pipe::hit_test_2d_node;
pub use pointer::two_d_input;

pub fn publish_view_state(
    two_d_cameras: Query<
        (&Camera, &GlobalTransform),
        (With<Camera2d>, Without<DeleteFxOverlayCamera>),
    >,
    camera_state: Res<TwoDCameraState>,
) {
    if let Ok((camera, camera_transform)) = two_d_cameras.single()
        && let Some(center) = view_center_design(camera, camera_transform)
    {
        crate::bridge::set_view_center_2d(center);
    }
    crate::bridge::set_zoom_2d(camera_state.zoom);
}

#[cfg(test)]
mod tests {
    use super::camera::{apply_camera_view_2d, clamp_two_d_camera_view, reset_two_d_camera};
    use super::geometry::node_local_to_design;
    use super::pipe::{normalized_pipe_node, snap_pipe_point};
    use super::pointer::update_pan;
    use super::snap::{drag_activation_reached, fine_nudge_snap, wheel_pan_translation};
    use super::{CenterSnapTargets, DragState, TwoDEditState};
    use bevy::input::{ButtonInput, mouse::MouseButton};
    use bevy::prelude::{KeyCode, OrthographicProjection, Projection, Transform, Vec2};
    use hmi_core::{CenterSnap, EquipmentKind, HexColor, Rect, UiNode, Widget2D};

    fn pipe_node(points: Vec<[f32; 2]>) -> UiNode {
        UiNode {
            id: "pipe".to_string(),
            name: "Pipe".to_string(),
            rect: Rect {
                x: 100.0,
                y: 100.0,
                width: 200.0,
                height: 80.0,
            },
            rotation_deg: 0.0,
            z: 2,
            visible: true,
            locked: false,
            widget: Widget2D::Pipe {
                points,
                thickness: 8.0,
                color: HexColor("#2d6d77".to_string()),
            },
            bindings: Vec::new(),
        }
    }

    fn equipment(id: &str, rect: Rect) -> UiNode {
        UiNode {
            id: id.to_string(),
            name: "Equipment".to_string(),
            rect,
            rotation_deg: 0.0,
            z: 1,
            visible: true,
            locked: false,
            widget: Widget2D::EquipmentSymbol {
                equipment: EquipmentKind::Fan,
                label: "Fan".to_string(),
            },
            bindings: Vec::new(),
        }
    }

    #[test]
    fn drag_activation_ignores_press_jitter() {
        assert!(!drag_activation_reached([1.0, 1.0], 1.0));
    }

    #[test]
    fn drag_activation_uses_screen_distance() {
        assert!(drag_activation_reached([3.0, 0.0], 1.0));
        assert!(!drag_activation_reached([3.0, 0.0], 0.5));
        assert!(drag_activation_reached([6.0, 0.0], 0.5));
    }

    #[test]
    fn wheel_pan_keeps_content_under_fingers() {
        assert_eq!(
            wheel_pan_translation(Vec2::new(10.0, 5.0), 2.0),
            Vec2::new(-5.0, 2.5)
        );
    }

    #[test]
    fn plain_left_pan_continues_until_release() {
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        let keyboard = ButtonInput::<KeyCode>::default();
        let mut edit_state = TwoDEditState {
            drag: Some(DragState::Pan {
                last_world: Vec2::new(10.0, 10.0),
                start_world: Vec2::new(10.0, 10.0),
                clear_on_click: true,
            }),
            ..TwoDEditState::default()
        };
        let mut transform = Transform::default();

        assert!(update_pan(
            &mouse,
            &keyboard,
            false,
            [20.0, 10.0],
            &mut transform,
            &mut edit_state,
        ));
        assert!(transform.translation.x < 0.0);
        assert!(matches!(edit_state.drag, Some(DragState::Pan { .. })));
    }

    #[test]
    fn pan_check_preserves_marquee_drag() {
        let mouse = ButtonInput::<MouseButton>::default();
        let keyboard = ButtonInput::<KeyCode>::default();
        let mut edit_state = TwoDEditState {
            drag: Some(DragState::Marquee {
                start: [10.0, 10.0],
                current: [20.0, 20.0],
                additive: false,
            }),
            ..TwoDEditState::default()
        };
        let mut transform = Transform::default();

        assert!(!update_pan(
            &mouse,
            &keyboard,
            false,
            [30.0, 30.0],
            &mut transform,
            &mut edit_state,
        ));
        assert!(matches!(edit_state.drag, Some(DragState::Marquee { .. })));
    }

    #[test]
    fn two_d_camera_stays_within_the_design_canvas() {
        let mut transform = Transform::from_xyz(2_000.0, -2_000.0, 0.0);

        clamp_two_d_camera_view(&mut transform);

        assert_eq!(transform.translation.x, 800.0);
        assert_eq!(transform.translation.y, -450.0);
    }

    #[test]
    fn reset_two_d_camera_restores_the_full_design_view() {
        let mut transform = Transform::from_xyz(320.0, -180.0, 1000.0);
        let mut projection = Projection::Orthographic(OrthographicProjection::default_2d());
        let mut camera_state = super::TwoDCameraState { zoom: 2.5 };

        reset_two_d_camera(&mut transform, &mut projection, &mut camera_state);

        assert_eq!(transform.translation.x, 0.0);
        assert_eq!(transform.translation.y, 0.0);
        assert_eq!(transform.translation.z, 1000.0);
        assert_eq!(camera_state.zoom, 1.0);
        let Projection::Orthographic(orthographic) = projection else {
            panic!("2D camera must use an orthographic projection");
        };
        assert_eq!(orthographic.scale, 1.0);
    }

    #[test]
    fn camera_view_command_sets_center_and_zoom() {
        let mut transform = Transform::default();
        let mut projection = Projection::Orthographic(OrthographicProjection::default_2d());
        let mut camera_state = super::TwoDCameraState { zoom: 1.0 };

        apply_camera_view_2d(
            [500.0, 300.0],
            2.0,
            &mut transform,
            &mut projection,
            &mut camera_state,
        );

        assert_eq!(transform.translation.x, -300.0);
        assert_eq!(transform.translation.y, 150.0);
        assert_eq!(camera_state.zoom, 2.0);
        let Projection::Orthographic(orthographic) = projection else {
            panic!("2D camera must use an orthographic projection");
        };
        assert_eq!(orthographic.scale, 0.5);
    }

    #[test]
    fn fine_nudge_escapes_an_existing_center_snap() {
        let original = Rect {
            x: 670.0,
            y: 250.0,
            width: 260.0,
            height: 180.0,
        };
        let raw = Rect {
            x: 671.0,
            y: 250.0,
            width: 260.0,
            height: 180.0,
        };
        let sticky_snap = CenterSnap {
            rect: Rect {
                x: 670.0,
                y: 250.0,
                width: 260.0,
                height: 180.0,
            },
            x: Some(800.0),
            y: Some(340.0),
        };
        let snapped = fine_nudge_snap(sticky_snap, raw, [1.0, 0.0], original);
        assert_eq!(snapped.rect.x, 671.0);
        assert_eq!(snapped.rect.y, 250.0);
        assert_eq!(snapped.x, None);
        assert_eq!(snapped.y, None);
    }

    #[test]
    fn fine_nudge_reengages_after_leaving_and_returning_to_center() {
        let start = Rect {
            x: 670.0,
            y: 250.0,
            width: 260.0,
            height: 180.0,
        };
        let moved = Rect {
            x: 671.0,
            y: 250.0,
            width: 260.0,
            height: 180.0,
        };
        let leaving = fine_nudge_snap(
            CenterSnap {
                rect: moved,
                x: Some(800.0),
                y: None,
            },
            moved,
            [1.0, 0.0],
            start,
        );
        assert_eq!(leaving.x, None);
        assert_eq!(leaving.rect.x, 671.0);

        let returning = fine_nudge_snap(
            CenterSnap {
                rect: start,
                x: Some(800.0),
                y: None,
            },
            start,
            [-1.0, 0.0],
            moved,
        );
        assert_eq!(returning.x, Some(800.0));
        assert_eq!(returning.rect.x, 670.0);
    }

    #[test]
    fn normalized_pipe_keeps_every_design_point_in_place() {
        let mut original = pipe_node(vec![[10.0, 20.0], [180.0, 20.0], [180.0, 60.0]]);
        original.rotation_deg = 37.0;
        if let Widget2D::Pipe { points, .. } = &mut original.widget {
            points[0] = [-40.0, -25.0];
        }
        let expected = match &original.widget {
            Widget2D::Pipe { points, .. } => points
                .iter()
                .map(|point| node_local_to_design(&original, *point))
                .collect::<Vec<_>>(),
            _ => unreachable!(),
        };
        let normalized = normalized_pipe_node(original);
        let actual = match &normalized.widget {
            Widget2D::Pipe { points, .. } => points
                .iter()
                .map(|point| node_local_to_design(&normalized, *point))
                .collect::<Vec<_>>(),
            _ => unreachable!(),
        };
        for (expected, actual) in expected.iter().zip(actual) {
            assert!((expected[0] - actual[0]).abs() < 0.001);
            assert!((expected[1] - actual[1]).abs() < 0.001);
        }
    }

    #[test]
    fn pipe_endpoint_snaps_to_nearest_equipment_edge() {
        let pipe = pipe_node(vec![[0.0, 20.0], [180.0, 20.0]]);
        let device = equipment(
            "fan",
            Rect {
                x: 320.0,
                y: 180.0,
                width: 100.0,
                height: 80.0,
            },
        );
        let nodes = [pipe.clone(), device];
        let targets = CenterSnapTargets::for_nodes(&nodes, std::slice::from_ref(&pipe.id));
        let snapped = snap_pipe_point(&pipe, 1, [316.0, 220.0], true, &nodes, &targets, 1.0, false);
        assert_eq!(snapped.device_id.as_deref(), Some("fan"));
        assert_eq!(snapped.point, [320.0, 220.0]);
    }

    #[test]
    fn pipe_point_snaps_to_center_line() {
        let pipe = pipe_node(vec![[0.0, 20.0], [100.0, 40.0], [180.0, 20.0]]);
        let nodes = [pipe.clone()];
        let targets = CenterSnapTargets::for_nodes(&nodes, std::slice::from_ref(&pipe.id));
        let snapped = snap_pipe_point(
            &pipe,
            1,
            [794.0, 350.0],
            false,
            &nodes,
            &targets,
            1.0,
            false,
        );
        assert_eq!(snapped.point[0], 800.0);
        assert_eq!(snapped.x, Some(800.0));
        assert_eq!(snapped.y, None);
    }

    #[test]
    fn pipe_point_snaps_segment_to_horizontal() {
        let pipe = pipe_node(vec![[0.0, 20.0], [180.0, 20.0]]);
        let nodes = [pipe.clone()];
        let targets = CenterSnapTargets::for_nodes(&nodes, std::slice::from_ref(&pipe.id));
        let snapped = snap_pipe_point(&pipe, 1, [300.0, 128.0], true, &nodes, &targets, 1.0, true);
        assert_eq!(snapped.point, [300.0, 120.0]);
        assert!(snapped.axis.horizontal_from.is_some());
        assert!(snapped.engaged());
    }

    #[test]
    fn pipe_point_snaps_segment_to_vertical() {
        let pipe = pipe_node(vec![[0.0, 20.0], [180.0, 20.0]]);
        let nodes = [pipe.clone()];
        let targets = CenterSnapTargets::for_nodes(&nodes, std::slice::from_ref(&pipe.id));
        let snapped = snap_pipe_point(&pipe, 0, [288.0, 300.0], true, &nodes, &targets, 1.0, true);
        assert_eq!(snapped.point, [280.0, 300.0]);
        assert!(snapped.axis.vertical_from.is_some());
    }

    #[test]
    fn interior_pipe_point_can_snap_both_axis_segments() {
        let pipe = pipe_node(vec![[0.0, 20.0], [100.0, 20.0], [100.0, 80.0]]);
        let nodes = [pipe.clone()];
        let targets = CenterSnapTargets::for_nodes(&nodes, std::slice::from_ref(&pipe.id));
        let snapped = snap_pipe_point(&pipe, 1, [206.0, 127.0], false, &nodes, &targets, 1.0, true);
        assert_eq!(snapped.point, [200.0, 120.0]);
        assert!(snapped.axis.horizontal_from.is_some());
        assert!(snapped.axis.vertical_from.is_some());
    }

    #[test]
    fn pipe_axis_snap_releases_outside_angle_tolerance() {
        let pipe = pipe_node(vec![[0.0, 20.0], [180.0, 20.0]]);
        let nodes = [pipe.clone()];
        let targets = CenterSnapTargets::for_nodes(&nodes, std::slice::from_ref(&pipe.id));
        let snapped = snap_pipe_point(&pipe, 1, [300.0, 180.0], true, &nodes, &targets, 1.0, true);
        assert_eq!(snapped.point, [300.0, 180.0]);
        assert!(!snapped.axis.engaged());
    }

    #[test]
    fn explicit_axis_lock_disables_automatic_angle_snap() {
        let pipe = pipe_node(vec![[0.0, 20.0], [180.0, 20.0]]);
        let nodes = [pipe.clone()];
        let targets = CenterSnapTargets::for_nodes(&nodes, std::slice::from_ref(&pipe.id));
        let snapped = snap_pipe_point(&pipe, 1, [300.0, 128.0], true, &nodes, &targets, 1.0, false);
        assert_eq!(snapped.point, [300.0, 128.0]);
        assert!(!snapped.axis.engaged());
    }
}
