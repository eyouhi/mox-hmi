use super::*;

pub(super) fn escalator_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.panel(
        "floor.upper",
        "站厅层楼板",
        rect(78.0, 226.0, 900.0, 34.0),
        "#0c3045",
        CYAN_SOFT,
        3,
    );
    page.panel(
        "floor.lower",
        "站台层楼板",
        rect(78.0, 630.0, 900.0, 34.0),
        "#0c3045",
        CYAN_SOFT,
        3,
    );
    for (index, x) in [150.0_f32, 390.0, 630.0].into_iter().enumerate() {
        page.polyline(
            &format!("escalator.{index}"),
            "自动扶梯梯路",
            &[[x, 628.0], [x + 170.0, 262.0]],
            10.0,
            "#2fb3cc",
        );
        page.polyline(
            &format!("handrail.{index}"),
            "自动扶梯扶手带",
            &[[x - 8.0, 608.0], [x + 158.0, 246.0]],
            3.0,
            "#70e4ff",
        );
        page.text(
            &format!("label.{index}"),
            "自动扶梯编号",
            rect(x, 664.0, 170.0, 22.0),
            &format!("{}# 自动扶梯 · 站厅 ↔ 站台", index + 1),
            9.0,
            MUTED,
            TextAlign::Center,
        );
    }
    page.equipment(
        "cabinet.1",
        "ESC-CP01 扶梯控制柜",
        rect(860.0, 280.0, 96.0, 150.0),
        EquipmentKind::ControlCabinet,
        "ESC-CP01",
        Vec::new(),
    );
    page.equipment(
        "cabinet.2",
        "ESC-CP02 扶梯控制柜",
        rect(860.0, 464.0, 96.0, 110.0),
        EquipmentKind::ControlCabinet,
        "ESC-CP02",
        Vec::new(),
    );
    page.polyline(
        "evac.arrow",
        "疏散方向",
        &[[118.0, 706.0], [430.0, 706.0]],
        3.0,
        GREEN,
    );
    page.text(
        "evac.label",
        "疏散方向标签",
        rect(118.0, 712.0, 300.0, 18.0),
        "疏散方向 → 站厅出口",
        8.0,
        GREEN,
        TextAlign::Left,
    );
    page.text(
        "note",
        "扶梯运行说明",
        rect(78.0, 174.0, 900.0, 40.0),
        "3 台自动扶梯 · 2 台上行 / 1 台备用 · 变频节能运行",
        11.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("电扶梯运行状态", "ESCALATOR / DRIVE / SAFETY");
    page.rail_status("up", "1# 扶梯", "上行运行 / 0.50 m/s", GREEN, 236.0);
    page.rail_status("down", "2# 扶梯", "下行运行 / 0.50 m/s", CYAN, 292.0);
    page.rail_status("standby", "3# 扶梯", "备用 / 自动唤醒", AMBER, 348.0);
    page.rail_status("safety", "安全回路", "急停与梳齿保护正常", GREEN, 404.0);
    page.rail_summary("3 × 自动扶梯\n2 × 变频驱动柜\n运行方向、故障与急停均可绑定点位");
}

pub(super) fn sensors_body(page: &mut PageBuilder<'_>, project: &ProjectDocument, spec: &PageSpec) {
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
        "room.plant",
        "设备管理用房 / PLANT ROOM",
        rect(398.0, 174.0, 300.0, 250.0),
        ROOM_ALT,
    );
    page.room(
        "room.platform",
        "站台层 / PLATFORM",
        rect(398.0, 436.0, 300.0, 296.0),
        ROOM,
    );
    page.room(
        "room.exit",
        "出入口 / ENTRANCE",
        rect(718.0, 174.0, 308.0, 250.0),
        ROOM,
    );
    page.room(
        "room.shaft",
        "风井 / SHAFT",
        rect(718.0, 436.0, 308.0, 296.0),
        ROOM_ALT,
    );
    for (suffix, location, tag_id, x, y, accent) in [
        (
            "east.co2",
            "站厅东端 · CO₂",
            "bas.station.co2",
            104.0,
            260.0,
            spec.accent,
        ),
        (
            "west.hum",
            "站厅西端 · 湿度",
            "bas.station.humidity",
            104.0,
            520.0,
            CYAN,
        ),
        (
            "plant.temp",
            "设备房 · 送风温度",
            "bas.ahu.supply_temp",
            424.0,
            260.0,
            spec.accent,
        ),
        (
            "platform.co2",
            "站台层 · CO₂",
            "bas.station.co2",
            424.0,
            520.0,
            CYAN,
        ),
        (
            "exit.hum",
            "出入口 · 湿度",
            "bas.station.humidity",
            744.0,
            260.0,
            spec.accent,
        ),
        (
            "shaft.temp",
            "风井 · 送风温度",
            "bas.ahu.supply_temp",
            744.0,
            520.0,
            CYAN,
        ),
    ] {
        page.sensor_tile(
            project,
            &format!("sensor.{suffix}"),
            location,
            tag_id,
            rect(x, y, 246.0, 64.0),
            accent,
        );
    }
    page.polyline(
        "bus",
        "传感器总线",
        &[[100.0, 380.0], [970.0, 380.0]],
        4.0,
        CYAN_SOFT,
    );
    page.polyline(
        "bus.platform",
        "站台传感器支线",
        &[[548.0, 380.0], [548.0, 436.0]],
        3.0,
        CYAN_SOFT,
    );
    page.text(
        "bus.label",
        "传感器总线标签",
        rect(620.0, 386.0, 260.0, 18.0),
        "BACnet / MODBUS SENSOR BUS",
        8.0,
        spec.accent,
        TextAlign::Left,
    );
    page.equipment(
        "gateway",
        "ENV-GW01 环境采集网关",
        rect(866.0, 610.0, 100.0, 70.0),
        EquipmentKind::ControlCabinet,
        "ENV-GW01",
        Vec::new(),
    );

    page.rail_header("环境传感器状态", "TEMPERATURE / HUMIDITY / CO₂");
    page.rail_status("online", "在线传感器", "48 / 48 在线", GREEN, 236.0);
    page.rail_status("bus", "采集总线", "MODBUS RTU / 正常", CYAN, 292.0);
    page.rail_status("calibration", "校准状态", "本月已校准", GREEN, 348.0);
    page.rail_status("alarm", "环境告警", "无越限", AMBER, 404.0);
    page.rail_gauge(
        project,
        "co2",
        "站厅 CO₂ 浓度",
        "bas.station.co2",
        400.0,
        1200.0,
    );
    page.rail_summary("6 类环境测点\n温度 / 湿度 / CO₂ / 压差\n全部节点可选择并重新绑定 Tag");
}

pub(super) fn lighting_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.concourse",
        "站厅公共区 / CONCOURSE",
        rect(78.0, 174.0, 620.0, 250.0),
        ROOM,
    );
    page.room(
        "room.platform",
        "站台公共区 / PLATFORM",
        rect(78.0, 436.0, 620.0, 296.0),
        ROOM_ALT,
    );
    page.room(
        "room.equipment",
        "照明配电间 / LIGHTING PANEL",
        rect(718.0, 174.0, 308.0, 558.0),
        ROOM_ALT,
    );
    for row in 0..2 {
        for column in 0..7 {
            page.panel(
                &format!("light.concourse.{row}.{column}"),
                "站厅照明回路",
                rect(
                    108.0 + column as f32 * 78.0,
                    246.0 + row as f32 * 86.0,
                    46.0,
                    14.0,
                ),
                "#43d8ff",
                "#2a91b3",
                6,
            );
            page.panel(
                &format!("light.platform.{row}.{column}"),
                "站台照明回路",
                rect(
                    108.0 + column as f32 * 78.0,
                    516.0 + row as f32 * 86.0,
                    46.0,
                    14.0,
                ),
                "#ffc857",
                "#a8873c",
                6,
            );
        }
    }
    page.equipment(
        "panel.1",
        "LP-01 照明配电柜",
        rect(746.0, 226.0, 116.0, 180.0),
        EquipmentKind::ControlCabinet,
        "LP-01 / HALL",
        Vec::new(),
    );
    page.equipment(
        "panel.2",
        "LP-02 照明配电柜",
        rect(884.0, 226.0, 116.0, 180.0),
        EquipmentKind::ControlCabinet,
        "LP-02 / PLATFORM",
        Vec::new(),
    );
    page.polyline(
        "bus.concourse",
        "站厅照明母线",
        &[
            [746.0, 300.0],
            [712.0, 300.0],
            [712.0, 220.0],
            [108.0, 220.0],
            [108.0, 246.0],
        ],
        5.0,
        CYAN,
    );
    page.polyline(
        "bus.platform",
        "站台照明母线",
        &[
            [746.0, 360.0],
            [704.0, 360.0],
            [704.0, 490.0],
            [108.0, 490.0],
            [108.0, 516.0],
        ],
        5.0,
        AMBER,
    );
    page.panel(
        "emergency",
        "应急照明集中电源",
        rect(746.0, 470.0, 254.0, 120.0),
        "#0a2232",
        FRAME_SOFT,
        3,
    );
    page.text(
        "emergency.label",
        "应急照明标签",
        rect(760.0, 488.0, 226.0, 60.0),
        "EPS-01 集中电源\n蓄电池 92% · 应急回路 8 路\n切换时间 < 0.25 s",
        10.0,
        GREEN,
        TextAlign::Left,
    );
    page.text(
        "metric",
        "照明负载",
        rect(748.0, 626.0, 250.0, 60.0),
        "站厅调光 62%  /  站台 75%\n功率 18.4 kW · 节能模式",
        9.5,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "note",
        "照明说明",
        rect(96.0, 206.0, 580.0, 18.0),
        "公共区照明按客流与自然光自动调光",
        9.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("照明运行状态", "CONCOURSE / PLATFORM / EMERGENCY");
    page.rail_status("concourse", "站厅照明", "自动调光 / 62%", CYAN, 236.0);
    page.rail_status("platform", "站台照明", "自动调光 / 75%", AMBER, 292.0);
    page.rail_status("emergency", "应急照明", "EPS 正常 / 92%", GREEN, 348.0);
    page.rail_status("fault", "回路故障", "无", GREEN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "环境联动阀位",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("26 个照明回路\n2 × 配电柜 · 1 × EPS\n每个灯带和配电回路均可编辑");
}

pub(super) fn water_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.tank",
        "生活水箱 / WATER TANK",
        rect(78.0, 174.0, 220.0, 370.0),
        ROOM,
    );
    page.room(
        "room.pump",
        "泵房 / PUMP ROOM",
        rect(320.0, 174.0, 340.0, 370.0),
        ROOM_ALT,
    );
    page.room(
        "room.platform",
        "站台给排水 / PLATFORM DRAIN",
        rect(78.0, 560.0, 582.0, 172.0),
        ROOM,
    );
    page.panel(
        "tank",
        "生活水箱",
        rect(104.0, 224.0, 168.0, 270.0),
        "#0b2638",
        CYAN_SOFT,
        4,
    );
    page.panel(
        "tank.level",
        "水箱液位",
        rect(116.0, 278.0, 144.0, 164.0),
        "#1f668f",
        "#4fc3ff",
        5,
    );
    page.text(
        "tank.label",
        "水箱标签",
        rect(118.0, 238.0, 140.0, 30.0),
        "WT-01\n75% · 18.6 m³",
        10.0,
        TEXT,
        TextAlign::Center,
    );
    page.equipment(
        "pump.1",
        "P-01 生活泵",
        rect(350.0, 250.0, 100.0, 84.0),
        EquipmentKind::Pump,
        "P-01",
        bool_color_bindings(project, "bas.chilled_pump.run", "#2ba78f", "#173c3b"),
    );
    page.equipment(
        "pump.2",
        "P-02 排水泵",
        rect(478.0, 250.0, 100.0, 84.0),
        EquipmentKind::Pump,
        "P-02",
        bool_color_bindings(project, "bas.chilled_pump.run", "#2ba78f", "#173c3b"),
    );
    page.equipment(
        "valve",
        "WV-01 给水阀",
        rect(350.0, 386.0, 64.0, 56.0),
        EquipmentKind::Valve,
        "WV-01",
        progress_bindings(project, "bas.ahu.valve.opening"),
    );
    page.equipment(
        "pressure",
        "PT-01 气压罐",
        rect(478.0, 386.0, 120.0, 84.0),
        EquipmentKind::HeatExchanger,
        "PT-01",
        Vec::new(),
    );
    page.equipment(
        "cabinet",
        "给排水控制柜",
        rect(852.0, 248.0, 106.0, 156.0),
        EquipmentKind::ControlCabinet,
        "WP-CP",
        Vec::new(),
    );
    page.polyline(
        "pipe.supply",
        "给水主管",
        &[[238.0, 306.0], [350.0, 306.0], [350.0, 292.0]],
        8.0,
        "#2a91b3",
    );
    page.polyline(
        "pipe.riser",
        "给水立管",
        &[
            [560.0, 306.0],
            [670.0, 306.0],
            [670.0, 700.0],
            [520.0, 700.0],
        ],
        8.0,
        "#2a91b3",
    );
    page.polyline(
        "pipe.drain",
        "排水管",
        &[[150.0, 700.0], [150.0, 760.0], [610.0, 760.0]],
        7.0,
        "#216b9c",
    );
    page.text(
        "label.pump",
        "泵组说明",
        rect(342.0, 448.0, 280.0, 64.0),
        "一用一备 · 自动轮换\n低液位启泵 / 高液位停泵",
        9.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "label.platform",
        "站台排水说明",
        rect(98.0, 580.0, 520.0, 40.0),
        "站台排水沟 · 集水坑 · 区间废水泵",
        9.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("给排水运行状态", "TANK / PUMP / DRAIN");
    page.rail_lamp(
        project,
        "pump.run",
        "生活泵运行",
        "bas.chilled_pump.run",
        236.0,
    );
    page.rail_status("tank", "生活水箱", "75% / 18.6 m³", CYAN, 292.0);
    page.rail_status("pressure", "给水压力", "0.32 MPa / 正常", GREEN, 348.0);
    page.rail_status("drain", "排水泵", "自动 / 集水坑低", GREEN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "给水阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("2 × 给排水泵\n1 × 生活水箱 · 1 × 气压罐\n液位、压力与泵组状态可绑点");
}

pub(super) fn fire_shutter_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.polyline(
        "wall",
        "防火分区墙",
        &[[78.0, 220.0], [966.0, 220.0]],
        3.0,
        FRAME,
    );
    for (index, x) in [130.0_f32, 420.0, 710.0].into_iter().enumerate() {
        page.panel(
            &format!("shutter.{index}.frame"),
            "防火卷帘门框",
            rect(x, 220.0, 160.0, 300.0),
            "#081c2a",
            FRAME_SOFT,
            3,
        );
        for slat in 0..9 {
            page.panel(
                &format!("shutter.{index}.slat.{slat}"),
                "卷帘门帘片",
                rect(x + 10.0, 236.0 + slat as f32 * 30.0, 140.0, 20.0),
                if slat % 2 == 0 { "#17435a" } else { "#12384d" },
                "#2c9dbe",
                6,
            );
        }
        page.text(
            &format!("shutter.{index}.label"),
            "卷帘门标签",
            rect(x, 532.0, 160.0, 22.0),
            &format!("FS-{:02} · 防火分区", index + 1),
            9.0,
            MUTED,
            TextAlign::Center,
        );
    }
    page.equipment(
        "control",
        "FAS 联动控制柜",
        rect(890.0, 250.0, 96.0, 166.0),
        EquipmentKind::ControlCabinet,
        "FAS-CP",
        Vec::new(),
    );
    for (index, x) in [180.0_f32, 470.0, 760.0].into_iter().enumerate() {
        page.panel(
            &format!("detector.{index}"),
            "烟感探测器",
            rect(x, 182.0, 44.0, 18.0),
            "#ffc857",
            "#a8873c",
            6,
        );
    }
    page.polyline(
        "fas.bus",
        "消防联动总线",
        &[[920.0, 220.0], [920.0, 174.0], [180.0, 174.0]],
        3.0,
        AMBER,
    );
    page.text(
        "note",
        "卷帘门说明",
        rect(96.0, 586.0, 800.0, 100.0),
        "3 樘防火卷帘 · 2 步降落 · 烟感与温感联动\n卷帘控制柜、探测器与门体均可单独选择\n点击门体后在 Inspector 绑定开闭状态点位",
        10.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("防火卷帘状态", "SHUTTER / DETECTOR / FAS");
    page.rail_status("shutter", "3 樘卷帘", "全部待命 / 100% 开启", GREEN, 236.0);
    page.rail_status(
        "detector",
        "烟感探测器",
        "3 / 3 在线 · 无火警",
        GREEN,
        292.0,
    );
    page.rail_status("fas", "FAS 联动", "通信正常", CYAN, 348.0);
    page.rail_status("fault", "设备故障", "无", AMBER, 404.0);
    page.rail_gauge(_project, "valve", "卷帘下降比例", "", 0.0, 100.0);
    page.rail_summary("3 × 防火卷帘\n3 × 烟感探测器\nFAS / BAS 双向联锁");
}

pub(super) fn water_meter_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.polyline(
        "pipe.main",
        "远传水表主管",
        &[[88.0, 318.0], [960.0, 318.0]],
        10.0,
        "#2a91b3",
    );
    for row in 0..2 {
        for column in 0..4 {
            let index = row * 4 + column;
            let x = 112.0 + column as f32 * 196.0;
            let y = 214.0 + row as f32 * 236.0;
            page.equipment(
                &format!("meter.{index}"),
                "远传水表",
                rect(x, y, 112.0, 116.0),
                EquipmentKind::ControlCabinet,
                &format!("WM-{:02}", index + 1),
                Vec::new(),
            );
            page.polyline(
                &format!("branch.{index}"),
                "水表支管",
                &[[x + 56.0, 318.0], [x + 56.0, y + 116.0]],
                4.0,
                "#2a91b3",
            );
            page.text(
                &format!("value.{index}"),
                "水表读数",
                rect(x + 6.0, y + 78.0, 100.0, 18.0),
                "0.0 m³/h",
                8.0,
                GREEN,
                TextAlign::Center,
            );
        }
    }
    page.panel(
        "gateway",
        "远传水表网关",
        rect(864.0, 536.0, 100.0, 86.0),
        ROOM_ALT,
        FRAME_SOFT,
        3,
    );
    page.text(
        "gateway.label",
        "水表网关标签",
        rect(872.0, 552.0, 84.0, 54.0),
        "WATER\nGW-01\nLORA",
        9.0,
        GREEN,
        TextAlign::Center,
    );
    page.text(
        "note",
        "水表说明",
        rect(96.0, 692.0, 700.0, 36.0),
        "8 只远传水表 · 4 个计量分区 · 每小时上传累计流量",
        9.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("远传水表状态", "FLOW / TOTAL / PRESSURE");
    page.rail_status("online", "水表在线", "8 / 8 在线", GREEN, 236.0);
    page.rail_status("flow", "瞬时流量", "2.84 m³/h", CYAN, 292.0);
    page.rail_status("today", "今日用水", "42.6 m³", BLUE, 348.0);
    page.rail_status("gateway", "采集网关", "LoRa / 信号良好", GREEN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "主管阀门开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("8 × 远传水表\n4 × 计量分区\n用量与阀门状态均可绑定点位");
}
