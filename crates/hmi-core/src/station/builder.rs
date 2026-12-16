use super::*;

pub(super) fn hx(value: &str) -> HexColor {
    HexColor(value.into())
}

pub(super) fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

pub(super) fn text_bindings(project: &ProjectDocument, tag_id: &str) -> Vec<Binding> {
    if tag_id.is_empty() || project.tag(tag_id).is_none() {
        return Vec::new();
    }
    vec![Binding {
        tag_id: tag_id.into(),
        target: BindingTarget::Text,
        mapping: BindingMapping::Format {
            precision: None,
            unit: None,
        },
    }]
}

pub(super) fn bool_color_bindings(
    project: &ProjectDocument,
    tag_id: &str,
    on: &str,
    off: &str,
) -> Vec<Binding> {
    if tag_id.is_empty() || project.tag(tag_id).is_none() {
        return Vec::new();
    }
    vec![Binding {
        tag_id: tag_id.into(),
        target: BindingTarget::Color,
        mapping: BindingMapping::BoolColor {
            true_color: hx(on),
            false_color: hx(off),
        },
    }]
}

pub(super) fn progress_bindings(project: &ProjectDocument, tag_id: &str) -> Vec<Binding> {
    if tag_id.is_empty() {
        return Vec::new();
    }
    let Some(tag) = project.tag(tag_id) else {
        return Vec::new();
    };
    vec![Binding {
        tag_id: tag_id.into(),
        target: BindingTarget::Progress,
        mapping: BindingMapping::Range {
            input_min: tag.min.unwrap_or(0.0),
            input_max: tag.max.unwrap_or(100.0),
            output_min: 0.0,
            output_max: 1.0,
            clamp: true,
        },
    }]
}

/// 可写 Bool 点位对应的开关按钮动作；点位不存在或不可写时不生成按钮。
pub(super) fn toggle_action(project: &ProjectDocument, tag_id: &str) -> Option<ButtonAction> {
    project
        .tag(tag_id)
        .filter(|tag| tag.writable && tag.value_type == TagValueType::Bool)
        .map(|tag| ButtonAction::ToggleTag {
            tag_id: tag.id.clone(),
        })
}

pub(super) fn fan_action(project: &ProjectDocument) -> Option<ButtonAction> {
    toggle_action(project, "bas.supply_fan.run")
}

pub(super) struct PageBuilder<'a> {
    pub(super) spec: &'a PageSpec,
    pub(super) nodes: Vec<UiNode>,
}

impl<'a> PageBuilder<'a> {
    pub(super) fn new(spec: &'a PageSpec) -> Self {
        Self {
            spec,
            nodes: Vec::new(),
        }
    }

    pub(super) fn id(&self, suffix: &str) -> String {
        format!("station.{}.{}", self.spec.key, suffix)
    }

    pub(super) fn push(
        &mut self,
        suffix: &str,
        name: &str,
        rect: Rect,
        z: i32,
        widget: Widget2D,
        bindings: Vec<Binding>,
    ) {
        self.nodes.push(UiNode {
            id: self.id(suffix),
            name: name.into(),
            rect,
            rotation_deg: 0.0,
            z,
            visible: true,
            locked: false,
            widget,
            bindings,
        });
    }

    pub(super) fn panel(
        &mut self,
        suffix: &str,
        name: &str,
        rect: Rect,
        fill: &str,
        stroke: &str,
        z: i32,
    ) {
        self.push(
            suffix,
            name,
            rect,
            z,
            Widget2D::Panel {
                fill: hx(fill),
                stroke: hx(stroke),
                stroke_width: 1.0,
            },
            Vec::new(),
        );
    }

    pub(super) fn text(
        &mut self,
        suffix: &str,
        name: &str,
        rect: Rect,
        value: &str,
        size: f32,
        color: &str,
        align: TextAlign,
    ) {
        self.push(
            suffix,
            name,
            rect,
            30,
            Widget2D::Label {
                text: value.into(),
                font_size: size,
                color: hx(color),
                align,
            },
            Vec::new(),
        );
    }

    pub(super) fn room(&mut self, suffix: &str, value: &str, bounds: Rect, fill: &str) {
        self.panel(suffix, value, bounds, fill, FRAME_SOFT, 3);
        self.text(
            &format!("{suffix}.label"),
            &format!("{value}标签"),
            rect(bounds.x + 12.0, bounds.y + 8.0, bounds.width - 24.0, 18.0),
            value,
            9.5,
            MUTED,
            TextAlign::Left,
        );
    }

    pub(super) fn card(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        spec: CardSpec,
        bounds: Rect,
    ) {
        self.push(
            suffix,
            spec.label,
            bounds,
            18,
            Widget2D::ValueCard {
                label: spec.label.into(),
            },
            text_bindings(project, spec.tag_id),
        );
    }

    pub(super) fn lamp(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        label: &str,
        tag_id: &str,
        bounds: Rect,
    ) {
        self.signal(project, suffix, label, tag_id, bounds, GREEN, "#31424b");
    }

    /// 状态灯：投入 / 触发时显示 `on` 颜色，待命时显示 `off` 颜色。
    #[allow(clippy::too_many_arguments)]
    pub(super) fn signal(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        label: &str,
        tag_id: &str,
        bounds: Rect,
        on: &str,
        off: &str,
    ) {
        self.push(
            suffix,
            label,
            bounds,
            18,
            Widget2D::StatusLamp {
                label: label.into(),
            },
            bool_color_bindings(project, tag_id, on, off),
        );
    }

    pub(super) fn gauge(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        name: &str,
        tag_id: &str,
        min: f32,
        max: f32,
        bounds: Rect,
    ) {
        self.push(
            suffix,
            name,
            bounds,
            18,
            Widget2D::BarGauge {
                min,
                max,
                direction: BarDirection::Horizontal,
            },
            progress_bindings(project, tag_id),
        );
    }

    pub(super) fn button(&mut self, suffix: &str, label: &str, action: ButtonAction, bounds: Rect) {
        self.push(
            suffix,
            label,
            bounds,
            20,
            Widget2D::Button {
                label: label.into(),
                action,
            },
            Vec::new(),
        );
    }

    pub(super) fn equipment(
        &mut self,
        suffix: &str,
        name: &str,
        bounds: Rect,
        equipment: EquipmentKind,
        label: &str,
        bindings: Vec<Binding>,
    ) {
        self.push(
            suffix,
            name,
            bounds,
            12,
            Widget2D::EquipmentSymbol {
                equipment,
                label: label.into(),
            },
            bindings,
        );
    }

    pub(super) fn polyline(
        &mut self,
        suffix: &str,
        name: &str,
        points: &[[f32; 2]],
        thickness: f32,
        color: &str,
    ) {
        if points.len() < 2 {
            return;
        }
        let min_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::INFINITY, f32::min);
        let max_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let min_y = points
            .iter()
            .map(|point| point[1])
            .fold(f32::INFINITY, f32::min);
        let max_y = points
            .iter()
            .map(|point| point[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let pad = (thickness * 0.8).max(3.0);
        let bounds = rect(
            min_x - pad,
            min_y - pad,
            (max_x - min_x + pad * 2.0).max(2.0),
            (max_y - min_y + pad * 2.0).max(2.0),
        );
        let local_points = points
            .iter()
            .map(|point| [point[0] - bounds.x, point[1] - bounds.y])
            .collect();
        self.push(
            suffix,
            name,
            bounds,
            9,
            Widget2D::Pipe {
                points: local_points,
                thickness,
                color: hx(color),
            },
            Vec::new(),
        );
    }

    pub(super) fn sensor_tile(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        location: &str,
        tag_id: &str,
        bounds: Rect,
        accent: &str,
    ) {
        self.panel(suffix, location, bounds, CARD, FRAME_SOFT, 5);
        self.panel(
            &format!("{suffix}.dot"),
            "传感器状态点",
            rect(bounds.x + 14.0, bounds.y + 22.0, 10.0, 10.0),
            accent,
            accent,
            6,
        );
        self.text(
            &format!("{suffix}.name"),
            "传感器位置",
            rect(bounds.x + 34.0, bounds.y + 8.0, bounds.width - 46.0, 18.0),
            location,
            9.5,
            MUTED,
            TextAlign::Left,
        );
        self.push(
            &format!("{suffix}.value"),
            "传感器实时值",
            rect(bounds.x + 34.0, bounds.y + 30.0, bounds.width - 46.0, 24.0),
            30,
            Widget2D::Label {
                text: "--".into(),
                font_size: 14.0,
                color: hx(accent),
                align: TextAlign::Left,
            },
            text_bindings(project, tag_id),
        );
    }

    pub(super) fn rail_header(&mut self, title: &str, subtitle: &str) {
        self.text(
            "rail.title",
            "状态区标题",
            rect(1080.0, 166.0, 438.0, 22.0),
            title,
            11.0,
            TEXT,
            TextAlign::Left,
        );
        self.text(
            "rail.subtitle",
            "状态区副标题",
            rect(1080.0, 190.0, 438.0, 18.0),
            subtitle,
            8.5,
            MUTED,
            TextAlign::Left,
        );
        self.panel(
            "rail.rule",
            "状态区分隔线",
            rect(1080.0, 216.0, 438.0, 1.0),
            FRAME_SOFT,
            FRAME_SOFT,
            6,
        );
    }

    pub(super) fn rail_status(
        &mut self,
        suffix: &str,
        label: &str,
        state: &str,
        color: &str,
        y: f32,
    ) {
        self.panel(
            &format!("rail.{suffix}"),
            label,
            rect(1080.0, y, 438.0, 48.0),
            CARD,
            FRAME_SOFT,
            5,
        );
        self.panel(
            &format!("rail.{suffix}.dot"),
            "状态点",
            rect(1096.0, y + 18.0, 10.0, 10.0),
            color,
            color,
            6,
        );
        self.text(
            &format!("rail.{suffix}.label"),
            "状态名称",
            rect(1118.0, y + 7.0, 204.0, 18.0),
            label,
            9.5,
            TEXT,
            TextAlign::Left,
        );
        self.text(
            &format!("rail.{suffix}.state"),
            "状态值",
            rect(1118.0, y + 25.0, 360.0, 16.0),
            state,
            8.0,
            color,
            TextAlign::Left,
        );
    }

    pub(super) fn rail_lamp(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        label: &str,
        tag_id: &str,
        y: f32,
    ) {
        self.lamp(
            project,
            &format!("rail.{suffix}"),
            label,
            tag_id,
            rect(1080.0, y, 438.0, 48.0),
        );
    }

    pub(super) fn rail_gauge(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        name: &str,
        tag_id: &str,
        min: f32,
        max: f32,
    ) {
        self.gauge(
            project,
            &format!("rail.{suffix}"),
            name,
            tag_id,
            min,
            max,
            rect(1080.0, 462.0, 438.0, 84.0),
        );
    }

    pub(super) fn rail_summary(&mut self, value: &str) {
        self.text(
            "rail.summary",
            "页面摘要",
            rect(1080.0, 558.0, 438.0, 54.0),
            value,
            9.5,
            MUTED,
            TextAlign::Left,
        );
    }

    pub(super) fn rail_action(&mut self, label: &str, action: Option<ButtonAction>) {
        if let Some(action) = action {
            self.button(
                "rail.action",
                label,
                action,
                rect(1080.0, 620.0, 438.0, 46.0),
            );
        }
    }

    pub(super) fn rail_hint(&mut self) {
        self.panel(
            "rail.hint.bg",
            "绑定提示背景",
            rect(1080.0, 692.0, 438.0, 44.0),
            "#071827",
            FRAME_SOFT,
            5,
        );
        self.text(
            "rail.hint",
            "点位绑定提示",
            rect(1092.0, 700.0, 414.0, 30.0),
            "选择设备后，在 Inspector 添加并选择 Tag；运行模式点击底部画面索引跳转。",
            8.0,
            MUTED,
            TextAlign::Left,
        );
    }
}

pub(super) fn rotation_range_bindings(
    project: &ProjectDocument,
    tag_id: &str,
    input_min: f32,
    input_max: f32,
    output_max: f32,
) -> Vec<Binding> {
    if project.tag(tag_id).is_none() {
        return Vec::new();
    }
    vec![Binding {
        tag_id: tag_id.into(),
        target: BindingTarget::RotationSpeed,
        mapping: BindingMapping::Range {
            input_min,
            input_max,
            output_min: 0.0,
            output_max,
            clamp: true,
        },
    }]
}

pub(super) fn scene_bindings(project: &ProjectDocument, kind: SceneKind) -> Vec<Binding> {
    match kind {
        SceneKind::Ahu => bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
        SceneKind::Fan => {
            let mut bindings =
                bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b");
            bindings.extend(rotation_range_bindings(
                project,
                "bas.supply_fan.freq",
                0.0,
                50.0,
                12.0,
            ));
            bindings
        }
        SceneKind::Pump => {
            bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d")
        }
        SceneKind::Valve => {
            rotation_range_bindings(project, "bas.ahu.valve.opening", 0.0, 100.0, 90.0)
        }
        SceneKind::Chiller => {
            bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d")
        }
        SceneKind::CoolingTower => {
            rotation_range_bindings(project, "bas.supply_fan.freq", 0.0, 50.0, 15.0)
        }
        SceneKind::HeatExchanger => {
            bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d")
        }
        SceneKind::SmokeDetector => {
            bool_color_bindings(project, "fas.detector.hall", "#ff5a5a", "#2a3f47")
        }
        SceneKind::ManualCallPoint => {
            bool_color_bindings(project, "fas.mcp.hall", "#ff5a5a", "#2a3f47")
        }
        SceneKind::Turnstile => {
            bool_color_bindings(project, "afc.gate.in.open", "#2aa38f", "#173c3b")
        }
        SceneKind::AirCurtain => {
            let mut bindings =
                bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b");
            bindings.extend(rotation_range_bindings(
                project,
                "bas.supply_fan.freq",
                0.0,
                50.0,
                14.0,
            ));
            bindings
        }
        SceneKind::PrecisionAc | SceneKind::Transformer => {
            let mut bindings =
                bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d");
            bindings.extend(rotation_range_bindings(
                project,
                "bas.supply_fan.freq",
                0.0,
                50.0,
                10.0,
            ));
            bindings
        }
        SceneKind::Duct
        | SceneKind::Pipe
        | SceneKind::ControlCabinet
        | SceneKind::FireHydrant
        | SceneKind::WaterTank => Vec::new(),
    }
}

pub(super) fn scene_model(kind: SceneKind) -> DeviceModel {
    match kind {
        SceneKind::Ahu => DeviceModel::Ahu {
            size: [3.6, 2.2, 2.0],
            color: hx("#2c6077"),
        },
        SceneKind::Fan => DeviceModel::Fan {
            size: [1.5, 1.5, 1.5],
            color: hx("#3e7080"),
        },
        SceneKind::Pump => DeviceModel::Pump {
            size: [1.2, 1.0, 1.0],
            color: hx("#376c7d"),
        },
        SceneKind::Duct => DeviceModel::Duct {
            length: 7.0,
            diameter: 0.75,
            color: hx("#315c70"),
        },
        SceneKind::Pipe => DeviceModel::Pipe {
            length: 7.0,
            diameter: 0.28,
            color: hx("#367785"),
        },
        SceneKind::Valve => DeviceModel::Valve {
            size: 0.7,
            color: hx("#48788a"),
        },
        SceneKind::Chiller => DeviceModel::Chiller {
            size: [3.2, 2.0, 2.2],
            color: hx("#315d7a"),
        },
        SceneKind::CoolingTower => DeviceModel::CoolingTower {
            size: [2.2, 3.2, 2.2],
            color: hx("#356977"),
        },
        SceneKind::HeatExchanger => DeviceModel::HeatExchanger {
            size: [2.4, 1.6, 1.2],
            color: hx("#3c6a7c"),
        },
        SceneKind::ControlCabinet => DeviceModel::ControlCabinet {
            size: [1.4, 2.0, 0.9],
            color: hx("#3b5f73"),
        },
        SceneKind::SmokeDetector => DeviceModel::SmokeDetector {
            size: 0.34,
            color: hx("#c8d2d4"),
        },
        SceneKind::ManualCallPoint => DeviceModel::ManualCallPoint {
            size: 0.28,
            color: hx("#b8322c"),
        },
        SceneKind::FireHydrant => DeviceModel::FireHydrant {
            size: [0.8, 1.6, 0.26],
            color: hx("#a8322c"),
        },
        SceneKind::Turnstile => DeviceModel::Turnstile {
            size: [1.6, 1.0, 1.0],
            color: hx("#486a7a"),
        },
        SceneKind::AirCurtain => DeviceModel::AirCurtain {
            size: [3.2, 0.42, 0.48],
            color: hx("#2b6174"),
        },
        SceneKind::PrecisionAc => DeviceModel::PrecisionAc {
            size: [1.4, 2.4, 0.85],
            color: hx("#315d73"),
        },
        SceneKind::WaterTank => DeviceModel::WaterTank {
            size: [3.0, 1.8, 1.5],
            color: hx("#8da6b4"),
        },
        SceneKind::Transformer => DeviceModel::Transformer {
            size: [2.6, 2.2, 1.6],
            color: hx("#3d5870"),
        },
    }
}

pub(super) fn station_3d_page(project: &ProjectDocument, index: usize, spec: &PageSpec) -> Screen {
    let nodes = SCENE_LAYOUTS[index]
        .iter()
        .map(|device_spec| DeviceNode {
            id: format!("station3d.{}.{}", spec.key, device_spec.suffix),
            name: device_spec.name.into(),
            position: device_spec.position,
            rotation_deg: [0.0, device_spec.rotation_y, 0.0],
            scale: [1.0, 1.0, 1.0],
            visible: true,
            locked: false,
            label: Some(device_spec.name.into()),
            model: scene_model(device_spec.kind),
            bindings: scene_bindings(project, device_spec.kind),
        })
        .collect();

    Screen::ThreeD {
        id: station_3d_page_id(spec.id).expect("station page IDs are always paired"),
        name: format!("{} · 3D", spec.name),
        background: hx(BG),
        nodes,
    }
}
