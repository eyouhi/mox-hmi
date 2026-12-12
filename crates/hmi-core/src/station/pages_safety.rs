use super::*;

pub(super) fn fas_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.hall",
        "站厅公共区 / CONCOURSE",
        rect(78.0, 174.0, 430.0, 250.0),
        ROOM,
    );
    page.room(
        "room.platform",
        "站台层 / PLATFORM",
        rect(78.0, 436.0, 430.0, 296.0),
        ROOM_ALT,
    );
    page.room(
        "room.plant",
        "消防泵房 / FIRE PUMP ROOM",
        rect(528.0, 174.0, 230.0, 250.0),
        ROOM_ALT,
    );
    page.room(
        "room.control",
        "车控室 / STATION CONTROL",
        rect(778.0, 174.0, 200.0, 250.0),
        ROOM,
    );
    page.room(
        "room.shaft",
        "排烟风井 / SMOKE SHAFT",
        rect(528.0, 436.0, 450.0, 296.0),
        ROOM_ALT,
    );

    // 烟感：站厅与站台各 3 只，按区域报警点变色。
    for (index, x) in [96.0_f32, 250.0, 404.0].into_iter().enumerate() {
        page.equipment(
            &format!("smoke.hall.{index}"),
            "站厅烟感探测器",
            rect(x, 212.0, 64.0, 56.0),
            EquipmentKind::SmokeDetector,
            &format!("SD-0{}", index + 1),
            bool_color_bindings(project, "fas.detector.hall", RED, "#173744"),
        );
        page.equipment(
            &format!("smoke.platform.{index}"),
            "站台烟感探测器",
            rect(x, 474.0, 64.0, 56.0),
            EquipmentKind::SmokeDetector,
            &format!("SD-0{}", index + 4),
            bool_color_bindings(project, "fas.detector.platform", RED, "#173744"),
        );
    }

    // 消防总线：站厅、站台环路经竖向联络接入报警主机。
    page.polyline(
        "bus.hall",
        "站厅消防总线",
        &[[90.0, 290.0], [496.0, 290.0]],
        3.0,
        AMBER,
    );
    page.polyline(
        "bus.platform",
        "站台消防总线",
        &[[90.0, 552.0], [496.0, 552.0]],
        3.0,
        AMBER,
    );
    page.polyline(
        "bus.riser",
        "消防总线竖向联络",
        &[
            [496.0, 290.0],
            [520.0, 290.0],
            [520.0, 552.0],
            [496.0, 552.0],
        ],
        3.0,
        AMBER,
    );
    page.polyline(
        "bus.host",
        "报警主机总线",
        &[[520.0, 400.0], [832.0, 400.0], [832.0, 380.0]],
        3.0,
        AMBER,
    );
    page.text(
        "bus.label",
        "消防总线标签",
        rect(330.0, 272.0, 170.0, 16.0),
        "消防总线 / FIRE LOOP",
        8.0,
        AMBER,
        TextAlign::Left,
    );

    // 手报与消火栓：站厅、站台各一组。
    page.equipment(
        "mcp.hall",
        "站厅手动报警按钮",
        rect(110.0, 318.0, 72.0, 64.0),
        EquipmentKind::ManualCallPoint,
        "MCP-01",
        bool_color_bindings(project, "fas.mcp.hall", RED, "#173744"),
    );
    page.equipment(
        "mcp.platform",
        "站台手动报警按钮",
        rect(110.0, 580.0, 72.0, 64.0),
        EquipmentKind::ManualCallPoint,
        "MCP-02",
        bool_color_bindings(project, "fas.mcp.platform", RED, "#173744"),
    );
    page.equipment(
        "hydrant.hall",
        "站厅消火栓",
        rect(250.0, 310.0, 76.0, 88.0),
        EquipmentKind::FireHydrant,
        "FH-01",
        Vec::new(),
    );
    page.equipment(
        "hydrant.platform",
        "站台消火栓",
        rect(250.0, 574.0, 76.0, 88.0),
        EquipmentKind::FireHydrant,
        "FH-02",
        Vec::new(),
    );

    // 消防给水：泵房出水管经站厅消火栓，再下供站台消火栓。
    page.polyline(
        "pipe.fire",
        "消防给水主管",
        &[[593.0, 314.0], [593.0, 354.0], [326.0, 354.0]],
        6.0,
        "#c2504a",
    );
    page.polyline(
        "pipe.branch",
        "站台消火栓支管",
        &[[486.0, 354.0], [486.0, 618.0], [326.0, 618.0]],
        5.0,
        "#c2504a",
    );
    page.text(
        "pipe.label",
        "消防给水管标签",
        rect(340.0, 360.0, 140.0, 16.0),
        "消防给水 / FIRE MAIN",
        8.0,
        "#e58a84",
        TextAlign::Left,
    );

    // 消防泵、报警主机、联动柜与排烟系统。
    for (index, x) in [548.0_f32, 656.0].into_iter().enumerate() {
        page.equipment(
            &format!("pump.{index}"),
            "消防泵",
            rect(x, 230.0, 90.0, 84.0),
            EquipmentKind::Pump,
            &format!("FP-0{}", index + 1),
            bool_color_bindings(project, "fas.pump.run", "#2b8f89", "#173b3d"),
        );
    }
    page.text(
        "plant.note",
        "泵房说明",
        rect(610.0, 322.0, 140.0, 28.0),
        "消防泵 ×2 · 一用一备\n消火栓与喷淋共用给水",
        8.0,
        MUTED,
        TextAlign::Left,
    );
    page.equipment(
        "host",
        "FAS-01 火灾报警主机",
        rect(792.0, 230.0, 80.0, 150.0),
        EquipmentKind::ControlCabinet,
        "FAS-01",
        bool_color_bindings(project, "fas.fire_alarm", "#a8322c", "#173744"),
    );
    page.equipment(
        "linkage",
        "FAS-02 联动控制柜",
        rect(886.0, 230.0, 80.0, 150.0),
        EquipmentKind::ControlCabinet,
        "FAS-02",
        bool_color_bindings(project, "fas.linkage.active", "#c98a2c", "#173744"),
    );
    page.text(
        "control.note",
        "车控室说明",
        rect(846.0, 386.0, 124.0, 32.0),
        "报警主机 + 联动柜\n火警确认后自动联动",
        8.0,
        MUTED,
        TextAlign::Left,
    );
    page.equipment(
        "smoke.fan",
        "SEF-01 排烟风机",
        rect(560.0, 500.0, 110.0, 110.0),
        EquipmentKind::Fan,
        "SEF-01",
        bool_color_bindings(project, "fas.linkage.active", "#2aa38f", "#173c3b"),
    );
    page.equipment(
        "smoke.valve",
        "SEF-V 排烟防火阀",
        rect(720.0, 527.0, 64.0, 56.0),
        EquipmentKind::Valve,
        "SEF-V",
        progress_bindings(project, "bas.ahu.valve.opening"),
    );
    page.polyline(
        "duct.fan",
        "排烟风机出口风管",
        &[[670.0, 555.0], [720.0, 555.0]],
        10.0,
        "#2d6d77",
    );
    page.polyline(
        "duct.outlet",
        "排烟风井风管",
        &[[784.0, 555.0], [962.0, 555.0]],
        10.0,
        "#2d6d77",
    );
    page.text(
        "duct.label",
        "排烟风管标签",
        rect(800.0, 566.0, 160.0, 16.0),
        "排烟风管 / SMOKE DUCT",
        8.0,
        CYAN,
        TextAlign::Left,
    );
    page.text(
        "hall.note",
        "站厅说明",
        rect(96.0, 402.0, 400.0, 16.0),
        "站厅：烟感 ×3 · 手报 ×1 · 消火栓 ×1",
        8.0,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "platform.note",
        "站台说明",
        rect(96.0, 684.0, 400.0, 36.0),
        "站台：烟感 ×3 · 手报 ×1 · 消火栓 ×1\n消防总线环形敷设，任意探测器报警触发联动",
        8.5,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("火灾报警状态", "FIRE ALARM / DETECTOR / LINKAGE");
    page.signal(
        project,
        "rail.fire",
        "火警",
        "fas.fire_alarm",
        rect(1080.0, 236.0, 438.0, 48.0),
        RED,
        "#31424b",
    );
    page.rail_status(
        "detector",
        "烟感探测器",
        "6 / 6 在线 · 无火警",
        GREEN,
        292.0,
    );
    page.rail_status("hydrant", "消火栓", "2 / 2 正常 · 压力正常", CYAN, 348.0);
    page.rail_lamp(project, "pump", "消防泵运行", "fas.pump.run", 404.0);
    page.rail_gauge(
        project,
        "pressure",
        "消火栓压力",
        "fas.hydrant.pressure",
        0.0,
        1.0,
    );
    page.rail_summary(
        "6 × 烟感 · 2 × 手报 · 2 × 消火栓\n2 × 消防泵 · 1 × 排烟风机\n探测器、手报与泵组均可绑定点位",
    );
    page.rail_action("启动 / 停止消防泵", toggle_action(project, "fas.pump.run"));
}

pub(super) fn ibp_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    const MODULES: [(&str, &str); 12] = [
        ("emergency_stop", "紧急停车"),
        ("train_hold", "扣车"),
        ("power_cut", "接触网断电"),
        ("tunnel_vent", "隧道通风"),
        ("smoke_exhaust", "车站排烟"),
        ("psd_open", "屏蔽门开启"),
        ("gate_release", "闸机释放"),
        ("pa_start", "应急广播"),
        ("lighting_force", "照明强启"),
        ("lift_down", "电梯迫降"),
        ("shutter_down", "卷帘降落"),
        ("fire_linkage", "消防联动"),
    ];

    page.panel(
        "console",
        "IBP 盘体",
        rect(78.0, 174.0, 900.0, 478.0),
        "#071622",
        FRAME,
        3,
    );
    page.text(
        "console.title",
        "盘面标题",
        rect(98.0, 184.0, 520.0, 20.0),
        "IBP 综合后备盘 / INTEGRATED BACKUP PANEL",
        11.0,
        AMBER,
        TextAlign::Left,
    );
    page.text(
        "console.note",
        "盘面说明",
        rect(640.0, 186.0, 320.0, 18.0),
        "后备模式下盘面按钮直接作用于现场设备",
        8.5,
        MUTED,
        TextAlign::Right,
    );

    // 12 个后备按钮模块：名称、命令反馈灯和执行按钮。
    for (index, (key, name)) in MODULES.into_iter().enumerate() {
        let column = index % 3;
        let row = index / 3;
        let x = 98.0 + column as f32 * 286.0;
        let y = 214.0 + row as f32 * 108.0;
        let tag_id = format!("ibp.{key}");
        page.panel(
            &format!("module.{key}"),
            name,
            rect(x, y, 270.0, 96.0),
            CARD,
            FRAME_SOFT,
            5,
        );
        page.text(
            &format!("module.{key}.index"),
            "模块编号",
            rect(x + 12.0, y + 8.0, 30.0, 16.0),
            &format!("{:02}", index + 1),
            9.0,
            AMBER,
            TextAlign::Left,
        );
        page.text(
            &format!("module.{key}.name"),
            "模块名称",
            rect(x + 44.0, y + 6.0, 190.0, 20.0),
            name,
            11.5,
            TEXT,
            TextAlign::Left,
        );
        page.signal(
            project,
            &format!("module.{key}.lamp"),
            "命令反馈",
            &tag_id,
            rect(x + 12.0, y + 36.0, 130.0, 44.0),
            AMBER,
            "#31424b",
        );
        if let Some(action) = toggle_action(project, &tag_id) {
            page.button(
                &format!("module.{key}.button"),
                "执行",
                action,
                rect(x + 152.0, y + 36.0, 106.0, 44.0),
            );
        }
    }

    page.equipment(
        "cabinet",
        "IBP-CP 后备盘控制柜",
        rect(98.0, 662.0, 90.0, 68.0),
        EquipmentKind::ControlCabinet,
        "IBP-CP",
        Vec::new(),
    );
    page.polyline(
        "bus",
        "IBP 通信总线",
        &[[188.0, 696.0], [940.0, 696.0]],
        4.0,
        BLUE,
    );
    page.text(
        "bus.note",
        "盘面说明",
        rect(200.0, 664.0, 740.0, 22.0),
        "盘面 12 个后备按钮 · 反馈灯与按钮均可单独选择并在 Inspector 绑定点位",
        9.0,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "bus.label",
        "IBP 总线标签",
        rect(200.0, 702.0, 320.0, 16.0),
        "IBP BUS / 硬线后备控制",
        8.0,
        BLUE,
        TextAlign::Left,
    );

    page.rail_header("IBP 后备盘状态", "BACKUP PANEL / COMMAND / FEEDBACK");
    page.signal(
        project,
        "rail.estop",
        "紧急停车",
        "ibp.emergency_stop",
        rect(1080.0, 236.0, 438.0, 48.0),
        RED,
        "#31424b",
    );
    page.signal(
        project,
        "rail.hold",
        "扣车",
        "ibp.train_hold",
        rect(1080.0, 292.0, 438.0, 48.0),
        AMBER,
        "#31424b",
    );
    page.signal(
        project,
        "rail.power",
        "接触网断电",
        "ibp.power_cut",
        rect(1080.0, 348.0, 438.0, 48.0),
        AMBER,
        "#31424b",
    );
    page.rail_status("mode", "后备模式", "待命 / 盘面授权", GREEN, 404.0);
    page.rail_gauge(
        project,
        "capacity",
        "后备电源容量",
        "ibp.power.capacity",
        0.0,
        100.0,
    );
    page.rail_summary("12 × 后备按钮\n紧急停车 / 扣车 / 断电 / 通风\n按钮与反馈灯均可绑定点位");
    page.rail_action("紧急停车", toggle_action(project, "ibp.emergency_stop"));
}

pub(super) fn afc_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.unpaid",
        "非付费区 / UNPAID AREA",
        rect(78.0, 174.0, 900.0, 150.0),
        ROOM,
    );
    page.room(
        "room.paid",
        "付费区 / PAID AREA",
        rect(78.0, 408.0, 900.0, 160.0),
        ROOM_ALT,
    );
    page.room(
        "room.center",
        "客服中心 / SERVICE CENTER",
        rect(78.0, 580.0, 300.0, 152.0),
        ROOM,
    );
    page.room(
        "room.equipment",
        "AFC 设备室 / AFC EQUIPMENT ROOM",
        rect(398.0, 580.0, 580.0, 152.0),
        ROOM_ALT,
    );

    // 自动售票机与客流显示。
    for index in 0..4 {
        page.equipment(
            &format!("tvm.{index}"),
            "自动售票机",
            rect(100.0 + index as f32 * 120.0, 206.0, 90.0, 108.0),
            EquipmentKind::ControlCabinet,
            &format!("TVM-0{}", index + 1),
            Vec::new(),
        );
    }
    for (suffix, title, tag_id, x) in [
        ("in", "进站客流 / IN", "afc.flow.in", 620.0_f32),
        ("out", "出站客流 / OUT", "afc.flow.out", 800.0),
    ] {
        page.panel(
            &format!("flow.{suffix}"),
            "客流显示",
            rect(x, 206.0, 160.0, 108.0),
            CARD,
            FRAME_SOFT,
            5,
        );
        page.text(
            &format!("flow.{suffix}.label"),
            "客流标题",
            rect(x + 12.0, 214.0, 136.0, 18.0),
            title,
            9.0,
            MUTED,
            TextAlign::Left,
        );
        page.push(
            &format!("flow.{suffix}.value"),
            "客流实时值",
            rect(x + 12.0, 240.0, 136.0, 56.0),
            30,
            Widget2D::Label {
                text: "--".into(),
                font_size: 22.0,
                color: hx(VIOLET),
                align: TextAlign::Left,
            },
            text_bindings(project, tag_id),
        );
    }

    // 闸机阵列：进站 4 台、出站 4 台，中间是付费区围栏。
    for index in 0..4 {
        page.equipment(
            &format!("gate.in.{index}"),
            "进站闸机",
            rect(150.0 + index as f32 * 100.0, 332.0, 84.0, 68.0),
            EquipmentKind::Turnstile,
            &format!("AGM-0{}", index + 1),
            bool_color_bindings(project, "afc.gate.in.open", "#2aa38f", "#173c3b"),
        );
        page.equipment(
            &format!("gate.out.{index}"),
            "出站闸机",
            rect(580.0 + index as f32 * 100.0, 332.0, 84.0, 68.0),
            EquipmentKind::Turnstile,
            &format!("AGM-0{}", index + 5),
            bool_color_bindings(project, "afc.gate.out.open", "#2aa38f", "#173c3b"),
        );
    }
    page.polyline(
        "fence",
        "付费区围栏",
        &[[84.0, 366.0], [972.0, 366.0]],
        3.0,
        CYAN_SOFT,
    );
    page.text(
        "gate.in.label",
        "进站闸机标签",
        rect(150.0, 412.0, 384.0, 16.0),
        "进站闸机 ×4 · 扫码 / 刷卡通行",
        8.5,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "gate.out.label",
        "出站闸机标签",
        rect(580.0, 412.0, 384.0, 16.0),
        "出站闸机 ×4 · 回收单程票",
        8.5,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "paid.note",
        "付费区说明",
        rect(100.0, 500.0, 400.0, 50.0),
        "付费区：闸机通行、TVM 售票与客服中心业务\n闸机、TVM 与车站计算机均可单独选择并绑定点位",
        9.5,
        TEXT,
        TextAlign::Left,
    );

    // 客服中心与 AFC 设备室。
    page.panel(
        "desk",
        "客服中心台面",
        rect(100.0, 616.0, 256.0, 70.0),
        CARD,
        FRAME_SOFT,
        5,
    );
    page.text(
        "desk.label",
        "客服中心说明",
        rect(112.0, 626.0, 232.0, 50.0),
        "票务处理 · 异常处理 · 票卡查询",
        9.5,
        TEXT,
        TextAlign::Center,
    );
    page.equipment(
        "sc",
        "SC-01 车站计算机",
        rect(430.0, 612.0, 90.0, 104.0),
        EquipmentKind::ControlCabinet,
        "SC-01",
        bool_color_bindings(project, "afc.sc.online", "#2b8ba8", "#173744"),
    );
    page.equipment(
        "net",
        "AFC-NET 通信柜",
        rect(860.0, 612.0, 90.0, 104.0),
        EquipmentKind::ControlCabinet,
        "AFC-NET",
        Vec::new(),
    );
    page.polyline(
        "bus.gate",
        "闸机通信总线",
        &[
            [534.0, 400.0],
            [534.0, 574.0],
            [905.0, 574.0],
            [905.0, 612.0],
        ],
        3.0,
        BLUE,
    );
    page.polyline(
        "bus.sc",
        "车站计算机总线",
        &[[520.0, 664.0], [860.0, 664.0]],
        3.0,
        BLUE,
    );
    page.text(
        "bus.label",
        "AFC 总线标签",
        rect(600.0, 670.0, 240.0, 16.0),
        "AFC BUS / 闸机 · TVM · SC",
        8.0,
        BLUE,
        TextAlign::Left,
    );

    page.rail_header("AFC 设备状态", "GATE / TVM / PASSENGER FLOW");
    page.rail_lamp(project, "gate.in", "进站闸机", "afc.gate.in.open", 236.0);
    page.rail_lamp(project, "gate.out", "出站闸机", "afc.gate.out.open", 292.0);
    page.rail_lamp(project, "sc", "车站计算机", "afc.sc.online", 348.0);
    page.rail_status("tvm", "自动售票机", "4 / 4 在线", CYAN, 404.0);
    page.rail_gauge(project, "flow", "进站客流", "afc.flow.in", 0.0, 120.0);
    page.rail_summary(
        "8 × 检票闸机 · 4 × 自动售票机\n1 × 车站计算机 · 1 × 通信柜\n闸机、TVM 与客流均可绑定点位",
    );
    page.rail_action(
        "开放 / 关闭进站闸机",
        toggle_action(project, "afc.gate.in.open"),
    );
}
