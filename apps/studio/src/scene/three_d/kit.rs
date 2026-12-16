use super::*;

const FRAC_PI_2: f32 = std::f32::consts::FRAC_PI_2;

/// 一台设备共享的材质组。
///
/// 同一种质感只创建一个材质句柄，零件之间复用：金属、橡胶、玻璃、指示灯有
/// 明显区分，同时避免每个零件都新建材质。
pub(super) struct PartKit {
    /// 拉丝钢：法兰、螺栓、轴、导杆。
    pub steel: Handle<StandardMaterial>,
    /// 深色结构件：底座、框架、凹槽。
    pub dark: Handle<StandardMaterial>,
    /// 中间色：面板、筋板、压条。
    pub trim: Handle<StandardMaterial>,
    /// 亮色金属：把手、轮缘、铭牌边框。
    pub accent: Handle<StandardMaterial>,
    /// 哑光橡胶：减振垫、保温层、软接。
    pub rubber: Handle<StandardMaterial>,
    /// 铜管。
    pub copper: Handle<StandardMaterial>,
    /// 叶轮叶片。
    pub blade: Handle<StandardMaterial>,
    /// 玻璃：视窗、表盘。
    pub glass: Handle<StandardMaterial>,
    /// 发光屏。
    pub screen: Handle<StandardMaterial>,
    /// 水面。
    pub water: Handle<StandardMaterial>,
    pub led_green: Handle<StandardMaterial>,
    pub led_amber: Handle<StandardMaterial>,
    pub led_blue: Handle<StandardMaterial>,
    pub led_red: Handle<StandardMaterial>,
    /// 警示黄。
    pub warning: Handle<StandardMaterial>,
}

impl PartKit {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            steel: metal_material(materials, Color::srgb(0.64, 0.75, 0.8)),
            dark: standard_material(materials, Color::srgb(0.045, 0.085, 0.115)),
            trim: standard_material(materials, Color::srgb(0.1, 0.24, 0.3)),
            accent: metal_material(materials, Color::srgb(0.3, 0.67, 0.69)),
            rubber: matte_material(materials, Color::srgb(0.035, 0.05, 0.065)),
            copper: metal_material(materials, Color::srgb(0.86, 0.55, 0.31)),
            blade: metal_material(materials, Color::srgb(0.28, 0.72, 0.75)),
            glass: glass_material(materials, Color::srgb(0.75, 0.92, 0.95), 0.35),
            screen: glow_material(materials, Color::srgb(0.22, 0.88, 0.82), 1.9),
            water: glass_material(materials, Color::srgb(0.1, 0.55, 0.75), 0.6),
            led_green: glow_material(materials, Color::srgb(0.24, 0.97, 0.78), 2.5),
            led_amber: glow_material(materials, Color::srgb(1.0, 0.73, 0.24), 2.5),
            led_blue: glow_material(materials, Color::srgb(0.34, 0.78, 1.0), 2.5),
            led_red: glow_material(materials, Color::srgb(1.0, 0.28, 0.27), 2.5),
            warning: standard_material(materials, Color::srgb(0.96, 0.74, 0.2)),
        }
    }
}

/// 把默认沿 Y 轴的几何体转到指定轴向。
pub(super) fn axis_rotation(axis: RotorAxis) -> Quat {
    match axis {
        RotorAxis::LocalX => Quat::from_rotation_z(FRAC_PI_2),
        RotorAxis::LocalY => Quat::IDENTITY,
        RotorAxis::LocalZ => Quat::from_rotation_x(FRAC_PI_2),
    }
}

fn ring_offset(axis: RotorAxis, angle: f32, radius: f32) -> Vec3 {
    (match axis {
        RotorAxis::LocalX => Vec3::new(0.0, angle.cos(), angle.sin()),
        RotorAxis::LocalY => Vec3::new(angle.cos(), 0.0, angle.sin()),
        RotorAxis::LocalZ => Vec3::new(angle.cos(), angle.sin(), 0.0),
    }) * radius
}

/// 用共享材质生成一个细节零件。
pub(super) fn part(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    node_id: &str,
    mesh: impl Into<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) -> Entity {
    parent
        .spawn((
            Mesh3d(meshes.add(mesh.into())),
            MeshMaterial3d(material.clone()),
            transform,
            HmiPickable {
                node_id: node_id.to_string(),
            },
        ))
        .id()
}

/// 绕指定轴线的一圈螺栓。
#[allow(clippy::too_many_arguments)]
pub(super) fn bolt_ring(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    node_id: &str,
    material: &Handle<StandardMaterial>,
    center: Vec3,
    axis: RotorAxis,
    ring_radius: f32,
    bolt_radius: f32,
    bolt_length: f32,
    count: usize,
) {
    let rotation = axis_rotation(axis);
    for index in 0..count {
        let angle = index as f32 / count as f32 * std::f32::consts::TAU;
        part(
            parent,
            meshes,
            node_id,
            Cylinder::new(bolt_radius, bolt_length).mesh().resolution(6),
            material,
            Transform::from_translation(center + ring_offset(axis, angle, ring_radius))
                .with_rotation(rotation),
        );
    }
}

/// 带螺栓圈的法兰盘。
#[allow(clippy::too_many_arguments)]
pub(super) fn flange(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    node_id: &str,
    kit: &PartKit,
    center: Vec3,
    axis: RotorAxis,
    radius: f32,
    thickness: f32,
    bolt_count: usize,
) {
    let rotation = axis_rotation(axis);
    part(
        parent,
        meshes,
        node_id,
        Cylinder::new(radius, thickness),
        &kit.steel,
        Transform::from_translation(center).with_rotation(rotation),
    );
    bolt_ring(
        parent,
        meshes,
        node_id,
        &kit.accent,
        center,
        axis,
        radius * 0.8,
        radius * 0.075,
        thickness * 1.5,
        bolt_count,
    );
}

/// 正面（+Z）压力表：表壳、表盘、指针和接头。
pub(super) fn gauge(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    node_id: &str,
    kit: &PartKit,
    center: Vec3,
    radius: f32,
) {
    part(
        parent,
        meshes,
        node_id,
        Cylinder::new(radius, radius * 0.5),
        &kit.steel,
        Transform::from_translation(center).with_rotation(axis_rotation(RotorAxis::LocalZ)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cylinder::new(radius * 0.82, radius * 0.1),
        &kit.dark,
        Transform::from_translation(center + Vec3::new(0.0, 0.0, radius * 0.26))
            .with_rotation(axis_rotation(RotorAxis::LocalZ)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cuboid::new(radius * 0.09, radius * 0.7, radius * 0.06),
        &kit.led_red,
        Transform::from_translation(
            center + Vec3::new(radius * 0.16, radius * 0.16, radius * 0.33),
        )
        .with_rotation(Quat::from_rotation_z(-0.6)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cylinder::new(radius * 0.86, radius * 0.06),
        &kit.glass,
        Transform::from_translation(center + Vec3::new(0.0, 0.0, radius * 0.36))
            .with_rotation(axis_rotation(RotorAxis::LocalZ)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cylinder::new(radius * 0.22, radius * 0.7),
        &kit.copper,
        Transform::from_translation(center + Vec3::new(0.0, -radius * 1.2, 0.0)),
    );
}

/// 正面（+Z）控制面板：发光屏、三色指示灯和急停按钮。
pub(super) fn control_panel(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    node_id: &str,
    kit: &PartKit,
    center: Vec3,
    width: f32,
    height: f32,
) {
    let depth = 0.05;
    part(
        parent,
        meshes,
        node_id,
        Cuboid::new(width, height, depth),
        &kit.dark,
        Transform::from_translation(center),
    );
    part(
        parent,
        meshes,
        node_id,
        Cuboid::new(width * 0.96, height * 0.94, 0.02),
        &kit.trim,
        Transform::from_translation(center + Vec3::new(0.0, 0.0, depth * 0.5)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cuboid::new(width * 0.52, height * 0.42, 0.02),
        &kit.screen,
        Transform::from_translation(
            center + Vec3::new(-width * 0.18, height * 0.16, depth * 0.5 + 0.012),
        ),
    );
    for (index, led) in [&kit.led_green, &kit.led_amber, &kit.led_blue]
        .into_iter()
        .enumerate()
    {
        part(
            parent,
            meshes,
            node_id,
            Cylinder::new(height * 0.06, 0.02),
            led,
            Transform::from_translation(
                center
                    + Vec3::new(
                        -width * 0.34 + index as f32 * width * 0.16,
                        -height * 0.24,
                        depth * 0.5 + 0.014,
                    ),
            )
            .with_rotation(axis_rotation(RotorAxis::LocalZ)),
        );
    }
    part(
        parent,
        meshes,
        node_id,
        Cylinder::new(height * 0.12, 0.02),
        &kit.warning,
        Transform::from_translation(
            center + Vec3::new(width * 0.3, -height * 0.2, depth * 0.5 + 0.012),
        )
        .with_rotation(axis_rotation(RotorAxis::LocalZ)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cylinder::new(height * 0.08, 0.035),
        &kit.led_red,
        Transform::from_translation(
            center + Vec3::new(width * 0.3, -height * 0.2, depth * 0.5 + 0.03),
        )
        .with_rotation(axis_rotation(RotorAxis::LocalZ)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cuboid::new(width * 0.2, height * 0.3, 0.016),
        &kit.steel,
        Transform::from_translation(
            center + Vec3::new(width * 0.3, height * 0.18, depth * 0.5 + 0.01),
        ),
    );
}

/// 弹簧减振器：上下垫板、螺杆和螺旋弹簧。
pub(super) fn spring_isolator(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    node_id: &str,
    kit: &PartKit,
    base: Vec3,
    height: f32,
    radius: f32,
) {
    part(
        parent,
        meshes,
        node_id,
        Cuboid::new(radius * 2.4, height * 0.12, radius * 2.4),
        &kit.steel,
        Transform::from_translation(base + Vec3::new(0.0, height * 0.06, 0.0)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cuboid::new(radius * 2.4, height * 0.12, radius * 2.4),
        &kit.steel,
        Transform::from_translation(base + Vec3::new(0.0, height * 0.94, 0.0)),
    );
    part(
        parent,
        meshes,
        node_id,
        Cylinder::new(radius * 0.3, height),
        &kit.accent,
        Transform::from_translation(base + Vec3::new(0.0, height * 0.5, 0.0)),
    );
    for index in 0..3 {
        part(
            parent,
            meshes,
            node_id,
            Torus::new(radius * 0.62, radius),
            &kit.rubber,
            Transform::from_translation(
                base + Vec3::new(0.0, height * (0.3 + index as f32 * 0.2), 0.0),
            ),
        );
    }
}

/// 设备铭牌：金属底板加两行刻线。
pub(super) fn nameplate(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    node_id: &str,
    kit: &PartKit,
    center: Vec3,
    width: f32,
    height: f32,
) {
    part(
        parent,
        meshes,
        node_id,
        Cuboid::new(width, height, 0.012),
        &kit.steel,
        Transform::from_translation(center),
    );
    for index in 0..2 {
        part(
            parent,
            meshes,
            node_id,
            Cuboid::new(width * (0.7 - index as f32 * 0.25), height * 0.12, 0.008),
            &kit.dark,
            Transform::from_translation(
                center
                    + Vec3::new(
                        -width * 0.08 * index as f32,
                        height * (0.18 - index as f32 * 0.36),
                        0.008,
                    ),
            ),
        );
    }
}
