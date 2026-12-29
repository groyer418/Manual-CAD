use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDef {
    pub name: String,
    pub color: [u8; 3],
    pub visible: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EntityKind {
    Line { start: Vec2, end: Vec2 },
    XLine { origin: Vec2, dir: Vec2 },
    Circle { center: Vec2, radius: f64 },
    Arc { center: Vec2, radius: f64, start_angle: f64, end_angle: f64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub layer: String,
    pub color_override: Option<[u8; 3]>,
    pub locked: bool,
    pub kind: EntityKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartDef {
    pub name: String,
    pub anchor: Vec2,
    pub entities: Vec<Entity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolMode {
    Select,
    Line,
    XLine,
    Circle,
    Offset,
    Trim,
    Fillet,
    InsertPart,
}

#[derive(Debug, Clone)]
struct Snapshot {
    entities: Vec<Entity>,
    layers: Vec<LayerDef>,
}

struct CadApp {
    entities: Vec<Entity>,
    layers: Vec<LayerDef>,
    active_layer: String,
    parts: Vec<PartDef>,
    selected_part: usize,
    selected_ids: Vec<String>,
    tool: ToolMode,
    pending_point: Option<Vec2>,
    fillet_first: Option<String>,
    offset_dist: f64,
    fillet_radius: f64,
    osnap_enabled: bool,
    ortho_enabled: bool,
    active_snap: Option<(&'static str, Vec2)>,
    command_input: String,
    cmd_log: Vec<String>,
    cmd_history: Vec<String>,
    history_idx: Option<usize>,
    new_layer_name: String,
    new_layer_rgb: [u8; 3],
    part_name_input: String,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    pan: egui::Vec2,
    zoom: f32,
    next_id: usize,
}

impl Default for CadApp {
    fn default() -> Self {
        let layers = vec![
            LayerDef { name: "OUTLINE".into(), color: [120, 255, 160], visible: true, locked: false },
            LayerDef { name: "CENTER".into(), color: [255, 110, 110], visible: true, locked: false },
            LayerDef { name: "PROJ".into(), color: [130, 190, 255], visible: true, locked: false },
            LayerDef { name: "DIM".into(), color: [255, 220, 110], visible: true, locked: false },
        ];
        let entities = vec![
            Entity { id: "e1".into(), layer: "OUTLINE".into(), color_override: None, locked: false, kind: EntityKind::Line { start: Vec2 { x: 0.0, y: 0.0 }, end: Vec2 { x: 100.0, y: 0.0 } } },
            Entity { id: "e2".into(), layer: "OUTLINE".into(), color_override: None, locked: false, kind: EntityKind::Line { start: Vec2 { x: 100.0, y: 0.0 }, end: Vec2 { x: 100.0, y: 60.0 } } },
            Entity { id: "e3".into(), layer: "OUTLINE".into(), color_override: None, locked: false, kind: EntityKind::Line { start: Vec2 { x: 100.0, y: 60.0 }, end: Vec2 { x: 0.0, y: 60.0 } } },
            Entity { id: "e4".into(), layer: "OUTLINE".into(), color_override: None, locked: false, kind: EntityKind::Line { start: Vec2 { x: 0.0, y: 60.0 }, end: Vec2 { x: 0.0, y: 0.0 } } },
        ];
        let parts = vec![PartDef {
            name: "M6_HoleMark".into(),
            anchor: Vec2 { x: 0.0, y: 0.0 },
            entities: vec![
                Entity { id: "p_c".into(), layer: "OUTLINE".into(), color_override: Some([255, 200, 60]), locked: false, kind: EntityKind::Circle { center: Vec2 { x: 0.0, y: 0.0 }, radius: 3.0 } },
                Entity { id: "p_o".into(), layer: "OUTLINE".into(), color_override: Some([255, 200, 60]), locked: false, kind: EntityKind::Circle { center: Vec2 { x: 0.0, y: 0.0 }, radius: 6.0 } },
            ],
        }];
        Self {
            entities,
            layers,
            active_layer: "OUTLINE".into(),
            parts,
            selected_part: 0,
            selected_ids: Vec::new(),
            tool: ToolMode::Select,
            pending_point: None,
            fillet_first: None,
            offset_dist: 10.0,
            fillet_radius: 5.0,
            osnap_enabled: true,
            ortho_enabled: false,
            active_snap: None,
            command_input: String::new(),
            cmd_log: vec!["Tools: L, XL, C, O <dist>, TR, F <r>, I | F3 OSNAP, F8 ORTHO, Ctrl+Z/Y".into()],
            cmd_history: Vec::new(),
            history_idx: None,
            new_layer_name: "DETAIL".into(),
            new_layer_rgb: [180, 120, 255],
            part_name_input: "Part1".into(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            pan: egui::vec2(200.0, 380.0),
            zoom: 3.0,
            next_id: 20,
        }
    }
}

impl CadApp {
    fn push_undo(&mut self) {
        self.undo_stack.push(Snapshot { entities: self.entities.clone(), layers: self.layers.clone() });
        if self.undo_stack.len() > 64 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn undo(&mut self) {
        if let Some(snap) = self.undo_stack.pop() {
            self.redo_stack.push(Snapshot { entities: self.entities.clone(), layers: self.layers.clone() });
            self.entities = snap.entities;
            self.layers = snap.layers;
            self.cmd_log.push("Undo.".into());
        }
    }

    fn redo(&mut self) {
        if let Some(snap) = self.redo_stack.pop() {
            self.undo_stack.push(Snapshot { entities: self.entities.clone(), layers: self.layers.clone() });
            self.entities = snap.entities;
            self.layers = snap.layers;
            self.cmd_log.push("Redo.".into());
        }
    }

    fn layer_locked(&self, name: &str) -> bool {
        self.layers.iter().find(|l| l.name == name).map(|l| l.locked).unwrap_or(false)
    }

    fn resolve_color(&self, e: &Entity) -> Option<egui::Color32> {
        let layer = self.layers.iter().find(|l| l.name == e.layer);
        if let Some(l) = layer {
            if !l.visible {
                return None;
            }
        }
        let rgb = e.color_override.unwrap_or_else(|| layer.map(|l| l.color).unwrap_or([180, 255, 180]));
        Some(egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]))
    }

    fn find_osnap(&self, world: Vec2, tol: f64) -> Option<(&'static str, Vec2)> {
        if !self.osnap_enabled {
            return None;
        }
        let mut best: Option<(&'static str, Vec2, f64)> = None;
        let mut check = |tag: &'static str, p: Vec2| {
            let d = (p.x - world.x).hypot(p.y - world.y);
            if d <= tol && best.map_or(true, |(_, _, bd)| d < bd) {
                best = Some((tag, p, d));
            }
        };
        for e in &self.entities {
            if self.layers.iter().any(|l| l.name == e.layer && !l.visible) {
                continue;
            }
            match &e.kind {
                EntityKind::Line { start, end } => {
                    check("END", *start);
                    check("END", *end);
                    check("MID", Vec2 { x: (start.x + end.x) * 0.5, y: (start.y + end.y) * 0.5 });
                }
                EntityKind::Circle { center, .. } | EntityKind::Arc { center, .. } => {
                    check("CEN", *center);
                }
                EntityKind::XLine { origin, .. } => {
                    check("END", *origin);
                }
            }
        }
        best.map(|(t, p, _)| (t, p))
    }

    fn apply_ortho(&self, p: Vec2) -> Vec2 {
        if self.ortho_enabled {
            if let Some(base) = self.pending_point {
                let dx = (p.x - base.x).abs();
                let dy = (p.y - base.y).abs();
                return if dx >= dy { Vec2 { x: p.x, y: base.y } } else { Vec2 { x: base.x, y: p.y } };
            }
        }
        p
    }

    fn next_entity_id(&mut self) -> String {
        self.next_id += 1;
        format!("e{}", self.next_id)
    }

    fn do_offset_selected(&mut self, dist: f64) {
        let targets: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
        if targets.is_empty() {
            self.cmd_log.push("Select a line or XLine first for OFFSET.".into());
            return;
        }
        self.push_undo();
        let mut added = 0;
        for e in targets {
            match e.kind {
                EntityKind::Line { start, end } => {
                    let dx = end.x - start.x;
                    let dy = end.y - start.y;
                    let len = dx.hypot(dy);
                    if len > 1e-9 {
                        let nx = -dy / len * dist;
                        let ny = dx / len * dist;
                        let id = self.next_entity_id();
                        self.entities.push(Entity {
                            id,
                            layer: self.active_layer.clone(),
                            color_override: None,
                            locked: false,
                            kind: EntityKind::Line {
                                start: Vec2 { x: start.x + nx, y: start.y + ny },
                                end: Vec2 { x: end.x + nx, y: end.y + ny },
                            },
                        });
                        added += 1;
                    }
                }
                EntityKind::XLine { origin, dir } => {
                    let len = dir.x.hypot(dir.y);
                    if len > 1e-9 {
                        let nx = -dir.y / len * dist;
                        let ny = dir.x / len * dist;
                        let id = self.next_entity_id();
                        self.entities.push(Entity {
                            id,
                            layer: "PROJ".into(),
                            color_override: None,
                            locked: false,
                            kind: EntityKind::XLine {
                                origin: Vec2 { x: origin.x + nx, y: origin.y + ny },
                                dir,
                            },
                        });
                        added += 1;
                    }
                }
                _ => {}
            }
        }
        self.cmd_log.push(format!("OFFSET +{added} entities."));
    }

    fn do_fillet_two(&mut self, id1: &str, id2: &str, radius: f64) {
        let (Some(i1), Some(i2)) = (
            self.entities.iter().position(|e| e.id == id1),
            self.entities.iter().position(|e| e.id == id2),
        ) else {
            return;
        };
        if i1 == i2 || self.entities[i1].locked || self.entities[i2].locked {
            return;
        }
        let (EntityKind::Line { start: a1, end: a2 }, EntityKind::Line { start: b1, end: b2 }) =
            (self.entities[i1].kind.clone(), self.entities[i2].kind.clone())
        else {
            self.cmd_log.push("FILLET currently supports two lines.".into());
            return;
        };
        if let Some(inter) = line_intersect(a1, a2, b1, b2) {
            self.push_undo();
            let da = Vec2 { x: a2.x - a1.x, y: a2.y - a1.y };
            let db = Vec2 { x: b2.x - b1.x, y: b2.y - b1.y };
            let la = da.x.hypot(da.y);
            let lb = db.x.hypot(db.y);
            if la > 1e-9 && lb > 1e-9 && radius > 0.0 {
                let ua = Vec2 { x: da.x / la, y: da.y / la };
                let ub = Vec2 { x: db.x / lb, y: db.y / lb };
                let pa = Vec2 { x: inter.x + ua.x * radius, y: inter.y + ua.y * radius };
                let pb = Vec2 { x: inter.x + ub.x * radius, y: inter.y + ub.y * radius };
                let arc_id = self.next_entity_id();
                self.entities.push(Entity {
                    id: arc_id,
                    layer: self.active_layer.clone(),
                    color_override: None,
                    locked: false,
                    kind: EntityKind::Arc {
                        center: inter,
                        radius,
                        start_angle: (pa.y - inter.y).atan2(pa.x - inter.x),
                        end_angle: (pb.y - inter.y).atan2(pb.x - inter.x),
                    },
                });
                self.cmd_log.push(format!("FILLET R={radius:.1} added."));
            }
        }
    }

    fn execute_command(&mut self) {
        let raw = self.command_input.trim().to_string();
        if raw.is_empty() {
            match self.tool {
                ToolMode::Line => {
                    self.pending_point = None;
                    self.tool = ToolMode::Select;
                }
                _ => {}
            }
            return;
        }
        self.cmd_history.push(raw.clone());
        self.history_idx = None;
        self.cmd_log.push(format!("> {raw}"));
        let parts: Vec<&str> = raw.split_whitespace().collect();
        match parts[0].to_uppercase().as_str() {
            "L" => { self.tool = ToolMode::Line; self.pending_point = None; }
            "XL" => { self.tool = ToolMode::XLine; self.pending_point = None; }
            "C" => { self.tool = ToolMode::Circle; self.pending_point = None; }
            "TR" => { self.tool = ToolMode::Trim; self.pending_point = None; }
            "I" => { self.tool = ToolMode::InsertPart; self.pending_point = None; }
            "F" => {
                if let Some(r) = parts.get(1).and_then(|s| s.parse::<f64>().ok()) {
                    self.fillet_radius = r;
                }
                self.tool = ToolMode::Fillet;
                self.fillet_first = None;
            }
            "O" => {
                if let Some(d) = parts.get(1).and_then(|s| s.parse::<f64>().ok()) {
                    self.offset_dist = d;
                    self.do_offset_selected(d);
                } else {
                    self.tool = ToolMode::Offset;
                }
            }
            "CLEAR" => {
                self.push_undo();
                let locked_layers: Vec<String> = self.layers.iter().filter(|l| l.locked).map(|l| l.name.clone()).collect();
                self.entities.retain(|e| e.locked || locked_layers.contains(&e.layer));
                self.cmd_log.push("Cleared unlocked entities.".into());
            }
            _ => self.cmd_log.push("Unknown command.".into()),
        }
        self.command_input.clear();
    }

    fn to_world(&self, rect: egui::Rect, p: egui::Pos2) -> Vec2 {
        Vec2 {
            x: ((p.x - rect.left() - self.pan.x) / self.zoom) as f64,
            y: -((p.y - rect.top() - self.pan.y) / self.zoom) as f64,
        }
    }

    fn to_screen(&self, rect: egui::Rect, p: Vec2) -> egui::Pos2 {
        egui::pos2(
            rect.left() + self.pan.x + (p.x as f32) * self.zoom,
            rect.top() + self.pan.y - (p.y as f32) * self.zoom,
        )
    }
}

fn line_intersect(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> Option<Vec2> {
    let denom = (a1.x - a2.x) * (b1.y - b2.y) - (a1.y - a2.y) * (b1.x - b2.x);
    if denom.abs() < 1e-9 {
        return None;
    }
    let px = ((a1.x * a2.y - a1.y * a2.x) * (b1.x - b2.x) - (a1.x - a2.x) * (b1.x * b2.y - b1.y * b2.x)) / denom;
    let py = ((a1.x * a2.y - a1.y * a2.x) * (b1.y - b2.y) - (a1.y - a2.y) * (b1.x * b2.y - b1.y * b2.x)) / denom;
    Some(Vec2 { x: px, y: py })
}

fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let vx = b.x - a.x;
    let vy = b.y - a.y;
    let l2 = vx * vx + vy * vy;
    if l2 < 1e-12 {
        return (p.x - a.x).hypot(p.y - a.y);
    }
    let t = (((p.x - a.x) * vx + (p.y - a.y) * vy) / l2).clamp(0.0, 1.0);
    let proj = Vec2 { x: a.x + t * vx, y: a.y + t * vy };
    (p.x - proj.x).hypot(p.y - proj.y)
}

impl eframe::App for CadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Z)) {
            self.undo();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Y)) {
            self.redo();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F3)) {
            self.osnap_enabled = !self.osnap_enabled;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F8)) {
            self.ortho_enabled = !self.ortho_enabled;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.tool = ToolMode::Select;
            self.pending_point = None;
            self.fillet_first = None;
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (label, mode) in [
                    ("Select", ToolMode::Select),
                    ("Line (L)", ToolMode::Line),
                    ("XLine (XL)", ToolMode::XLine),
                    ("Circle (C)", ToolMode::Circle),
                    ("Offset (O)", ToolMode::Offset),
                    ("Trim (TR)", ToolMode::Trim),
                    ("Fillet (F)", ToolMode::Fillet),
                    ("Insert (I)", ToolMode::InsertPart),
                ] {
                    if ui.selectable_label(self.tool == mode, label).clicked() {
                        self.tool = mode;
                        self.pending_point = None;
                        self.fillet_first = None;
                    }
                }
                ui.separator();
                ui.checkbox(&mut self.osnap_enabled, "OSNAP(F3)");
                ui.checkbox(&mut self.ortho_enabled, "ORTHO(F8)");
                if ui.button("Undo").clicked() { self.undo(); }
                if ui.button("Redo").clicked() { self.redo(); }
            });
        });

        egui::SidePanel::left("browser_panel").min_width(220.0).show(ctx, |ui| {
            ui.heading("Layers (RGB)");
            for l in &mut self.layers {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut l.visible, "");
                    ui.checkbox(&mut l.locked, "L");
                    if ui.radio_value(&mut self.active_layer, l.name.clone(), &l.name).clicked() {}
                    ui.color_edit_button_srgb(&mut l.color);
                });
            }
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.new_layer_name);
                ui.color_edit_button_srgb(&mut self.new_layer_rgb);
                if ui.button("+").clicked() && !self.new_layer_name.trim().is_empty() {
                    let name = self.new_layer_name.trim().to_uppercase();
                    if !self.layers.iter().any(|l| l.name == name) {
                        self.layers.push(LayerDef { name: name.clone(), color: self.new_layer_rgb, visible: true, locked: false });
                        self.active_layer = name;
                    }
                }
            });

            ui.separator();
            ui.heading("Parts (Snap CEN)");
            for (idx, p) in self.parts.iter().enumerate() {
                if ui.selectable_label(self.selected_part == idx, &p.name).clicked() {
                    self.selected_part = idx;
                    self.tool = ToolMode::InsertPart;
                }
            }
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.part_name_input);
                if ui.button("Save Sel").clicked() && !self.selected_ids.is_empty() {
                    let base = self.entities.iter().find(|e| self.selected_ids.contains(&e.id)).cloned();
                    let anchor = base.map(|e| match e.kind {
                        EntityKind::Circle { center, .. } => center,
                        EntityKind::Line { start, .. } => start,
                        EntityKind::XLine { origin, .. } => origin,
                        EntityKind::Arc { center, .. } => center,
                    }).unwrap_or(Vec2 { x: 0.0, y: 0.0 });
                    let ents: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
                    self.parts.push(PartDef { name: self.part_name_input.clone(), anchor, entities: ents });
                    self.cmd_log.push(format!("Saved part '{}'.", self.part_name_input));
                }
            });
        });

        egui::SidePanel::right("props_panel").min_width(210.0).show(ctx, |ui| {
            ui.heading("Params");
            ui.add(egui::DragValue::new(&mut self.offset_dist).prefix("Offset: ").speed(0.5));
            if ui.button("Apply Offset").clicked() {
                self.do_offset_selected(self.offset_dist);
            }
            ui.add(egui::DragValue::new(&mut self.fillet_radius).prefix("Fillet R: ").speed(0.5));
            ui.separator();
            ui.label(format!("Selected: {}", self.selected_ids.len()));
            if ui.button("Override RGB (Gold)").clicked() {
                self.push_undo();
                for e in &mut self.entities {
                    if self.selected_ids.contains(&e.id) && !e.locked {
                        e.color_override = Some([255, 200, 40]);
                    }
                }
            }
            if ui.button("Clear Override").clicked() {
                self.push_undo();
                for e in &mut self.entities {
                    if self.selected_ids.contains(&e.id) && !e.locked {
                        e.color_override = None;
                    }
                }
            }
        });

        egui::TopBottomPanel::bottom("cmd_panel").min_height(110.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(65.0).show(ui, |ui| {
                for line in &self.cmd_log {
                    ui.label(line);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Command:");
                let resp = ui.text_edit_singleline(&mut self.command_input);
                if resp.has_focus() {
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) && !self.cmd_history.is_empty() {
                        let next = self.history_idx.map(|i| i.saturating_sub(1)).unwrap_or(self.cmd_history.len() - 1);
                        self.history_idx = Some(next);
                        self.command_input = self.cmd_history[next].clone();
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                        if let Some(i) = self.history_idx {
                            if i + 1 < self.cmd_history.len() {
                                self.history_idx = Some(i + 1);
                                self.command_input = self.cmd_history[i + 1].clone();
                            } else {
                                self.history_idx = None;
                                self.command_input.clear();
                            }
                        }
                    }
                }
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
            let (rect, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
            if response.dragged_by(egui::PointerButton::Middle) {
                self.pan += response.drag_delta();
            }
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let factor = if scroll > 0.0 { 1.1 } else { 0.9 };
                self.zoom = (self.zoom * factor).clamp(0.4, 40.0);
            }

            let pointer_pos = ui.input(|i| i.pointer.hover_pos());
            let mut hover_world = pointer_pos.map(|p| self.to_world(rect, p));
            let snap_tol = (10.0 / self.zoom) as f64;
            self.active_snap = hover_world.and_then(|w| self.find_osnap(w, snap_tol));
            if let Some((_, sp)) = self.active_snap {
                hover_world = Some(sp);
            }
            if let Some(w) = hover_world {
                hover_world = Some(self.apply_ortho(w));
            }

            if response.clicked_by(egui::PointerButton::Secondary) {
                self.pending_point = None;
                self.fillet_first = None;
                self.tool = ToolMode::Select;
            }

            if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(pt) = hover_world {
                    match self.tool {
                        ToolMode::Select => {
                            let hit = self.entities.iter().find(|e| match &e.kind {
                                EntityKind::Line { start, end } => dist_to_segment(pt, *start, *end) <= snap_tol,
                                EntityKind::Circle { center, radius } => ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol,
                                _ => false,
                            }).map(|e| e.id.clone());
                            self.selected_ids = hit.into_iter().collect();
                        }
                        ToolMode::Line => {
                            if let Some(p1) = self.pending_point {
                                self.push_undo();
                                let id = self.next_entity_id();
                                self.entities.push(Entity { id, layer: self.active_layer.clone(), color_override: None, locked: false, kind: EntityKind::Line { start: p1, end: pt } });
                                self.pending_point = Some(pt);
                            } else {
                                self.pending_point = Some(pt);
                            }
                        }
                        ToolMode::XLine => {
                            if let Some(p1) = self.pending_point {
                                let dx = pt.x - p1.x;
                                let dy = pt.y - p1.y;
                                if dx.hypot(dy) > 1e-6 {
                                    self.push_undo();
                                    let id = self.next_entity_id();
                                    self.entities.push(Entity { id, layer: "PROJ".into(), color_override: None, locked: false, kind: EntityKind::XLine { origin: p1, dir: Vec2 { x: dx, y: dy } } });
                                }
                                self.pending_point = None;
                            } else {
                                self.pending_point = Some(pt);
                            }
                        }
                        ToolMode::Circle => {
                            if let Some(c) = self.pending_point {
                                let r = (pt.x - c.x).hypot(pt.y - c.y);
                                if r > 1e-6 {
                                    self.push_undo();
                                    let id = self.next_entity_id();
                                    self.entities.push(Entity { id, layer: self.active_layer.clone(), color_override: None, locked: false, kind: EntityKind::Circle { center: c, radius: r } });
                                }
                                self.pending_point = None;
                            } else {
                                self.pending_point = Some(pt);
                            }
                        }
                        ToolMode::Offset => {
                            let hit = self.entities.iter().find(|e| match &e.kind {
                                EntityKind::Line { start, end } => dist_to_segment(pt, *start, *end) <= snap_tol,
                                _ => false,
                            }).map(|e| e.id.clone());
                            if let Some(id) = hit {
                                self.selected_ids = vec![id];
                                self.do_offset_selected(self.offset_dist);
                            }
                        }
                        ToolMode::Trim => {
                            let hit = self.entities.iter().position(|e| {
                                !e.locked && !self.layer_locked(&e.layer) && matches!(e.kind, EntityKind::Line { start, end } if dist_to_segment(pt, start, end) <= snap_tol)
                            });
                            if let Some(idx) = hit {
                                self.push_undo();
                                self.entities.remove(idx);
                                self.cmd_log.push("Trimmed segment.".into());
                            }
                        }
                        ToolMode::Fillet => {
                            let hit = self.entities.iter().find(|e| matches!(e.kind, EntityKind::Line { .. })).and_then(|_| {
                                self.entities.iter().find(|e| match &e.kind {
                                    EntityKind::Line { start, end } => dist_to_segment(pt, *start, *end) <= snap_tol,
                                    _ => false,
                                }).map(|e| e.id.clone())
                            });
                            if let Some(id) = hit {
                                if let Some(first) = self.fillet_first.clone() {
                                    self.do_fillet_two(&first, &id, self.fillet_radius);
                                    self.fillet_first = None;
                                } else {
                                    self.fillet_first = Some(id);
                                }
                            }
                        }
                        ToolMode::InsertPart => {
                            if let Some(part) = self.parts.get(self.selected_part).cloned() {
                                self.push_undo();
                                for pe in part.entities {
                                    let id = self.next_entity_id();
                                    let kind = match pe.kind {
                                        EntityKind::Circle { center, radius } => EntityKind::Circle {
                                            center: Vec2 { x: center.x - part.anchor.x + pt.x, y: center.y - part.anchor.y + pt.y },
                                            radius,
                                        },
                                        EntityKind::Line { start, end } => EntityKind::Line {
                                            start: Vec2 { x: start.x - part.anchor.x + pt.x, y: start.y - part.anchor.y + pt.y },
                                            end: Vec2 { x: end.x - part.anchor.x + pt.x, y: end.y - part.anchor.y + pt.y },
                                        },
                                        other => other,
                                    };
                                    self.entities.push(Entity { id, layer: pe.layer, color_override: pe.color_override, locked: false, kind });
                                }
                                self.cmd_log.push(format!("Inserted part '{}'.", part.name));
                            }
                        }
                    }
                }
            }

            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(20, 24, 30));

            for e in &self.entities {
                let Some(mut color) = self.resolve_color(e) else { continue; };
                if self.selected_ids.contains(&e.id) || self.fillet_first.as_deref() == Some(e.id.as_str()) {
                    color = egui::Color32::WHITE;
                }
                let width = if self.selected_ids.contains(&e.id) { 3.5 } else { 2.0 };
                match &e.kind {
                    EntityKind::Line { start, end } => {
                        painter.line_segment([self.to_screen(rect, *start), self.to_screen(rect, *end)], egui::Stroke::new(width, color));
                    }
                    EntityKind::XLine { origin, dir } => {
                        let len = dir.x.hypot(dir.y).max(1e-6);
                        let ux = dir.x / len * 5000.0;
                        let uy = dir.y / len * 5000.0;
                        let a = self.to_screen(rect, Vec2 { x: origin.x - ux, y: origin.y - uy });
                        let b = self.to_screen(rect, Vec2 { x: origin.x + ux, y: origin.y + uy });
                        painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                    }
                    EntityKind::Circle { center, radius } => {
                        painter.circle_stroke(self.to_screen(rect, *center), (*radius as f32) * self.zoom, egui::Stroke::new(width, color));
                    }
                    EntityKind::Arc { center, radius, start_angle, end_angle } => {
                        let segs = 24;
                        let mut pts = Vec::with_capacity(segs + 1);
                        for i in 0..=segs {
                            let t = i as f64 / segs as f64;
                            let a = start_angle + (end_angle - start_angle) * t;
                            pts.push(self.to_screen(rect, Vec2 { x: center.x + a.cos() * radius, y: center.y + a.sin() * radius }));
                        }
                        painter.add(egui::Shape::line(pts, egui::Stroke::new(width, color)));
                    }
                }
            }

            if let (Some(p1), Some(p2)) = (self.pending_point, hover_world) {
                let a = self.to_screen(rect, p1);
                let b = self.to_screen(rect, p2);
                match self.tool {
                    ToolMode::Line => {
                        painter.line_segment([a, b], egui::Stroke::new(1.5, egui::Color32::LIGHT_BLUE));
                    }
                    ToolMode::XLine => {
                        let dx = p2.x - p1.x;
                        let dy = p2.y - p1.y;
                        let len = dx.hypot(dy).max(1e-6);
                        let ux = dx / len * 5000.0;
                        let uy = dy / len * 5000.0;
                        painter.line_segment(
                            [self.to_screen(rect, Vec2 { x: p1.x - ux, y: p1.y - uy }), self.to_screen(rect, Vec2 { x: p1.x + ux, y: p1.y + uy })],
                            egui::Stroke::new(1.2, egui::Color32::LIGHT_BLUE),
                        );
                    }
                    ToolMode::Circle => {
                        let r = (p2.x - p1.x).hypot(p2.y - p1.y) as f32 * self.zoom;
                        painter.circle_stroke(a, r, egui::Stroke::new(1.5, egui::Color32::LIGHT_BLUE));
                    }
                    _ => {}
                }
            }

            if let Some((tag, sp)) = self.active_snap {
                let s = self.to_screen(rect, sp);
                painter.rect_stroke(egui::Rect::from_center_size(s, egui::vec2(14.0, 14.0)), 2.0, egui::Stroke::new(2.0, egui::Color32::YELLOW));
                painter.text(s + egui::vec2(10.0, -10.0), egui::Align2::LEFT_BOTTOM, tag, egui::FontId::proportional(11.0), egui::Color32::YELLOW);
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "CAD-RS v0.2 (Mouse + OSNAP + Layer RGB + Offset/Trim/Fillet + Parts)",
        options,
        Box::new(|_cc| Ok(Box::new(CadApp::default()))),
    )
}
