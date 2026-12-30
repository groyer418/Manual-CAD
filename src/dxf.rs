//! DXF（ASCII）の読み書き。
//! レイヤー名・色（ACI＋TrueColor 420）・線種を保持する。
//! 対応要素: LINE / CIRCLE / ARC / XLINE / DIMENSION / LWPOLYLINE / POLYLINE。

use crate::{Entity, EntityKind, LayerDef, LineType, Vec2};

fn linetype_name(lt: LineType) -> &'static str {
    match lt {
        LineType::Solid => "CONTINUOUS",
        LineType::Dashed => "DASHED",
        LineType::Center => "CENTER",
        LineType::Phantom => "PHANTOM",
        LineType::Dotted => "DOT",
        LineType::LongDashed => "LONGDASH",
    }
}

fn linetype_from_name(name: &str) -> LineType {
    match name.to_ascii_uppercase().as_str() {
        "DASHED" | "HIDDEN" | "HIDDEN2" => LineType::Dashed,
        "CENTER" | "CENTER2" => LineType::Center,
        "PHANTOM" | "PHANTOM2" => LineType::Phantom,
        "DOT" | "DOTTED" => LineType::Dotted,
        "LONGDASH" | "LONG_DASH" => LineType::LongDashed,
        _ => LineType::Solid,
    }
}

/// AutoCAD Color Index 全255色。最近傍で選ぶ。
const ACI_RGB: [[u8; 3]; 255] = [[255,0,0],[255,255,0],[0,255,0],[0,255,255],[0,0,255],[255,0,255],[255,255,255],[128,128,128],[192,192,192],[255,0,0],[255,127,127],[165,0,0],[165,82,82],[127,0,0],[127,63,63],[76,0,0],[76,38,38],[38,0,0],[38,19,19],[255,63,0],[255,159,127],[165,41,0],[165,103,82],[127,31,0],[127,79,63],[76,19,0],[76,47,38],[38,9,0],[38,23,19],[255,127,0],[255,191,127],[165,82,0],[165,124,82],[127,63,0],[127,95,63],[76,38,0],[76,57,38],[38,19,0],[38,28,19],[255,191,0],[255,223,127],[165,124,0],[165,145,82],[127,95,0],[127,111,63],[76,57,0],[76,66,38],[38,28,0],[38,33,19],[255,255,0],[255,255,127],[165,165,0],[165,165,82],[127,127,0],[127,127,63],[76,76,0],[76,76,38],[38,38,0],[38,38,19],[191,255,0],[223,255,127],[124,165,0],[145,165,82],[95,127,0],[111,127,63],[57,76,0],[66,76,38],[28,38,0],[33,38,19],[127,255,0],[191,255,127],[82,165,0],[124,165,82],[63,127,0],[95,127,63],[38,76,0],[57,76,38],[19,38,0],[28,38,19],[63,255,0],[159,255,127],[41,165,0],[103,165,82],[31,127,0],[79,127,63],[19,76,0],[47,76,38],[9,38,0],[23,38,19],[0,255,0],[127,255,127],[0,165,0],[82,165,82],[0,127,0],[63,127,63],[0,76,0],[38,76,38],[0,38,0],[19,38,19],[0,255,63],[127,255,159],[0,165,41],[82,165,103],[0,127,31],[63,127,79],[0,76,19],[38,76,47],[0,38,9],[19,88,23],[0,255,127],[127,255,191],[0,165,82],[82,165,124],[0,127,63],[63,127,95],[0,76,38],[38,76,57],[0,38,19],[19,88,28],[0,255,191],[127,255,223],[0,165,124],[82,165,145],[0,127,95],[63,127,111],[0,76,57],[38,76,66],[0,38,28],[19,88,88],[0,255,255],[127,255,255],[0,165,165],[82,165,165],[0,127,127],[63,127,127],[0,76,76],[38,76,76],[0,38,38],[19,88,88],[0,191,255],[127,223,255],[0,124,165],[82,145,165],[0,95,127],[63,111,127],[0,57,76],[38,66,126],[0,28,38],[19,88,88],[0,127,255],[127,191,255],[0,82,165],[82,124,165],[0,63,127],[63,95,127],[0,38,76],[38,57,126],[0,19,38],[19,28,88],[0,63,255],[127,159,255],[0,41,165],[82,103,165],[0,31,127],[63,79,127],[0,19,76],[38,47,126],[0,9,38],[19,23,88],[0,0,255],[127,127,255],[0,0,165],[82,82,165],[0,0,127],[63,63,127],[0,0,76],[38,38,126],[0,0,38],[19,19,88],[63,0,255],[159,127,255],[41,0,165],[103,82,165],[31,0,127],[79,63,127],[19,0,76],[47,38,126],[9,0,38],[23,19,88],[127,0,255],[191,127,255],[82,0,165],[124,82,165],[63,0,127],[95,63,127],[38,0,76],[57,38,126],[19,0,38],[28,19,88],[191,0,255],[223,127,255],[124,0,165],[145,82,165],[95,0,127],[111,63,127],[57,0,76],[66,38,76],[28,0,38],[88,19,88],[255,0,255],[255,127,255],[165,0,165],[165,82,165],[127,0,127],[127,63,127],[76,0,76],[76,38,76],[38,0,38],[88,19,88],[255,0,191],[255,127,223],[165,0,124],[165,82,145],[127,0,95],[127,63,111],[76,0,57],[76,38,66],[38,0,28],[88,19,88],[255,0,127],[255,127,191],[165,0,82],[165,82,124],[127,0,63],[127,63,95],[76,0,38],[76,38,57],[38,0,19],[88,19,28],[255,0,63],[255,127,159],[165,0,41],[165,82,103],[127,0,31],[127,63,79],[76,0,19],[76,38,47],[38,0,9],[88,19,23],[0,0,0],[101,101,101],[102,102,102],[153,153,153],[204,204,204],[255,255,255]];

fn rgb_to_aci(rgb: [u8; 3]) -> i32 {
    ACI_RGB.iter().enumerate()
        .min_by_key(|(_, c)| {
            let dr = rgb[0] as i32 - c[0] as i32;
            let dg = rgb[1] as i32 - c[1] as i32;
            let db = rgb[2] as i32 - c[2] as i32;
            dr * dr + dg * dg + db * db
        })
        .map(|(i, _)| i as i32 + 1)
        .unwrap_or(7)
}

fn aci_to_rgb(code: i32) -> [u8; 3] {
    let code = code.abs();
    if (1..=255).contains(&code) { ACI_RGB[(code - 1) as usize] } else { [200, 200, 200] }
}

fn pack_true_color(rgb: [u8; 3]) -> i32 {
    ((rgb[0] as i32) << 16) | ((rgb[1] as i32) << 8) | rgb[2] as i32
}

fn unpack_true_color(v: i32) -> [u8; 3] {
    [((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8]
}

struct DxfWriter {
    out: String,
}

impl DxfWriter {
    fn pair(&mut self, code: i32, value: &str) {
        self.out.push_str(&format!("{code}\n{value}\n"));
    }
    fn f(&mut self, code: i32, value: f64) {
        self.pair(code, &format!("{value:.6}"));
    }
    fn i(&mut self, code: i32, value: i32) {
        self.pair(code, &value.to_string());
    }
}

pub fn write_dxf(layers: &[LayerDef], entities: &[Entity]) -> String {
    // 互換性優先でR12形式（AC1009）で書く。
    // R2000形式はハンドル・サブクラス・BLOCK/DIMSTYLE等の必須要素が多く、
    // 欠けると他CAD（Jw_cad等）が開けない。R12なら最小構成で確実に開ける。
    // 代償: TrueColor(420)は書けずACI近似色になる。寸法は線分＋文字に分解する。
    let mut w = DxfWriter { out: String::new() };
    w.pair(0, "SECTION");
    w.pair(2, "HEADER");
    w.pair(9, "$ACADVER");
    w.pair(1, "AC1009");
    w.pair(9, "$INSUNITS");
    w.i(70, 4); // mm
    w.pair(0, "ENDSEC");

    // TABLES: LTYPE + LAYER + STYLE
    w.pair(0, "SECTION");
    w.pair(2, "TABLES");
    w.pair(0, "TABLE");
    w.pair(2, "LTYPE");
    w.i(70, LineType::ALL.len() as i32);
    for lt in LineType::ALL {
        w.pair(0, "LTYPE");
        w.pair(2, linetype_name(lt));
        w.i(70, 0);
        w.pair(3, match lt {
            LineType::Solid => "Solid line",
            LineType::Dashed => "Dashed __ __ __",
            LineType::Center => "Center ____ _ ____",
            LineType::Phantom => "Phantom ____ _ _ ____",
            LineType::Dotted => "Dot . . . .",
            LineType::LongDashed => "Long dash ______ __",
        });
        w.i(72, 65);
        let pattern: &[f64] = match lt {
            LineType::Solid => &[],
            LineType::Dashed => &[7.0, -3.5],
            LineType::Center => &[18.0, -3.0, 3.5, -3.0],
            LineType::Phantom => &[18.0, -3.0, 3.5, -3.0, 3.5, -3.0],
            LineType::Dotted => &[0.0, -3.0],
            LineType::LongDashed => &[14.0, -4.0],
        };
        w.i(73, pattern.len() as i32);
        w.f(40, pattern.iter().map(|v| v.abs()).sum());
        for v in pattern {
            w.f(49, *v);
        }
    }
    w.pair(0, "ENDTAB");

    w.pair(0, "TABLE");
    w.pair(2, "LAYER");
    w.i(70, layers.len() as i32);
    for l in layers {
        w.pair(0, "LAYER");
        w.pair(2, &l.name);
        w.i(70, if l.locked { 4 } else { 0 });
        let aci = rgb_to_aci(l.color);
        w.i(62, if l.visible { aci } else { -aci });
        w.i(420, pack_true_color(l.color)); // 正確な色（対応CADと本ソフトが読む、非対応は無視）
        w.pair(6, linetype_name(l.linetype));
    }
    w.pair(0, "ENDTAB");

    w.pair(0, "TABLE");
    w.pair(2, "STYLE");
    w.i(70, 1);
    w.pair(0, "STYLE");
    w.pair(2, "STANDARD");
    w.i(70, 0);
    w.f(40, 0.0);
    w.f(41, 1.0);
    w.f(50, 0.0);
    w.i(71, 0);
    w.f(42, 2.5);
    w.pair(3, "txt");
    w.pair(4, "");
    w.pair(0, "ENDTAB");
    w.pair(0, "ENDSEC");

    // BLOCKS（空でも必須）
    w.pair(0, "SECTION");
    w.pair(2, "BLOCKS");
    w.pair(0, "ENDSEC");

    // ENTITIES
    w.pair(0, "SECTION");
    w.pair(2, "ENTITIES");
    for e in entities {
        let common = |w: &mut DxfWriter| {
            w.pair(8, &e.layer);
            match e.color_override {
                Some(rgb) => {
                    w.i(62, rgb_to_aci(rgb));
                    w.i(420, pack_true_color(rgb));
                }
                None => w.i(62, 256), // BYLAYER
            }
            match e.linetype_override {
                Some(lt) => w.pair(6, linetype_name(lt)),
                None => w.pair(6, "BYLAYER"),
            }
        };
        let line = |w: &mut DxfWriter, a: Vec2, b: Vec2| {
            w.pair(0, "LINE");
            common(w);
            w.f(10, a.x); w.f(20, a.y); w.f(30, 0.0);
            w.f(11, b.x); w.f(21, b.y); w.f(31, 0.0);
        };
        match &e.kind {
            EntityKind::Line { start, end } => line(&mut w, *start, *end),
            EntityKind::XLine { origin, dir } => {
                // XLINEはR13以降のため、長い線分として書く
                let len = dir.x.hypot(dir.y).max(1e-9);
                let (ux, uy) = (dir.x / len, dir.y / len);
                line(&mut w,
                    Vec2 { x: origin.x - ux * 10000.0, y: origin.y - uy * 10000.0 },
                    Vec2 { x: origin.x + ux * 10000.0, y: origin.y + uy * 10000.0 });
            }
            EntityKind::Circle { center, radius } => {
                w.pair(0, "CIRCLE");
                common(&mut w);
                w.f(10, center.x); w.f(20, center.y); w.f(30, 0.0);
                w.f(40, *radius);
            }
            EntityKind::Arc { center, radius, start_angle, end_angle } => {
                w.pair(0, "ARC");
                common(&mut w);
                w.f(10, center.x); w.f(20, center.y); w.f(30, 0.0);
                w.f(40, *radius);
                w.f(50, start_angle.to_degrees());
                w.f(51, end_angle.to_degrees());
            }
            EntityKind::RadiusDim { center, point } => {
                line(&mut w, *center, *point);
                let r = (point.x - center.x).hypot(point.y - center.y);
                w.pair(0, "TEXT");
                common(&mut w);
                let mx = (center.x + point.x) * 0.5;
                let my = (center.y + point.y) * 0.5;
                w.f(10, mx); w.f(20, my); w.f(30, 0.0);
                w.f(40, 3.5);
                w.pair(1, &format!("R{r:.1}"));
                w.pair(7, "STANDARD");
                w.i(72, 1);
                w.f(11, mx); w.f(21, my); w.f(31, 0.0);
            }
            EntityKind::DiameterDim { center, point } => {
                let other = Vec2 { x: 2.0 * center.x - point.x, y: 2.0 * center.y - point.y };
                line(&mut w, other, *point);
                let r = (point.x - center.x).hypot(point.y - center.y);
                w.pair(0, "TEXT");
                common(&mut w);
                w.f(10, center.x); w.f(20, center.y); w.f(30, 0.0);
                w.f(40, 3.5);
                w.pair(1, &format!("%%C{:.1}", r * 2.0));
                w.pair(7, "STANDARD");
                w.i(72, 1);
                w.f(11, center.x); w.f(21, center.y); w.f(31, 0.0);
            }
            EntityKind::AngleDim { vertex, p1, p2 } => {
                let a1 = (p1.y - vertex.y).atan2(p1.x - vertex.x);
                let a2 = (p2.y - vertex.y).atan2(p2.x - vertex.x);
                let mut diff = a2 - a1;
                while diff > std::f64::consts::PI { diff -= 2.0 * std::f64::consts::PI; }
                while diff < -std::f64::consts::PI { diff += 2.0 * std::f64::consts::PI; }
                w.pair(0, "ARC");
                common(&mut w);
                w.f(10, vertex.x); w.f(20, vertex.y); w.f(30, 0.0);
                w.f(40, 15.0);
                w.f(50, a1.to_degrees());
                w.f(51, (a1 + diff).to_degrees());
                let mid_a = a1 + diff * 0.5;
                let tx = vertex.x + 20.0 * mid_a.cos();
                let ty = vertex.y + 20.0 * mid_a.sin();
                w.pair(0, "TEXT");
                common(&mut w);
                w.f(10, tx); w.f(20, ty); w.f(30, 0.0);
                w.f(40, 3.5);
                w.pair(1, &format!("{:.1}%%D", diff.abs().to_degrees()));
                w.pair(7, "STANDARD");
                w.i(72, 1);
                w.f(11, tx); w.f(21, ty); w.f(31, 0.0);
            }
            EntityKind::Text { pos, height, text } => {
                w.pair(0, "TEXT");
                common(&mut w);
                w.f(10, pos.x); w.f(20, pos.y); w.f(30, 0.0);
                w.f(40, *height);
                w.pair(1, text);
                w.pair(7, "STANDARD");
                w.i(72, 1);
                w.f(11, pos.x); w.f(21, pos.y); w.f(31, 0.0);
            }
            EntityKind::Dimension { start, end, offset, .. } => {
                // DIMENSIONはブロック参照必須で他CADが開けない原因になるため分解する
                let (da, db) = crate::dimension_line_points(*start, *end, *offset);
                let dist = (end.x - start.x).hypot(end.y - start.y);
                line(&mut w, *start, da);
                line(&mut w, *end, db);
                line(&mut w, da, db);
                w.pair(0, "TEXT");
                common(&mut w);
                w.f(10, (da.x + db.x) * 0.5);
                w.f(20, (da.y + db.y) * 0.5);
                w.f(30, 0.0);
                w.f(40, 3.5);
                w.pair(1, &format!("{dist:.1}"));
                w.pair(7, "STANDARD");
                w.i(72, 1);
                w.f(11, (da.x + db.x) * 0.5);
                w.f(21, (da.y + db.y) * 0.5);
                w.f(31, 0.0);
            }
        }
    }
    w.pair(0, "ENDSEC");
    w.pair(0, "EOF");
    w.out.replace('\n', "\r\n")
}

// ---------- 読み込み ----------

type Pair = (i32, String);

fn parse_pairs(text: &str) -> Vec<Pair> {
    let lines: Vec<&str> = text.lines().collect();
    let mut pairs = Vec::new();
    let mut i = 0;
    while i + 1 < lines.len() {
        if let Ok(code) = lines[i].trim().parse::<i32>() {
            pairs.push((code, lines[i + 1].trim().to_string()));
            i += 2;
        } else {
            i += 1;
        }
    }
    pairs
}

fn get_f(fields: &[Pair], code: i32) -> Option<f64> {
    fields.iter().find(|(c, _)| *c == code).and_then(|(_, v)| v.parse().ok())
}
fn get_i(fields: &[Pair], code: i32) -> Option<i32> {
    fields.iter().find(|(c, _)| *c == code).and_then(|(_, v)| v.parse().ok())
}
fn get_s<'a>(fields: &'a [Pair], code: i32) -> Option<&'a str> {
    fields.iter().find(|(c, _)| *c == code).map(|(_, v)| v.as_str())
}

pub fn parse_dxf(text: &str) -> Result<(Vec<LayerDef>, Vec<Entity>), String> {
    let pairs = parse_pairs(text);
    if pairs.is_empty() {
        return Err("DXFとして読めませんでした。".into());
    }
    let mut layers: Vec<LayerDef> = Vec::new();
    let mut entities: Vec<Entity> = Vec::new();
    let mut section = String::new();
    let mut next_id = 1000usize;
    let mut mk_id = || {
        next_id += 1;
        format!("e{next_id}")
    };

    let mut i = 0;
    while i < pairs.len() {
        let (code, value) = &pairs[i];
        if *code == 0 && value == "SECTION" {
            if let Some((2, name)) = pairs.get(i + 1) {
                section = name.clone();
            }
            i += 2;
            continue;
        }
        if *code == 0 && value == "ENDSEC" {
            section.clear();
            i += 1;
            continue;
        }
        if *code != 0 {
            i += 1;
            continue;
        }
        // レコード収集: 次の code 0 まで
        let kind = value.clone();
        let start = i + 1;
        let mut j = start;
        while j < pairs.len() && pairs[j].0 != 0 {
            j += 1;
        }
        let fields = &pairs[start..j];

        if section == "TABLES" && kind == "LAYER" {
            if let Some(name) = get_s(fields, 2) {
                let aci = get_i(fields, 62).unwrap_or(7);
                let color = get_i(fields, 420).map(unpack_true_color).unwrap_or_else(|| aci_to_rgb(aci));
                layers.push(LayerDef {
                    name: name.to_string(),
                    color,
                    visible: aci >= 0,
                    locked: get_i(fields, 70).unwrap_or(0) & 4 != 0,
                    linetype: get_s(fields, 6).map(linetype_from_name).unwrap_or(LineType::Solid),
                });
            }
        } else if section == "ENTITIES" {
            let layer = get_s(fields, 8).unwrap_or("0").to_string();
            let color_override = match get_i(fields, 62) {
                Some(c) if c == 256 || c == 0 => None, // BYLAYER/BYBLOCK: 420があっても画層色に従う
                _ => match get_i(fields, 420) {
                    Some(v) => Some(unpack_true_color(v)),
                    None => match get_i(fields, 62) {
                        Some(c) => Some(aci_to_rgb(c)),
                        None => None,
                    },
                },
            };
            let linetype_override = match get_s(fields, 6) {
                Some(name) if !name.eq_ignore_ascii_case("BYLAYER") => Some(linetype_from_name(name)),
                _ => None,
            };
            let mut push = |kind: EntityKind, entities: &mut Vec<Entity>| {
                entities.push(Entity {
                    id: mk_id(),
                    layer: layer.clone(),
                    color_override,
                    linetype_override,
                    locked: false,
                    kind,
                });
            };
            match kind.as_str() {
                "LINE" => {
                    if let (Some(x1), Some(y1), Some(x2), Some(y2)) =
                        (get_f(fields, 10), get_f(fields, 20), get_f(fields, 11), get_f(fields, 21))
                    {
                        push(EntityKind::Line { start: Vec2 { x: x1, y: y1 }, end: Vec2 { x: x2, y: y2 } }, &mut entities);
                    }
                }
                "XLINE" => {
                    if let (Some(x), Some(y), Some(dx), Some(dy)) =
                        (get_f(fields, 10), get_f(fields, 20), get_f(fields, 11), get_f(fields, 21))
                    {
                        push(EntityKind::XLine { origin: Vec2 { x, y }, dir: Vec2 { x: dx, y: dy } }, &mut entities);
                    }
                }
                "CIRCLE" => {
                    if let (Some(x), Some(y), Some(r)) = (get_f(fields, 10), get_f(fields, 20), get_f(fields, 40)) {
                        push(EntityKind::Circle { center: Vec2 { x, y }, radius: r }, &mut entities);
                    }
                }
                "ARC" => {
                    if let (Some(x), Some(y), Some(r)) = (get_f(fields, 10), get_f(fields, 20), get_f(fields, 40)) {
                        push(
                            EntityKind::Arc {
                                center: Vec2 { x, y },
                                radius: r,
                                start_angle: get_f(fields, 50).unwrap_or(0.0).to_radians(),
                                end_angle: get_f(fields, 51).unwrap_or(360.0).to_radians(),
                            },
                            &mut entities,
                        );
                    }
                }
                "DIMENSION" => {
                    if let (Some(x1), Some(y1), Some(x2), Some(y2)) =
                        (get_f(fields, 13), get_f(fields, 23), get_f(fields, 14), get_f(fields, 24))
                    {
                        let start = Vec2 { x: x1, y: y1 };
                        let end = Vec2 { x: x2, y: y2 };
                        let dx = end.x - start.x;
                        let dy = end.y - start.y;
                        let len = dx.hypot(dy).max(1e-9);
                        let offset = match (get_f(fields, 10), get_f(fields, 20)) {
                            (Some(px), Some(py)) => (-dy * (px - start.x) + dx * (py - start.y)) / len,
                            _ => 15.0,
                        };
                        push(EntityKind::Dimension { start, end, offset, text_offset: None }, &mut entities);
                    }
                }
                "TEXT" | "MTEXT" => {
                    if let (Some(x), Some(y), Some(txt)) = (get_f(fields, 10), get_f(fields, 20), get_s(fields, 1)) {
                        if !txt.trim().is_empty() {
                            push(EntityKind::Text { pos: Vec2 { x, y }, height: get_f(fields, 40).unwrap_or(3.5), text: txt.to_string() }, &mut entities);
                        }
                    }
                }
                "LWPOLYLINE" => {
                    let mut pts: Vec<Vec2> = Vec::new();
                    let mut cur: Option<f64> = None;
                    for (c, v) in fields {
                        if *c == 10 {
                            cur = v.parse().ok();
                        } else if *c == 20 {
                            if let (Some(x), Ok(y)) = (cur, v.parse::<f64>()) {
                                pts.push(Vec2 { x, y });
                            }
                            cur = None;
                        }
                    }
                    let closed = get_i(fields, 70).unwrap_or(0) & 1 != 0;
                    let n = pts.len();
                    for k in 0..n.saturating_sub(1) {
                        push(EntityKind::Line { start: pts[k], end: pts[k + 1] }, &mut entities);
                    }
                    if closed && n > 2 {
                        push(EntityKind::Line { start: pts[n - 1], end: pts[0] }, &mut entities);
                    }
                }
                _ => {}
            }
        }
        i = j;
    }

    // 使われていない画層0は勝手に残さない
    if !entities.iter().any(|e| e.layer == "0") {
        layers.retain(|l| l.name != "0");
    }
    // 要素が使うレイヤーが表に無ければ補う
    for e in &entities {
        if !layers.iter().any(|l| l.name == e.layer) {
            layers.push(LayerDef {
                name: e.layer.clone(),
                color: [200, 220, 200],
                visible: true,
                locked: false,
                linetype: LineType::Solid,
            });
        }
    }
    if layers.is_empty() {
        layers.push(LayerDef {
            name: "OUTLINE".into(),
            color: [120, 255, 160],
            visible: true,
            locked: false,
            linetype: LineType::Solid,
        });
    }
    Ok((layers, entities))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_keeps_layer_color_linetype() {
        let layers = vec![
            LayerDef { name: "OUTLINE".into(), color: [120, 255, 160], visible: true, locked: false, linetype: LineType::Solid },
            LayerDef { name: "CENTER".into(), color: [255, 110, 110], visible: true, locked: false, linetype: LineType::Center },
        ];
        let entities = vec![
            Entity {
                id: "e1".into(),
                layer: "OUTLINE".into(),
                color_override: Some([255, 200, 40]),
                linetype_override: Some(LineType::Dashed),
                locked: false,
                kind: EntityKind::Line { start: Vec2 { x: 0.0, y: 0.0 }, end: Vec2 { x: 100.0, y: 0.0 } },
            },
            Entity {
                id: "c1".into(),
                layer: "CENTER".into(),
                color_override: None,
                linetype_override: None,
                locked: false,
                kind: EntityKind::Circle { center: Vec2 { x: 50.0, y: 30.0 }, radius: 10.0 },
            },
            Entity {
                id: "d1".into(),
                layer: "OUTLINE".into(),
                color_override: None,
                linetype_override: None,
                locked: false,
                kind: EntityKind::Dimension { start: Vec2 { x: 0.0, y: 0.0 }, end: Vec2 { x: 100.0, y: 0.0 }, offset: -15.0, text_offset: None },
            },
        ];
        let text = write_dxf(&layers, &entities);
        if let Ok(path) = std::env::var("DXF_SAMPLE_OUT") {
            std::fs::write(path, &text).unwrap();
        }
        let (layers2, entities2) = parse_dxf(&text).unwrap();
                        assert_eq!(layers2.len(), 2); // 画層0は追加しない
        assert_eq!(layers2[0].name, "OUTLINE");
        assert_eq!(layers2[0].color, [120, 255, 160]); // 420で正確に保持
        assert_eq!(layers2[1].linetype, LineType::Center);
        assert_eq!(entities2.len(), 6); // 寸法は線分3件＋文字に分解
        assert_eq!(entities2[0].color_override, Some([255, 200, 40]));
        assert_eq!(entities2[0].linetype_override, Some(LineType::Dashed));
        assert!(text.contains("AC1009"));
    }
}
