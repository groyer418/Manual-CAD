use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EntityKind {
    Line { start: Vec2, end: Vec2 },
    Circle { center: Vec2, radius: f64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub layer: String,
    pub locked: bool,
    pub kind: EntityKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoDim {
    pub label: String,
    pub p1: Vec2,
    pub p2: Vec2,
    pub offset: f64,
    pub locked: bool,
    pub horizontal: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum PatchOp {
    Add { entity: Entity },
    Delete { id: String },
    ClearUnlocked,
}

struct CadApp {
    entities: Vec<Entity>,
    dims: Vec<AutoDim>,
    auto_dim_enabled: bool,
    command_input: String,
    cmd_log: Vec<String>,
    ai_patch_input: String,
    pan: egui::Vec2,
    zoom: f32,
    next_id: usize,
}

impl Default for CadApp {
    fn default() -> Self {
        let mut app = Self {
            entities: vec![
                Entity {
                    id: "e1".into(),
                    layer: "OUTLINE".into(),
                    locked: false,
                    kind: EntityKind::Line {
                        start: Vec2 { x: 0.0, y: 0.0 },
                        end: Vec2 { x: 100.0, y: 0.0 },
                    },
                },
                Entity {
                    id: "e2".into(),
                    layer: "OUTLINE".into(),
                    locked: false,
                    kind: EntityKind::Line {
                        start: Vec2 { x: 100.0, y: 0.0 },
                        end: Vec2 { x: 100.0, y: 60.0 },
                    },
                },
                Entity {
                    id: "e3".into(),
                    layer: "OUTLINE".into(),
                    locked: false,
                    kind: EntityKind::Line {
                        start: Vec2 { x: 100.0, y: 60.0 },
                        end: Vec2 { x: 0.0, y: 60.0 },
                    },
                },
                Entity {
                    id: "e4".into(),
                    layer: "OUTLINE".into(),
                    locked: false,
                    kind: EntityKind::Line {
                        start: Vec2 { x: 0.0, y: 60.0 },
                        end: Vec2 { x: 0.0, y: 0.0 },
                    },
                },
            ],
            dims: Vec::new(),
            auto_dim_enabled: true,
            command_input: String::new(),
            cmd_log: vec!["Command: L x1 y1 x2 y2 | C cx cy r | AUTODIM | CLEAR".into()],
            ai_patch_input: r#"[{"op":"add","entity":{"id":"hole1","layer":"OUTLINE","locked":false,"kind":{"type":"circle","center":{"x":50.0,"y":30.0},"radius":10.0}}}]"#.into(),
            pan: egui::vec2(180.0, 360.0),
            zoom: 3.0,
            next_id: 10,
        };
        app.rebuild_auto_dims();
        app
    }
}

impl CadApp {
    fn rebuild_auto_dims(&mut self) {
        let locked_dims: Vec<AutoDim> = self.dims.iter().filter(|d| d.locked).cloned().collect();
        self.dims = locked_dims;

        if !self.auto_dim_enabled || self.entities.is_empty() {
            return;
        }

        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        for e in &self.entities {
            match &e.kind {
                EntityKind::Line { start, end } => {
                    min_x = min_x.min(start.x).min(end.x);
                    max_x = max_x.max(start.x).max(end.x);
                    min_y = min_y.min(start.y).min(end.y);
                    max_y = max_y.max(start.y).max(end.y);
                }
                EntityKind::Circle { center, radius } => {
                    min_x = min_x.min(center.x - radius);
                    max_x = max_x.max(center.x + radius);
                    min_y = min_y.min(center.y - radius);
                    max_y = max_y.max(center.y + radius);
                }
            }
        }

        if min_x.is_finite() {
            let w = max_x - min_x;
            let h = max_y - min_y;
            self.dims.push(AutoDim {
                label: format!("W={w:.1}"),
                p1: Vec2 { x: min_x, y: min_y },
                p2: Vec2 { x: max_x, y: min_y },
                offset: -12.0,
                locked: false,
                horizontal: true,
            });
            self.dims.push(AutoDim {
                label: format!("H={h:.1}"),
                p1: Vec2 { x: min_x, y: min_y },
                p2: Vec2 { x: min_x, y: max_y },
                offset: -12.0,
                locked: false,
                horizontal: false,
            });
        }
    }

    fn execute_command(&mut self) {
        let raw = self.command_input.trim().to_string();
        if raw.is_empty() {
            return;
        }
        self.cmd_log.push(format!("> {raw}"));
        let parts: Vec<&str> = raw.split_whitespace().collect();
        match parts[0].to_uppercase().as_str() {
            "L" if parts.len() == 5 => {
                if let (Ok(x1), Ok(y1), Ok(x2), Ok(y2)) = (
                    parts[1].parse::<f64>(),
                    parts[2].parse::<f64>(),
                    parts[3].parse::<f64>(),
                    parts[4].parse::<f64>(),
                ) {
                    self.next_id += 1;
                    self.entities.push(Entity {
                        id: format!("e{}", self.next_id),
                        layer: "OUTLINE".into(),
                        locked: false,
                        kind: EntityKind::Line {
                            start: Vec2 { x: x1, y: y1 },
                            end: Vec2 { x: x2, y: y2 },
                        },
                    });
                    self.rebuild_auto_dims();
                    self.cmd_log.push("Added line.".into());
                } else {
                    self.cmd_log.push("Invalid numbers for L.".into());
                }
            }
            "C" if parts.len() == 4 => {
                if let (Ok(cx), Ok(cy), Ok(r)) = (
                    parts[1].parse::<f64>(),
                    parts[2].parse::<f64>(),
                    parts[3].parse::<f64>(),
                ) {
                    self.next_id += 1;
                    self.entities.push(Entity {
                        id: format!("e{}", self.next_id),
                        layer: "OUTLINE".into(),
                        locked: false,
                        kind: EntityKind::Circle {
                            center: Vec2 { x: cx, y: cy },
                            radius: r,
                        },
                    });
                    self.rebuild_auto_dims();
                    self.cmd_log.push("Added circle.".into());
                } else {
                    self.cmd_log.push("Invalid numbers for C.".into());
                }
            }
            "AUTODIM" => {
                self.auto_dim_enabled = !self.auto_dim_enabled;
                self.rebuild_auto_dims();
                self.cmd_log.push(format!("AutoDim = {}", self.auto_dim_enabled));
            }
            "CLEAR" => {
                self.entities.retain(|e| e.locked);
                self.rebuild_auto_dims();
                self.cmd_log.push("Cleared unlocked entities.".into());
            }
            _ => self.cmd_log.push("Unknown or invalid command.".into()),
        }
        self.command_input.clear();
    }

    fn apply_ai_patch(&mut self) {
        match serde_json::from_str::<Vec<PatchOp>>(&self.ai_patch_input) {
            Ok(ops) => {
                for op in ops {
                    match op {
                        PatchOp::Add { entity } => {
                            if !self.entities.iter().any(|e| e.id == entity.id) {
                                self.entities.push(entity);
                            }
                        }
                        PatchOp::Delete { id } => {
                            self.entities.retain(|e| e.id != id || e.locked);
                        }
                        PatchOp::ClearUnlocked => {
                            self.entities.retain(|e| e.locked);
                        }
                    }
                }
                self.rebuild_auto_dims();
                self.cmd_log.push("AI patch applied.".into());
            }
            Err(err) => {
                self.cmd_log.push(format!("AI patch JSON error: {err}"));
            }
        }
    }

    fn to_screen(&self, rect: egui::Rect, p: Vec2) -> egui::Pos2 {
        egui::pos2(
            rect.left() + self.pan.x + (p.x as f32) * self.zoom,
            rect.top() + self.pan.y - (p.y as f32) * self.zoom,
        )
    }
}

impl eframe::App for CadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::right("ai_panel").min_width(280.0).show(ctx, |ui| {
            ui.heading("AI Patch (JSON)");
            ui.checkbox(&mut self.auto_dim_enabled, "AutoDim");
            if ui.button("Rebuild Dims").clicked() {
                self.rebuild_auto_dims();
            }
            ui.separator();
            ui.text_edit_multiline(&mut self.ai_patch_input);
            if ui.button("Apply Patch").clicked() {
                self.apply_ai_patch();
            }
            ui.separator();
            ui.label("Entities (locked):");
            for e in &mut self.entities {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut e.locked, "");
                    ui.label(format!("{} [{}]", e.id, e.layer));
                });
            }
        });

        egui::TopBottomPanel::bottom("cmd_panel").min_height(130.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(80.0).show(ui, |ui| {
                for line in &self.cmd_log {
                    ui.label(line);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Command:");
                let resp = ui.text_edit_singleline(&mut self.command_input);
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.execute_command();
                    resp.request_focus();
                }
                if ui.button("Run").clicked() {
                    self.execute_command();
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::drag());

            if response.dragged_by(egui::PointerButton::Middle) {
                self.pan += response.drag_delta();
            }
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let factor = if scroll > 0.0 { 1.1 } else { 0.9 };
                self.zoom = (self.zoom * factor).clamp(0.5, 30.0);
            }

            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(24, 28, 34));

            for e in &self.entities {
                let color = if e.locked {
                    egui::Color32::YELLOW
                } else {
                    egui::Color32::LIGHT_GREEN
                };
                match &e.kind {
                    EntityKind::Line { start, end } => {
                        painter.line_segment(
                            [self.to_screen(rect, *start), self.to_screen(rect, *end)],
                            egui::Stroke::new(2.0, color),
                        );
                    }
                    EntityKind::Circle { center, radius } => {
                        painter.circle_stroke(
                            self.to_screen(rect, *center),
                            (*radius as f32) * self.zoom,
                            egui::Stroke::new(2.0, color),
                        );
                    }
                }
            }

            for d in &self.dims {
                let (a_world, b_world) = if d.horizontal {
                    (
                        Vec2 { x: d.p1.x, y: d.p1.y + d.offset },
                        Vec2 { x: d.p2.x, y: d.p2.y + d.offset },
                    )
                } else {
                    (
                        Vec2 { x: d.p1.x + d.offset, y: d.p1.y },
                        Vec2 { x: d.p2.x + d.offset, y: d.p2.y },
                    )
                };
                let a = self.to_screen(rect, a_world);
                let b = self.to_screen(rect, b_world);
                painter.line_segment([a, b], egui::Stroke::new(1.0, egui::Color32::LIGHT_BLUE));
                let mid = egui::pos2((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
                painter.text(
                    mid,
                    egui::Align2::CENTER_CENTER,
                    &d.label,
                    egui::FontId::proportional(12.0),
                    egui::Color32::WHITE,
                );
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "CAD-RS v0.1 (AutoCAD-like + AI Patch + AutoDim)",
        options,
        Box::new(|_cc| Ok(Box::new(CadApp::default()))),
    )
}
