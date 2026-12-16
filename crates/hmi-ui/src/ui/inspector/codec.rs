use super::*;

pub(super) fn format_points(points: &[[f32; 2]]) -> String {
    points
        .iter()
        .map(|point| format!("{},{}", format_number(point[0]), format_number(point[1])))
        .collect::<Vec<_>>()
        .join(";")
}

pub(super) fn parse_points(value: &str) -> Result<Vec<[f32; 2]>, String> {
    let mut points = Vec::new();
    for pair in value.split(';') {
        let pair = pair.trim();
        if pair.is_empty() {
            continue;
        }
        let mut values = pair.split(',');
        let x = values
            .next()
            .ok_or_else(|| "折点格式应为 x,y;x,y".to_string())?
            .trim()
            .parse::<f32>()
            .map_err(|_| "折点 X 不是数值".to_string())?;
        let y = values
            .next()
            .ok_or_else(|| "折点格式应为 x,y;x,y".to_string())?
            .trim()
            .parse::<f32>()
            .map_err(|_| "折点 Y 不是数值".to_string())?;
        if !x.is_finite() || !y.is_finite() {
            return Err("折点必须是有限数值".to_string());
        }
        points.push([x, y]);
    }
    if points.len() < 2 {
        return Err("管线至少需要两个折点".to_string());
    }
    Ok(points)
}

pub(super) fn text_align_value(align: TextAlign) -> &'static str {
    match align {
        TextAlign::Left => "left",
        TextAlign::Center => "center",
        TextAlign::Right => "right",
    }
}

pub(super) fn parse_text_align(value: &str) -> TextAlign {
    match value {
        "center" => TextAlign::Center,
        "right" => TextAlign::Right,
        _ => TextAlign::Left,
    }
}

pub(super) fn equipment_value(equipment: EquipmentKind) -> &'static str {
    match equipment {
        EquipmentKind::Fan => "fan",
        EquipmentKind::Pump => "pump",
        EquipmentKind::Ahu => "ahu",
        EquipmentKind::Valve => "valve",
        EquipmentKind::Chiller => "chiller",
        EquipmentKind::CoolingTower => "cooling-tower",
        EquipmentKind::HeatExchanger => "heat-exchanger",
        EquipmentKind::ControlCabinet => "control-cabinet",
        EquipmentKind::SmokeDetector => "smoke-detector",
        EquipmentKind::ManualCallPoint => "manual-call-point",
        EquipmentKind::FireHydrant => "fire-hydrant",
        EquipmentKind::Turnstile => "turnstile",
        EquipmentKind::AirCurtain => "air-curtain",
        EquipmentKind::PrecisionAc => "precision-ac",
        EquipmentKind::WaterTank => "water-tank",
        EquipmentKind::Transformer => "transformer",
    }
}

pub(super) fn backdrop_value(style: BackdropStyle) -> &'static str {
    match style {
        BackdropStyle::TechnicalGrid => "technical_grid",
        BackdropStyle::StationSection => "station_section",
        BackdropStyle::HvacSchematic => "hvac_schematic",
        BackdropStyle::EquipmentPlan => "equipment_plan",
    }
}

pub(super) fn parse_backdrop(value: &str) -> BackdropStyle {
    match value {
        "station_section" => BackdropStyle::StationSection,
        "hvac_schematic" => BackdropStyle::HvacSchematic,
        "equipment_plan" => BackdropStyle::EquipmentPlan,
        _ => BackdropStyle::TechnicalGrid,
    }
}

pub(super) fn parse_equipment(value: &str) -> EquipmentKind {
    match value {
        "pump" => EquipmentKind::Pump,
        "ahu" => EquipmentKind::Ahu,
        "valve" => EquipmentKind::Valve,
        "chiller" => EquipmentKind::Chiller,
        "cooling-tower" => EquipmentKind::CoolingTower,
        "heat-exchanger" => EquipmentKind::HeatExchanger,
        "control-cabinet" => EquipmentKind::ControlCabinet,
        "smoke-detector" => EquipmentKind::SmokeDetector,
        "manual-call-point" => EquipmentKind::ManualCallPoint,
        "fire-hydrant" => EquipmentKind::FireHydrant,
        "turnstile" => EquipmentKind::Turnstile,
        "air-curtain" => EquipmentKind::AirCurtain,
        "precision-ac" => EquipmentKind::PrecisionAc,
        "water-tank" => EquipmentKind::WaterTank,
        "transformer" => EquipmentKind::Transformer,
        _ => EquipmentKind::Fan,
    }
}
