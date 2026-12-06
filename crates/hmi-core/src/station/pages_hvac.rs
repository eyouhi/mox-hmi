use super::*;

pub(super) fn hvac_major_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.ahu",
        "环控机房 / AHU ROOM",
        rect(78.0, 174.0, 340.0, 240.0),
        ROOM,
    );
    page.room(
        "room.plant",
        "冷冻水机房 / CHILLED WATER PLANT",
        rect(78.0, 432.0, 520.0, 300.0),
        ROOM_ALT,
    );
    page.room(
        "room.concourse",
        "站厅公共区 / CONCOURSE",
        rect(618.0, 174.0, 408.0, 558.0),
        ROOM,
    );
    page.equipment(
        "ahu",
        "AHU-01 组合空调",
        rect(110.0, 236.0, 160.0, 104.0),
        EquipmentKind::Ahu,
        "AHU-01",
        bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
    );
    page.equipment(
        "fan.supply",
        "SF-01 送风机",
        rect(296.0, 218.0, 82.0, 78.0),
        EquipmentKind::Fan,
        "SF-01",
        bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b"),
    );
    page.equipment(
        "fan.return",
        "EF-01 回风机",
        rect(296.0, 342.0, 82.0, 78.0),
        EquipmentKind::Fan,
        "EF-01",
        bool_color_bindings(project, "bas.supply_fan.run", "#2a768f", "#17333f"),
    );
    page.equipment(
        "valve.chw",
        "CHW-V 冷冻水阀",
        rect(126.0, 500.0, 64.0, 56.0),
        EquipmentKind::Valve,
        "CHW-V",
        progress_bindings(project, "bas.ahu.valve.opening"),
    );
    page.equipment(
        "chiller.1",
        "CH-01 冷水机组",
        rect(330.0, 474.0, 140.0, 92.0),
        EquipmentKind::Chiller,
        "CH-01",
        bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d"),
    );
    page.equipment(
        "chiller.2",
        "CH-02 冷水机组",
        rect(530.0, 474.0, 140.0, 92.0),
        EquipmentKind::Chiller,
        "CH-02",
        bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d"),
    );
    page.equipment(
        "cabinet",
        "CP-01 环控控制柜",
        rect(830.0, 226.0, 102.0, 160.0),
        EquipmentKind::ControlCabinet,
        "CP-01",
        Vec::new(),
    );
    page.polyline(
        "duct.supply",
        "送风主管",
        &[
            [378.0, 252.0],
            [618.0, 252.0],
            [618.0, 332.0],
            [830.0, 332.0],
            [830.0, 402.0],
        ],
        12.0,
        "#217890",
    );
    page.polyline(
        "duct.return",
        "回风主管",
        &[[378.0, 376.0], [746.0, 376.0], [746.0, 492.0]],
        9.0,
        "#26596d",
    );
    page.polyline(
        "pipe.chw",
        "冷冻水供水",
        &[
            [196.0, 528.0],
            [196.0, 690.0],
            [330.0, 690.0],
            [330.0, 568.0],
        ],
        8.0,
        "#216b9c",
    );
    page.polyline(
        "pipe.chw.return",
        "冷冻水回水",
        &[
            [470.0, 520.0],
            [560.0, 520.0],
            [560.0, 610.0],
            [730.0, 610.0],
            [730.0, 404.0],
        ],
        8.0,
        "#2d6d9c",
    );
    page.text(
        "label.supply",
        "送风主管标签",
        rect(472.0, 226.0, 180.0, 18.0),
        "送风主管 / SUPPLY DUCT",
        8.5,
        CYAN,
        TextAlign::Left,
    );
    page.text(
        "label.return",
        "回风主管标签",
        rect(472.0, 400.0, 180.0, 18.0),
        "回风主管 / RETURN DUCT",
        8.5,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "label.chw",
        "冷冻水管标签",
        rect(210.0, 668.0, 200.0, 18.0),
        "CHW SUPPLY / RETURN",
        8.5,
        BLUE,
        TextAlign::Left,
    );
    page.text(
        "label.public",
        "公共区说明",
        rect(654.0, 520.0, 334.0, 96.0),
        "站厅送风、回风与冷冻水联调\nAHU 联锁 · 变频送风 · 阀位反馈\n选择任一设备可在右侧绑定点位",
        10.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("大系统运行状态", "AIR HANDLING / CHILLED WATER");
    page.rail_lamp(
        project,
        "fan.run",
        "SF-01 送风机运行",
        "bas.supply_fan.run",
        236.0,
    );
    page.rail_lamp(
        project,
        "fan.fault",
        "送风机故障",
        "bas.supply_fan.fault",
        292.0,
    );
    page.rail_status("ahu", "AHU-01 控制", "自动 / 联锁运行", GREEN, 348.0);
    page.rail_status("chw", "冷冻水系统", "2 台冷机 · 1 台运行", CYAN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "冷冻水阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("1 × AHU-01 组合空调\n2 × 风机 · 2 × 冷水机组\n设备、管线与点位均可单独编辑");
    page.rail_action("启动 / 停止送风机", fan_action(project));
}

pub(super) fn hvac_minor_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.east",
        "站厅东端 / EAST HALL",
        rect(78.0, 174.0, 300.0, 250.0),
        ROOM,
    );
    page.room(
        "room.west",
        "站厅西端 / WEST HALL",
        rect(78.0, 436.0, 300.0, 296.0),
        ROOM_ALT,
    );
    page.room(
        "room.management",
        "设备管理用房 / PLANT ROOM",
        rect(398.0, 174.0, 300.0, 250.0),
        ROOM_ALT,
    );
    page.room(
        "room.public",
        "公共区 / PUBLIC AREA",
        rect(718.0, 174.0, 308.0, 558.0),
        ROOM,
    );
    for (suffix, label, bounds) in [
        ("ahu.east", "AHU-E01", rect(108.0, 236.0, 110.0, 72.0)),
        ("ahu.west", "AHU-W01", rect(108.0, 496.0, 110.0, 72.0)),
        ("ahu.management", "AHU-M01", rect(428.0, 236.0, 110.0, 72.0)),
    ] {
        page.equipment(
            suffix,
            label,
            bounds,
            EquipmentKind::Ahu,
            label,
            bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
        );
    }
    for (suffix, label, bounds) in [
        ("fan.east", "FCU-E", rect(232.0, 244.0, 56.0, 56.0)),
        ("fan.west", "FCU-W", rect(232.0, 504.0, 56.0, 56.0)),
        ("fan.management", "FCU-M", rect(552.0, 244.0, 56.0, 56.0)),
    ] {
        page.equipment(
            suffix,
            label,
            bounds,
            EquipmentKind::Fan,
            label,
            bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b"),
        );
    }
    page.equipment(
        "valve",
        "CHW-V02 区域水阀",
        rect(612.0, 330.0, 56.0, 50.0),
        EquipmentKind::Valve,
        "CHW-V02",
        progress_bindings(project, "bas.ahu.valve.opening"),
    );
    page.equipment(
        "cabinet",
        "CP-M 小系统控制柜",
        rect(840.0, 270.0, 92.0, 140.0),
        EquipmentKind::ControlCabinet,
        "CP-M",
        Vec::new(),
    );
    page.polyline(
        "duct.supply",
        "小系统送风管",
        &[
            [160.0, 310.0],
            [700.0, 310.0],
            [700.0, 430.0],
            [840.0, 430.0],
        ],
        9.0,
        "#217890",
    );
    page.polyline(
        "duct.return",
        "小系统回风管",
        &[[160.0, 360.0], [660.0, 360.0], [660.0, 270.0]],
        7.0,
        "#26596d",
    );
    page.polyline(
        "pipe.branch",
        "支路水管",
        &[
            [160.0, 568.0],
            [160.0, 640.0],
            [640.0, 640.0],
            [640.0, 380.0],
        ],
        6.0,
        "#216b9c",
    );
    page.text(
        "label.rooms",
        "小系统说明",
        rect(738.0, 500.0, 266.0, 110.0),
        "站厅东、西端与设备管理用房\n三套末端空调独立控制\n送风温度 / 湿度 / 阀位联动",
        10.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "label.return",
        "回风管标签",
        rect(454.0, 338.0, 160.0, 18.0),
        "RETURN / 回风",
        8.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("小系统运行状态", "TERMINAL UNITS / ROOM COMFORT");
    page.rail_lamp(
        project,
        "fan.run",
        "末端风机运行",
        "bas.supply_fan.run",
        236.0,
    );
    page.rail_lamp(
        project,
        "fan.fault",
        "末端风机故障",
        "bas.supply_fan.fault",
        292.0,
    );
    page.rail_status("east", "站厅东端", "24.1 °C / 52 %RH", GREEN, 348.0);
    page.rail_status("west", "站厅西端", "23.8 °C / 54 %RH", CYAN, 404.0);
    page.rail_gauge(
        project,
        "humidity",
        "车站湿度",
        "bas.station.humidity",
        30.0,
        80.0,
    );
    page.rail_summary("3 × 末端 AHU\n3 × 风机盘管 · 1 × 区域水阀\n就地控制与环控大系统联锁");
    page.rail_action("启动 / 停止末端送风机", fan_action(project));
}

pub(super) fn tunnel_vent_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "shaft.left",
        "1 号风井 / SHAFT 1",
        rect(78.0, 174.0, 140.0, 558.0),
        ROOM_ALT,
    );
    page.room(
        "shaft.right",
        "2 号风井 / SHAFT 2",
        rect(886.0, 174.0, 140.0, 558.0),
        ROOM_ALT,
    );
    page.room(
        "tunnel.upper",
        "上行区间隧道 / UPPER TUNNEL",
        rect(238.0, 220.0, 628.0, 180.0),
        ROOM,
    );
    page.room(
        "platform",
        "站台层 / PLATFORM",
        rect(238.0, 420.0, 628.0, 90.0),
        "#071827",
    );
    page.room(
        "tunnel.lower",
        "下行区间隧道 / LOWER TUNNEL",
        rect(238.0, 530.0, 628.0, 180.0),
        ROOM,
    );
    for (suffix, label, bounds) in [
        ("fan.left.upper", "TVF-01", rect(96.0, 236.0, 100.0, 88.0)),
        ("fan.left.lower", "TVF-02", rect(96.0, 404.0, 100.0, 88.0)),
        ("fan.right.upper", "TVF-03", rect(906.0, 236.0, 100.0, 88.0)),
        ("fan.right.lower", "TVF-04", rect(906.0, 404.0, 100.0, 88.0)),
    ] {
        page.equipment(
            suffix,
            label,
            bounds,
            EquipmentKind::Fan,
            label,
            bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b"),
        );
    }
    for (suffix, label, bounds) in [
        ("damper.1", "DMP-01", rect(300.0, 248.0, 58.0, 50.0)),
        ("damper.2", "DMP-02", rect(300.0, 318.0, 58.0, 50.0)),
        ("damper.3", "DMP-03", rect(300.0, 560.0, 58.0, 50.0)),
        ("damper.4", "DMP-04", rect(748.0, 248.0, 58.0, 50.0)),
        ("damper.5", "DMP-05", rect(748.0, 560.0, 58.0, 50.0)),
    ] {
        page.equipment(
            suffix,
            label,
            bounds,
            EquipmentKind::Valve,
            label,
            progress_bindings(project, "bas.ahu.valve.opening"),
        );
    }
    page.polyline(
        "air.upper",
        "上行车隧通风路径",
        &[
            [196.0, 280.0],
            [238.0, 280.0],
            [238.0, 310.0],
            [866.0, 310.0],
            [866.0, 280.0],
        ],
        9.0,
        "#2a91b3",
    );
    page.polyline(
        "air.lower",
        "下行车隧通风路径",
        &[
            [196.0, 548.0],
            [238.0, 548.0],
            [238.0, 620.0],
            [866.0, 620.0],
            [866.0, 548.0],
        ],
        9.0,
        "#2a91b3",
    );
    page.polyline(
        "platform.link",
        "站台送风立管",
        &[[552.0, 400.0], [552.0, 530.0]],
        7.0,
        "#217890",
    );
    page.text(
        "label.air",
        "隧道气流标签",
        rect(454.0, 284.0, 280.0, 20.0),
        "TUNNEL AIR PATH →  TVF 联锁",
        9.0,
        AMBER,
        TextAlign::Center,
    );
    page.text(
        "label.mode",
        "隧道通风模式",
        rect(454.0, 444.0, 280.0, 40.0),
        "正常 / 阻塞 / 火灾工况\n风阀与隧道风机联锁",
        9.0,
        TEXT,
        TextAlign::Center,
    );

    page.rail_header("隧道通风状态", "TVF / SHAFT / DAMPER");
    page.rail_lamp(
        project,
        "tvf.run",
        "TVF-01 运行",
        "bas.supply_fan.run",
        236.0,
    );
    page.rail_lamp(
        project,
        "tvf.fault",
        "隧道风机故障",
        "bas.supply_fan.fault",
        292.0,
    );
    page.rail_status("shaft", "风井压差", "正常 / 12 Pa", GREEN, 348.0);
    page.rail_status("damper", "排烟风阀", "5 / 5 反馈正常", CYAN, 404.0);
    page.rail_gauge(
        project,
        "damper.position",
        "风阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("4 × 隧道风机 TVF\n5 × 电动风阀\n阻塞与火灾工况可联动");
    page.rail_action("启动 / 停止隧道风机", fan_action(project));
}

pub(super) fn mode_control_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    mode_card(
        page,
        "normal",
        "正常工况",
        "NORMAL / AUTO",
        "按 CO₂ 与温湿度调节",
        rect(90.0, 210.0, 390.0, 170.0),
        GREEN,
        true,
    );
    mode_card(
        page,
        "fire",
        "火灾工况",
        "FIRE / SMOKE",
        "排烟风机全开，风阀联锁",
        rect(520.0, 210.0, 390.0, 170.0),
        AMBER,
        false,
    );
    mode_card(
        page,
        "blocked",
        "阻塞工况",
        "BLOCKED / TUNNEL",
        "区间温升控制，TVF 联动",
        rect(90.0, 410.0, 390.0, 170.0),
        RED,
        false,
    );
    mode_card(
        page,
        "night",
        "夜间工况",
        "NIGHT / LOW LOAD",
        "低频运行，照明降载",
        rect(520.0, 410.0, 390.0, 170.0),
        BLUE,
        false,
    );
    page.polyline(
        "link.horizontal",
        "模式横向联动",
        &[[280.0, 390.0], [720.0, 390.0]],
        4.0,
        FRAME_SOFT,
    );
    page.polyline(
        "link.vertical",
        "模式纵向联动",
        &[[505.0, 250.0], [505.0, 540.0]],
        4.0,
        FRAME_SOFT,
    );
    page.panel(
        "schedule",
        "模式联锁矩阵",
        rect(930.0, 210.0, 84.0, 370.0),
        ROOM_ALT,
        FRAME_SOFT,
        3,
    );
    page.text(
        "schedule.label",
        "模式矩阵标签",
        rect(940.0, 224.0, 64.0, 18.0),
        "联锁",
        9.0,
        MUTED,
        TextAlign::Center,
    );
    for (index, (label, color)) in [
        ("风机", GREEN),
        ("风阀", CYAN),
        ("照明", AMBER),
        ("广播", BLUE),
    ]
    .into_iter()
    .enumerate()
    {
        page.text(
            &format!("schedule.{index}"),
            "联锁项目",
            rect(936.0, 264.0 + index as f32 * 64.0, 72.0, 20.0),
            label,
            9.0,
            color,
            TextAlign::Center,
        );
    }
    page.text(
        "mode.footer",
        "模式说明",
        rect(90.0, 604.0, 600.0, 96.0),
        "模式切换由车站 BAS 与 FAS 共同确认\n当前保持「正常工况」，按钮和联锁点均可单独绑定\n运行模式下可从底部索引进入其他专业页面",
        10.0,
        TEXT,
        TextAlign::Left,
    );
    page.equipment(
        "control_cabinet",
        "MODE-CP 模式控制柜",
        rect(716.0, 608.0, 148.0, 88.0),
        EquipmentKind::ControlCabinet,
        "MODE-CP",
        bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
    );
    page.polyline(
        "control_bus",
        "模式控制总线",
        &[[790.0, 608.0], [790.0, 580.0]],
        4.0,
        BLUE,
    );

    page.rail_header("模式控制状态", "MODE / INTERLOCK / SCHEDULE");
    page.rail_status("mode", "当前模式", "正常工况 / AUTO", GREEN, 236.0);
    page.rail_status("interlock", "联锁条件", "全部满足", GREEN, 292.0);
    page.rail_lamp(project, "fan", "送风机运行", "bas.supply_fan.run", 348.0);
    page.rail_lamp(
        project,
        "fault",
        "送风机故障",
        "bas.supply_fan.fault",
        404.0,
    );
    page.rail_gauge(
        project,
        "valve",
        "模式执行阀位",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("4 套运行模式\n12 个联锁条件\n正常 / 阻塞 / 火灾 / 夜间");
    page.rail_action("启动 / 停止送风机", fan_action(project));
}

pub(super) fn mode_card(
    page: &mut PageBuilder<'_>,
    suffix: &str,
    title: &str,
    english: &str,
    detail: &str,
    bounds: Rect,
    accent: &str,
    active: bool,
) {
    page.panel(
        &format!("mode.{suffix}"),
        title,
        bounds,
        if active { "#0a2733" } else { "#071825" },
        if active { accent } else { FRAME_SOFT },
        3,
    );
    page.panel(
        &format!("mode.{suffix}.mark"),
        "模式状态条",
        rect(bounds.x, bounds.y, 4.0, bounds.height),
        accent,
        accent,
        4,
    );
    page.text(
        &format!("mode.{suffix}.title"),
        "模式名称",
        rect(bounds.x + 18.0, bounds.y + 18.0, bounds.width - 36.0, 26.0),
        title,
        16.0,
        if active { TEXT } else { MUTED },
        TextAlign::Left,
    );
    page.text(
        &format!("mode.{suffix}.english"),
        "模式英文名",
        rect(bounds.x + 18.0, bounds.y + 48.0, bounds.width - 36.0, 18.0),
        english,
        8.5,
        accent,
        TextAlign::Left,
    );
    page.text(
        &format!("mode.{suffix}.detail"),
        "模式说明",
        rect(bounds.x + 18.0, bounds.y + 78.0, bounds.width - 36.0, 62.0),
        detail,
        9.5,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        &format!("mode.{suffix}.state"),
        "模式状态",
        rect(
            bounds.x + 18.0,
            bounds.y + bounds.height - 30.0,
            bounds.width - 36.0,
            18.0,
        ),
        if active {
            "● 当前运行"
        } else {
            "○ 待命"
        },
        9.0,
        if active { GREEN } else { MUTED },
        TextAlign::Left,
    );
}
