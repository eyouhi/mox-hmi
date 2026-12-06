use super::*;

pub(super) fn electric_meter_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.polyline(
        "bus.upper",
        "低压母线",
        &[[88.0, 252.0], [960.0, 252.0]],
        8.0,
        "#5077a8",
    );
    page.polyline(
        "bus.lower",
        "备用母线",
        &[[88.0, 646.0], [960.0, 646.0]],
        6.0,
        "#5077a8",
    );
    for index in 0..6 {
        let x = 108.0 + index as f32 * 144.0;
        page.equipment(
            &format!("meter.{index}"),
            "智能电表",
            rect(x, 294.0, 108.0, 154.0),
            EquipmentKind::ControlCabinet,
            &format!("EM-{:02}", index + 1),
            Vec::new(),
        );
        page.polyline(
            &format!("branch.{index}"),
            "电表支路",
            &[[x + 54.0, 252.0], [x + 54.0, 294.0]],
            3.0,
            "#5077a8",
        );
        page.panel(
            &format!("ct.{index}"),
            "电流互感器",
            rect(x + 34.0, 456.0, 40.0, 26.0),
            "#1d3f5e",
            "#5f9ed1",
            6,
        );
        page.text(
            &format!("value.{index}"),
            "电表读数",
            rect(x + 4.0, 494.0, 100.0, 22.0),
            "32.6 kW",
            8.5,
            BLUE,
            TextAlign::Center,
        );
    }
    page.panel(
        "gateway",
        "电力采集网关",
        rect(100.0, 544.0, 260.0, 76.0),
        ROOM_ALT,
        FRAME_SOFT,
        3,
    );
    page.text(
        "gateway.label",
        "电力网关标签",
        rect(116.0, 558.0, 228.0, 46.0),
        "POWER GW-01 · MODBUS TCP\n24 路电表 · 15 min 冻结",
        9.0,
        BLUE,
        TextAlign::Left,
    );
    page.text(
        "note",
        "电表说明",
        rect(400.0, 554.0, 550.0, 60.0),
        "6 只智能电表 · 电压 / 电流 / 功率 / 累计电量\n每只电表均可单独选择并绑定计量点位",
        9.5,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("智能电表状态", "ENERGY / POWER / METER BUS");
    page.rail_status("online", "电表在线", "6 / 6 在线", GREEN, 236.0);
    page.rail_status("power", "总有功功率", "196.4 kW", BLUE, 292.0);
    page.rail_status("energy", "今日用电", "1,284 kWh", CYAN, 348.0);
    page.rail_status("bus", "采集总线", "MODBUS TCP / 正常", GREEN, 404.0);
    page.rail_gauge(project, "load", "变压器负载率", "", 0.0, 100.0);
    page.rail_summary("6 × 智能电表\n24 × 计量回路\n电压、电流与累计电量可绑点");
}

pub(super) fn fire_power_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.battery",
        "消防电源室 / BATTERY ROOM",
        rect(78.0, 174.0, 500.0, 558.0),
        ROOM,
    );
    page.room(
        "room.distribution",
        "消防配电间 / FIRE POWER ROOM",
        rect(598.0, 174.0, 428.0, 558.0),
        ROOM_ALT,
    );
    for (index, x) in [108.0_f32, 230.0, 352.0].into_iter().enumerate() {
        page.panel(
            &format!("battery.{index}"),
            "蓄电池屏",
            rect(x, 236.0, 96.0, 260.0),
            "#0b2638",
            "#8b6a3c",
            4,
        );
        for cell in 0..4 {
            page.panel(
                &format!("battery.{index}.cell.{cell}"),
                "蓄电池组",
                rect(x + 12.0, 252.0 + cell as f32 * 56.0, 72.0, 40.0),
                "#18354a",
                "#b88b45",
                6,
            );
        }
        page.text(
            &format!("battery.{index}.label"),
            "电池屏标签",
            rect(x, 512.0, 96.0, 40.0),
            &format!("BAT-0{}\n110 V", index + 1),
            8.5,
            AMBER,
            TextAlign::Center,
        );
    }
    page.equipment(
        "ats",
        "ATS 双电源切换柜",
        rect(640.0, 250.0, 130.0, 180.0),
        EquipmentKind::ControlCabinet,
        "ATS-01",
        Vec::new(),
    );
    page.equipment(
        "distribution",
        "消防配电柜",
        rect(824.0, 250.0, 130.0, 180.0),
        EquipmentKind::ControlCabinet,
        "FIRE-DP",
        Vec::new(),
    );
    page.polyline(
        "feed.a",
        "市电 A 路",
        &[[468.0, 320.0], [640.0, 320.0]],
        7.0,
        "#d28f4d",
    );
    page.polyline(
        "feed.b",
        "市电 B 路",
        &[[468.0, 380.0], [640.0, 380.0]],
        7.0,
        "#5077a8",
    );
    page.polyline(
        "feed.load",
        "消防负载母线",
        &[[770.0, 330.0], [824.0, 330.0]],
        7.0,
        "#ff9d66",
    );
    page.text(
        "ats.label",
        "ATS 说明",
        rect(638.0, 446.0, 320.0, 76.0),
        "双电源自动切换 · 切换时间 < 0.5 s\n消防设备优先保障 · 蓄电池浮充",
        9.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "battery.summary",
        "电池摘要",
        rect(108.0, 566.0, 430.0, 86.0),
        "3 组 110 V 消防电源屏\n蓄电池容量 92% · 备电 180 min\n每块电池屏均可独立绑定点位",
        9.5,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "note",
        "消防电源说明",
        rect(640.0, 554.0, 340.0, 72.0),
        "市电 A / B 双路输入\nATS 状态与电池电压实时采集",
        9.0,
        AMBER,
        TextAlign::Left,
    );

    page.rail_header("消防电源状态", "BATTERY / ATS / DISTRIBUTION");
    page.rail_status("battery", "蓄电池组", "3 / 3 正常 · 92%", GREEN, 236.0);
    page.rail_status("ats", "ATS 切换", "市电 A 路供电", CYAN, 292.0);
    page.rail_lamp(project, "ready", "消防电源就绪", "", 348.0);
    page.rail_status("backup", "备电时长", "180 min", AMBER, 404.0);
    page.rail_gauge(project, "voltage", "蓄电池电压", "", 0.0, 100.0);
    page.rail_summary("3 × 消防电源屏\n1 × ATS 双切柜\n市电、电池与负载状态可绑点");
}

pub(super) fn evacuation_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.panel(
        "floor.hall",
        "站厅层平面",
        rect(78.0, 190.0, 860.0, 200.0),
        ROOM,
        FRAME_SOFT,
        3,
    );
    page.panel(
        "floor.platform",
        "站台层平面",
        rect(78.0, 470.0, 860.0, 180.0),
        ROOM_ALT,
        FRAME_SOFT,
        3,
    );
    page.text(
        "floor.hall.label",
        "站厅层标签",
        rect(94.0, 202.0, 220.0, 18.0),
        "L1 · 站厅层",
        9.5,
        CYAN,
        TextAlign::Left,
    );
    page.text(
        "floor.platform.label",
        "站台层标签",
        rect(94.0, 482.0, 220.0, 18.0),
        "L2 · 站台层",
        9.5,
        CYAN,
        TextAlign::Left,
    );
    page.polyline(
        "route.platform",
        "站台疏散路径",
        &[
            [190.0, 560.0],
            [720.0, 560.0],
            [720.0, 350.0],
            [870.0, 350.0],
        ],
        7.0,
        GREEN,
    );
    page.polyline(
        "route.hall",
        "站厅疏散路径",
        &[[350.0, 300.0], [820.0, 300.0], [820.0, 250.0]],
        7.0,
        GREEN,
    );
    page.polyline(
        "stair.1",
        "疏散楼梯 1",
        &[[500.0, 470.0], [580.0, 390.0]],
        6.0,
        "#58f7c4",
    );
    page.polyline(
        "stair.2",
        "疏散楼梯 2",
        &[[650.0, 470.0], [730.0, 390.0]],
        6.0,
        "#58f7c4",
    );
    for (index, x) in [810.0_f32, 860.0].into_iter().enumerate() {
        page.panel(
            &format!("exit.{index}"),
            "疏散出口",
            rect(x, 248.0, 34.0, 72.0),
            "#0b3a35",
            GREEN,
            4,
        );
    }
    page.text(
        "exit.label",
        "出口标签",
        rect(736.0, 168.0, 172.0, 20.0),
        "EXIT → 1 号口 / 2 号口",
        8.5,
        GREEN,
        TextAlign::Right,
    );
    page.panel(
        "assembly",
        "应急集合点",
        rect(100.0, 682.0, 180.0, 48.0),
        "#0b3a35",
        GREEN,
        4,
    );
    page.text(
        "assembly.label",
        "集合点标签",
        rect(112.0, 694.0, 156.0, 20.0),
        "应急集合点 / A-01",
        9.0,
        GREEN,
        TextAlign::Center,
    );
    page.equipment(
        "eps",
        "EPS-CP 应急照明控制柜",
        rect(798.0, 488.0, 124.0, 130.0),
        EquipmentKind::ControlCabinet,
        "EPS-CP",
        Vec::new(),
    );
    page.polyline(
        "eps.feed",
        "应急照明供电",
        &[[798.0, 552.0], [720.0, 552.0], [720.0, 560.0]],
        4.0,
        AMBER,
    );
    page.text(
        "note",
        "疏散说明",
        rect(306.0, 682.0, 630.0, 50.0),
        "站台 → 疏散楼梯 → 站厅 → 地面出口\n绿色路径为当前推荐疏散方向，应急照明自动点亮",
        9.5,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("应急疏散状态", "ROUTE / EXIT / LIGHTING");
    page.rail_status(
        "route",
        "推荐疏散路径",
        "站台 → 站厅 → 2 号口",
        GREEN,
        236.0,
    );
    page.rail_status("exit", "疏散出口", "2 / 2 畅通", GREEN, 292.0);
    page.rail_status("lighting", "应急照明", "EPS 正常 / 92%", CYAN, 348.0);
    page.rail_status("broadcast", "应急广播", "待命 / 分区 4", AMBER, 404.0);
    page.rail_summary("2 条疏散楼梯\n2 个地面出口\n路径、出口与广播均可绑定点位");
}

pub(super) fn vrv_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.outdoor",
        "室外机平台 / OUTDOOR UNITS",
        rect(78.0, 174.0, 430.0, 230.0),
        ROOM_ALT,
    );
    page.room(
        "room.indoor",
        "设备管理用房 / INDOOR UNITS",
        rect(528.0, 174.0, 498.0, 558.0),
        ROOM,
    );
    page.room(
        "room.public",
        "站厅公共区 / CONCOURSE",
        rect(78.0, 432.0, 430.0, 300.0),
        ROOM,
    );
    for index in 0..4 {
        page.equipment(
            &format!("outdoor.{index}"),
            "VRV 室外机",
            rect(104.0 + index as f32 * 94.0, 240.0, 78.0, 106.0),
            EquipmentKind::Fan,
            &format!("VRF-{:02}", index + 1),
            bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b"),
        );
    }
    for index in 0..4 {
        page.equipment(
            &format!("indoor.{index}"),
            "VRV 室内机",
            rect(
                570.0 + (index % 2) as f32 * 190.0,
                260.0 + (index / 2) as f32 * 180.0,
                150.0,
                92.0,
            ),
            EquipmentKind::Ahu,
            &format!("IDU-{:02}", index + 1),
            bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
        );
    }
    page.polyline(
        "refrigerant.loop",
        "冷媒回路",
        &[
            [182.0, 346.0],
            [182.0, 400.0],
            [500.0, 400.0],
            [500.0, 270.0],
            [570.0, 270.0],
        ],
        7.0,
        "#5dd8ff",
    );
    page.polyline(
        "refrigerant.return",
        "冷媒回气",
        &[
            [182.0, 380.0],
            [460.0, 380.0],
            [460.0, 520.0],
            [760.0, 520.0],
            [760.0, 440.0],
        ],
        5.0,
        "#2a91b3",
    );
    page.text(
        "note",
        "VRV 说明",
        rect(104.0, 468.0, 370.0, 100.0),
        "4 台室外机 · 4 台室内机\n冷媒管路与房间负荷联动\n设备与管路全部可编辑",
        10.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "loop.label",
        "冷媒回路标签",
        rect(292.0, 402.0, 240.0, 18.0),
        "REFRIGERANT LOOP / 冷媒环网",
        8.0,
        CYAN,
        TextAlign::Left,
    );

    page.rail_header("VRV 空调状态", "OUTDOOR / INDOOR / REFRIGERANT");
    page.rail_lamp(
        project,
        "vrv.run",
        "VRV 系统运行",
        "bas.supply_fan.run",
        236.0,
    );
    page.rail_status("outdoor", "室外机", "4 / 4 在线", GREEN, 292.0);
    page.rail_status("indoor", "室内机", "4 / 4 运行", CYAN, 348.0);
    page.rail_status("temp", "房间温度", "24.0 °C / 设定 23.5 °C", GREEN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "电子膨胀阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("4 × VRV 室外机\n4 × 室内机\n冷媒回路与房间点位可绑点");
}

pub(super) fn dual_power_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.room(
        "room.a",
        "A 路电源 / SOURCE A",
        rect(78.0, 174.0, 300.0, 558.0),
        ROOM,
    );
    page.room(
        "room.b",
        "B 路电源 / SOURCE B",
        rect(706.0, 174.0, 300.0, 558.0),
        ROOM_ALT,
    );
    page.panel(
        "source.a",
        "A 路进线柜",
        rect(116.0, 248.0, 130.0, 260.0),
        "#0b2638",
        "#8b6a3c",
        4,
    );
    page.panel(
        "source.b",
        "B 路进线柜",
        rect(838.0, 248.0, 130.0, 260.0),
        "#0b2638",
        "#5077a8",
        4,
    );
    page.text(
        "source.a.label",
        "A 路标签",
        rect(128.0, 270.0, 106.0, 90.0),
        "市电 A\n380 V\n50 Hz",
        11.0,
        AMBER,
        TextAlign::Center,
    );
    page.text(
        "source.b.label",
        "B 路标签",
        rect(850.0, 270.0, 106.0, 90.0),
        "市电 B\n380 V\n50 Hz",
        11.0,
        BLUE,
        TextAlign::Center,
    );
    page.equipment(
        "ats",
        "ATS 双切箱",
        rect(430.0, 282.0, 200.0, 190.0),
        EquipmentKind::ControlCabinet,
        "ATS-01",
        Vec::new(),
    );
    page.polyline(
        "line.a",
        "A 路输入",
        &[[246.0, 340.0], [430.0, 340.0]],
        8.0,
        AMBER,
    );
    page.polyline(
        "line.b",
        "B 路输入",
        &[[838.0, 410.0], [630.0, 410.0]],
        8.0,
        BLUE,
    );
    page.polyline(
        "line.load",
        "双切后负载",
        &[
            [630.0, 380.0],
            [746.0, 380.0],
            [746.0, 600.0],
            [500.0, 600.0],
            [500.0, 472.0],
        ],
        7.0,
        VIOLET,
    );
    page.text(
        "ats.label",
        "ATS 状态标签",
        rect(442.0, 320.0, 176.0, 80.0),
        "ATS\n主用 A / 备用 B\n切换 0.32 s",
        10.0,
        VIOLET,
        TextAlign::Center,
    );
    page.panel(
        "load",
        "重要负载母线",
        rect(360.0, 580.0, 280.0, 70.0),
        "#0a2232",
        FRAME_SOFT,
        3,
    );
    page.text(
        "load.label",
        "重要负载标签",
        rect(378.0, 594.0, 244.0, 42.0),
        "消防 / 通信 / 应急照明\n负载率 46% · 三相平衡",
        9.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "note",
        "双切箱说明",
        rect(112.0, 560.0, 240.0, 90.0),
        "双路电源自动切换\n每路电源与切换状态均可绑点",
        9.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("双切电源状态", "SOURCE A / SOURCE B / ATS");
    page.rail_status("a", "A 路电源", "正常 / 380 V", AMBER, 236.0);
    page.rail_status("b", "B 路电源", "备用 / 380 V", BLUE, 292.0);
    page.rail_status("ats", "ATS 状态", "主用 A / 备用 B", VIOLET, 348.0);
    page.rail_status("load", "重要负载", "46% / 三相平衡", GREEN, 404.0);
    page.rail_gauge(_project, "load.gauge", "ATS 负载率", "", 0.0, 100.0);
    page.rail_summary("2 路市电输入\n1 × ATS 双切箱\n电源、切换与负载状态可绑点");
}

pub(super) fn electric_fire_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.room(
        "room.distribution",
        "低压配电室 / DISTRIBUTION",
        rect(78.0, 174.0, 620.0, 340.0),
        ROOM,
    );
    page.room(
        "room.control",
        "消防控制室 / FIRE CONTROL",
        rect(718.0, 174.0, 308.0, 340.0),
        ROOM_ALT,
    );
    page.room(
        "room.cable",
        "电缆夹层 / CABLE TRENCH",
        rect(78.0, 526.0, 948.0, 206.0),
        ROOM_ALT,
    );
    for index in 0..4 {
        let x = 108.0 + index as f32 * 142.0;
        page.equipment(
            &format!("cabinet.{index}"),
            "低压配电柜",
            rect(x, 238.0, 108.0, 180.0),
            EquipmentKind::ControlCabinet,
            &format!("LV-{:02}", index + 1),
            Vec::new(),
        );
        page.panel(
            &format!("detector.{index}"),
            "剩余电流探测器",
            rect(x + 34.0, 448.0, 40.0, 28.0),
            "#ff6478",
            "#9f3c4b",
            6,
        );
    }
    page.equipment(
        "host",
        "电气火灾监控主机",
        rect(750.0, 248.0, 120.0, 190.0),
        EquipmentKind::ControlCabinet,
        "EF-01",
        Vec::new(),
    );
    page.polyline(
        "bus",
        "剩余电流采集总线",
        &[[128.0, 486.0], [810.0, 486.0], [810.0, 438.0]],
        4.0,
        RED,
    );
    page.polyline(
        "cable.1",
        "电缆桥架 1",
        &[[100.0, 606.0], [986.0, 606.0]],
        8.0,
        "#8b6a3c",
    );
    page.polyline(
        "cable.2",
        "电缆桥架 2",
        &[[100.0, 666.0], [986.0, 666.0]],
        6.0,
        "#5077a8",
    );
    page.text(
        "host.label",
        "监控主机标签",
        rect(760.0, 278.0, 100.0, 80.0),
        "EF-01\n32 回路\n无告警",
        9.5,
        RED,
        TextAlign::Center,
    );
    page.text(
        "cable.label",
        "电缆夹层标签",
        rect(100.0, 540.0, 300.0, 18.0),
        "温度 / 剩余电流 / 故障电弧监测",
        8.5,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "note",
        "电气火灾说明",
        rect(100.0, 690.0, 880.0, 28.0),
        "4 台低压柜 · 32 个探测回路 · 报警阈值 300 mA / 70 °C",
        9.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("电气火灾监控", "RESIDUAL CURRENT / TEMPERATURE / ALARM");
    page.rail_status("host", "监控主机", "在线 / 32 回路", GREEN, 236.0);
    page.rail_status("residual", "最大剩余电流", "42 mA / 正常", GREEN, 292.0);
    page.rail_status("temperature", "电缆最高温度", "38.6 °C / 正常", CYAN, 348.0);
    page.rail_status("alarm", "告警事件", "0 条", GREEN, 404.0);
    page.rail_gauge(_project, "risk", "电气火灾风险", "", 0.0, 100.0);
    page.rail_summary("4 × 低压配电柜\n32 × 剩余电流探测器\n探测回路与告警阈值可绑点");
}

pub(super) fn cross_passage_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "tunnel.left",
        "上行区间 / UPPER TUNNEL",
        rect(78.0, 190.0, 260.0, 540.0),
        ROOM,
    );
    page.room(
        "tunnel.right",
        "下行区间 / LOWER TUNNEL",
        rect(786.0, 190.0, 240.0, 540.0),
        ROOM_ALT,
    );
    page.room(
        "passage",
        "旁通道 / CROSS PASSAGE",
        rect(338.0, 250.0, 448.0, 420.0),
        "#071827",
    );
    page.panel(
        "door.left",
        "旁通道门 A",
        rect(376.0, 320.0, 54.0, 260.0),
        "#0f4057",
        "#2c9dbe",
        4,
    );
    page.panel(
        "door.right",
        "旁通道门 B",
        rect(694.0, 320.0, 54.0, 260.0),
        "#0f4057",
        "#2c9dbe",
        4,
    );
    page.polyline(
        "passage.center",
        "旁通道中心线",
        &[[430.0, 620.0], [694.0, 620.0]],
        3.0,
        GREEN,
    );
    page.text(
        "passage.description",
        "旁通道标签",
        rect(430.0, 300.0, 264.0, 50.0),
        "CROSS PASSAGE\n防火门 · 双扇常闭 · 推杠开启",
        9.5,
        TEXT,
        TextAlign::Center,
    );
    page.panel(
        "phone",
        "区间电话",
        rect(552.0, 600.0, 80.0, 60.0),
        "#0a2232",
        FRAME_SOFT,
        4,
    );
    page.text(
        "phone.label",
        "区间电话标签",
        rect(558.0, 614.0, 68.0, 30.0),
        "PHONE\nT-01",
        8.5,
        CYAN,
        TextAlign::Center,
    );
    page.equipment(
        "door_cabinet",
        "旁通道门控制箱",
        rect(558.0, 440.0, 126.0, 120.0),
        EquipmentKind::ControlCabinet,
        "DOOR-CP",
        Vec::new(),
    );
    page.polyline(
        "door_control",
        "门磁控制总线",
        &[[558.0, 500.0], [430.0, 500.0]],
        3.0,
        CYAN,
    );
    page.polyline(
        "rail.upper",
        "上行轨道",
        &[[80.0, 616.0], [338.0, 616.0]],
        5.0,
        "#347fa2",
    );
    page.polyline(
        "rail.lower",
        "下行轨道",
        &[[786.0, 616.0], [1026.0, 616.0]],
        5.0,
        "#347fa2",
    );
    page.text(
        "left.label",
        "上行区间标签",
        rect(100.0, 240.0, 216.0, 40.0),
        "22 号线 · 上行\n往东滩方向",
        9.0,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "right.label",
        "下行区间标签",
        rect(806.0, 240.0, 200.0, 40.0),
        "22 号线 · 下行\n往裕安方向",
        9.0,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "note",
        "旁通道说明",
        rect(78.0, 700.0, 948.0, 32.0),
        "旁通道门常闭 · 区间火灾工况可远程释放 · 门磁、电话和应急照明均接入 BAS",
        9.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("旁通道门状态", "DOOR / PHONE / PRESSURE");
    page.rail_status("door.a", "A 侧防火门", "关闭 / 门磁正常", GREEN, 236.0);
    page.rail_status("door.b", "B 侧防火门", "关闭 / 门磁正常", GREEN, 292.0);
    page.rail_status("passage", "通道压差", "+28 Pa / 正常", CYAN, 348.0);
    page.rail_status("phone", "区间电话", "在线 / 音量正常", AMBER, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "防烟阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("2 樘旁通道防火门\n1 × 区间电话\n门磁、压差与电话状态可绑点");
}

pub(super) fn communication_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.control",
        "车站控制室 / STATION CONTROL",
        rect(78.0, 174.0, 430.0, 260.0),
        ROOM,
    );
    page.room(
        "room.rack",
        "通信设备室 / COMMUNICATION RACK",
        rect(528.0, 174.0, 498.0, 260.0),
        ROOM_ALT,
    );
    page.room(
        "room.platform",
        "站台通信 / PLATFORM COMMUNICATION",
        rect(78.0, 462.0, 620.0, 270.0),
        ROOM,
    );
    page.room(
        "room.antenna",
        "天线 / ANTENNA",
        rect(718.0, 462.0, 308.0, 270.0),
        ROOM_ALT,
    );
    for (index, label) in ["NET-01 / CORE", "NET-02 / RADIO", "NET-03 / CCTV"]
        .into_iter()
        .enumerate()
    {
        page.equipment(
            &format!("rack.{index}"),
            "核心通信机柜",
            rect(556.0 + index as f32 * 120.0, 238.0, 82.0, 150.0),
            EquipmentKind::ControlCabinet,
            label,
            Vec::new(),
        );
    }
    page.panel(
        "operator",
        "行车调度台",
        rect(116.0, 248.0, 300.0, 112.0),
        "#0a2232",
        FRAME_SOFT,
        4,
    );
    page.text(
        "operator.label",
        "调度台标签",
        rect(130.0, 266.0, 272.0, 76.0),
        "OCC 调度 / 车站 ATS\n列车运行图 · 通信状态\nLTE-M 集群 · CCTV",
        9.5,
        TEXT,
        TextAlign::Left,
    );
    page.polyline(
        "backbone",
        "通信骨干环网",
        &[
            [160.0, 432.0],
            [160.0, 420.0],
            [896.0, 420.0],
            [896.0, 238.0],
        ],
        6.0,
        "#78e0ff",
    );
    page.polyline(
        "fiber.platform",
        "站台光纤",
        &[[160.0, 420.0], [160.0, 560.0], [660.0, 560.0]],
        5.0,
        "#2a91b3",
    );
    page.polyline(
        "radio",
        "无线覆盖",
        &[
            [790.0, 500.0],
            [790.0, 590.0],
            [900.0, 590.0],
            [900.0, 500.0],
        ],
        4.0,
        "#78e0ff",
    );
    page.polyline(
        "antenna.line",
        "天线馈线",
        &[[876.0, 700.0], [876.0, 592.0]],
        4.0,
        "#78e0ff",
    );
    page.text(
        "antenna.label",
        "天线标签",
        rect(744.0, 654.0, 256.0, 54.0),
        "LTE-M 室内分布\n天线 12 副 · 覆盖 100%",
        9.0,
        CYAN,
        TextAlign::Center,
    );
    page.text(
        "note",
        "通信说明",
        rect(96.0, 590.0, 560.0, 84.0),
        "传输 / 无线 / 视频监控 / 广播 / 时钟\n通信骨干环网双路由，设备与链路均可编辑",
        9.5,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("通信信号状态", "BACKBONE / RADIO / SIGNAL");
    page.rail_status("backbone", "通信骨干", "双环网 / 正常", GREEN, 236.0);
    page.rail_status("radio", "LTE-M 无线", "24 / 24 基站在线", CYAN, 292.0);
    page.rail_status("cctv", "视频监控", "128 / 128 在线", GREEN, 348.0);
    page.rail_status("signal", "信号 ATS", "通信正常 / 自动", AMBER, 404.0);
    page.rail_gauge(project, "link", "骨干链路负载", "", 0.0, 100.0);
    page.rail_summary("3 × 核心通信机柜\n24 × 无线基站\n链路与设备状态可绑定点位");
}
