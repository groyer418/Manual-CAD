#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod dxf;

use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineType {
    Solid,
    Dashed,
    Center,
    Phantom,
    Dotted,
    LongDashed,
}

impl LineType {
    pub fn label(self) -> &'static str {
        match self {
            LineType::Solid => "実線",
            LineType::Dashed => "破線（隠れ線）",
            LineType::Center => "一点鎖線（中心線）",
            LineType::Phantom => "二点鎖線（想像線）",
            LineType::Dotted => "点線",
            LineType::LongDashed => "長破線",
        }
    }
    pub fn pattern(self) -> &'static [f32] {
        // 画面ピクセル単位。偶数番目が描画、奇数番目が空白。
        match self {
            LineType::Solid => &[],
            LineType::Dashed => &[14.0, 7.0],
            LineType::Center => &[36.0, 6.0, 7.0, 6.0],
            LineType::Phantom => &[36.0, 6.0, 7.0, 6.0, 7.0, 6.0],
            LineType::Dotted => &[2.0, 6.0],
            LineType::LongDashed => &[28.0, 8.0],
        }
    }
    pub const ALL: [LineType; 6] = [
        LineType::Solid,
        LineType::Dashed,
        LineType::Center,
        LineType::Phantom,
        LineType::Dotted,
        LineType::LongDashed,
    ];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDef {
    pub name: String,
    pub color: [u8; 3],
    pub visible: bool,
    pub locked: bool,
    #[serde(default = "default_linetype")]
    pub linetype: LineType,
}

fn default_linetype() -> LineType {
    LineType::Solid
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EntityKind {
    Line { start: Vec2, end: Vec2 },
    XLine { origin: Vec2, dir: Vec2 },
    Circle { center: Vec2, radius: f64 },
    Arc { center: Vec2, radius: f64, start_angle: f64, end_angle: f64 },
    Dimension {
        start: Vec2,
        end: Vec2,
        offset: f64,
        #[serde(default)]
        text_offset: Option<Vec2>,
    },
    Text { pos: Vec2, height: f64, text: String },
    RadiusDim { center: Vec2, point: Vec2 },
    DiameterDim { center: Vec2, point: Vec2 },
    AngleDim { vertex: Vec2, p1: Vec2, p2: Vec2 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub layer: String,
    pub color_override: Option<[u8; 3]>,
    #[serde(default)]
    pub linetype_override: Option<LineType>,
    pub locked: bool,
    pub kind: EntityKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartDef {
    pub name: String,
    pub anchor: Vec2,
    pub entities: Vec<Entity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawingFile {
    pub version: String,
    pub layers: Vec<LayerDef>,
    pub entities: Vec<Entity>,
    pub parts: Vec<PartDef>,
    #[serde(default)]
    pub groups: Vec<Vec<String>>,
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
    Chamfer,
    InsertPart,
    Dimension,
    Mirror,
    PointSym,
    CircularArray,
    Move,
    Copy,
    Rotate,
    Scale,
    Rect,
    Extend,
    Join,
    RectCenter,
    Paste,
    RadiusDim,
    CopyBase,
    DiameterDim,
    AngleDim,
    Break,
    Group,
    Explode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OffsetStage {
    Distance,
    Object,
    Side,
}

#[derive(Debug, Clone)]
struct Snapshot {
    entities: Vec<Entity>,
    layers: Vec<LayerDef>,
    parts: Vec<PartDef>,
    groups: Vec<Vec<String>>,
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
    dim_points: Vec<Vec2>,
    offset_dist: f64,
    offset_stage: OffsetStage,
    offset_target: Option<String>,
    focus_command: bool,
    drag_select_start: Option<egui::Pos2>,
    dragging_dim_text: Option<String>,
    dragging_dim_line: Option<String>,
    circle_preset_radius: Option<f64>,
    extend_boundary: Option<String>,
    rect_preset_size: Option<(f64, f64)>,
    radius_edit: Option<(String, String)>,
    dim_text_drag_pushed: bool,
    group_choice: [usize; 5],
    open_group: Option<usize>,
    array_cols: usize,
    array_rows: usize,
    array_dx: f64,
    array_dy: f64,
    array_count: usize,
    canvas_rect: egui::Rect,
    show_parts_window: bool,
    show_ai_window: bool,
    ai_provider: String,
    ai_api_key: String,
    ai_model: String,
    ai_base_url: String,
    ai_prompt: String,
    ime_composing: bool,
    last_command: Option<String>,
    clipboard_entities: Vec<Entity>,
    clipboard_anchor: Vec2,
    grid_step: Option<f64>,
    queued_click: Option<Vec2>,
    dragging_endpoint: Option<Vec2>,
    endpoint_drag_pushed: bool,
    angle_points: Vec<Vec2>,
    groups: Vec<Vec<String>>,
    ai_status: String,
    ai_rx: Option<std::sync::mpsc::Receiver<Result<Vec<Entity>, String>>>,
    current_path: Option<std::path::PathBuf>,
    fillet_radius: f64,
    chamfer_dist: f64,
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

/// 部品ライブラリは図面ではなくCAD本体側に記録する。
/// 保存先: %APPDATA%\Manual-CAD\parts.json（取れなければexeと同じフォルダ）
fn part_library_path() -> std::path::PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let dir = std::path::PathBuf::from(appdata).join("Manual-CAD");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("parts.json");
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("manual-cad-parts.json");
        }
    }
    std::path::PathBuf::from("manual-cad-parts.json")
}

fn load_part_library() -> Option<Vec<PartDef>> {
    let text = std::fs::read_to_string(part_library_path()).ok()?;
    serde_json::from_str::<Vec<PartDef>>(&text).ok()
}

fn save_part_library(parts: &[PartDef]) -> Result<std::path::PathBuf, String> {
    let path = part_library_path();
    let text = serde_json::to_string_pretty(parts).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(path)
}


fn ai_settings_path() -> std::path::PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let dir = std::path::PathBuf::from(appdata).join("Manual-CAD");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("ai_settings.json");
    }
    std::path::PathBuf::from("manual-cad-ai-settings.json")
}
fn ai_provider_defaults(provider: &str) -> (&'static str, &'static str) {
    // (既定モデル, 既定ベースURL。Geminiは専用形式のため空)
    match provider {
        "Groq" => ("llama-3.3-70b-versatile", "https://api.groq.com/openai/v1"),
        "Mistral" => ("mistral-small-latest", "https://api.mistral.ai/v1"),
        "OpenRouter" => ("openrouter/free", "https://openrouter.ai/api/v1"),
        "OpenAI互換（カスタム）" => ("", ""),
        _ => ("gemini-3.5-flash", ""),
    }
}
const AI_PROVIDERS: [&str; 5] = ["Gemini", "Groq", "Mistral", "OpenRouter", "OpenAI互換（カスタム）"];
/// 戻り値: (プロバイダ, APIキー, モデル, ベースURL)。プロバイダごとに保存する。
fn load_ai_settings() -> (String, String, String, String) {
    load_ai_settings_for(None)
}
fn load_ai_settings_for(want: Option<&str>) -> (String, String, String, String) {
    let mut provider = "Gemini".to_string();
    let mut saved: Option<serde_json::Value> = None;
    if let Ok(text) = std::fs::read_to_string(ai_settings_path()) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(p) = v.get("provider").and_then(|x| x.as_str()) { provider = p.to_string(); }
            if let Some(w) = want { provider = w.to_string(); }
            saved = v.get("providers").and_then(|m| m.get(&provider)).cloned();
            // 旧形式（単一キー）からの移行
            if saved.is_none() && provider == "Gemini" {
                if let (Some(k), Some(m)) = (v.get("api_key"), v.get("model")) {
                    saved = Some(serde_json::json!({"api_key": k, "model": m, "base_url": ""}));
                }
            }
        }
    }
    if let Some(w) = want { provider = w.to_string(); }
    let (def_model, def_base) = ai_provider_defaults(&provider);
    let get = |k: &str| saved.as_ref().and_then(|v| v.get(k)).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let model = get("model");
    let base = get("base_url");
    (provider, get("api_key"),
     if model.is_empty() { def_model.to_string() } else { model },
     if base.is_empty() { def_base.to_string() } else { base })
}
fn save_ai_settings(provider: &str, key: &str, model: &str, base_url: &str) {
    let mut root = std::fs::read_to_string(ai_settings_path())
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    root["provider"] = serde_json::json!(provider);
    if !root.get("providers").map(|v| v.is_object()).unwrap_or(false) {
        root["providers"] = serde_json::json!({});
    }
    root["providers"][provider] = serde_json::json!({"api_key": key, "model": model, "base_url": base_url});
    let _ = std::fs::write(ai_settings_path(), root.to_string());
}
/// AI APIへ指示を送り、図面要素JSON配列を受け取る（試作）。Gemini専用形式とOpenAI互換形式に対応。
/// 通信はWindows標準のcurl.exeを使う（追加依存なし）。
fn ai_generate(provider: String, base_url: String, api_key: String, model: String, prompt: String, current_json: String) -> Result<Vec<Entity>, String> {
    let entities = ai_generate_once(provider.clone(), base_url.clone(), api_key.clone(), model.clone(), prompt.clone(), current_json.clone())?;
    // 寸法漏れ検査: 隠れ線の位置を示す寸法がなければ、不足を指摘して1回だけ再依頼する
    if prompt.contains("寸法") {
        let dim_xs: Vec<f64> = entities.iter().filter_map(|e| match &e.kind {
            EntityKind::Dimension { start, end, .. } => Some(vec![start.x, end.x]),
            _ => None,
        }).flatten().collect();
        let dim_ys: Vec<f64> = entities.iter().filter_map(|e| match &e.kind {
            EntityKind::Dimension { start, end, .. } => Some(vec![start.y, end.y]),
            _ => None,
        }).flatten().collect();
        let mut missing: Vec<String> = Vec::new();
        for e in &entities {
            if e.layer != "HIDDEN" { continue; }
            if let EntityKind::Line { start, end } = &e.kind {
                if (start.x - end.x).abs() < 0.01 && !dim_xs.iter().any(|x| (x - start.x).abs() <= 0.6) {
                    missing.push(format!("x={}の隠れ線", trim_num(start.x)));
                }
                if (start.y - end.y).abs() < 0.01 && !dim_ys.iter().any(|y| (y - start.y).abs() <= 0.6) {
                    missing.push(format!("y={}の隠れ線", trim_num(start.y)));
                }
            }
        }
        missing.sort();
        missing.dedup();
        if !missing.is_empty() {
            let retry_prompt = format!(
                "{}\n前回の回答では次の位置に寸法がありませんでした: {}。これらの隠れ線・段差の位置を示す寸法を必ず追加して、図面全体を返してください。",
                prompt,
                missing.join("、")
            );
            if let Ok(entities2) = ai_generate_once(provider, base_url, api_key, model, retry_prompt, current_json) {
                return Ok(entities2);
            }
        }
    }
    Ok(entities)
}

fn ai_generate_once(provider: String, base_url: String, api_key: String, model: String, prompt: String, current_json: String) -> Result<Vec<Entity>, String> {
    let instruction = [
        "あなたは2D CADの図面コード生成器です。単位mm、X右・Y上。次の形式の要素JSON配列だけを返してください。説明文やコードフェンスは禁止。",
        "要素形式の例: {\"id\":\"e1\",\"layer\":\"OUTLINE\",\"color_override\":null,\"linetype_override\":null,\"locked\":false,\"kind\":{\"type\":\"line\",\"start\":{\"x\":0,\"y\":0},\"end\":{\"x\":100,\"y\":0}}}",
        "kindの種類: line{start,end} / x_line{origin,dir} / circle{center,radius} / arc{center,radius,start_angle,end_angle}（角度rad、反時計回り） / dimension{start,end,offset}（offsetは数値1つ。{x,y}形式にしない） / radius_dim{center,point} / diameter_dim{center,point} / angle_dim{vertex,p1,p2}",
        "layer: OUTLINE(外形) / CENTER(中心線) / PROJ(投影線) / DIM(寸法) / HIDDEN(隠れ線)。直径指定はradius=直径/2に換算。全座標を数値で書く。座標は{x:数値,y:数値}形式で、[x,y]配列にしない。数値を文字列にしない。offset・radius・height・角度は数値1つ。idは重複させない。",
        &if current_json == "[]" { "現在の図面要素: なし".to_string() } else { format!("現在の図面要素: {}", current_json) },
        &format!("指示: {}", prompt),
        "寸法の指示がある場合は必ずdimension要素を追加すること。寸法線は図形や他の線と重ならない位置に置く: 外形寸法は図形の外側15〜30mm離し、複数の寸法線はoffsetを15mmずつずらして段違いにする。円・穴には直径寸法(diameter_dim)で統一し、半径寸法(radius_dim)は円弧・フィレットだけに使う（直径と半径を混ぜない）、穴位置は中心座標の寸法で示す。隠れ線・段差・肩の位置も寸法で示すこと（側面図で隠れ線だけあって寸法がない状態にしない）。各面ごとに、形状が寸法だけで再現できるか確認して不足分を補う。",
        "指示を反映した図面全体の要素JSON配列を返してください。指示された追加・変更を省略しないこと。",
    ].join("\n");
    let is_gemini = provider == "Gemini";
    let (body, url, auth_header) = if is_gemini {
        (serde_json::json!({
            "contents": [{"parts": [{"text": instruction}]}],
            "generationConfig": {"temperature": 0.2, "responseMimeType": "application/json", "maxOutputTokens": 16384, "thinkingConfig": {"thinkingLevel": "minimal"}}
        }),
        format!("https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent", model.trim()),
        format!("x-goog-api-key: {}", api_key.trim()))
    } else {
        (serde_json::json!({
            "model": model.trim(),
            "messages": [{"role": "user", "content": instruction}],
            "temperature": 0.2
        }),
        format!("{}/chat/completions", base_url.trim().trim_end_matches('/')),
        format!("Authorization: Bearer {}", api_key.trim()))
    };
    let dir = std::env::temp_dir();
    let body_path = dir.join("manual-cad-ai-body.json");
    std::fs::write(&body_path, body.to_string()).map_err(|e| e.to_string())?;
    // 混雑エラー（503/high demand/429）は少し待って自動再試行する
    let mut text = String::new();
    for attempt in 0..4 {
        let output = std::process::Command::new("curl.exe")
            .args(["-sS", "--max-time", "120", "-X", "POST", &url,
                   "-H", "Content-Type: application/json",
                   "-H", &auth_header,
                   "--data-binary", &format!("@{}", body_path.display())])
            .output()
            .map_err(|e| format!("curl.exeを実行できません: {}", e))?;
        text = String::from_utf8_lossy(&output.stdout).to_string();
        let busy = text.contains("high demand") || text.contains("\"code\": 503") || text.contains("\"code\":503")
            || text.contains("\"code\": 429") || text.contains("\"code\":429") || text.contains("RESOURCE_EXHAUSTED");
        if !busy || attempt == 3 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(3 * (attempt as u64 + 1)));
    }
    let _ = std::fs::remove_file(&body_path);
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|_| format!("API応答を解析できません: {}", &text.chars().take(200).collect::<String>()))?;
    if let Some(err) = v.get("error") {
        let msg = err.get("message").and_then(|m| m.as_str()).unwrap_or("不明なエラー");
        return Err(format!("{} APIエラー: {}", provider, msg));
    }
    let reply_owned: String = if is_gemini {
        v.pointer("/candidates/0/content/parts/0/text").and_then(|t| t.as_str()).unwrap_or("").to_string()
    } else {
        v.pointer("/choices/0/message/content").and_then(|t| t.as_str()).unwrap_or("").to_string()
    };
    if reply_owned.is_empty() {
        return Err("API応答に本文がありません".to_string());
    }
    let reply = reply_owned.as_str();
    let cleaned = reply.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```").trim();
    // AIの形式ゆれを吸収: offsetが{x,y}、座標が[ x, y ]、数値が文字列など
    let mut root: serde_json::Value = serde_json::from_str(cleaned)
        .map_err(|e| format!("図面JSONの解析に失敗: {}", e))?;
    fn fix(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(map) => {
                for (k, val) in map.iter_mut() {
                    if k == "offset" {
                        if let serde_json::Value::Object(o) = val {
                            let n = o.get("x").and_then(|x| x.as_f64())
                                .or_else(|| o.get("y").and_then(|y| y.as_f64())).unwrap_or(15.0);
                            *val = serde_json::json!(n);
                        }
                    }
                    if ["start", "end", "center", "point", "vertex", "p1", "p2", "pos", "origin", "dir", "text_offset"].contains(&k.as_str()) {
                        if let serde_json::Value::Array(a) = val {
                            let x = a.first().and_then(|x| x.as_f64()).unwrap_or(0.0);
                            let y = a.get(1).and_then(|y| y.as_f64()).unwrap_or(0.0);
                            *val = serde_json::json!({"x": x, "y": y});
                        } else if let Some(n) = val.as_f64() {
                            *val = serde_json::json!({"x": n, "y": 0.0});
                        }
                    }
                    if ["radius", "height", "start_angle", "end_angle"].contains(&k.as_str()) {
                        if let Some(t) = val.as_str() {
                            if let Ok(n) = t.parse::<f64>() { *val = serde_json::json!(n); }
                        }
                    }
                    fix(val);
                }
            }
            serde_json::Value::Array(a) => { for item in a { fix(item); } }
            _ => {}
        }
    }
    fix(&mut root);
    let entities: Vec<Entity> = serde_json::from_value(root)
        .map_err(|e| format!("図面JSONの解析に失敗: {}", e))?;
    // 検証: ID重複・座標の有限性
    let mut ids = std::collections::HashSet::new();
    for e in &entities {
        if !ids.insert(e.id.clone()) { return Err(format!("IDが重複しています: {}", e.id)); }
        let finite = match &e.kind {
            EntityKind::Line { start, end } => start.x.is_finite() && start.y.is_finite() && end.x.is_finite() && end.y.is_finite(),
            EntityKind::Circle { center, radius } => center.x.is_finite() && center.y.is_finite() && radius.is_finite() && *radius > 0.0,
            _ => true,
        };
        if !finite { return Err(format!("不正な座標・半径があります: {}", e.id)); }
    }
    Ok(entities)
}

impl Default for CadApp {
    fn default() -> Self {
        let layers = vec![
            LayerDef { name: "OUTLINE".into(), color: [120, 255, 160], visible: true, locked: false, linetype: LineType::Solid },
            LayerDef { name: "CENTER".into(), color: [255, 110, 110], visible: true, locked: false, linetype: LineType::Center },
            LayerDef { name: "PROJ".into(), color: [130, 190, 255], visible: true, locked: false, linetype: LineType::Phantom },
            LayerDef { name: "DIM".into(), color: [255, 220, 110], visible: true, locked: false, linetype: LineType::Solid },
            LayerDef { name: "HIDDEN".into(), color: [200, 200, 200], visible: true, locked: false, linetype: LineType::Dashed },
        ];
        let entities: Vec<Entity> = Vec::new(); // 起動時は空図面（サンプルを保存に混ぜない）
        let default_parts = vec![PartDef {
            name: "M6穴マーク".into(),
            anchor: Vec2 { x: 0.0, y: 0.0 },
            entities: vec![
                Entity { id: "p_c".into(), layer: "OUTLINE".into(), color_override: Some([255, 200, 60]), linetype_override: None, locked: false, kind: EntityKind::Circle { center: Vec2 { x: 0.0, y: 0.0 }, radius: 3.0 } },
                Entity { id: "p_o".into(), layer: "OUTLINE".into(), color_override: Some([255, 200, 60]), linetype_override: None, locked: false, kind: EntityKind::Circle { center: Vec2 { x: 0.0, y: 0.0 }, radius: 6.0 } },
            ],
        }];
        let parts = load_part_library().unwrap_or_else(|| {
            let _ = save_part_library(&default_parts);
            default_parts
        });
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
            dim_points: Vec::new(),
            offset_dist: 10.0,
            offset_stage: OffsetStage::Distance,
            offset_target: None,
            focus_command: false,
            drag_select_start: None,
            dragging_dim_text: None,
            dragging_dim_line: None,
            circle_preset_radius: None,
            extend_boundary: None,
            rect_preset_size: None,
            radius_edit: None,
            dim_text_drag_pushed: false,
            group_choice: [0, 0, 0, 0, 0],
            open_group: None,
            array_cols: 3,
            array_rows: 2,
            array_dx: 30.0,
            array_dy: 30.0,
            array_count: 6,
            canvas_rect: egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
            show_parts_window: false,
            show_ai_window: false,
            ai_provider: load_ai_settings().0,
            ai_api_key: load_ai_settings().1,
            ai_model: load_ai_settings().2,
            ai_base_url: load_ai_settings().3,
            ai_prompt: String::new(),
            ime_composing: false,
            last_command: None,
            clipboard_entities: Vec::new(),
            clipboard_anchor: Vec2 { x: 0.0, y: 0.0 },
            grid_step: None,
            queued_click: None,
            dragging_endpoint: None,
            endpoint_drag_pushed: false,
            angle_points: Vec::new(),
            groups: Vec::new(),
            ai_status: String::new(),
            ai_rx: None,
            current_path: None,
            fillet_radius: 5.0,
            chamfer_dist: 5.0,
            osnap_enabled: true,
            ortho_enabled: false,
            active_snap: None,
            command_input: String::new(),
            cmd_log: vec![
                "コマンド: L 線分 / C 円 / REC 長方形 / O オフセット / TR トリム / DIM 寸法 / G グループ化 / X 分解 / BR 分割 / CENTER 中心表示".into(),
                "F3 吸着 / F8 直交 / Ctrl+Z 元に戻す / Ctrl+Y やり直し / Ctrl+左ドラッグで図面移動".into(),
            ],
            cmd_history: Vec::new(),
            history_idx: None,
            new_layer_name: "詳細".into(),
            new_layer_rgb: [180, 120, 255],
            part_name_input: "部品1".into(),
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
        self.undo_stack.push(Snapshot { entities: self.entities.clone(), layers: self.layers.clone(), parts: self.parts.clone(), groups: self.groups.clone() });
        if self.undo_stack.len() > 64 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn undo(&mut self) {
        if let Some(snap) = self.undo_stack.pop() {
            self.redo_stack.push(Snapshot { entities: self.entities.clone(), layers: self.layers.clone(), parts: self.parts.clone(), groups: self.groups.clone() });
            self.entities = snap.entities;
            self.layers = snap.layers;
            self.parts = snap.parts;
            self.groups = snap.groups;
            if self.selected_part >= self.parts.len() {
                self.selected_part = self.parts.len().saturating_sub(1);
            }
            let _ = save_part_library(&self.parts);
            self.cmd_log.push("元に戻しました。".into());
        }
    }

    fn redo(&mut self) {
        if let Some(snap) = self.redo_stack.pop() {
            self.undo_stack.push(Snapshot { entities: self.entities.clone(), layers: self.layers.clone(), parts: self.parts.clone(), groups: self.groups.clone() });
            self.entities = snap.entities;
            self.layers = snap.layers;
            self.parts = snap.parts;
            self.groups = snap.groups;
            if self.selected_part >= self.parts.len() {
                self.selected_part = self.parts.len().saturating_sub(1);
            }
            let _ = save_part_library(&self.parts);
            self.cmd_log.push("やり直しました。".into());
        }
    }

    fn layer_locked(&self, name: &str) -> bool {
        self.layers.iter().find(|l| l.name == name).map(|l| l.locked).unwrap_or(false)
    }
    fn layer_visible(&self, name: &str) -> bool {
        self.layers.iter().find(|l| l.name == name).map_or(true, |l| l.visible)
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

    fn resolve_linetype(&self, e: &Entity) -> LineType {
        e.linetype_override.unwrap_or_else(|| {
            self.layers.iter().find(|l| l.name == e.layer).map(|l| l.linetype).unwrap_or(LineType::Solid)
        })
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
                    check("端点", *start);
                    check("端点", *end);
                    check("中点", Vec2 { x: (start.x + end.x) * 0.5, y: (start.y + end.y) * 0.5 });
                }
                EntityKind::Circle { center, radius } => {
                    check("中心", *center);
                    for q in [
                        Vec2 { x: center.x + radius, y: center.y },
                        Vec2 { x: center.x - radius, y: center.y },
                        Vec2 { x: center.x, y: center.y + radius },
                        Vec2 { x: center.x, y: center.y - radius },
                    ] {
                        check("四半円点", q);
                    }
                }
                EntityKind::Arc { center, radius, start_angle, end_angle } => {
                    check("中心", *center);
                    check("端点", Vec2 { x: center.x + radius * start_angle.cos(), y: center.y + radius * start_angle.sin() });
                    check("端点", Vec2 { x: center.x + radius * end_angle.cos(), y: center.y + radius * end_angle.sin() });
                    for q in [
                        Vec2 { x: center.x + radius, y: center.y },
                        Vec2 { x: center.x - radius, y: center.y },
                        Vec2 { x: center.x, y: center.y + radius },
                        Vec2 { x: center.x, y: center.y - radius },
                    ] {
                        check("四半円点", q);
                    }
                }
                EntityKind::XLine { origin, .. } => {
                    check("端点", *origin);
                }
                EntityKind::Dimension { start, end, .. } => {
                    check("端点", *start);
                    check("端点", *end);
                }
                EntityKind::Text { .. } | EntityKind::RadiusDim { .. } | EntityKind::DiameterDim { .. } | EntityKind::AngleDim { .. } => {}
            }
        }
        // 交点（線分同士・線分と円・円同士）
        let lines: Vec<(Vec2, Vec2)> = self.entities.iter().filter_map(|e| {
            if let EntityKind::Line { start, end } = &e.kind { Some((*start, *end)) } else { None }
        }).collect();
        let circles: Vec<(Vec2, f64)> = self.entities.iter().filter_map(|e| {
            if let EntityKind::Circle { center, radius } = &e.kind { Some((*center, *radius)) } else { None }
        }).collect();
        for i in 0..lines.len() {
            for j in (i + 1)..lines.len() {
                if let Some(p) = segment_intersection(lines[i].0, lines[i].1, lines[j].0, lines[j].1) {
                    check("交点", p);
                }
            }
            for (c, r) in &circles {
                for p in segment_circle_intersections(lines[i].0, lines[i].1, *c, *r) {
                    check("交点", p);
                }
            }
        }
        for i in 0..circles.len() {
            for j in (i + 1)..circles.len() {
                for p in circle_circle_intersections(circles[i].0, circles[i].1, circles[j].0, circles[j].1) {
                    check("交点", p);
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

    fn start_offset(&mut self, dist: Option<f64>) {
        self.tool = ToolMode::Offset;
        self.pending_point = None;
        self.offset_target = None;
        match dist {
            Some(d) if d > 0.0 => {
                self.offset_dist = d;
                self.offset_stage = OffsetStage::Object;
                self.cmd_log.push(format!(
                    "オフセット距離 {}。オフセットするオブジェクトを選択してください。",
                    trim_num(d)
                ));
            }
            _ => {
                self.offset_stage = OffsetStage::Distance;
                self.focus_command = true;
                self.cmd_log.push(format!(
                    "オフセット距離を指定してください（現在 {}）。数値を入力してEnter。",
                    trim_num(self.offset_dist)
                ));
            }
        }
    }

    fn offset_kind_toward(&self, e: &Entity, side: Vec2) -> Option<EntityKind> {
        let dist = self.offset_dist.abs();
        match &e.kind {
            EntityKind::Line { start, end } => {
                let dx = end.x - start.x;
                let dy = end.y - start.y;
                let len = dx.hypot(dy);
                if len < 1e-9 {
                    return None;
                }
                let nx = -dy / len;
                let ny = dx / len;
                let sign = if (side.x - start.x) * nx + (side.y - start.y) * ny >= 0.0 { 1.0 } else { -1.0 };
                Some(EntityKind::Line {
                    start: Vec2 { x: start.x + nx * dist * sign, y: start.y + ny * dist * sign },
                    end: Vec2 { x: end.x + nx * dist * sign, y: end.y + ny * dist * sign },
                })
            }
            EntityKind::XLine { origin, dir } => {
                let len = dir.x.hypot(dir.y);
                if len < 1e-9 {
                    return None;
                }
                let nx = -dir.y / len;
                let ny = dir.x / len;
                let sign = if (side.x - origin.x) * nx + (side.y - origin.y) * ny >= 0.0 { 1.0 } else { -1.0 };
                Some(EntityKind::XLine {
                    origin: Vec2 { x: origin.x + nx * dist * sign, y: origin.y + ny * dist * sign },
                    dir: *dir,
                })
            }
            EntityKind::Circle { center, radius } => {
                let outside = (side.x - center.x).hypot(side.y - center.y) >= *radius;
                let r = if outside { radius + dist } else { radius - dist };
                if r <= 0.0 {
                    return None;
                }
                Some(EntityKind::Circle { center: *center, radius: r })
            }
            EntityKind::Arc { center, radius, start_angle, end_angle } => {
                let outside = (side.x - center.x).hypot(side.y - center.y) >= *radius;
                let r = if outside { radius + dist } else { radius - dist };
                if r <= 0.0 {
                    return None;
                }
                Some(EntityKind::Arc { center: *center, radius: r, start_angle: *start_angle, end_angle: *end_angle })
            }
            EntityKind::Dimension { .. } | EntityKind::Text { .. } | EntityKind::RadiusDim { .. } | EntityKind::DiameterDim { .. } | EntityKind::AngleDim { .. } => None,
        }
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
            self.cmd_log.push("フィレットは現在、2本の線分だけに対応しています。".into());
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
                    color_override: None, linetype_override: None,
                    locked: false,
                    kind: EntityKind::Arc {
                        center: inter,
                        radius,
                        start_angle: (pa.y - inter.y).atan2(pa.x - inter.x),
                        end_angle: (pb.y - inter.y).atan2(pb.x - inter.x),
                    },
                });
                self.cmd_log.push(format!("フィレット R={radius:.1} を追加しました。"));
            }
        }
    }

    fn do_chamfer_two(&mut self, id1: &str, id2: &str, dist: f64) {
        let (Some(i1), Some(i2)) = (
            self.entities.iter().position(|e| e.id == id1),
            self.entities.iter().position(|e| e.id == id2),
        ) else { return; };
        if i1 == i2 || self.entities[i1].locked || self.entities[i2].locked { return; }
        let (EntityKind::Line { start: a1, end: a2 }, EntityKind::Line { start: b1, end: b2 }) =
            (self.entities[i1].kind.clone(), self.entities[i2].kind.clone())
        else {
            self.cmd_log.push("面取りは現在、2本の線分だけに対応しています。".into());
            return;
        };
        let Some(inter) = line_intersect(a1, a2, b1, b2) else {
            self.cmd_log.push("2本の線分が交わっていないため面取りできません。".into());
            return;
        };
        if dist <= 0.0 { return; }
        // 交点から遠い側の端点方向へ dist だけ戻った点が面取り位置
        let far = |p: Vec2, q: Vec2| -> (Vec2, Vec2) {
            let dp = (p.x - inter.x).hypot(p.y - inter.y);
            let dq = (q.x - inter.x).hypot(q.y - inter.y);
            if dp >= dq { (p, q) } else { (q, p) }
        };
        let (a_far, a_near) = far(a1, a2);
        let (b_far, b_near) = far(b1, b2);
        let unit = |to: Vec2| -> Option<Vec2> {
            let dx = to.x - inter.x; let dy = to.y - inter.y;
            let l = dx.hypot(dy);
            if l <= dist { None } else { Some(Vec2 { x: dx / l, y: dy / l }) }
        };
        let (Some(ua), Some(ub)) = (unit(a_far), unit(b_far)) else {
            self.cmd_log.push("面取り距離が線分の長さ以上です。".into());
            return;
        };
        let pa = Vec2 { x: inter.x + ua.x * dist, y: inter.y + ua.y * dist };
        let pb = Vec2 { x: inter.x + ub.x * dist, y: inter.y + ub.y * dist };
        self.push_undo();
        self.entities[i1].kind = EntityKind::Line { start: a_far, end: pa };
        self.entities[i2].kind = EntityKind::Line { start: b_far, end: pb };
        let _ = (a_near, b_near);
        let id = self.next_entity_id();
        self.entities.push(Entity {
            id,
            layer: self.active_layer.clone(),
            color_override: None, linetype_override: None,
            locked: false,
            kind: EntityKind::Line { start: pa, end: pb },
        });
        self.cmd_log.push(format!("面取り C={dist:.1} を追加しました。"));
    }

    fn persist_parts(&mut self) {
        match save_part_library(&self.parts) {
            Ok(path) => self.cmd_log.push(format!("部品ライブラリを本体へ記録しました: {}", path.display())),
            Err(e) => self.cmd_log.push(format!("部品ライブラリの記録に失敗しました: {e}")),
        }
    }

    fn save_to_path(&mut self, path: &std::path::Path) {
        // 拡張子なしで保存された場合は既定のDXFとして .dxf を補う。
        // 補わないと中身DXFの無拡張子ファイルになり、開く側がJSONとして読んで失敗する。
        let owned;
        let path = if path.extension().is_none() {
            owned = path.with_extension("json");
            &owned
        } else {
            path
        };
        let is_json = path.extension().map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false);
        let text = if is_json {
            let data = DrawingFile { version: "0.6".into(), layers: self.layers.clone(), entities: self.entities.clone(), parts: Vec::new(), groups: self.groups.clone() };
            match serde_json::to_string_pretty(&data) { Ok(t) => t, Err(e) => { self.cmd_log.push(format!("保存に失敗しました: {e}")); return; } }
        } else {
            dxf::write_dxf(&self.layers, &self.entities)
        };
        match std::fs::write(path, text) {
            Ok(()) => {
                self.current_path = Some(path.to_path_buf());
                self.cmd_log.push(format!("保存しました: {}", path.display()));
            }
            Err(e) => self.cmd_log.push(format!("保存に失敗しました: {e}")),
        }
    }

    /// 上書き保存（Windows標準 Ctrl+S）。未保存なら名前を付けて保存（既定DXF）。
    fn save_overwrite(&mut self) {
        if let Some(path) = self.current_path.clone() {
            self.save_to_path(&path);
        } else {
            self.save_as();
        }
    }

    /// 名前を付けて保存（Ctrl+Shift+S）。既定はDXF。
    fn save_as(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Manual-CAD図面(JSON)", &["json"])
            .add_filter("DXF図面", &["dxf"])
            .set_file_name("drawing.json")
            .save_file()
        else { return; };
        self.save_to_path(&path);
    }

    /// 開く（Ctrl+O）。DXF/JSONを拡張子で自動判定。
    fn open_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("図面(DXF/JSON)", &["dxf", "json"])
            .add_filter("DXF図面", &["dxf"])
            .add_filter("Manual-CAD図面(JSON)", &["json"])
            .pick_file()
        else { return; };
        // 拡張子で判定し、拡張子が無い/未知の場合は中身（DXFのSECTION）で判定する。
        let is_dxf = match path.extension().and_then(|e| e.to_str()) {
            Some(e) if e.eq_ignore_ascii_case("dxf") => true,
            Some(e) if e.eq_ignore_ascii_case("json") => false,
            _ => std::fs::read_to_string(&path)
                .map(|t| t.lines().take(20).any(|l| l.trim() == "SECTION"))
                .unwrap_or(false),
        };
        if is_dxf {
            match std::fs::read_to_string(&path) {
                Ok(text) => match dxf::parse_dxf(&text) {
                    Ok((layers, entities)) => {
                        self.push_undo();
                        self.layers = layers;
                        self.entities = entities;
                        self.selected_ids.clear();
                        if let Some(first) = self.layers.iter().find(|l| l.name != "0").or_else(|| self.layers.first()) { self.active_layer = first.name.clone(); }
                        self.current_path = Some(path.clone());
                        self.cmd_log.push(format!("読み込みました: {}（要素{}件）", path.display(), self.entities.len()));
                    }
                    Err(e) => self.cmd_log.push(format!("読み込みに失敗しました: {e}")),
                },
                Err(e) => self.cmd_log.push(format!("読み込みに失敗しました: {e}")),
            }
        } else {
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    let parsed = serde_json::from_str::<DrawingFile>(&text).map(|d| (d.layers, d.entities, d.parts, d.groups)).or_else(|_| {
                        serde_json::from_str::<Vec<Entity>>(&text).map(|ents| (self.layers.clone(), ents, Vec::new(), Vec::new()))
                    });
                    match parsed {
                        Ok((layers, entities, parts, groups)) => {
                            self.push_undo();
                            self.layers = layers;
                            self.entities = entities;
                            self.groups = groups;
                            for part in parts {
                                if !self.parts.iter().any(|p| p.name == part.name) { self.parts.push(part); }
                            }
                            self.selected_ids.clear();
                            if let Some(first) = self.layers.iter().find(|l| l.name != "0").or_else(|| self.layers.first()) { self.active_layer = first.name.clone(); }
                            self.current_path = Some(path.clone());
                            self.cmd_log.push(format!("読み込みました: {}（要素{}件）", path.display(), self.entities.len()));
                        }
                        Err(e) => self.cmd_log.push(format!("読み込みに失敗しました: {e}")),
                    }
                }
                Err(e) => self.cmd_log.push(format!("読み込みに失敗しました: {e}")),
            }
        }
    }

    fn save_native(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Manual-CAD図面", &["json"])
            .set_file_name("drawing.json")
            .save_file()
        else {
            return;
        };
        let data = DrawingFile {
            version: "0.6".into(),
            layers: self.layers.clone(),
            entities: self.entities.clone(),
            parts: Vec::new(), // 部品は図面ではなくCAD本体のライブラリに記録する
            groups: self.groups.clone(),
        };
        match serde_json::to_string_pretty(&data) {
            Ok(text) => match std::fs::write(&path, text) {
                Ok(()) => self.cmd_log.push(format!("保存しました: {}", path.display())),
                Err(e) => self.cmd_log.push(format!("保存に失敗しました: {e}")),
            },
            Err(e) => self.cmd_log.push(format!("保存に失敗しました: {e}")),
        }
    }

    fn load_native(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Manual-CAD図面", &["json"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                // 図面ファイル形式と、要素だけのJSON配列（AI出力）の両方を受ける
                let parsed = serde_json::from_str::<DrawingFile>(&text).map(|d| (d.layers, d.entities, d.parts, d.groups)).or_else(|_| {
                    serde_json::from_str::<Vec<Entity>>(&text).map(|ents| (self.layers.clone(), ents, Vec::new(), Vec::new()))
                });
                match parsed {
                    Ok((layers, entities, parts, groups)) => {
                        self.push_undo();
                        self.layers = layers;
                        self.entities = entities;
                        // 旧形式の図面に入っていた部品は本体ライブラリへ取り込む
                        let mut merged = 0;
                        for part in parts {
                            if !self.parts.iter().any(|p| p.name == part.name) {
                                self.parts.push(part);
                                merged += 1;
                            }
                        }
                        if merged > 0 {
                            self.persist_parts();
                        }
                        if self.selected_part >= self.parts.len() {
                            self.selected_part = self.parts.len().saturating_sub(1);
                        }
                        self.selected_ids.clear();
                        if let Some(first) = self.layers.first() {
                            self.active_layer = first.name.clone();
                        }
                        self.cmd_log.push(format!("読み込みました: {}（要素{}件）", path.display(), self.entities.len()));
                    }
                    Err(e) => self.cmd_log.push(format!("読み込みに失敗しました: {e}")),
                }
            }
            Err(e) => self.cmd_log.push(format!("読み込みに失敗しました: {e}")),
        }
    }

    fn export_dxf(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("DXF", &["dxf"])
            .set_file_name("drawing.dxf")
            .save_file()
        else {
            return;
        };
        let text = dxf::write_dxf(&self.layers, &self.entities);
        match std::fs::write(&path, text) {
            Ok(()) => self.cmd_log.push(format!("DXFを書き出しました: {}", path.display())),
            Err(e) => self.cmd_log.push(format!("DXF書き出しに失敗しました: {e}")),
        }
    }

    fn import_dxf(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("DXF", &["dxf"]).pick_file() else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => match dxf::parse_dxf(&text) {
                Ok((layers, entities)) => {
                    self.push_undo();
                    self.layers = layers;
                    self.entities = entities;
                    self.selected_ids.clear();
                    if let Some(first) = self.layers.first() {
                        self.active_layer = first.name.clone();
                    }
                    self.cmd_log.push(format!(
                        "DXFを読み込みました: {}（レイヤー{}件・要素{}件）",
                        path.display(),
                        self.layers.len(),
                        self.entities.len()
                    ));
                }
                Err(e) => self.cmd_log.push(format!("DXF読み込みに失敗しました: {e}")),
            },
            Err(e) => self.cmd_log.push(format!("DXF読み込みに失敗しました: {e}")),
        }
    }

    fn activate_tool(&mut self, mode: ToolMode) {
        // ボタンで始めたコマンドもEnter繰り返しの対象にする
        let cmd = match mode {
            ToolMode::Line => Some("L"),
            ToolMode::XLine => Some("XL"),
            ToolMode::Circle => Some("C"),
            ToolMode::Rect => Some("REC"),
            ToolMode::RectCenter => Some("CREC"),
            ToolMode::Trim => Some("TR"),
            ToolMode::Extend => Some("EX"),
            ToolMode::Dimension => Some("DIM"),
            ToolMode::RadiusDim => Some("RDIM"),
            ToolMode::Fillet => Some("F"),
            ToolMode::Chamfer => Some("CHA"),
            ToolMode::Offset => Some("O"),
            ToolMode::Move => Some("M"),
            ToolMode::Copy => Some("CO"),
            ToolMode::Rotate => Some("RO"),
            ToolMode::Scale => Some("SC"),
            ToolMode::Mirror => Some("MI"),
            ToolMode::PointSym => Some("PS"),
            ToolMode::CircularArray => Some("CA"),
            _ => None,
        };
        if let Some(c) = cmd {
            self.last_command = Some(c.to_string());
        }
        if mode == ToolMode::Offset {
            self.start_offset(None);
            return;
        }
        if mode == ToolMode::Group || mode == ToolMode::Explode {
            self.command_input = if mode == ToolMode::Group { "GROUP".into() } else { "EXPLODE".into() };
            self.execute_command();
            self.tool = ToolMode::Select;
            return;
        }
        self.tool = mode;
        self.pending_point = None;
        self.fillet_first = None;
        self.dim_points.clear();
        self.offset_target = None;
        match mode {
            ToolMode::Mirror => {
                if self.selected_ids.is_empty() {
                    self.cmd_log.push("線対称コピー: 先にコピーする要素を選択してください。".into());
                } else {
                    self.cmd_log.push("線対称コピー: 対称軸の1点目をクリックしてください。".into());
                }
            }
            ToolMode::PointSym => {
                if self.selected_ids.is_empty() {
                    self.cmd_log.push("点対称コピー: 先にコピーする要素を選択してください。".into());
                } else {
                    self.cmd_log.push("点対称コピー: 対称の中心をクリックしてください。".into());
                }
            }
            ToolMode::Move | ToolMode::Copy => {
                if self.selected_ids.is_empty() {
                    self.cmd_log.push("先に要素を選択してください。".into());
                } else {
                    self.cmd_log.push("基点をクリックしてください。".into());
                }
            }
            ToolMode::Rotate => self.cmd_log.push("回転: 要素を選択し、基点をクリックして角度を入力してください。".into()),
            ToolMode::Scale => self.cmd_log.push("尺度変更: 要素を選択し、基点をクリックして倍率を入力してください。".into()),
            ToolMode::Rect => self.cmd_log.push("長方形: 1つ目の角をクリック（サイズは REC 100x60 や角クリック後に 100x60 入力でも可）。".into()),
            ToolMode::RectCenter => self.cmd_log.push("中心長方形: 中心をクリック（サイズは CREC 100x60 や中心クリック後に 100x60 入力でも可）。".into()),
            ToolMode::Extend => {
                self.extend_boundary = None;
                self.cmd_log.push("延長: 境界になる線分・円をクリックしてください。".into());
            }
            ToolMode::Join => {
                self.join_selected_lines();
                self.tool = ToolMode::Select;
            }
            ToolMode::CircularArray => {
                if self.selected_ids.is_empty() {
                    self.cmd_log.push("円形配列: 先に複写する要素を選択してください。".into());
                } else {
                    self.cmd_log.push(format!("円形配列: 個数{}。配列の中心をクリックしてください。", self.array_count));
                }
            }
            _ => {}
        }
    }

    fn transformed_copy(&mut self, src: &Entity, map: &dyn Fn(Vec2) -> Vec2, angle: &dyn Fn(f64) -> f64, flip_arc: bool) -> Entity {
        let kind = match &src.kind {
            EntityKind::Line { start, end } => EntityKind::Line { start: map(*start), end: map(*end) },
            EntityKind::XLine { origin, dir } => {
                let o = map(*origin);
                let d = map(Vec2 { x: origin.x + dir.x, y: origin.y + dir.y });
                EntityKind::XLine { origin: o, dir: Vec2 { x: d.x - o.x, y: d.y - o.y } }
            }
            EntityKind::Circle { center, radius } => EntityKind::Circle { center: map(*center), radius: *radius },
            EntityKind::Arc { center, radius, start_angle, end_angle } => {
                let (a, b) = if flip_arc {
                    (angle(*end_angle), angle(*start_angle))
                } else {
                    (angle(*start_angle), angle(*end_angle))
                };
                EntityKind::Arc { center: map(*center), radius: *radius, start_angle: a, end_angle: b }
            }
            EntityKind::Dimension { start, end, offset, text_offset } => EntityKind::Dimension {
                start: map(*start),
                end: map(*end),
                offset: if flip_arc { -*offset } else { *offset },
                text_offset: *text_offset,
            },
            EntityKind::Text { pos, height, text } => EntityKind::Text { pos: map(*pos), height: *height, text: text.clone() },
            EntityKind::RadiusDim { center, point } => EntityKind::RadiusDim { center: map(*center), point: map(*point) },
            EntityKind::DiameterDim { center, point } => EntityKind::DiameterDim { center: map(*center), point: map(*point) },
            EntityKind::AngleDim { vertex, p1, p2 } => EntityKind::AngleDim { vertex: map(*vertex), p1: map(*p1), p2: map(*p2) },
        };
        Entity {
            id: self.next_entity_id(),
            layer: src.layer.clone(),
            color_override: src.color_override,
            linetype_override: src.linetype_override,
            locked: false,
            kind,
        }
    }

    fn copy_selected_transformed(&mut self, map: &dyn Fn(Vec2) -> Vec2, angle: &dyn Fn(f64) -> f64, flip_arc: bool, label: &str) {
        let srcs: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
        if srcs.is_empty() {
            self.cmd_log.push(format!("{label}: コピーする要素が選択されていません。"));
            return;
        }
        self.push_undo();
        let mut new_ids = Vec::new();
        for src in &srcs {
            let copy = self.transformed_copy(src, map, angle, flip_arc);
            new_ids.push(copy.id.clone());
            self.entities.push(copy);
        }
        self.selected_ids = new_ids;
        self.cmd_log.push(format!("{label}: {}件をコピーしました。", srcs.len()));
    }

    fn execute_rect_array(&mut self) {
        let srcs: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
        if srcs.is_empty() {
            self.cmd_log.push("矩形配列: 先に複写する要素を選択してください。".into());
            return;
        }
        let (cols, rows, dx, dy) = (self.array_cols.max(1), self.array_rows.max(1), self.array_dx, self.array_dy);
        self.push_undo();
        let mut made = 0;
        for row in 0..rows {
            for col in 0..cols {
                if col == 0 && row == 0 {
                    continue;
                }
                let (ox, oy) = (col as f64 * dx, row as f64 * dy);
                for src in &srcs {
                    let copy = self.transformed_copy(src, &|pt| Vec2 { x: pt.x + ox, y: pt.y + oy }, &|a| a, false);
                    self.entities.push(copy);
                    made += 1;
                }
            }
        }
        self.cmd_log.push(format!("矩形配列: 横{cols}×縦{rows}で{made}件を複写しました。"));
    }

    fn execute_circular_array(&mut self, center: Vec2) {
        let srcs: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
        if srcs.is_empty() {
            self.cmd_log.push("円形配列: 先に複写する要素を選択してください。".into());
            return;
        }
        let count = self.array_count.max(2);
        self.push_undo();
        let mut made = 0;
        for k in 1..count {
            let a = std::f64::consts::TAU * k as f64 / count as f64;
            let (cos, sin) = (a.cos(), a.sin());
            for src in &srcs {
                let copy = self.transformed_copy(
                    src,
                    &|pt| {
                        let (x, y) = (pt.x - center.x, pt.y - center.y);
                        Vec2 { x: center.x + x * cos - y * sin, y: center.y + x * sin + y * cos }
                    },
                    &|ang| ang + a,
                    false,
                );
                self.entities.push(copy);
                made += 1;
            }
        }
        self.cmd_log.push(format!("円形配列: {count}個配置で{made}件を複写しました。"));
    }

    fn transform_selected_in_place(&mut self, map: &dyn Fn(Vec2) -> Vec2, angle: &dyn Fn(f64) -> f64, radius_scale: f64, label: &str) {
        let srcs: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
        if srcs.is_empty() {
            self.cmd_log.push(format!("{label}: 先に要素を選択してください。"));
            return;
        }
        self.push_undo();
        for src in &srcs {
            let mut copy = self.transformed_copy(src, map, angle, false);
            copy.id = src.id.clone();
            if radius_scale != 1.0 {
                match &mut copy.kind {
                    EntityKind::Circle { radius, .. } | EntityKind::Arc { radius, .. } => *radius *= radius_scale,
                    EntityKind::Dimension { offset, .. } => *offset *= radius_scale,
                    _ => {}
                }
            }
            if let Some(slot) = self.entities.iter_mut().find(|e| e.id == src.id) {
                *slot = copy;
            }
        }
        self.cmd_log.push(format!("{label}: {}件を変換しました。", srcs.len()));
    }

    fn delete_selected(&mut self) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.push_undo();
        let before = self.entities.len();
        self.entities.retain(|e| !self.selected_ids.contains(&e.id) || e.locked);
        let removed = before - self.entities.len();
        self.selected_ids.clear();
        self.cmd_log.push(format!("{removed}件を削除しました。"));
    }

    fn zoom_extents(&mut self, rect: egui::Rect) {
        let mut min = Vec2 { x: f64::INFINITY, y: f64::INFINITY };
        let mut max = Vec2 { x: f64::NEG_INFINITY, y: f64::NEG_INFINITY };
        for e in &self.entities {
            if let Some((a, b)) = entity_bbox(e) {
                min.x = min.x.min(a.x);
                min.y = min.y.min(a.y);
                max.x = max.x.max(b.x);
                max.y = max.y.max(b.y);
            }
        }
        if !min.x.is_finite() {
            return;
        }
        let w = (max.x - min.x).max(1.0);
        let h = (max.y - min.y).max(1.0);
        self.zoom = ((rect.width() as f64 / w).min(rect.height() as f64 / h) * 0.9).clamp(0.05, 40.0) as f32;
        let cx = (min.x + max.x) * 0.5;
        let cy = (min.y + max.y) * 0.5;
        self.pan = egui::vec2(
            rect.width() * 0.5 - cx as f32 * self.zoom,
            rect.height() * 0.5 + cy as f32 * self.zoom,
        );
        self.cmd_log.push("全体表示にしました。".into());
    }

    fn join_selected_lines(&mut self) {
        let selected: Vec<Entity> = self.entities.iter()
            .filter(|e| self.selected_ids.contains(&e.id) && !e.locked && matches!(e.kind, EntityKind::Line { .. }))
            .cloned().collect();
        if selected.len() < 2 {
            self.cmd_log.push("線統合: 同一直線上の線分を2本以上選択してください。".into());
            return;
        }
        // 方向と直線の位置でグループ化し、端から端まで1本にする
        let mut groups: Vec<(f64, f64, f64, Vec<Entity>)> = Vec::new(); // (角度, 垂直距離, 基準点射影, 要素)
        for e in &selected {
            if let EntityKind::Line { start, end } = e.kind {
                let dx = end.x - start.x;
                let dy = end.y - start.y;
                let len = dx.hypot(dy).max(1e-9);
                let mut ang = dy.atan2(dx);
                if ang < 0.0 { ang += std::f64::consts::PI; }
                if ang >= std::f64::consts::PI { ang -= std::f64::consts::PI; }
                let (ux, uy) = (ang.cos(), ang.sin());
                let perp = -uy * start.x + ux * start.y;
                let _ = len;
                if let Some(g) = groups.iter_mut().find(|g| (g.0 - ang).abs() < 1e-6 && (g.1 - perp).abs() < 1e-6 && g.3[0].layer == e.layer) {
                    g.3.push(e.clone());
                } else {
                    groups.push((ang, perp, 0.0, vec![e.clone()]));
                }
            }
        }
        let mut merged = 0usize;
        let mut new_entities: Vec<Entity> = Vec::new();
        let mut remove_ids: Vec<String> = Vec::new();
        for (ang, perp, _, ents) in &groups {
            if ents.len() < 2 { continue; }
            let (ux, uy) = (ang.cos(), ang.sin());
            let (nx, ny) = (-uy, ux);
            let mut lo = f64::INFINITY;
            let mut hi = f64::NEG_INFINITY;
            for e in ents {
                if let EntityKind::Line { start, end } = e.kind {
                    for q in [start, end] {
                        let t = ux * q.x + uy * q.y;
                        lo = lo.min(t);
                        hi = hi.max(t);
                    }
                }
                remove_ids.push(e.id.clone());
            }
            let mut base = ents[0].clone();
            base.kind = EntityKind::Line {
                start: Vec2 { x: ux * lo + nx * perp, y: uy * lo + ny * perp },
                end: Vec2 { x: ux * hi + nx * perp, y: uy * hi + ny * perp },
            };
            new_entities.push(base);
            merged += ents.len();
        }
        if new_entities.is_empty() {
            self.cmd_log.push("線統合: 同一直線上の線分がありませんでした。".into());
            return;
        }
        self.push_undo();
        self.entities.retain(|e| !remove_ids.contains(&e.id));
        self.selected_ids = new_entities.iter().map(|e| e.id.clone()).collect();
        let n = new_entities.len();
        self.entities.extend(new_entities);
        self.cmd_log.push(format!("線統合: {}本を{}本に統合しました。", merged, n));
    }

    fn extend_line_to_boundary(&mut self, boundary_id: &str, pt: Vec2, snap_tol: f64) {
        let Some(boundary) = self.entities.iter().find(|e| e.id == boundary_id).cloned() else { return; };
        let hit = self.entities.iter().position(|e| {
            e.id != boundary_id && !e.locked && matches!(e.kind, EntityKind::Line { start, end } if dist_to_segment(pt, start, end) <= snap_tol)
        });
        let Some(idx) = hit else { return; };
        let (start, end) = match self.entities[idx].kind {
            EntityKind::Line { start, end } => (start, end),
            _ => return,
        };
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let len = dx.hypot(dy).max(1e-9);
        let (ux, uy) = (dx / len, dy / len);
        // クリックに近い端を伸ばす
        let extend_start = (pt.x - start.x).hypot(pt.y - start.y) < (pt.x - end.x).hypot(pt.y - end.y);
        let mut candidates: Vec<Vec2> = Vec::new();
        match boundary.kind {
            EntityKind::Line { start: bs, end: be } => {
                let bdx = be.x - bs.x;
                let bdy = be.y - bs.y;
                let denom = ux * bdy - uy * bdx;
                if denom.abs() > 1e-9 {
                    let t = ((bs.x - start.x) * bdy - (bs.y - start.y) * bdx) / denom;
                    let q = Vec2 { x: start.x + ux * t, y: start.y + uy * t };
                    // 交点が境界線分の範囲内か
                    let bl = bdx.hypot(bdy).max(1e-9);
                    let bt = ((q.x - bs.x) * bdx + (q.y - bs.y) * bdy) / (bl * bl);
                    if (-0.001..=1.001).contains(&bt) {
                        candidates.push(q);
                    }
                }
            }
            EntityKind::Circle { center, radius } | EntityKind::Arc { center, radius, .. } => {
                let fx = start.x - center.x;
                let fy = start.y - center.y;
                let b = fx * ux + fy * uy;
                let c = fx * fx + fy * fy - radius * radius;
                let disc = b * b - c;
                if disc >= 0.0 {
                    for t in [-b - disc.sqrt(), -b + disc.sqrt()] {
                        candidates.push(Vec2 { x: start.x + ux * t, y: start.y + uy * t });
                    }
                }
            }
            _ => {}
        }
        // 伸ばす方向にある交点のうち一番近いもの
        let chosen = candidates.into_iter().filter(|q| {
            if extend_start {
                (q.x - start.x) * ux + (q.y - start.y) * uy < -1e-6
            } else {
                (q.x - end.x) * ux + (q.y - end.y) * uy > 1e-6
            }
        }).min_by(|a, b| {
            let da = if extend_start { (a.x - start.x).hypot(a.y - start.y) } else { (a.x - end.x).hypot(a.y - end.y) };
            let db = if extend_start { (b.x - start.x).hypot(b.y - start.y) } else { (b.x - end.x).hypot(b.y - end.y) };
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });
        match chosen {
            Some(q) => {
                self.push_undo();
                if let EntityKind::Line { start: s2, end: e2 } = &mut self.entities[idx].kind {
                    if extend_start { *s2 = q; } else { *e2 = q; }
                }
                self.cmd_log.push("線分を境界まで延長しました。".into());
            }
            None => self.cmd_log.push("延長できませんでした（境界と交わりません）。".into()),
        }
    }

    fn draw_rect(&mut self, a: Vec2, b: Vec2) {
        self.push_undo();
        let corners = [
            Vec2 { x: a.x, y: a.y },
            Vec2 { x: b.x, y: a.y },
            Vec2 { x: b.x, y: b.y },
            Vec2 { x: a.x, y: b.y },
        ];
        for i in 0..4 {
            let id = self.next_entity_id();
            self.entities.push(Entity {
                id,
                layer: self.active_layer.clone(),
                color_override: None,
                linetype_override: None,
                locked: false,
                kind: EntityKind::Line { start: corners[i], end: corners[(i + 1) % 4] },
            });
        }
    }

    fn copy_selected_to_clipboard(&mut self, ctx: &egui::Context) {
        let ents: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
        if ents.is_empty() {
            self.cmd_log.push("コピー: 先に要素を選択してください。".into());
            return;
        }
        // 基準点は選択範囲の左下
        let mut anchor = Vec2 { x: f64::INFINITY, y: f64::INFINITY };
        for e in &ents {
            if let Some((a, _)) = entity_bbox(e) {
                anchor.x = anchor.x.min(a.x);
                anchor.y = anchor.y.min(a.y);
            }
        }
        if !anchor.x.is_finite() { anchor = Vec2 { x: 0.0, y: 0.0 }; }
        self.clipboard_anchor = anchor;
        if let Ok(json) = serde_json::to_string(&ents) {
            ctx.copy_text(json);
        }
        self.cmd_log.push(format!("{}件をコピーしました。Ctrl+Vで貼り付け位置をクリックしてください。", ents.len()));
        self.clipboard_entities = ents;
    }

    fn start_paste(&mut self) {
        if self.clipboard_entities.is_empty() {
            self.cmd_log.push("貼り付け: 先にCtrl+Cでコピーしてください。".into());
            return;
        }
        self.tool = ToolMode::Paste;
        self.cmd_log.push("貼り付け: 置きたい位置をクリックしてください（続けて貼れます、Escで終了）。".into());
    }

    fn execute_command(&mut self) {
        let raw = self.command_input.trim().to_string();
        if raw.is_empty() {
            // Enter空入力で直前のコマンドを繰り返す
            if let Some(last) = self.last_command.clone() {
                self.command_input = last;
                self.execute_command();
            } else if self.tool == ToolMode::Line {
                self.pending_point = None;
                self.tool = ToolMode::Select;
            }
            return;
        }
        if raw.chars().next().map_or(false, |c| c.is_ascii_alphabetic()) {
            self.last_command = Some(raw.clone());
        }
        self.cmd_history.push(raw.clone());
        self.history_idx = None;
        self.cmd_log.push(format!("> {raw}"));
        // 座標入力 x,y（作図中のクリック代わり）
        if self.tool != ToolMode::Select && raw.contains(',') {
            let nums: Vec<f64> = raw.split(',').filter_map(|t| t.trim().parse::<f64>().ok()).collect();
            if nums.len() == 2 {
                self.queued_click = Some(Vec2 { x: nums[0], y: nums[1] });
                self.command_input.clear();
                return;
            }
        }
        if matches!(self.tool, ToolMode::Rotate | ToolMode::Scale) {
            if let (Some(base), Ok(v)) = (self.pending_point, raw.parse::<f64>()) {
                if self.tool == ToolMode::Rotate {
                    let a = v.to_radians();
                    let (cos, sin) = (a.cos(), a.sin());
                    self.transform_selected_in_place(
                        &|q| {
                            let (x, y) = (q.x - base.x, q.y - base.y);
                            Vec2 { x: base.x + x * cos - y * sin, y: base.y + x * sin + y * cos }
                        },
                        &|ang| ang + a,
                        1.0,
                        "回転",
                    );
                } else if v > 0.0 {
                    self.transform_selected_in_place(
                        &|q| Vec2 { x: base.x + (q.x - base.x) * v, y: base.y + (q.y - base.y) * v },
                        &|ang| ang,
                        v,
                        "尺度変更",
                    );
                }
                self.pending_point = None;
                self.command_input.clear();
                return;
            }
        }
        if matches!(self.tool, ToolMode::Rect | ToolMode::RectCenter) {
            let cleaned = raw.replace(['x', 'X', ',', '×'], " ");
            let nums: Vec<f64> = cleaned.split_whitespace().filter_map(|t| t.parse::<f64>().ok()).collect();
            if nums.len() == 2 && nums[0] > 0.0 && nums[1] > 0.0 {
                let (w, h) = (nums[0], nums[1]);
                if let Some(a) = self.pending_point.take() {
                    if self.tool == ToolMode::RectCenter {
                        self.draw_rect(Vec2 { x: a.x - w / 2.0, y: a.y - h / 2.0 }, Vec2 { x: a.x + w / 2.0, y: a.y + h / 2.0 });
                    } else {
                        self.draw_rect(a, Vec2 { x: a.x + w, y: a.y + h });
                    }
                    self.cmd_log.push(format!("長方形 {}×{} を作図しました。", trim_num(w), trim_num(h)));
                } else {
                    self.rect_preset_size = Some((w, h));
                    self.cmd_log.push(format!("長方形 {}×{}。{}をクリックしてください。", trim_num(w), trim_num(h),
                        if self.tool == ToolMode::RectCenter { "中心" } else { "1つ目の角" }));
                }
                self.command_input.clear();
                return;
            }
        }
        if self.tool == ToolMode::Circle {
            let v = raw.trim().trim_start_matches(['R', 'r']).parse::<f64>().ok()
                .or_else(|| raw.trim().strip_prefix(['D', 'd']).and_then(|x| x.parse::<f64>().ok()).map(|d| d / 2.0));
            if let Some(r) = v {
                if r > 0.0 {
                    if let Some(c) = self.pending_point {
                        self.push_undo();
                        let id = self.next_entity_id();
                        self.entities.push(Entity { id, layer: self.active_layer.clone(), color_override: None, linetype_override: None, locked: false, kind: EntityKind::Circle { center: c, radius: r } });
                        self.pending_point = None;
                        self.cmd_log.push(format!("円を作図しました（R{}）。", trim_num(r)));
                    } else {
                        self.circle_preset_radius = Some(r);
                        self.cmd_log.push(format!("円の半径R{}。中心をクリックしてください。", trim_num(r)));
                    }
                } else {
                    self.cmd_log.push("半径は正の数値で指定してください。".into());
                }
                self.command_input.clear();
                return;
            }
        }
        if self.tool == ToolMode::Offset && self.offset_stage == OffsetStage::Distance {
            if let Ok(d) = raw.parse::<f64>() {
                if d > 0.0 {
                    self.offset_dist = d;
                    self.offset_stage = OffsetStage::Object;
                    self.cmd_log.push(format!(
                        "オフセット距離 {}。オフセットするオブジェクトを選択してください。",
                        trim_num(d)
                    ));
                } else {
                    self.cmd_log.push("距離は正の数値で指定してください。".into());
                }
                self.command_input.clear();
                return;
            }
        }
        let parts: Vec<&str> = raw.split_whitespace().collect();
        match parts[0].to_uppercase().as_str() {
            "L" => { self.tool = ToolMode::Line; self.pending_point = None; }
            "XL" => { self.tool = ToolMode::XLine; self.pending_point = None; }
            "C" => {
                self.tool = ToolMode::Circle;
                self.pending_point = None;
                if let Some(r) = parts.get(1).and_then(|x| x.trim_start_matches(['R', 'r']).parse::<f64>().ok()) {
                    if r > 0.0 {
                        self.circle_preset_radius = Some(r);
                        self.cmd_log.push(format!("円の半径R{}。中心をクリックしてください。", trim_num(r)));
                    }
                } else {
                    self.cmd_log.push("円: 中心をクリック後、半径を数値入力（例 R10）でも決められます。".into());
                }
            }
            "TR" => { self.tool = ToolMode::Trim; self.pending_point = None; }
            "EX" | "EXTEND" => self.activate_tool(ToolMode::Extend),
            "J" | "JOIN" => self.join_selected_lines(),
            "GROUP" | "G" => {
                if self.selected_ids.len() < 2 {
                    self.cmd_log.push("グループ化: 2つ以上の要素を選択してから実行してください。".into());
                } else {
                    self.push_undo();
                    let ids = self.selected_ids.clone();
                    self.groups.retain(|g| !g.iter().any(|id| ids.contains(id)));
                    self.cmd_log.push(format!("{}件をグループ化しました。1つクリックで全体が選択されます。", ids.len()));
                    self.groups.push(ids);
                }
            }
            "SAVEJSON" | "JSON" => self.save_native(),
            "DXF" | "SAVEDXF" => self.export_dxf(),
            "BR" | "BREAK" => {
                self.tool = ToolMode::Break;
                self.cmd_log.push("分割: 線分の分けたい位置をクリックしてください。".into());
            }
            "EXPLODE" | "X" => {
                if self.selected_ids.is_empty() {
                    self.cmd_log.push("分解: 要素を選択してから実行してください。".into());
                } else {
                    self.push_undo();
                    let ids = self.selected_ids.clone();
                    // グループは解除
                    self.groups.retain(|g| !g.iter().any(|id| ids.contains(id)));
                    // 寸法は線分と文字に分解
                    let mut added: Vec<Entity> = Vec::new();
                    let mut remove: Vec<String> = Vec::new();
                    for e in self.entities.iter().filter(|e| ids.contains(&e.id)) {
                        let mut mk = |kind: EntityKind, added: &mut Vec<Entity>| {
                            added.push(Entity { id: format!("{}_x{}", e.id, added.len()), layer: e.layer.clone(), color_override: e.color_override, linetype_override: e.linetype_override, locked: false, kind });
                        };
                        match &e.kind {
                            EntityKind::Dimension { start, end, offset, .. } => {
                                let (a, b) = dimension_line_points(*start, *end, *offset);
                                mk(EntityKind::Line { start: *start, end: a }, &mut added);
                                mk(EntityKind::Line { start: *end, end: b }, &mut added);
                                mk(EntityKind::Line { start: a, end: b }, &mut added);
                                let dist = (end.x - start.x).hypot(end.y - start.y);
                                mk(EntityKind::Text { pos: Vec2 { x: (a.x + b.x) * 0.5, y: (a.y + b.y) * 0.5 }, height: 3.5, text: format!("{dist:.1}") }, &mut added);
                                remove.push(e.id.clone());
                            }
                            EntityKind::RadiusDim { center, point } => {
                                mk(EntityKind::Line { start: *center, end: *point }, &mut added);
                                let r = (point.x - center.x).hypot(point.y - center.y);
                                mk(EntityKind::Text { pos: Vec2 { x: (center.x + point.x) * 0.5, y: (center.y + point.y) * 0.5 }, height: 3.5, text: format!("R{r:.1}") }, &mut added);
                                remove.push(e.id.clone());
                            }
                            EntityKind::DiameterDim { center, point } => {
                                let other = Vec2 { x: 2.0 * center.x - point.x, y: 2.0 * center.y - point.y };
                                mk(EntityKind::Line { start: other, end: *point }, &mut added);
                                let r = (point.x - center.x).hypot(point.y - center.y);
                                mk(EntityKind::Text { pos: *center, height: 3.5, text: format!("φ{:.1}", r * 2.0) }, &mut added);
                                remove.push(e.id.clone());
                            }
                            _ => {}
                        }
                    }
                    self.entities.retain(|e| !remove.contains(&e.id));
                    let n = added.len();
                    self.selected_ids = added.iter().map(|e| e.id.clone()).collect();
                    self.entities.extend(added);
                    self.cmd_log.push(format!("分解しました（{}件の要素に）。", n));
                }
            }
            "UNGROUP" | "UG" => {
                if self.selected_ids.is_empty() {
                    self.cmd_log.push("グループ解除: グループの要素を選択してから実行してください。".into());
                } else {
                    self.push_undo();
                    let ids = self.selected_ids.clone();
                    let before = self.groups.len();
                    self.groups.retain(|g| !g.iter().any(|id| ids.contains(id)));
                    self.cmd_log.push(format!("グループを{}件解除しました。", before - self.groups.len()));
                }
            }
            "I" => { self.tool = ToolMode::InsertPart; self.pending_point = None; }
            "M" | "MOVE" => self.activate_tool(ToolMode::Move),
            "CO" | "CP" | "COPY" => self.activate_tool(ToolMode::Copy),
            "RO" | "ROTATE" => self.activate_tool(ToolMode::Rotate),
            "SC" | "SCALE" => self.activate_tool(ToolMode::Scale),
            "E" | "ERASE" => self.delete_selected(),
            "REC" | "RECTANG" => {
                self.activate_tool(ToolMode::Rect);
                let cleaned = raw.replace(['x', 'X', ',', '×'], " ");
                let nums: Vec<f64> = cleaned.split_whitespace().skip(1).filter_map(|t| t.parse::<f64>().ok()).collect();
                if nums.len() == 2 && nums[0] > 0.0 && nums[1] > 0.0 {
                    self.rect_preset_size = Some((nums[0], nums[1]));
                    self.cmd_log.push(format!("長方形 {}×{}。1つ目の角をクリックしてください。", trim_num(nums[0]), trim_num(nums[1])));
                }
            }
            "CREC" => {
                self.activate_tool(ToolMode::RectCenter);
                let cleaned = raw.replace(['x', 'X', ',', '×'], " ");
                let nums: Vec<f64> = cleaned.split_whitespace().skip(1).filter_map(|t| t.parse::<f64>().ok()).collect();
                if nums.len() == 2 && nums[0] > 0.0 && nums[1] > 0.0 {
                    self.rect_preset_size = Some((nums[0], nums[1]));
                    self.cmd_log.push(format!("中心長方形 {}×{}。中心をクリックしてください。", trim_num(nums[0]), trim_num(nums[1])));
                }
            }
            "ZE" | "ZOOM" | "CENTER" => { let r = self.canvas_rect; self.zoom_extents(r); }
            "U" | "UNDO" => self.undo(),
            "MI" | "MIRROR" => self.activate_tool(ToolMode::Mirror),
            "PS" => self.activate_tool(ToolMode::PointSym),
            "AR" | "ARRAY" => self.execute_rect_array(),
            "CA" => self.activate_tool(ToolMode::CircularArray),
            "DDIM" => {
                self.tool = ToolMode::DiameterDim;
                self.cmd_log.push("直径寸法: 円をクリックしてください。".into());
            }
            "ADIM" => {
                self.tool = ToolMode::AngleDim;
                self.angle_points.clear();
                self.cmd_log.push("角度寸法: 頂点→1点目→2点目の順にクリックしてください。".into());
            }
            "GRID" => {
                match parts.get(1).and_then(|x| x.parse::<f64>().ok()) {
                    Some(v) if v > 0.0 => {
                        self.grid_step = Some(v);
                        self.cmd_log.push(format!("グリッド吸着 {}mm を有効にしました（GRID 0で解除）。", trim_num(v)));
                    }
                    _ => {
                        self.grid_step = None;
                        self.cmd_log.push("グリッド吸着を解除しました。".into());
                    }
                }
            }
            "RDIM" => {
                self.tool = ToolMode::RadiusDim;
                self.pending_point = None;
                self.cmd_log.push("半径寸法: 円をクリックしてください。".into());
            }
            "DIM" | "D" => {
                self.tool = ToolMode::Dimension;
                self.pending_point = None;
                self.dim_points.clear();
                self.cmd_log.push("寸法: 始点→終点→寸法線の位置の順にクリックしてください。".into());
            }
            "F" => {
                if let Some(r) = parts.get(1).and_then(|s| s.parse::<f64>().ok()) {
                    self.fillet_radius = r;
                }
                self.tool = ToolMode::Fillet;
                self.fillet_first = None;
            }
            "CHA" | "CHAMFER" => {
                if let Some(d) = parts.get(1).and_then(|s| s.parse::<f64>().ok()) {
                    self.chamfer_dist = d;
                }
                self.tool = ToolMode::Chamfer;
                self.fillet_first = None;
                self.cmd_log.push("面取り: 1本目→2本目の線分をクリックしてください。".into());
            }
            "O" | "OFFSET" => {
                let d = parts.get(1).and_then(|s| s.parse::<f64>().ok());
                self.start_offset(d);
            }
            "CLEAR" => {
                self.push_undo();
                let locked_layers: Vec<String> = self.layers.iter().filter(|l| l.locked).map(|l| l.name.clone()).collect();
                self.entities.retain(|e| e.locked || locked_layers.contains(&e.layer));
                self.cmd_log.push("ロックされていない要素を削除しました。".into());
            }
            _ => self.cmd_log.push("不明なコマンドです。".into()),
        }
        self.command_input.clear();
    }

    fn to_world(&self, rect: egui::Rect, p: egui::Pos2) -> Vec2 {
        Vec2 {
            x: ((p.x - rect.left() - self.pan.x) / self.zoom) as f64,
            y: -((p.y - rect.top() - self.pan.y) / self.zoom) as f64,
        }
    }

    fn dimension_text_screen_pos(
        &self,
        rect: egui::Rect,
        start: Vec2,
        end: Vec2,
        offset: f64,
        text_offset: Option<Vec2>,
    ) -> egui::Pos2 {
        let (da, db) = dimension_line_points(start, end, offset);
        let sa0 = self.to_screen(rect, start);
        let sb0 = self.to_screen(rect, end);
        let a0 = self.to_screen(rect, da);
        let shift = a0 - sa0;
        let shift_len = shift.length().max(1.0);
        let clamped = shift / shift_len * shift_len.clamp(26.0, 110.0);
        let a = sa0 + clamped;
        let b = sb0 + clamped;
        let dir = (b - a) / (b - a).length().max(1.0);
        let perp = egui::vec2(-dir.y, dir.x);
        let mid = egui::pos2((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
        match text_offset {
            // 移動した文字は寸法線中点からの画面ピクセル差で保持（拡大縮小でずれない）
            Some(off) => egui::pos2(mid.x + off.x as f32, mid.y + off.y as f32),
            None => mid - perp * 9.0,
        }
    }

    fn to_screen(&self, rect: egui::Rect, p: Vec2) -> egui::Pos2 {
        egui::pos2(
            rect.left() + self.pan.x + (p.x as f32) * self.zoom,
            rect.top() + self.pan.y - (p.y as f32) * self.zoom,
        )
    }
}

fn entity_bbox(e: &Entity) -> Option<(Vec2, Vec2)> {
    match &e.kind {
        EntityKind::Line { start, end } => Some((
            Vec2 { x: start.x.min(end.x), y: start.y.min(end.y) },
            Vec2 { x: start.x.max(end.x), y: start.y.max(end.y) },
        )),
        EntityKind::Circle { center, radius } | EntityKind::Arc { center, radius, .. } => Some((
            Vec2 { x: center.x - radius, y: center.y - radius },
            Vec2 { x: center.x + radius, y: center.y + radius },
        )),
        EntityKind::Dimension { start, end, .. } => Some((
            Vec2 { x: start.x.min(end.x), y: start.y.min(end.y) },
            Vec2 { x: start.x.max(end.x), y: start.y.max(end.y) },
        )),
        EntityKind::DiameterDim { center, point } => Some((
            Vec2 { x: center.x.min(point.x) - (point.x - center.x).abs(), y: center.y.min(point.y) - (point.y - center.y).abs() },
            Vec2 { x: center.x.max(point.x) + (point.x - center.x).abs(), y: center.y.max(point.y) + (point.y - center.y).abs() },
        )),
        EntityKind::AngleDim { vertex, p1, p2 } => Some((
            Vec2 { x: vertex.x.min(p1.x).min(p2.x), y: vertex.y.min(p1.y).min(p2.y) },
            Vec2 { x: vertex.x.max(p1.x).max(p2.x), y: vertex.y.max(p1.y).max(p2.y) },
        )),
        EntityKind::RadiusDim { center, point } => Some((
            Vec2 { x: center.x.min(point.x), y: center.y.min(point.y) },
            Vec2 { x: center.x.max(point.x), y: center.y.max(point.y) },
        )),
        EntityKind::Text { pos, height, text } => Some((
            Vec2 { x: pos.x - text.len() as f64 * height * 0.3, y: pos.y - height * 0.5 },
            Vec2 { x: pos.x + text.len() as f64 * height * 0.3, y: pos.y + height * 0.5 },
        )),
        EntityKind::XLine { .. } => None,
    }
}

fn trim_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v}")
    }
}

fn dimension_line_points(start: Vec2, end: Vec2, offset: f64) -> (Vec2, Vec2) {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let len = dx.hypot(dy).max(1e-9);
    let nx = -dy / len * offset;
    let ny = dx / len * offset;
    (
        Vec2 { x: start.x + nx, y: start.y + ny },
        Vec2 { x: end.x + nx, y: end.y + ny },
    )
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

fn segment_intersection(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<Vec2> {
    let r = Vec2 { x: b.x - a.x, y: b.y - a.y };
    let s2 = Vec2 { x: d.x - c.x, y: d.y - c.y };
    let denom = r.x * s2.y - r.y * s2.x;
    if denom.abs() < 1e-12 { return None; }
    let t = ((c.x - a.x) * s2.y - (c.y - a.y) * s2.x) / denom;
    let u = ((c.x - a.x) * r.y - (c.y - a.y) * r.x) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(Vec2 { x: a.x + r.x * t, y: a.y + r.y * t })
    } else { None }
}

fn segment_circle_intersections(a: Vec2, b: Vec2, c: Vec2, r: f64) -> Vec<Vec2> {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let fx = a.x - c.x;
    let fy = a.y - c.y;
    let aa = dx * dx + dy * dy;
    if aa < 1e-12 { return Vec::new(); }
    let bb = 2.0 * (fx * dx + fy * dy);
    let cc = fx * fx + fy * fy - r * r;
    let disc = bb * bb - 4.0 * aa * cc;
    if disc < 0.0 { return Vec::new(); }
    let sq = disc.sqrt();
    let mut out = Vec::new();
    for t in [(-bb - sq) / (2.0 * aa), (-bb + sq) / (2.0 * aa)] {
        if (0.0..=1.0).contains(&t) {
            out.push(Vec2 { x: a.x + dx * t, y: a.y + dy * t });
        }
    }
    out
}

fn circle_circle_intersections(c0: Vec2, r0: f64, c1: Vec2, r1: f64) -> Vec<Vec2> {
    let dx = c1.x - c0.x;
    let dy = c1.y - c0.y;
    let d = dx.hypot(dy);
    if d < 1e-9 || d > r0 + r1 || d < (r0 - r1).abs() { return Vec::new(); }
    let a = (r0 * r0 - r1 * r1 + d * d) / (2.0 * d);
    let h2 = r0 * r0 - a * a;
    if h2 < 0.0 { return Vec::new(); }
    let h = h2.sqrt();
    let xm = c0.x + a * dx / d;
    let ym = c0.y + a * dy / d;
    vec![
        Vec2 { x: xm - h * dy / d, y: ym + h * dx / d },
        Vec2 { x: xm + h * dy / d, y: ym - h * dx / d },
    ]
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

fn clip_segment_to_rect(a: egui::Pos2, b: egui::Pos2, rect: egui::Rect) -> Option<(egui::Pos2, egui::Pos2)> {
    let d = b - a;
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;
    for (p, q) in [
        (-d.x, a.x - rect.left()),
        (d.x, rect.right() - a.x),
        (-d.y, a.y - rect.top()),
        (d.y, rect.bottom() - a.y),
    ] {
        if p.abs() < 1e-9 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
            if t0 > t1 {
                return None;
            }
        }
    }
    Some((a + d * t0, a + d * t1))
}

fn draw_pattern_polyline(painter: &egui::Painter, pts: &[egui::Pos2], linetype: LineType, stroke: egui::Stroke) {
    if pts.len() < 2 {
        return;
    }
    let pattern = linetype.pattern();
    if pattern.is_empty() {
        painter.add(egui::Shape::line(pts.to_vec(), stroke));
        return;
    }
    let mut pattern_idx = 0usize;
    let mut remaining = pattern[0];
    for pair in pts.windows(2) {
        let (mut a, b) = (pair[0], pair[1]);
        let mut seg_len = a.distance(b);
        while seg_len > 0.01 {
            let step = remaining.min(seg_len);
            let t = step / seg_len;
            let next = egui::pos2(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            if pattern_idx % 2 == 0 {
                painter.line_segment([a, next], stroke);
            }
            a = next;
            seg_len -= step;
            remaining -= step;
            if remaining <= 0.01 {
                pattern_idx = (pattern_idx + 1) % pattern.len();
                remaining = pattern[pattern_idx];
            }
        }
    }
}

fn draw_linetype_preview(ui: &mut egui::Ui, linetype: LineType) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(76.0, 14.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let y = rect.center().y;
    draw_pattern_polyline(
        &painter,
        &[egui::pos2(rect.left() + 2.0, y), egui::pos2(rect.right() - 2.0, y)],
        linetype,
        egui::Stroke::new(1.8_f32, egui::Color32::from_rgb(40, 70, 110)),
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IconKind {
    Select,
    Line,
    XLine,
    Circle,
    Offset,
    Trim,
    Fillet,
    Chamfer,
    Insert,
    Dimension,
    Mirror,
    PointSym,
    Array,
    Move,
    Copy,
    Rotate,
    Scale,
    Rect,
    Undo,
    Redo,
    Snap,
    Ortho,
    Open,
    Save,
    SaveAs,
    HiddenAuto,
    DimAuto,
    Ai,
    Extend,
    Join,
    Break,
    Group,
    Explode,
}

/// グループボタン: 本体クリックで現在の工具、右の三角クリックで切り替えメニュー。
/// 戻り値: (本体クリック, 三角クリック, 矩形)
fn group_tool_button(ui: &mut egui::Ui, selected: bool, label: &str, key: &str, kind: IconKind) -> (bool, bool, egui::Rect) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(84.0, 58.0), egui::Sense::click());
    let tri_rect = egui::Rect::from_min_max(egui::pos2(rect.right() - 18.0, rect.top()), rect.max);
    let painter = ui.painter_at(rect);
    let fill = if selected {
        egui::Color32::from_rgb(38, 92, 150)
    } else if response.hovered() {
        egui::Color32::from_rgb(70, 76, 84)
    } else {
        egui::Color32::from_rgb(45, 49, 55)
    };
    painter.rect_filled(rect, 6.0, fill);
    painter.rect_filled(tri_rect, 6.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 70));
    let fg = egui::Color32::WHITE;
    draw_icon(&painter, egui::Rect::from_center_size(egui::pos2(rect.center().x - 9.0, rect.top() + 17.0), egui::vec2(30.0, 30.0)), kind, fg);
    painter.text(egui::pos2(rect.center().x - 9.0, rect.top() + 38.0), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(12.0), fg);
    painter.text(egui::pos2(rect.center().x - 9.0, rect.top() + 51.0), egui::Align2::CENTER_CENTER, key, egui::FontId::proportional(9.0), egui::Color32::LIGHT_GRAY);
    let tc = tri_rect.center();
    painter.add(egui::Shape::convex_polygon(
        vec![egui::pos2(tc.x - 5.0, tc.y - 3.0), egui::pos2(tc.x + 5.0, tc.y - 3.0), egui::pos2(tc.x, tc.y + 4.0)],
        fg,
        egui::Stroke::NONE,
    ));
    let clicked = response.clicked();
    let pos = response.interact_pointer_pos().unwrap_or(rect.center());
    (clicked && !tri_rect.contains(pos), clicked && tri_rect.contains(pos), rect)
}

fn draw_icon(painter: &egui::Painter, rect: egui::Rect, kind: IconKind, color: egui::Color32) {
    let c = rect.center();
    let s = egui::Stroke::new(2.0_f32, color);
    let thin = egui::Stroke::new(1.4_f32, color);
    let p = |dx: f32, dy: f32| egui::pos2(c.x + dx, c.y + dy);
    match kind {
        IconKind::Select => {
            let pts = vec![p(-6.0, -10.0), p(7.0, 2.0), p(1.0, 3.0), p(5.0, 10.0), p(1.0, 11.0), p(-2.0, 4.0), p(-6.0, 8.0)];
            painter.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
        }
        IconKind::Line => {
            painter.line_segment([p(-10.0, 8.0), p(10.0, -8.0)], s);
            for q in [p(-10.0, 8.0), p(10.0, -8.0)] {
                painter.rect_stroke(egui::Rect::from_center_size(q, egui::vec2(6.0, 6.0)), 0.0, thin);
            }
        }
        IconKind::XLine => {
            painter.line_segment([p(-13.0, 9.0), p(13.0, -9.0)], thin);
            painter.circle_filled(c, 2.5, color);
            painter.line_segment([p(-13.0, 4.0), p(-8.0, 9.0)], thin);
            painter.line_segment([p(8.0, -9.0), p(13.0, -4.0)], thin);
        }
        IconKind::Circle => {
            painter.circle_stroke(c, 10.0, s);
            painter.circle_filled(c, 2.0, color);
            painter.line_segment([c, p(7.0, -7.0)], thin);
        }
        IconKind::Offset => {
            painter.line_segment([p(-11.0, 9.0), p(5.0, -9.0)], s);
            for i in 0..3 {
                let t = i as f32 * 6.0;
                painter.line_segment([p(-3.0 + t * 0.55, 9.0 - t), p(0.0 + t * 0.55, 4.0 - t)], thin);
            }
            painter.line_segment([p(-5.0, 0.0), p(4.0, 0.0)], thin);
            painter.line_segment([p(4.0, 0.0), p(1.0, -3.0)], thin);
            painter.line_segment([p(4.0, 0.0), p(1.0, 3.0)], thin);
        }
        IconKind::Trim => {
            painter.line_segment([p(-13.0, 4.0), p(-4.0, 4.0)], s);
            painter.line_segment([p(4.0, 4.0), p(13.0, 4.0)], s);
            painter.line_segment([p(0.0, -10.0), p(0.0, 10.0)], thin);
            let red = egui::Color32::from_rgb(255, 110, 110);
            let rs = egui::Stroke::new(2.0_f32, red);
            painter.line_segment([p(-5.0, -9.0), p(5.0, 1.0)], rs);
            painter.line_segment([p(5.0, -9.0), p(-5.0, 1.0)], rs);
        }
        IconKind::Fillet => {
            painter.line_segment([p(-11.0, 10.0), p(-11.0, -2.0)], s);
            painter.line_segment([p(1.0, -10.0), p(11.0, -10.0)], s);
            let mut pts = Vec::new();
            for i in 0..=8 {
                let a = std::f32::consts::PI + (i as f32 / 8.0) * std::f32::consts::FRAC_PI_2;
                pts.push(egui::pos2(c.x + 1.0 + a.cos() * 12.0, c.y + 2.0 + a.sin() * 12.0));
            }
            painter.add(egui::Shape::line(pts, s));
        }
        IconKind::Chamfer => {
            painter.line_segment([p(-11.0, 10.0), p(-11.0, -1.0)], s);
            painter.line_segment([p(-11.0, -1.0), p(-2.0, -10.0)], s);
            painter.line_segment([p(-2.0, -10.0), p(11.0, -10.0)], s);
        }
        IconKind::Insert => {
            painter.rect_stroke(egui::Rect::from_center_size(p(-3.0, 2.0), egui::vec2(16.0, 16.0)), 2.0, s);
            painter.circle_stroke(p(-3.0, 2.0), 4.0, thin);
            painter.line_segment([p(8.0, -10.0), p(8.0, -2.0)], s);
            painter.line_segment([p(4.0, -6.0), p(12.0, -6.0)], s);
        }
        IconKind::Dimension => {
            painter.line_segment([p(-12.0, -8.0), p(-12.0, 8.0)], thin);
            painter.line_segment([p(12.0, -8.0), p(12.0, 8.0)], thin);
            painter.line_segment([p(-12.0, 0.0), p(12.0, 0.0)], s);
            painter.line_segment([p(-12.0, 0.0), p(-6.0, -3.0)], s);
            painter.line_segment([p(-12.0, 0.0), p(-6.0, 3.0)], s);
            painter.line_segment([p(12.0, 0.0), p(6.0, -3.0)], s);
            painter.line_segment([p(12.0, 0.0), p(6.0, 3.0)], s);
        }
        IconKind::Mirror => {
            painter.line_segment([p(0.0, -11.0), p(0.0, 11.0)], thin);
            painter.line_segment([p(-11.0, 7.0), p(-4.0, -7.0)], s);
            painter.line_segment([p(11.0, 7.0), p(4.0, -7.0)], s);
        }
        IconKind::PointSym => {
            painter.circle_filled(p(0.0, 0.0), 2.0, color);
            painter.line_segment([p(-11.0, -7.0), p(-4.0, 4.0)], s);
            painter.line_segment([p(11.0, 7.0), p(4.0, -4.0)], s);
        }
        IconKind::Array => {
            for dx in [-9.0, 0.0, 9.0] {
                for dy in [-7.0, 7.0] {
                    painter.circle_stroke(p(dx, dy), 3.0, s);
                }
            }
        }
        IconKind::Move => {
            painter.line_segment([p(-11.0, 0.0), p(11.0, 0.0)], s);
            painter.line_segment([p(0.0, -11.0), p(0.0, 11.0)], s);
            painter.line_segment([p(11.0, 0.0), p(6.0, -4.0)], s);
            painter.line_segment([p(11.0, 0.0), p(6.0, 4.0)], s);
        }
        IconKind::Copy => {
            painter.rect_stroke(egui::Rect::from_min_max(p(-11.0, -4.0), p(3.0, 10.0)), 0.0, s);
            painter.rect_stroke(egui::Rect::from_min_max(p(-3.0, -10.0), p(11.0, 4.0)), 0.0, s);
        }
        IconKind::Rotate => {
            painter.circle_stroke(p(0.0, 0.0), 8.0, s);
            painter.line_segment([p(8.0, 0.0), p(12.0, -5.0)], s);
            painter.circle_filled(p(0.0, 0.0), 2.0, color);
        }
        IconKind::Scale => {
            painter.rect_stroke(egui::Rect::from_min_max(p(-11.0, 2.0), p(-1.0, 11.0)), 0.0, thin);
            painter.rect_stroke(egui::Rect::from_min_max(p(-11.0, -11.0), p(11.0, 11.0)), 0.0, s);
        }
        IconKind::Rect => {
            painter.rect_stroke(egui::Rect::from_min_max(p(-12.0, -8.0), p(12.0, 8.0)), 0.0, s);
        }
        IconKind::Undo | IconKind::Redo => {
            let flip = if kind == IconKind::Undo { -1.0 } else { 1.0 };
            let pts = vec![
                p(flip * 10.0, -5.0),
                p(flip * -2.0, -5.0),
                p(flip * -8.0, -1.0),
                p(flip * -8.0, 5.0),
                p(flip * -3.0, 9.0),
                p(flip * 8.0, 9.0),
            ];
            painter.add(egui::Shape::line(pts, s));
            let tip = p(flip * 10.0, -5.0);
            painter.line_segment([tip, p(flip * 4.0, -9.0)], s);
            painter.line_segment([tip, p(flip * 4.0, -1.0)], s);
        }
        IconKind::Snap => {
            painter.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(16.0, 16.0)), 1.0, s);
            painter.circle_filled(c, 2.5, color);
            painter.line_segment([p(-13.0, 0.0), p(-8.0, 0.0)], thin);
            painter.line_segment([p(8.0, 0.0), p(13.0, 0.0)], thin);
            painter.line_segment([p(0.0, -13.0), p(0.0, -8.0)], thin);
            painter.line_segment([p(0.0, 8.0), p(0.0, 13.0)], thin);
        }
        IconKind::Ortho => {
            painter.line_segment([p(-10.0, 10.0), p(-10.0, -10.0)], s);
            painter.line_segment([p(-10.0, 10.0), p(11.0, 10.0)], s);
            painter.rect_stroke(egui::Rect::from_min_size(p(-10.0, 3.0), egui::vec2(7.0, 7.0)), 0.0, thin);
        }

        IconKind::HiddenAuto => {
            // 外形＋破線の隠れ線
            painter.rect_stroke(egui::Rect::from_min_max(p(-12.0, -9.0), p(12.0, 9.0)), 0.0, s);
            for x in [-5.0, 5.0] {
                for (y0, y1) in [(-9.0, -5.0), (-2.0, 2.0), (5.0, 9.0)] {
                    painter.line_segment([p(x, y0), p(x, y1)], thin);
                }
            }
        }
        IconKind::DimAuto => {
            // 寸法線＋自動の星
            painter.line_segment([p(-12.0, -4.0), p(-12.0, 9.0)], thin);
            painter.line_segment([p(8.0, -4.0), p(8.0, 9.0)], thin);
            painter.line_segment([p(-12.0, 4.0), p(8.0, 4.0)], s);
            painter.line_segment([p(-12.0, 4.0), p(-7.0, 1.0)], s);
            painter.line_segment([p(-12.0, 4.0), p(-7.0, 7.0)], s);
            painter.line_segment([p(8.0, 4.0), p(3.0, 1.0)], s);
            painter.line_segment([p(8.0, 4.0), p(3.0, 7.0)], s);
            let star = egui::Stroke::new(1.8_f32, egui::Color32::from_rgb(255, 200, 90));
            painter.line_segment([p(10.0, -11.0), p(10.0, -5.0)], star);
            painter.line_segment([p(7.0, -8.0), p(13.0, -8.0)], star);
        }
        IconKind::Ai => {
            // 吹き出し＋星
            painter.rect_stroke(egui::Rect::from_min_max(p(-12.0, -10.0), p(12.0, 6.0)), 3.0, s);
            painter.line_segment([p(-5.0, 6.0), p(-8.0, 12.0)], s);
            painter.line_segment([p(-8.0, 12.0), p(2.0, 6.0)], s);
            let star = egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 200, 90));
            painter.line_segment([p(0.0, -7.0), p(0.0, 3.0)], star);
            painter.line_segment([p(-5.0, -2.0), p(5.0, -2.0)], star);
            painter.line_segment([p(-3.5, -5.5), p(3.5, 1.5)], star);
            painter.line_segment([p(3.5, -5.5), p(-3.5, 1.5)], star);
        }
        IconKind::Extend => {
            painter.line_segment([p(8.0, -11.0), p(8.0, 11.0)], s);
            painter.line_segment([p(-12.0, 0.0), p(-2.0, 0.0)], s);
            for x in [1.0, 4.0] { painter.line_segment([p(x, 0.0), p(x + 2.0, 0.0)], thin); }
            painter.line_segment([p(8.0, 0.0), p(3.0, -4.0)], thin);
            painter.line_segment([p(8.0, 0.0), p(3.0, 4.0)], thin);
        }
        IconKind::Join => {
            painter.line_segment([p(-12.0, 0.0), p(-3.0, 0.0)], s);
            painter.line_segment([p(3.0, 0.0), p(12.0, 0.0)], s);
            painter.line_segment([p(-3.0, -4.0), p(0.0, 0.0)], thin);
            painter.line_segment([p(-3.0, 4.0), p(0.0, 0.0)], thin);
            painter.line_segment([p(3.0, -4.0), p(0.0, 0.0)], thin);
            painter.line_segment([p(3.0, 4.0), p(0.0, 0.0)], thin);
        }
        IconKind::Break => {
            painter.line_segment([p(-12.0, 0.0), p(-3.0, 0.0)], s);
            painter.line_segment([p(3.0, 0.0), p(12.0, 0.0)], s);
            painter.line_segment([p(0.0, -7.0), p(0.0, 7.0)], thin);
        }
        IconKind::Group => {
            // 破線の枠で囲む
            for (a, b) in [((-12.0,-9.0),(-4.0,-9.0)), ((4.0,-9.0),(12.0,-9.0)), ((-12.0,9.0),(-4.0,9.0)), ((4.0,9.0),(12.0,9.0)), ((-12.0,-9.0),(-12.0,-2.0)), ((-12.0,2.0),(-12.0,9.0)), ((12.0,-9.0),(12.0,-2.0)), ((12.0,2.0),(12.0,9.0))] {
                painter.line_segment([p(a.0, a.1), p(b.0, b.1)], thin);
            }
            painter.line_segment([p(-7.0, 5.0), p(7.0, 5.0)], s);
            painter.line_segment([p(-7.0, 5.0), p(-7.0, -5.0)], s);
            painter.line_segment([p(7.0, 5.0), p(7.0, -5.0)], s);
        }
        IconKind::Explode => {
            painter.line_segment([p(-10.0, 6.0), p(-2.0, 6.0)], s);
            painter.line_segment([p(2.0, -6.0), p(10.0, -6.0)], s);
            painter.line_segment([p(-10.0, 6.0), p(-10.0, -2.0)], s);
            painter.line_segment([p(10.0, -6.0), p(10.0, 2.0)], s);
            painter.line_segment([p(-3.0, -3.0), p(3.0, 3.0)], thin);
            painter.line_segment([p(3.0, -3.0), p(-3.0, 3.0)], thin);
        }
        IconKind::Open => {
            // フォルダ
            painter.line_segment([p(-12.0, 8.0), p(-12.0, -6.0)], s);
            painter.line_segment([p(-12.0, -6.0), p(-4.0, -6.0)], s);
            painter.line_segment([p(-4.0, -6.0), p(-1.0, -2.0)], s);
            painter.line_segment([p(-1.0, -2.0), p(12.0, -2.0)], s);
            painter.line_segment([p(12.0, -2.0), p(9.0, 8.0)], s);
            painter.line_segment([p(9.0, 8.0), p(-12.0, 8.0)], s);
        }
        IconKind::Save | IconKind::SaveAs => {
            // フロッピー
            painter.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(20.0, 20.0)), 1.0, s);
            painter.rect_stroke(egui::Rect::from_min_size(p(-6.0, -10.0), egui::vec2(12.0, 8.0)), 0.0, thin);
            painter.rect_stroke(egui::Rect::from_min_size(p(-7.0, 2.0), egui::vec2(14.0, 8.0)), 0.0, thin);
            if kind == IconKind::SaveAs {
                let pen = egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 200, 90));
                painter.line_segment([p(4.0, 12.0), p(12.0, 4.0)], pen);
                painter.line_segment([p(12.0, 4.0), p(13.0, 1.0)], pen);
            }
        }
    }
}

fn tool_button(ui: &mut egui::Ui, selected: bool, label: &str, key: &str, kind: IconKind) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(66.0, 58.0), egui::Sense::click());
    let painter = ui.painter_at(rect);
    let fill = if selected {
        egui::Color32::from_rgb(38, 92, 150)
    } else if response.hovered() {
        egui::Color32::from_rgb(52, 58, 68)
    } else {
        egui::Color32::from_rgb(34, 38, 46)
    };
    painter.rect_filled(rect, 6.0, fill);
    painter.rect_stroke(rect, 6.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(90, 98, 110)));
    let icon_rect = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 17.0), egui::vec2(30.0, 26.0));
    draw_icon(&painter, icon_rect, kind, egui::Color32::from_rgb(235, 240, 245));
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 39.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(11.0),
        egui::Color32::WHITE,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 51.0),
        egui::Align2::CENTER_CENTER,
        key,
        egui::FontId::proportional(9.0),
        egui::Color32::from_rgb(170, 180, 192),
    );
    response.on_hover_text(format!("{label}（{key}）"))
}

fn layer_display_name(name: &str) -> &str {
    match name {
        "OUTLINE" => "外形線",
        "CENTER" => "中心線",
        "PROJ" => "投影線",
        "DIM" => "寸法",
        "HIDDEN" => "隠れ線",
        other => other,
    }
}

fn install_japanese_font(ctx: &egui::Context) {
    let candidates = [
        r"C:\Windows\Fonts\YuGothM.ttc",
        r"C:\Windows\Fonts\meiryo.ttc",
        r"C:\Windows\Fonts\msgothic.ttc",
        r"Z:\usr\share\fonts\opentype\noto\NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert("japanese".to_owned(), egui::FontData::from_owned(bytes));
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                family.push("japanese".to_owned());
            }
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                family.push("japanese".to_owned());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

impl eframe::App for CadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.ai_rx {
            match rx.try_recv() {
                Ok(Ok(entities)) => {
                    self.push_undo();
                    let n = entities.len();
                    self.entities = entities;
                    self.selected_ids.clear();
                    self.ai_status = format!("AI作図完了: {}件の要素を反映しました（Ctrl+Zで戻せます）。", n);
                    self.cmd_log.push(self.ai_status.clone());
                    self.ai_rx = None;
                }
                Ok(Err(e)) => {
                    self.ai_status = e.clone();
                    self.cmd_log.push(e);
                    self.ai_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => { ctx.request_repaint_after(std::time::Duration::from_millis(200)); }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { self.ai_rx = None; }
            }
        }
        // 日本語変換の確定Enterで改行・実行しないよう、変換中はEnterを捨てる
        {
            let mut composing = self.ime_composing;
            let mut ime_event = false;
            ctx.input(|i| {
                for e in &i.events {
                    if let egui::Event::Ime(ime) = e {
                        ime_event = true;
                        match ime {
                            egui::ImeEvent::Preedit(t) => composing = !t.is_empty(),
                            egui::ImeEvent::Commit(_) | egui::ImeEvent::Disabled => composing = false,
                            egui::ImeEvent::Enabled => {}
                        }
                    }
                }
            });
            if self.ime_composing || ime_event {
                ctx.input_mut(|i| {
                    i.events.retain(|e| !matches!(e, egui::Event::Key { key: egui::Key::Enter, pressed: true, .. }));
                });
            }
            self.ime_composing = composing;
        }
        // 文字ずれ対策: フォント実測に依存しない固定寸法を全体へ適用する
        ctx.style_mut(|style| {
            style.spacing.interact_size.y = 26.0;
            style.spacing.button_padding = egui::vec2(8.0, 4.0);
            style.spacing.item_spacing = egui::vec2(6.0, 4.0);
            style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
            style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
            style.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        });
        {
            let hidden: Vec<String> = self.layers.iter().filter(|l| !l.visible).map(|l| l.name.clone()).collect();
            if !hidden.is_empty() {
                let ents = &self.entities;
                self.selected_ids.retain(|id| ents.iter().find(|e| &e.id == id).map_or(false, |e| !hidden.contains(&e.layer)));
            }
        }
        if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::C))
            && !self.show_ai_window && !self.show_parts_window && self.radius_edit.is_none() {
            if self.selected_ids.is_empty() {
                self.cmd_log.push("起点コピー: 先に要素を選択してください。".into());
            } else {
                self.tool = ToolMode::CopyBase;
                self.cmd_log.push("起点コピー: 起点をクリックしてください。".into());
            }
        }
        if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::C)) && !self.selected_ids.is_empty()
            && !self.show_ai_window && !self.show_parts_window && self.radius_edit.is_none() {
            self.copy_selected_to_clipboard(ctx);
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::V))
            && !self.show_ai_window && !self.show_parts_window && self.radius_edit.is_none() {
            self.start_paste();
        }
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
        if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::S)) {
            self.save_as();
        } else if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::S)) {
            self.save_overwrite();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::O)) {
            self.open_file();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete))
            && !self.selected_ids.is_empty()
            && !self.show_ai_window && !self.show_parts_window && self.radius_edit.is_none()
        {
            self.delete_selected();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) && ctx.memory(|m| m.focused().is_none()) {
            self.command_input.clear();
            self.execute_command();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.tool = ToolMode::Select;
            self.pending_point = None;
            self.fillet_first = None;
            self.dim_points.clear();
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if tool_button(ui, self.tool == ToolMode::Select, "選択", "Esc", IconKind::Select).clicked() {
                    self.activate_tool(ToolMode::Select);
                    self.open_group = None;
                }
                let groups: [(&str, &[(&str, &str, ToolMode, IconKind)]); 5] = [
                    ("直線系", &[("線分", "L", ToolMode::Line, IconKind::Line), ("構築線", "XL", ToolMode::XLine, IconKind::XLine), ("長方形", "REC", ToolMode::Rect, IconKind::Rect), ("中心長方形", "CREC", ToolMode::RectCenter, IconKind::Rect)]),
                    ("円系", &[("円", "C", ToolMode::Circle, IconKind::Circle)]),
                    ("編集系", &[
                        ("トリム", "TR", ToolMode::Trim, IconKind::Trim),
                        ("延長", "EX", ToolMode::Extend, IconKind::Extend),
                        ("線統合", "J", ToolMode::Join, IconKind::Join),
                        ("分割", "BR", ToolMode::Break, IconKind::Break),
                        ("グループ化", "G", ToolMode::Group, IconKind::Group),
                        ("分解", "X", ToolMode::Explode, IconKind::Explode),
                        ("線対称", "MI", ToolMode::Mirror, IconKind::Mirror),
                        ("点対称", "PS", ToolMode::PointSym, IconKind::PointSym),
                        ("円形配列", "CA", ToolMode::CircularArray, IconKind::Array),
                        ("移動", "M", ToolMode::Move, IconKind::Move),
                        ("複写", "CO", ToolMode::Copy, IconKind::Copy),
                        ("回転", "RO", ToolMode::Rotate, IconKind::Rotate),
                        ("尺度", "SC", ToolMode::Scale, IconKind::Scale),
                    ]),
                    ("配置系", &[("部品配置", "I", ToolMode::InsertPart, IconKind::Insert), ("寸法", "DIM", ToolMode::Dimension, IconKind::Dimension), ("半径寸法", "RDIM", ToolMode::RadiusDim, IconKind::Dimension), ("直径寸法", "DDIM", ToolMode::DiameterDim, IconKind::Dimension), ("角度寸法", "ADIM", ToolMode::AngleDim, IconKind::Dimension)]),
                    ("角部系", &[("フィレット", "F", ToolMode::Fillet, IconKind::Fillet), ("面取り", "CHA", ToolMode::Chamfer, IconKind::Chamfer)]),
                ];
                let mut menu_anchor: Option<(usize, egui::Rect)> = None;
                for (gi, (_gname, tools)) in groups.iter().enumerate() {
                    let choice = self.group_choice[gi].min(tools.len() - 1);
                    let (label, key, mode, icon) = tools[choice];
                    let (main_clicked, tri_clicked, rect) = group_tool_button(ui, self.tool == mode, label, key, icon);
                    if tri_clicked {
                        self.open_group = if self.open_group == Some(gi) { None } else { Some(gi) };
                    } else if main_clicked {
                        self.activate_tool(mode);
                        self.open_group = None;
                    }
                    if self.open_group == Some(gi) {
                        menu_anchor = Some((gi, rect));
                    }
                }
                if let Some((gi, rect)) = menu_anchor {
                    let (_gname, tools) = &groups[gi];
                    let mut chosen: Option<usize> = None;
                    egui::Area::new(egui::Id::new("tool_group_menu"))
                        .fixed_pos(egui::pos2(rect.left(), rect.bottom() + 4.0))
                        .order(egui::Order::Foreground)
                        .show(ui.ctx(), |ui| {
                            egui::Frame::popup(ui.style()).show(ui, |ui| {
                                ui.set_min_width(150.0);
                                for (ti, (label, key, _mode, _icon)) in tools.iter().enumerate() {
                                    if ui.selectable_label(self.group_choice[gi] == ti, format!("{label}  ({key})")).clicked() {
                                        chosen = Some(ti);
                                    }
                                }
                            });
                        });
                    if let Some(ti) = chosen {
                        self.group_choice[gi] = ti;
                        self.activate_tool(tools[ti].2);
                        self.open_group = None;
                    }
                }
                ui.separator();
                if tool_button(ui, self.tool == ToolMode::Offset, "オフセット", "O", IconKind::Offset).clicked() {
                    self.activate_tool(ToolMode::Offset);
                    self.open_group = None;
                }
                ui.separator();
                if tool_button(ui, self.osnap_enabled, "吸着", "F3", IconKind::Snap).clicked() {
                    self.osnap_enabled = !self.osnap_enabled;
                }
                if tool_button(ui, self.ortho_enabled, "直交", "F8", IconKind::Ortho).clicked() {
                    self.ortho_enabled = !self.ortho_enabled;
                }
                ui.separator();
                if tool_button(ui, false, "元に戻す", "Ctrl+Z", IconKind::Undo).clicked() {
                    self.undo();
                }
                if tool_button(ui, false, "やり直し", "Ctrl+Y", IconKind::Redo).clicked() {
                    self.redo();
                }
                ui.separator();
                if tool_button(ui, self.show_ai_window, "AI連携", "AI", IconKind::Ai).clicked() { self.show_ai_window = true; }
            });
            ui.separator();
            egui::ScrollArea::horizontal().max_height(96.0).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                // ファイル
                ui.vertical(|ui| {
                    ui.set_min_height(82.0);
                    ui.horizontal(|ui| {
                        if tool_button(ui, false, "開く", "Ctrl+O", IconKind::Open).clicked() { self.open_file(); }
                        if tool_button(ui, false, "上書き保存", "Ctrl+S", IconKind::Save).clicked() { self.save_overwrite(); }
                        if tool_button(ui, false, "名前を付けて", "Ctrl+Shift+S", IconKind::SaveAs).clicked() { self.save_as(); }
                        if tool_button(ui, false, "DXF保存", "DXF", IconKind::Save).clicked() { self.export_dxf(); }
                    });
                    ui.add_sized([210.0, 16.0], egui::Label::new("ファイル（既定JSON）"));
                });
                ui.separator();
                // 画層（AutoCADの画層パネル相当を上に配置）
                ui.vertical(|ui| {
                    ui.set_min_height(82.0);
                    ui.horizontal(|ui| {
                        let active_name = self.active_layer.clone();
                        egui::ComboBox::from_id_salt("active_layer")
                            .selected_text(layer_display_name(&active_name))
                            .width(130.0)
                            .show_ui(ui, |ui| {
                                for l in &self.layers {
                                    ui.selectable_value(&mut self.active_layer, l.name.clone(), layer_display_name(&l.name));
                                }
                            });
                        if let Some(l) = self.layers.iter_mut().find(|l| l.name == active_name) {
                            ui.color_edit_button_srgb(&mut l.color);
                            ui.checkbox(&mut l.visible, "表示");
                            ui.checkbox(&mut l.locked, "ロック");
                        }
                        if ui.add_sized([118.0, 26.0], egui::Button::new("選択をこの画層へ")).clicked() {
                            if self.selected_ids.is_empty() {
                                self.cmd_log.push("画層変更: 先に要素を選択してください。".into());
                            } else {
                                self.push_undo();
                                let target = self.active_layer.clone();
                                let selected = self.selected_ids.clone();
                                let mut n = 0usize;
                                for e in &mut self.entities {
                                    if selected.contains(&e.id) && !e.locked {
                                        e.layer = target.clone();
                                        e.color_override = None;
                                        e.linetype_override = None;
                                        n += 1;
                                    }
                                }
                                self.cmd_log.push(format!("選択{}件を画層「{}」へ移しました（色・線種は画層に従います）。", n, layer_display_name(&target)));
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        let active_name2 = self.active_layer.clone();
                        let mut changed_linetype: Option<LineType> = None;
                        if let Some(l) = self.layers.iter_mut().find(|l| l.name == active_name2) {
                            let prev_lt = l.linetype;
                            egui::ComboBox::from_id_salt("active_linetype")
                                .selected_text(l.linetype.label())
                                .width(150.0)
                                .show_ui(ui, |ui| {
                                    for lt in LineType::ALL {
                                        ui.selectable_value(&mut l.linetype, lt, lt.label());
                                    }
                                });
                            if l.linetype != prev_lt {
                                changed_linetype = Some(l.linetype);
                            }
                            draw_linetype_preview(ui, l.linetype);
                        }
                        if let Some(new_lt) = changed_linetype {
                            if !self.selected_ids.is_empty() {
                                let has_override = self.entities.iter().any(|e| {
                                    self.selected_ids.contains(&e.id)
                                        && !e.locked
                                        && !self.layer_locked(&e.layer)
                                        && e.linetype_override.is_some()
                                });
                                if has_override {
                                    self.push_undo();
                                    let mut cleared = 0usize;
                                    let selected = self.selected_ids.clone();
                                    let locked_layers: Vec<String> = self.layers.iter().filter(|l| l.locked).map(|l| l.name.clone()).collect();
                                    for e in &mut self.entities {
                                        if selected.contains(&e.id)
                                            && !e.locked
                                            && !locked_layers.contains(&e.layer)
                                            && e.linetype_override.is_some()
                                        {
                                            e.linetype_override = None;
                                            cleared += 1;
                                        }
                                    }
                                    self.cmd_log.push(format!(
                                        "画層「{}」の線種を{}に変更しました（選択{}件の線種上書きを解除して追従）。",
                                        layer_display_name(&active_name2),
                                        new_lt.label(),
                                        cleared
                                    ));
                                } else {
                                    self.cmd_log.push(format!(
                                        "画層「{}」の線種を{}に変更しました。",
                                        layer_display_name(&active_name2),
                                        new_lt.label()
                                    ));
                                }
                            }
                        }
                        ui.add(egui::TextEdit::singleline(&mut self.new_layer_name).desired_width(70.0));
                        ui.color_edit_button_srgb(&mut self.new_layer_rgb);
                        if ui.add_sized([76.0, 26.0], egui::Button::new("画層追加")).clicked() && !self.new_layer_name.trim().is_empty() {
                            let name = self.new_layer_name.trim().to_uppercase();
                            if !self.layers.iter().any(|l| l.name == name) {
                                self.layers.push(LayerDef { name: name.clone(), color: self.new_layer_rgb, visible: true, locked: false, linetype: LineType::Solid });
                                self.active_layer = name;
                            }
                        }
                    });
                    ui.add_sized([200.0, 16.0], egui::Label::new("画層"));
                });
                ui.separator();
                // ブロック（部品）
                ui.vertical(|ui| {
                    ui.set_min_height(82.0);
                    ui.horizontal(|ui| {
                        let current = self.parts.get(self.selected_part).map(|p| p.name.clone()).unwrap_or_else(|| "（なし）".into());
                        egui::ComboBox::from_id_salt("part_select")
                            .selected_text(current)
                            .width(130.0)
                            .show_ui(ui, |ui| {
                                let parts_snapshot: Vec<(String, usize)> = self.parts.iter().map(|p| (p.name.clone(), p.entities.len())).collect();
                    for (idx, (part_name, part_count)) in parts_snapshot.into_iter().enumerate() {
                                    if ui.selectable_label(self.selected_part == idx, &part_name).clicked() {
                                        self.selected_part = idx;
                                    }
                                }
                            });
                        if ui.add_sized([76.0, 26.0], egui::Button::new("配置")).clicked() { self.activate_tool(ToolMode::InsertPart); }
                        if ui.add_sized([76.0, 26.0], egui::Button::new("部品管理")).clicked() { self.show_parts_window = true; }
                    });
                    ui.add_sized([200.0, 16.0], egui::Label::new("ブロック（部品）"));
                });
                ui.separator();
                // プロパティ・配列
                ui.vertical(|ui| {
                    ui.set_min_height(82.0);
                    ui.horizontal(|ui| {
                        ui.add_sized([92.0, 26.0], egui::DragValue::new(&mut self.offset_dist).prefix("オフセット: ").speed(0.5));
                        ui.add_sized([92.0, 26.0], egui::DragValue::new(&mut self.fillet_radius).prefix("フィレットR: ").speed(0.5));
                        ui.add_sized([84.0, 26.0], egui::DragValue::new(&mut self.chamfer_dist).prefix("面取りC: ").speed(0.5));
                        if ui.add_sized([76.0, 26.0], egui::Button::new("全体 ZE")).clicked() {
                            let r = self.canvas_rect;
                            self.zoom_extents(r);
                        }
                        if ui.add_sized([76.0, 26.0], egui::Button::new("中心表示")).clicked() {
                            let r = self.canvas_rect;
                            self.zoom_extents(r);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized([76.0, 26.0], egui::DragValue::new(&mut self.array_cols).prefix("列: ").range(1..=50));
                        ui.add_sized([76.0, 26.0], egui::DragValue::new(&mut self.array_rows).prefix("行: ").range(1..=50));
                        ui.add_sized([92.0, 26.0], egui::DragValue::new(&mut self.array_dx).prefix("横: ").speed(1.0));
                        ui.add_sized([92.0, 26.0], egui::DragValue::new(&mut self.array_dy).prefix("縦: ").speed(1.0));
                        if ui.add_sized([76.0, 26.0], egui::Button::new("矩形配列 AR")).clicked() { self.execute_rect_array(); }
                        ui.add_sized([76.0, 26.0], egui::DragValue::new(&mut self.array_count).prefix("円形個数: ").range(2..=100));
                    });
                    ui.add_sized([240.0, 16.0], egui::Label::new(format!("プロパティ（選択中 {}件）", self.selected_ids.len())));
                });
            });

        });

            });

        if self.show_ai_window {
            let mut open = true;
            egui::Window::new("AI連携（試作）")
                .open(&mut open)
                .default_size([460.0, 340.0])
                .show(ctx, |ui| {
                    ui.add_sized([432.0, 42.0], egui::Label::new("指示文をAI APIへ送り、返ってきた図面JSONを作図します。現在の図面も一緒に送るので修正指示もできます。プロバイダごとにキーとモデルを保存します。").wrap());
                    ui.horizontal(|ui| {
                        ui.add_sized([96.0, 26.0], egui::Label::new("プロバイダ:"));
                        let before = self.ai_provider.clone();
                        egui::ComboBox::from_id_salt("ai_provider")
                            .selected_text(self.ai_provider.clone())
                            .show_ui(ui, |ui| {
                                for name in AI_PROVIDERS {
                                    ui.selectable_value(&mut self.ai_provider, name.to_string(), name);
                                }
                            });
                        if self.ai_provider != before {
                            save_ai_settings(&before, &self.ai_api_key, &self.ai_model, &self.ai_base_url);
                            let (_, k, m, b) = load_ai_settings_for(Some(&self.ai_provider.clone()));
                            self.ai_api_key = k; self.ai_model = m; self.ai_base_url = b;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized([96.0, 26.0], egui::Label::new("APIキー:"));
                        ui.add_sized([320.0, 26.0], egui::TextEdit::singleline(&mut self.ai_api_key).password(true));
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized([96.0, 26.0], egui::Label::new("モデル:"));
                        ui.add_sized([320.0, 26.0], egui::TextEdit::singleline(&mut self.ai_model));
                    });
                    if self.ai_provider != "Gemini" {
                        ui.horizontal(|ui| {
                            ui.add_sized([96.0, 26.0], egui::Label::new("ベースURL:"));
                            ui.add_sized([320.0, 26.0], egui::TextEdit::singleline(&mut self.ai_base_url));
                        });
                    }
                    ui.horizontal(|ui| {
                        if ui.add_sized([160.0, 26.0], egui::Button::new("キーとモデルを保存")).clicked() {
                            save_ai_settings(&self.ai_provider, &self.ai_api_key, &self.ai_model, &self.ai_base_url);
                            self.ai_status = "保存しました（%APPDATA%\\Manual-CAD\\ai_settings.json）。".into();
                        }
                    });
                    ui.add_sized([96.0, 20.0], egui::Label::new("指示:"));
                    ui.add_sized([432.0, 88.0], egui::TextEdit::multiline(&mut self.ai_prompt).desired_rows(4)
                        .hint_text("例: 100x60の板を描き、四隅から10mm内側に直径6の穴をあけて"));
                    let busy = self.ai_rx.is_some();
                    if ui.add_enabled(!busy, egui::Button::new(if busy { "送信中…" } else { "送信して作図" })).clicked() {
                        if self.ai_api_key.trim().is_empty() {
                            self.ai_status = "APIキーを入力してください（各プロバイダの無料枠キー）。".into();
                        } else if self.ai_prompt.trim().is_empty() {
                            self.ai_status = "指示を入力してください。".into();
                        } else {
                            save_ai_settings(&self.ai_provider, &self.ai_api_key, &self.ai_model, &self.ai_base_url);
                            let (tx, rx) = std::sync::mpsc::channel();
                            self.ai_rx = Some(rx);
                            self.ai_status = format!("{}へ送信中…", self.ai_provider);
                            let (provider, base, key, model, prompt) = (self.ai_provider.clone(), self.ai_base_url.clone(), self.ai_api_key.clone(), self.ai_model.clone(), self.ai_prompt.clone());
                            let current = serde_json::to_string(&self.entities).unwrap_or_else(|_| "[]".into());
                            std::thread::spawn(move || {
                                let _ = tx.send(ai_generate(provider, base, key, model, prompt, current));
                            });
                        }
                    }
                    if !self.ai_status.is_empty() {
                        ui.separator();
                        ui.label(&self.ai_status);
                    }
                });
            self.show_ai_window = open;
        }
        if self.show_parts_window {
            let mut open = true;
            let mut delete_idx: Option<usize> = None;
            let mut register = false;
            egui::Window::new("部品管理（本体ライブラリ）")
                .open(&mut open)
                .default_size([420.0, 360.0])
                .show(ctx, |ui| {
                    ui.label("部品はCAD本体に記録され、どの図面でも呼び出せます。");
                    ui.separator();
                    ui.heading("登録済み部品");
                    if self.parts.is_empty() {
                        ui.label("登録部品はありません。");
                    }
                    let parts_snapshot: Vec<(String, usize)> = self.parts.iter().map(|p| (p.name.clone(), p.entities.len())).collect();
                    for (idx, (part_name, part_count)) in parts_snapshot.into_iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.selectable_label(self.selected_part == idx, &part_name).clicked() {
                                self.selected_part = idx;
                            }
                            ui.label(format!("{part_count}件"));
                            if ui.button("配置").clicked() {
                                self.selected_part = idx;
                                self.activate_tool(ToolMode::InsertPart);
                            }
                            if ui.button("削除").clicked() {
                                delete_idx = Some(idx);
                            }
                        });
                    }
                    ui.separator();
                    ui.heading("部品の追加");
                    ui.label(format!("選択中の要素: {}件（Shift+クリックやドラッグで複数選択）", self.selected_ids.len()));
                    ui.horizontal(|ui| {
                        ui.label("部品名:");
                        ui.add(egui::TextEdit::singleline(&mut self.part_name_input).desired_width(180.0));
                        if ui.button("選択を部品として追加").clicked() {
                            register = true;
                        }
                    });
                    ui.label("同名の部品がある場合は上書きします。");
                });
            if !open {
                self.show_parts_window = false;
            }
            if let Some(idx) = delete_idx {
                self.push_undo();
                let removed = self.parts.remove(idx);
                if self.selected_part >= self.parts.len() {
                    self.selected_part = self.parts.len().saturating_sub(1);
                }
                self.cmd_log.push(format!("部品「{}」を削除しました。", removed.name));
                self.persist_parts();
            }
            if register {
                if self.selected_ids.is_empty() {
                    self.cmd_log.push("部品登録する要素を先に選択してください。".into());
                } else if self.part_name_input.trim().is_empty() {
                    self.cmd_log.push("部品名を入力してください。".into());
                } else {
                    let name = self.part_name_input.trim().to_string();
                    let anchor = self.entities.iter().find(|e| self.selected_ids.contains(&e.id)).map(|e| match e.kind {
                        EntityKind::Circle { center, .. } => center,
                        EntityKind::Line { start, .. } => start,
                        EntityKind::XLine { origin, .. } => origin,
                        EntityKind::Arc { center, .. } => center,
                        EntityKind::Dimension { start, .. } => start,
                        EntityKind::Text { pos, .. } => pos,
                        EntityKind::RadiusDim { center, .. } => center,
                        EntityKind::DiameterDim { center, .. } => center,
                        EntityKind::AngleDim { vertex, .. } => vertex,
                    }).unwrap_or(Vec2 { x: 0.0, y: 0.0 });
                    let ents: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
                    self.push_undo();
                    if let Some(existing) = self.parts.iter_mut().find(|part| part.name == name) {
                        existing.anchor = anchor;
                        existing.entities = ents;
                    } else {
                        self.parts.push(PartDef { name: name.clone(), anchor, entities: ents });
                        self.selected_part = self.parts.len() - 1;
                    }
                    self.cmd_log.push(format!("部品「{name}」を本体へ登録しました。"));
                    self.persist_parts();
                }
            }
        }

        if let Some((edit_id, mut text)) = self.radius_edit.clone() {
            let mut open = true;
            let mut apply = false;
            egui::Window::new("半径Rの変更").open(&mut open).resizable(false).default_size([260.0, 120.0]).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("半径 R:");
                    let resp = ui.add_sized([110.0, 26.0], egui::TextEdit::singleline(&mut text));
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { apply = true; }
                });
                ui.horizontal(|ui| {
                    if ui.add_sized([76.0, 26.0], egui::Button::new("変更")).clicked() { apply = true; }
                    if ui.add_sized([76.0, 26.0], egui::Button::new("閉じる")).clicked() { apply = false; text = String::new(); }
                });
            });
            if apply {
                if let Ok(r) = text.trim().trim_start_matches(['R', 'r']).parse::<f64>() {
                    if r > 0.0 {
                        self.push_undo();
                        for e in &mut self.entities {
                            if e.id == edit_id {
                                match &mut e.kind {
                                    EntityKind::Circle { radius, .. } | EntityKind::Arc { radius, .. } => *radius = r,
                                    _ => {}
                                }
                            }
                        }
                        self.cmd_log.push(format!("半径をR{}に変更しました。", trim_num(r)));
                        open = false;
                    }
                }
            }
            self.radius_edit = if open && !text.is_empty() { Some((edit_id, text)) } else { None };
        }
        egui::TopBottomPanel::bottom("cmd_panel").exact_height(112.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(62.0).stick_to_bottom(true).show(ui, |ui| {
                for line in &self.cmd_log {
                    ui.label(line);
                }
            });
            let row_width = ui.available_width();
            let (row_rect, _) = ui.allocate_exact_size(egui::vec2(row_width, 30.0), egui::Sense::hover());
            let label_rect = egui::Rect::from_min_size(row_rect.min, egui::vec2(72.0, 26.0));
            let button_rect = egui::Rect::from_min_size(
                egui::pos2(row_rect.right() - 64.0, row_rect.top()),
                egui::vec2(64.0, 26.0),
            );
            let edit_rect = egui::Rect::from_min_max(
                egui::pos2(label_rect.right() + 4.0, row_rect.top()),
                egui::pos2(button_rect.left() - 6.0, row_rect.top() + 26.0),
            );
            ui.put(label_rect, egui::Label::new("コマンド:"));
            let _ = &label_rect;
            let resp = ui.put(
                edit_rect,
                egui::TextEdit::singleline(&mut self.command_input).desired_width(edit_rect.width()),
            );
            // 作図でフォーカスが外れてもコマンド窓へ戻す（他窓の入力中は奪わない）
            if self.focus_command
                || (ctx.memory(|m| m.focused().is_none())
                    && !self.show_ai_window
                    && !self.show_parts_window
                    && self.radius_edit.is_none())
            {
                resp.request_focus();
                self.focus_command = false;
            }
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
            if (resp.has_focus() || resp.lost_focus()) && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.execute_command();
                resp.request_focus();
            }
            if ui.put(button_rect, egui::Button::new("実行")).clicked() {
                self.execute_command();
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
            self.canvas_rect = rect;
            let shift_down = ui.input(|i| i.modifiers.shift);
            let ctrl_down = ui.input(|i| i.modifiers.ctrl);
            if response.dragged_by(egui::PointerButton::Middle)
                || (ctrl_down && response.dragged_by(egui::PointerButton::Primary))
            {
                self.pan += response.drag_delta();
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            } else if ctrl_down && response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
            if self.tool == ToolMode::Select && !ctrl_down {
                if response.drag_started_by(egui::PointerButton::Primary) {
                    let press_pos = ui.input(|i| i.pointer.press_origin()).or_else(|| response.interact_pointer_pos());
                    // ストレッチ: 線分の端点を掴んでドラッグ（同じ点の端点は一緒に動く）
                    if let Some(pos) = press_pos {
                        let world = self.to_world(rect, pos);
                        let tol = (10.0 / self.zoom) as f64;
                        let grip = self.entities.iter().filter(|e| !e.locked && self.layer_visible(&e.layer)).find_map(|e| match &e.kind {
                            EntityKind::Line { start, end } | EntityKind::Dimension { start, end, .. } => {
                                if (start.x - world.x).hypot(start.y - world.y) <= tol { Some(*start) }
                                else if (end.x - world.x).hypot(end.y - world.y) <= tol { Some(*end) }
                                else { None }
                            }
                            _ => None,
                        });
                        if let Some(g) = grip {
                            self.dragging_endpoint = Some(g);
                            self.endpoint_drag_pushed = false;
                            self.drag_select_start = None;
                        }
                    }
                    if self.dragging_endpoint.is_none() {
                    if let Some(pos) = press_pos {
                        let hit_dim = self.entities.iter().find(|e| {
                            if e.locked || !self.layer_visible(&e.layer) {
                                return false;
                            }
                            match &e.kind {
                                EntityKind::Dimension { start, end, offset, text_offset } => {
                                    let tp = self.dimension_text_screen_pos(rect, *start, *end, *offset, *text_offset);
                                    (tp - pos).length() <= 36.0
                                }
                                EntityKind::Text { pos: tp, .. } => {
                                    (self.to_screen(rect, *tp) - pos).length() <= 36.0
                                }
                                _ => false,
                            }
                        }).map(|e| e.id.clone());

                        // 寸法線そのものを掴んだら、引出線を伸ばしながら寸法位置を動かす
                        let hit_dim_line = self.entities.iter().find(|e| {
                            if e.locked || !self.layer_visible(&e.layer) { return false; }
                            match &e.kind {
                                EntityKind::Dimension { start, end, offset, .. } => {
                                    // 描画と同じ画面クランプ後の位置で判定する
                                    let (da, _db) = dimension_line_points(*start, *end, *offset);
                                    let sa0 = self.to_screen(rect, *start);
                                    let sb0 = self.to_screen(rect, *end);
                                    let a0 = self.to_screen(rect, da);
                                    let shift = a0 - sa0;
                                    let shift_len = shift.length().max(1.0);
                                    let clamped = shift / shift_len * shift_len.clamp(26.0, 110.0);
                                    let a = sa0 + clamped;
                                    let b = sb0 + clamped;
                                    let ab = b - a;
                                    let t = if ab.length_sq() > 0.0 { ((pos - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0) } else { 0.0 };
                                    (a + ab * t - pos).length() <= 10.0
                                }
                                _ => false,
                            }
                        }).map(|e| e.id.clone());
                        if let Some(id) = hit_dim_line {
                            self.dragging_dim_line = Some(id.clone());
                            self.dim_text_drag_pushed = false;
                            self.selected_ids = vec![id];
                            self.drag_select_start = None;
                        } else if let Some(id) = hit_dim {
                            self.dragging_dim_text = Some(id.clone());
                            self.dim_text_drag_pushed = false;
                            self.selected_ids = vec![id];
                            self.drag_select_start = None;
                        } else {
                            self.drag_select_start = Some(pos);
                        }
                    }
                    }
                }
                if response.dragged_by(egui::PointerButton::Primary) {
                    if let (Some(old), Some(pos)) = (self.dragging_endpoint, response.interact_pointer_pos()) {
                        if !self.endpoint_drag_pushed {
                            self.push_undo();
                            self.endpoint_drag_pushed = true;
                        }
                        let mut world = self.to_world(rect, pos);
                        if let Some(step) = self.grid_step {
                            world = Vec2 { x: (world.x / step).round() * step, y: (world.y / step).round() * step };
                        }
                        for e in self.entities.iter_mut() {
                            if e.locked { continue; }
                            match &mut e.kind {
                                EntityKind::Line { start, end } | EntityKind::Dimension { start, end, .. } => {
                                    if (start.x - old.x).abs() < 1e-6 && (start.y - old.y).abs() < 1e-6 { *start = world; }
                                    if (end.x - old.x).abs() < 1e-6 && (end.y - old.y).abs() < 1e-6 { *end = world; }
                                }
                                _ => {}
                            }
                        }
                        self.dragging_endpoint = Some(world);
                    }
                    if let (Some(id), Some(pos)) = (self.dragging_dim_line.clone(), response.interact_pointer_pos()) {
                        if !self.dim_text_drag_pushed {
                            self.push_undo();
                            self.dim_text_drag_pushed = true;
                        }
                        let world_pos = self.to_world(rect, pos);
                        if let Some(e) = self.entities.iter_mut().find(|e| e.id == id) {
                            if let EntityKind::Dimension { start, end, offset, .. } = &mut e.kind {
                                let dx = end.x - start.x;
                                let dy = end.y - start.y;
                                let len = (dx * dx + dy * dy).sqrt().max(1e-9);
                                // dimension_line_pointsの法線方向に合わせた符号付き距離
                                *offset = (-dy * (world_pos.x - start.x) + dx * (world_pos.y - start.y)) / len;
                                if offset.abs() < 1.0 { *offset = offset.signum().max(1.0) * 1.0; }
                            }
                        }
                    }
                    if let (Some(id), Some(pos)) = (self.dragging_dim_text.clone(), response.interact_pointer_pos()) {
                        if !self.dim_text_drag_pushed {
                            self.push_undo();
                            self.dim_text_drag_pushed = true;
                        }
                        let world_pos = self.to_world(rect, pos);
                        if let Some(e) = self.entities.iter_mut().find(|e| e.id == id) {
                            if let EntityKind::Text { pos: tp, .. } = &mut e.kind {
                                *tp = world_pos;
                            } else if let EntityKind::Dimension { start, end, offset, text_offset } = &mut e.kind {
                                let (da, db) = dimension_line_points(*start, *end, *offset);
                                let (pan, zoom) = (self.pan, self.zoom);
                                let a = egui::pos2(rect.left() + pan.x + da.x as f32 * zoom, rect.top() + pan.y - da.y as f32 * zoom);
                                let b = egui::pos2(rect.left() + pan.x + db.x as f32 * zoom, rect.top() + pan.y - db.y as f32 * zoom);
                                let mid = egui::pos2((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
                                *text_offset = Some(Vec2 { x: (pos.x - mid.x) as f64, y: (pos.y - mid.y) as f64 });
                            }
                        }
                    }
                }
                if response.drag_stopped_by(egui::PointerButton::Primary) {
                    if self.dragging_endpoint.take().is_some() {
                        self.endpoint_drag_pushed = false;
                        self.cmd_log.push("ストレッチしました。".into());
                    } else if self.dragging_dim_line.take().is_some() {
                        self.dim_text_drag_pushed = false;
                    } else if self.dragging_dim_text.take().is_some() {
                        self.dim_text_drag_pushed = false;
                    } else if let (Some(start), Some(end)) = (self.drag_select_start.take(), response.interact_pointer_pos()) {
                        if (end - start).length() > 4.0 {
                            let crossing = end.x < start.x;
                            let sel = egui::Rect::from_two_pos(start, end);
                            let mut ids = Vec::new();
                            for e in &self.entities {
                                if !self.layer_visible(&e.layer) { continue; }
                                if let Some((a, b)) = entity_bbox(e) {
                                    let sa = self.to_screen(rect, a);
                                    let sb = self.to_screen(rect, b);
                                    let eb = egui::Rect::from_two_pos(sa, sb);
                                    let hit = if crossing { sel.intersects(eb) } else { sel.contains_rect(eb) };
                                    if hit {
                                        ids.push(e.id.clone());
                                    }
                                }
                            }
                            self.cmd_log.push(format!("ドラッグ選択: {}件（{}）", ids.len(), if crossing { "交差" } else { "窓" }));
                            self.selected_ids = ids;
                        }
                    }
                }
            }
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                // カーソル位置を中心にズームし、図面がずれないようにする
                let factor = if scroll > 0.0 { 1.1 } else { 0.9 };
                let new_zoom = (self.zoom * factor).clamp(0.4, 40.0);
                if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
                    let before = self.to_world(rect, pos);
                    self.zoom = new_zoom;
                    let after_screen = self.to_screen(rect, before);
                    self.pan += pos - after_screen;
                } else {
                    self.zoom = new_zoom;
                }
            }

            let pointer_pos = ui.input(|i| i.pointer.hover_pos());
            let mut hover_world = pointer_pos.map(|p| self.to_world(rect, p));
            let snap_tol = (8.0 / self.zoom) as f64;
            self.active_snap = hover_world.and_then(|w| self.find_osnap(w, snap_tol));
            if let Some((_, sp)) = self.active_snap {
                hover_world = Some(sp);
            }
            if let Some(w) = hover_world {
                hover_world = Some(self.apply_ortho(w));
            }
            if self.active_snap.is_none() {
                if let (Some(step), Some(w)) = (self.grid_step, hover_world) {
                    hover_world = Some(Vec2 { x: (w.x / step).round() * step, y: (w.y / step).round() * step });
                }
            }

            if response.clicked_by(egui::PointerButton::Secondary) {
                self.pending_point = None;
                self.fillet_first = None;
                self.dim_points.clear();
                self.tool = ToolMode::Select;
            }

            if response.double_clicked_by(egui::PointerButton::Primary) && self.tool == ToolMode::Select && !ctrl_down {
                if let Some(pt) = hover_world {
                    let hit = self.entities.iter().find(|e| !e.locked && match &e.kind {
                        EntityKind::Circle { center, radius } => ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol,
                        EntityKind::Arc { center, radius, .. } => ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol,
                        _ => false,
                    }).map(|e| {
                        let r = match &e.kind {
                            EntityKind::Circle { radius, .. } | EntityKind::Arc { radius, .. } => *radius,
                            _ => 0.0,
                        };
                        (e.id.clone(), r)
                    });
                    if let Some((id, r)) = hit {
                        self.selected_ids = vec![id.clone()];
                        self.radius_edit = Some((id, trim_num(r)));
                    }
                }
            }
            if (response.clicked_by(egui::PointerButton::Primary) || self.queued_click.is_some()) && !ctrl_down {
                if let Some(pt) = self.queued_click.take().or(hover_world) {
                    match self.tool {
                        ToolMode::Select => {
                            let hit = self.entities.iter().find(|e| self.layer_visible(&e.layer) && match &e.kind {
                                EntityKind::Line { start, end } => dist_to_segment(pt, *start, *end) <= snap_tol,
                                EntityKind::Circle { center, radius } => ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol,
                                EntityKind::Dimension { start, end, offset, text_offset } => {
                                    let (a, b) = dimension_line_points(*start, *end, *offset);
                                    if dist_to_segment(pt, a, b) <= snap_tol {
                                        return true;
                                    }
                                    // 寸法文字の上でも選択できる
                                    let mid = Vec2 { x: (a.x + b.x) * 0.5, y: (a.y + b.y) * 0.5 };
                                    let tp = match text_offset {
                                        Some(off) => Vec2 { x: mid.x + off.x / self.zoom as f64, y: mid.y - off.y / self.zoom as f64 },
                                        None => mid,
                                    };
                                    (pt.x - tp.x).hypot(pt.y - tp.y) <= snap_tol * 3.0
                                }
                                EntityKind::Text { pos, .. } => (pt.x - pos.x).hypot(pt.y - pos.y) <= snap_tol * 3.0,
                                EntityKind::RadiusDim { center, point } => dist_to_segment(pt, *center, *point) <= snap_tol,
                                EntityKind::DiameterDim { center, point } => dist_to_segment(pt, Vec2 { x: 2.0 * center.x - point.x, y: 2.0 * center.y - point.y }, *point) <= snap_tol,
                                EntityKind::AngleDim { vertex, .. } => (pt.x - vertex.x).hypot(pt.y - vertex.y) <= snap_tol * 3.0,
                                _ => false,
                            }).map(|e| e.id.clone());
                            if shift_down {
                                if let Some(id) = hit {
                                    if let Some(pos) = self.selected_ids.iter().position(|x| x == &id) {
                                        self.selected_ids.remove(pos);
                                    } else {
                                        self.selected_ids.push(id);
                                    }
                                }
                            } else {
                                // グループの要素なら全体を選択
                                self.selected_ids = match &hit {
                                    Some(id) => self.groups.iter().find(|g| g.contains(id)).cloned()
                                        .unwrap_or_else(|| vec![id.clone()]),
                                    None => Vec::new(),
                                };
                            }
                        }
                        ToolMode::Line => {
                            if let Some(p1) = self.pending_point {
                                self.push_undo();
                                let id = self.next_entity_id();
                                self.entities.push(Entity { id, layer: self.active_layer.clone(), color_override: None, linetype_override: None, locked: false, kind: EntityKind::Line { start: p1, end: pt } });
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
                                    self.entities.push(Entity { id, layer: "PROJ".into(), color_override: None, linetype_override: None, locked: false, kind: EntityKind::XLine { origin: p1, dir: Vec2 { x: dx, y: dy } } });
                                }
                                self.pending_point = None;
                            } else {
                                self.pending_point = Some(pt);
                            }
                        }
                        ToolMode::Circle => {
                            if self.pending_point.is_none() {
                                if let Some(r) = self.circle_preset_radius {
                                    self.push_undo();
                                    let id = self.next_entity_id();
                                    self.entities.push(Entity { id, layer: self.active_layer.clone(), color_override: None, linetype_override: None, locked: false, kind: EntityKind::Circle { center: pt, radius: r } });
                                    self.cmd_log.push(format!("円を作図しました（R{}）。続けて中心クリックで同じ半径、Escで終了。", trim_num(r)));
                                } else {
                                    self.pending_point = Some(pt);
                                    self.cmd_log.push("円: 半径をクリックするか、コマンドに R10 のように入力してください。".into());
                                    self.focus_command = true;
                                }
                            } else if let Some(c) = self.pending_point {
                                let r = (pt.x - c.x).hypot(pt.y - c.y);
                                if r > 1e-6 {
                                    self.push_undo();
                                    let id = self.next_entity_id();
                                    self.entities.push(Entity { id, layer: self.active_layer.clone(), color_override: None, linetype_override: None, locked: false, kind: EntityKind::Circle { center: c, radius: r } });
                                }
                                self.pending_point = None;
                            } else {
                                self.pending_point = Some(pt);
                            }
                        }
                        ToolMode::Offset => match self.offset_stage {
                            OffsetStage::Distance => {
                                self.cmd_log.push("先にオフセット距離を入力してEnterを押してください。".into());
                                self.focus_command = true;
                            }
                            OffsetStage::Object => {
                                let hit = self.entities.iter().find(|e| match &e.kind {
                                    EntityKind::Line { start, end } => dist_to_segment(pt, *start, *end) <= snap_tol,
                                    EntityKind::Circle { center, radius } => {
                                        ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol
                                    }
                                    EntityKind::Arc { center, radius, .. } => {
                                        ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol
                                    }
                                    EntityKind::XLine { origin, dir } => {
                                        let len = dir.x.hypot(dir.y).max(1e-9);
                                        ((-dir.y / len) * (pt.x - origin.x) + (dir.x / len) * (pt.y - origin.y)).abs() <= snap_tol
                                    }
                                    EntityKind::Dimension { .. } | EntityKind::Text { .. } | EntityKind::RadiusDim { .. } | EntityKind::DiameterDim { .. } | EntityKind::AngleDim { .. } => false,
                                }).map(|e| e.id.clone());
                                if let Some(id) = hit {
                                    self.selected_ids = vec![id.clone()];
                                    self.offset_target = Some(id);
                                    self.offset_stage = OffsetStage::Side;
                                    self.cmd_log.push("オフセットする側の点を指定してください。".into());
                                }
                            }
                            OffsetStage::Side => {
                                if let Some(target_id) = self.offset_target.clone() {
                                    if let Some(src) = self.entities.iter().find(|e| e.id == target_id).cloned() {
                                        match self.offset_kind_toward(&src, pt) {
                                            Some(kind) => {
                                                self.push_undo();
                                                let id = self.next_entity_id();
                                                self.entities.push(Entity {
                                                    id,
                                                    layer: src.layer.clone(),
                                                    color_override: src.color_override,
                                                    linetype_override: src.linetype_override,
                                                    locked: false,
                                                    kind,
                                                });
                                                self.cmd_log.push(
                                                    "オフセットしました。次のオブジェクトを選択してください（Escで終了）。".into(),
                                                );
                                            }
                                            None => {
                                                self.cmd_log.push("その側へはオフセットできません。".into());
                                            }
                                        }
                                    }
                                }
                                self.offset_target = None;
                                self.selected_ids.clear();
                                self.offset_stage = OffsetStage::Object;
                            }
                        },
                        ToolMode::Extend => {
                            if let Some(bid) = self.extend_boundary.clone() {
                                self.extend_line_to_boundary(&bid, pt, snap_tol);
                            } else {
                                let hit = self.entities.iter().find(|e| match &e.kind {
                                    EntityKind::Line { start, end } => dist_to_segment(pt, *start, *end) <= snap_tol,
                                    EntityKind::Circle { center, radius } | EntityKind::Arc { center, radius, .. } =>
                                        ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol,
                                    _ => false,
                                }).map(|e| e.id.clone());
                                if let Some(id) = hit {
                                    self.extend_boundary = Some(id);
                                    self.cmd_log.push("延長: 伸ばしたい線分の、伸ばす側の端近くをクリックしてください。".into());
                                }
                            }
                        }
                        ToolMode::Join => {}
                        ToolMode::Group | ToolMode::Explode => {}
                        ToolMode::Break => {
                            let hit = self.entities.iter().position(|e| {
                                !e.locked && self.layer_visible(&e.layer)
                                    && matches!(e.kind, EntityKind::Line { start, end } if dist_to_segment(pt, start, end) <= snap_tol)
                            });
                            if let Some(idx) = hit {
                                let target = self.entities[idx].clone();
                                if let EntityKind::Line { start: a, end: b } = target.kind {
                                    let dx = b.x - a.x;
                                    let dy = b.y - a.y;
                                    let len2 = (dx * dx + dy * dy).max(1e-12);
                                    let t = (((pt.x - a.x) * dx + (pt.y - a.y) * dy) / len2).clamp(0.0, 1.0);
                                    if t > 0.001 && t < 0.999 {
                                        let mid = Vec2 { x: a.x + dx * t, y: a.y + dy * t };
                                        self.push_undo();
                                        self.entities.remove(idx);
                                        for (s0, s1) in [(a, mid), (mid, b)] {
                                            let mut e = target.clone();
                                            e.id = self.next_entity_id();
                                            e.kind = EntityKind::Line { start: s0, end: s1 };
                                            self.entities.push(e);
                                        }
                                        self.cmd_log.push("線分を2つに分割しました（統合はJ）。".into());
                                    } else {
                                        self.cmd_log.push("分割: 端点ではなく途中でクリックしてください。".into());
                                    }
                                }
                            }
                        }
                        ToolMode::Trim => {
                            // クリックした区間（交点と交点の間）だけを切り取る
                            let hit = self.entities.iter().position(|e| {
                                !e.locked && !self.layer_locked(&e.layer) && self.layer_visible(&e.layer) && matches!(e.kind, EntityKind::Line { start, end } if dist_to_segment(pt, start, end) <= snap_tol)
                            });
                            if let Some(idx) = hit {
                                let target = self.entities[idx].clone();
                                if let EntityKind::Line { start: a, end: b } = target.kind {
                                    let dx = b.x - a.x;
                                    let dy = b.y - a.y;
                                    let len2 = dx * dx + dy * dy;
                                    let param = |q: Vec2| ((q.x - a.x) * dx + (q.y - a.y) * dy) / len2.max(1e-12);
                                    let mut cuts: Vec<f64> = vec![0.0, 1.0];
                                    for (i, e) in self.entities.iter().enumerate() {
                                        if i == idx { continue; }
                                        match &e.kind {
                                            EntityKind::Line { start, end } => {
                                                if let Some(p) = segment_intersection(a, b, *start, *end) {
                                                    cuts.push(param(p));
                                                }
                                            }
                                            EntityKind::Circle { center, radius } | EntityKind::Arc { center, radius, .. } => {
                                                for p in segment_circle_intersections(a, b, *center, *radius) {
                                                    cuts.push(param(p));
                                                }
                                            }
                                            _ => {}
                                        }
                                    }
                                    cuts.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
                                    cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-6);
                                    let click_t = param(pt).clamp(0.0, 1.0);
                                    let mut interval: Option<(f64, f64)> = None;
                                    for w in cuts.windows(2) {
                                        if click_t >= w[0] - 1e-9 && click_t <= w[1] + 1e-9 {
                                            interval = Some((w[0], w[1]));
                                            break;
                                        }
                                    }
                                    self.push_undo();
                                    self.entities.remove(idx);
                                    if let Some((t0, t1)) = interval {
                                        let at = |t: f64| Vec2 { x: a.x + dx * t, y: a.y + dy * t };
                                        let mut kept = 0;
                                        for (s0, s1) in [(0.0, t0), (t1, 1.0)] {
                                            if s1 - s0 > 1e-6 {
                                                kept += 1;
                                                let mut e = target.clone();
                                                e.id = self.next_entity_id();
                                                e.kind = EntityKind::Line { start: at(s0), end: at(s1) };
                                                self.entities.push(e);
                                            }
                                        }
                                        self.cmd_log.push(format!("トリムしました（残り{}区間）。", kept));
                                    }
                                }
                            }
                        }
                        ToolMode::Fillet | ToolMode::Chamfer => {
                            let hit = self.entities.iter().find(|e| matches!(e.kind, EntityKind::Line { .. })).and_then(|_| {
                                self.entities.iter().find(|e| match &e.kind {
                                    EntityKind::Line { start, end } => dist_to_segment(pt, *start, *end) <= snap_tol,
                                    _ => false,
                                }).map(|e| e.id.clone())
                            });
                            if let Some(id) = hit {
                                if let Some(first) = self.fillet_first.clone() {
                                    if self.tool == ToolMode::Chamfer {
                                        self.do_chamfer_two(&first, &id, self.chamfer_dist);
                                    } else {
                                        self.do_fillet_two(&first, &id, self.fillet_radius);
                                    }
                                    self.fillet_first = None;
                                } else {
                                    self.fillet_first = Some(id);
                                }
                            }
                        }
                        ToolMode::DiameterDim => {
                            let hit = self.entities.iter().find_map(|e| match &e.kind {
                                EntityKind::Circle { center, radius }
                                    if ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol * 2.0 =>
                                {
                                    Some((*center, *radius))
                                }
                                _ => None,
                            });
                            if let Some((center, radius)) = hit {
                                let dx = pt.x - center.x;
                                let dy = pt.y - center.y;
                                let len = dx.hypot(dy).max(1e-9);
                                let point = Vec2 { x: center.x + dx / len * radius, y: center.y + dy / len * radius };
                                self.push_undo();
                                let id = self.next_entity_id();
                                self.entities.push(Entity { id, layer: "DIM".into(), color_override: None, linetype_override: None, locked: false, kind: EntityKind::DiameterDim { center, point } });
                                self.cmd_log.push(format!("直径寸法 φ{} を追加しました。", trim_num(radius * 2.0)));
                            } else {
                                self.cmd_log.push("直径寸法: 円の円周をクリックしてください。".into());
                            }
                        }
                        ToolMode::AngleDim => {
                            self.angle_points.push(pt);
                            if self.angle_points.len() == 3 {
                                let (vertex, p1, p2) = (self.angle_points[0], self.angle_points[1], self.angle_points[2]);
                                self.angle_points.clear();
                                self.push_undo();
                                let id = self.next_entity_id();
                                self.entities.push(Entity { id, layer: "DIM".into(), color_override: None, linetype_override: None, locked: false, kind: EntityKind::AngleDim { vertex, p1, p2 } });
                                self.cmd_log.push("角度寸法を追加しました。".into());
                            } else {
                                self.cmd_log.push(format!("角度寸法: あと{}点クリックしてください。", 3 - self.angle_points.len()));
                            }
                        }
                        ToolMode::RadiusDim => {
                            let hit = self.entities.iter().find_map(|e| match &e.kind {
                                EntityKind::Circle { center, radius } | EntityKind::Arc { center, radius, .. }
                                    if ((pt.x - center.x).hypot(pt.y - center.y) - radius).abs() <= snap_tol * 2.0 =>
                                {
                                    Some((*center, *radius))
                                }
                                _ => None,
                            });
                            if let Some((center, radius)) = hit {
                                let dx = pt.x - center.x;
                                let dy = pt.y - center.y;
                                let len = dx.hypot(dy).max(1e-9);
                                let point = Vec2 { x: center.x + dx / len * radius, y: center.y + dy / len * radius };
                                self.push_undo();
                                let id = self.next_entity_id();
                                self.entities.push(Entity { id, layer: "DIM".into(), color_override: None, linetype_override: None, locked: false, kind: EntityKind::RadiusDim { center, point } });
                                self.cmd_log.push(format!("半径寸法 R{} を追加しました。", trim_num(radius)));
                            } else {
                                self.cmd_log.push("半径寸法: 円の円周をクリックしてください。".into());
                            }
                        }
                        ToolMode::Dimension => {
                            self.dim_points.push(pt);
                            if self.dim_points.len() == 3 {
                                let (start, end, place) = (self.dim_points[0], self.dim_points[1], self.dim_points[2]);
                                let dx = end.x - start.x;
                                let dy = end.y - start.y;
                                let len = dx.hypot(dy);
                                if len > 1e-6 {
                                    // 寸法線までの符号付き垂直距離
                                    let mut offset = (-dy * (place.x - start.x) + dx * (place.y - start.y)) / len;
                                    if offset.abs() < 3.0 {
                                        offset = if offset < 0.0 { -15.0 } else { 15.0 };
                                    }
                                    self.push_undo();
                                    let id = self.next_entity_id();
                                    self.entities.push(Entity {
                                        id,
                                        layer: "DIM".into(),
                                        color_override: None,
                                        linetype_override: None,
                                        locked: false,
                                        kind: EntityKind::Dimension { start, end, offset, text_offset: None },
                                    });
                                    self.cmd_log.push(format!("寸法 {:.1} を追加しました。", len));
                                }
                                self.dim_points.clear();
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
                                        EntityKind::Dimension { start, end, offset, text_offset } => EntityKind::Dimension {
                                            start: Vec2 { x: start.x - part.anchor.x + pt.x, y: start.y - part.anchor.y + pt.y },
                                            end: Vec2 { x: end.x - part.anchor.x + pt.x, y: end.y - part.anchor.y + pt.y },
                                            offset,
                                            text_offset,
                                        },
                                        other => other,
                                    };
                                    self.entities.push(Entity { id, layer: pe.layer, color_override: pe.color_override, linetype_override: pe.linetype_override, locked: false, kind });
                                }
                                self.cmd_log.push(format!("部品「{}」を配置しました。", part.name));
                            }
                        }
                        ToolMode::Mirror => {
                            if self.selected_ids.is_empty() {
                                self.cmd_log.push("線対称コピー: 先に要素を選択してください。".into());
                            } else if let Some(axis_a) = self.pending_point.take() {
                                let axis_b = pt;
                                let dx = axis_b.x - axis_a.x;
                                let dy = axis_b.y - axis_a.y;
                                let len2 = dx * dx + dy * dy;
                                if len2 < 1e-9 {
                                    self.cmd_log.push("対称軸の2点が同じ位置です。".into());
                                } else {
                                    let theta = dy.atan2(dx);
                                    self.copy_selected_transformed(
                                        &|q| {
                                            let t = ((q.x - axis_a.x) * dx + (q.y - axis_a.y) * dy) / len2;
                                            let proj = Vec2 { x: axis_a.x + dx * t, y: axis_a.y + dy * t };
                                            Vec2 { x: 2.0 * proj.x - q.x, y: 2.0 * proj.y - q.y }
                                        },
                                        &|a| 2.0 * theta - a,
                                        true,
                                        "線対称コピー",
                                    );
                                }
                            } else {
                                self.pending_point = Some(pt);
                                self.cmd_log.push("対称軸の2点目をクリックしてください。".into());
                            }
                        }
                        ToolMode::PointSym => {
                            let center = pt;
                            self.copy_selected_transformed(
                                &|q| Vec2 { x: 2.0 * center.x - q.x, y: 2.0 * center.y - q.y },
                                &|a| a + std::f64::consts::PI,
                                false,
                                "点対称コピー",
                            );
                        }
                        ToolMode::CircularArray => {
                            self.execute_circular_array(pt);
                        }
                        ToolMode::Move | ToolMode::Copy => {
                            if self.selected_ids.is_empty() {
                                self.cmd_log.push("先に要素を選択してください。".into());
                            } else if let Some(base) = self.pending_point {
                                let (ox, oy) = (pt.x - base.x, pt.y - base.y);
                                if self.tool == ToolMode::Move {
                                    self.transform_selected_in_place(&|q| Vec2 { x: q.x + ox, y: q.y + oy }, &|a| a, 1.0, "移動");
                                    self.pending_point = None;
                                } else {
                                    self.copy_selected_transformed(&|q| Vec2 { x: q.x + ox, y: q.y + oy }, &|a| a, false, "複写");
                                    // 複写は基点を保持して連続配置できる
                                }
                            } else {
                                self.pending_point = Some(pt);
                                self.cmd_log.push(if self.tool == ToolMode::Move { "移動先をクリックしてください。" } else { "複写先をクリックしてください（連続可）。" }.into());
                            }
                        }
                        ToolMode::Rotate | ToolMode::Scale => {
                            self.pending_point = Some(pt);
                            self.focus_command = true;
                            self.cmd_log.push(if self.tool == ToolMode::Rotate {
                                "回転角度（度）を入力してEnter。"
                            } else {
                                "倍率を入力してEnter。"
                            }.into());
                        }
                        ToolMode::CopyBase => {
                            let ents: Vec<Entity> = self.entities.iter().filter(|e| self.selected_ids.contains(&e.id)).cloned().collect();
                            if ents.is_empty() {
                                self.cmd_log.push("起点コピー: 先に要素を選択してください。".into());
                                self.tool = ToolMode::Select;
                            } else {
                                self.clipboard_anchor = pt;
                                if let Ok(json) = serde_json::to_string(&ents) {
                                    ui.ctx().copy_text(json);
                                }
                                self.cmd_log.push(format!("{}件を起点指定でコピーしました。Ctrl+Vで貼り付け位置をクリックしてください。", ents.len()));
                                self.clipboard_entities = ents;
                                self.tool = ToolMode::Select;
                            }
                        }
                        ToolMode::Paste => {
                            let dx = pt.x - self.clipboard_anchor.x;
                            let dy = pt.y - self.clipboard_anchor.y;
                            let srcs = self.clipboard_entities.clone();
                            self.push_undo();
                            let mut new_ids = Vec::new();
                            for src in &srcs {
                                let e = self.transformed_copy(src, &|q| Vec2 { x: q.x + dx, y: q.y + dy }, &|a| a, false);
                                new_ids.push(e.id.clone());
                                self.entities.push(e);
                            }
                            self.selected_ids = new_ids;
                            self.cmd_log.push(format!("{}件を貼り付けました。", srcs.len()));
                        }
                        ToolMode::Rect | ToolMode::RectCenter => {
                            if self.pending_point.is_none() {
                                if let Some((w, h)) = self.rect_preset_size {
                                    if self.tool == ToolMode::RectCenter {
                                        self.draw_rect(Vec2 { x: pt.x - w / 2.0, y: pt.y - h / 2.0 }, Vec2 { x: pt.x + w / 2.0, y: pt.y + h / 2.0 });
                                    } else {
                                        self.draw_rect(pt, Vec2 { x: pt.x + w, y: pt.y + h });
                                    }
                                    self.cmd_log.push(format!("長方形 {}×{} を作図しました。続けてクリックで同じサイズ、Escで終了。", trim_num(w), trim_num(h)));
                                } else {
                                    self.pending_point = Some(pt);
                                    self.cmd_log.push(if self.tool == ToolMode::RectCenter {
                                        "反対側の角をクリックするか、100x60 のようにサイズ入力してください。".into()
                                    } else {
                                        "反対側の角をクリックするか、100x60 のようにサイズ入力してください。".into()
                                    });
                                    self.focus_command = true;
                                }
                            } else if let Some(a) = self.pending_point.take() {
                                if self.tool == ToolMode::RectCenter {
                                    self.draw_rect(Vec2 { x: 2.0 * a.x - pt.x, y: 2.0 * a.y - pt.y }, pt);
                                } else {
                                    self.draw_rect(a, pt);
                                }
                                self.cmd_log.push("長方形を作図しました。".into());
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
                let linetype = self.resolve_linetype(e);
                let stroke = egui::Stroke::new(width, color);
                match &e.kind {
                    EntityKind::Line { start, end } => {
                        let a = self.to_screen(rect, *start);
                        let b = self.to_screen(rect, *end);
                        if let Some((a, b)) = clip_segment_to_rect(a, b, rect) {
                            draw_pattern_polyline(&painter, &[a, b], linetype, stroke);
                        }
                    }
                    EntityKind::XLine { origin, dir } => {
                        let len = dir.x.hypot(dir.y).max(1e-6);
                        let ux = dir.x / len * 5000.0;
                        let uy = dir.y / len * 5000.0;
                        let a = self.to_screen(rect, Vec2 { x: origin.x - ux, y: origin.y - uy });
                        let b = self.to_screen(rect, Vec2 { x: origin.x + ux, y: origin.y + uy });
                        if let Some((a, b)) = clip_segment_to_rect(a, b, rect) {
                            draw_pattern_polyline(&painter, &[a, b], linetype, egui::Stroke::new(1.2_f32, color));
                        }
                    }
                    EntityKind::Circle { center, radius } => {
                        let segs = 96;
                        let mut pts = Vec::with_capacity(segs + 1);
                        for i in 0..=segs {
                            let a = (i as f64 / segs as f64) * std::f64::consts::TAU;
                            pts.push(self.to_screen(rect, Vec2 { x: center.x + a.cos() * radius, y: center.y + a.sin() * radius }));
                        }
                        draw_pattern_polyline(&painter, &pts, linetype, stroke);
                    }
                    EntityKind::Arc { center, radius, start_angle, end_angle } => {
                        let segs = 48;
                        let mut pts = Vec::with_capacity(segs + 1);
                        for i in 0..=segs {
                            let t = i as f64 / segs as f64;
                            let a = start_angle + (end_angle - start_angle) * t;
                            pts.push(self.to_screen(rect, Vec2 { x: center.x + a.cos() * radius, y: center.y + a.sin() * radius }));
                        }
                        draw_pattern_polyline(&painter, &pts, linetype, stroke);
                    }
                    EntityKind::RadiusDim { center, point } => {
                        let a = self.to_screen(rect, *center);
                        let b = self.to_screen(rect, *point);
                        painter.line_segment([a, b], stroke);
                        let dir = (b - a) / (b - a).length().max(1.0);
                        let perp = egui::vec2(-dir.y, dir.x);
                        let base = b - dir * 11.0;
                        painter.add(egui::Shape::convex_polygon(vec![b, base + perp * 3.2, base - perp * 3.2], color, egui::Stroke::NONE));
                        let r = (point.x - center.x).hypot(point.y - center.y);
                        painter.text(
                            egui::pos2((a.x + b.x) * 0.5, (a.y + b.y) * 0.5) - perp * 9.0,
                            egui::Align2::CENTER_CENTER,
                            format!("R{r:.1}"),
                            egui::FontId::proportional(13.0),
                            color,
                        );
                    }
                    EntityKind::DiameterDim { center, point } => {
                        let a = self.to_screen(rect, Vec2 { x: 2.0 * center.x - point.x, y: 2.0 * center.y - point.y });
                        let b = self.to_screen(rect, *point);
                        painter.line_segment([a, b], stroke);
                        let dir = (b - a) / (b - a).length().max(1.0);
                        let perp = egui::vec2(-dir.y, dir.x);
                        for (tip, d) in [(b, dir), (a, -dir)] {
                            let base = tip - d * 11.0;
                            painter.add(egui::Shape::convex_polygon(vec![tip, base + perp * 3.2, base - perp * 3.2], color, egui::Stroke::NONE));
                        }
                        let r = (point.x - center.x).hypot(point.y - center.y);
                        let c = self.to_screen(rect, *center);
                        painter.text(c - perp * 9.0, egui::Align2::CENTER_CENTER, format!("φ{:.1}", r * 2.0), egui::FontId::proportional(13.0), color);
                    }
                    EntityKind::AngleDim { vertex, p1, p2 } => {
                        let v = self.to_screen(rect, *vertex);
                        let a1 = (p1.y - vertex.y).atan2(p1.x - vertex.x);
                        let a2 = (p2.y - vertex.y).atan2(p2.x - vertex.x);
                        let mut diff = a2 - a1;
                        while diff > std::f64::consts::PI { diff -= 2.0 * std::f64::consts::PI; }
                        while diff < -std::f64::consts::PI { diff += 2.0 * std::f64::consts::PI; }
                        let radius_px = 42.0f32;
                        let mut pts = Vec::new();
                        for i in 0..=24 {
                            let a = a1 + diff * (i as f64 / 24.0);
                            pts.push(egui::pos2(v.x + radius_px * a.cos() as f32, v.y - radius_px * a.sin() as f32));
                        }
                        painter.add(egui::Shape::line(pts, stroke));
                        let mid_a = a1 + diff * 0.5;
                        painter.text(
                            egui::pos2(v.x + (radius_px + 14.0) * mid_a.cos() as f32, v.y - (radius_px + 14.0) * mid_a.sin() as f32),
                            egui::Align2::CENTER_CENTER,
                            format!("{:.1}°", diff.abs().to_degrees()),
                            egui::FontId::proportional(13.0),
                            color,
                        );
                    }
                    EntityKind::Text { pos, height, text } => {
                        painter.text(
                            self.to_screen(rect, *pos),
                            egui::Align2::CENTER_CENTER,
                            text,
                            egui::FontId::proportional((*height as f32 * self.zoom).clamp(8.0, 64.0)),
                            color,
                        );
                    }
                    EntityKind::Dimension { start, end, offset, text_offset } => {
                        // 寸法線の離れは画面上で一定範囲に収め、ズームで崩れないようにする
                        let (da, db) = dimension_line_points(*start, *end, *offset);
                        let sa0 = self.to_screen(rect, *start);
                        let sb0 = self.to_screen(rect, *end);
                        let a0 = self.to_screen(rect, da);
                        let shift = a0 - sa0;
                        let shift_len = shift.length().max(1.0);
                        let clamped = shift / shift_len * shift_len.clamp(26.0, 110.0);
                        let a = sa0 + clamped;
                        let b = sb0 + clamped;
                        let sa = self.to_screen(rect, *start);
                        let sb = self.to_screen(rect, *end);
                        let thin = egui::Stroke::new(1.0_f32, color);
                        // 補助線（少しだけ寸法線の外へ伸ばす）
                        let ext = |from: egui::Pos2, to: egui::Pos2| {
                            let d = to - from;
                            let l = d.length().max(1.0);
                            to + d / l * 6.0
                        };
                        painter.line_segment([sa, ext(sa, a)], thin);
                        painter.line_segment([sb, ext(sb, b)], thin);
                        draw_pattern_polyline(&painter, &[a, b], linetype, stroke);
                        // 矢印（両端、補助線へ向く）
                        let dir = (b - a) / (b - a).length().max(1.0);
                        let perp = egui::vec2(-dir.y, dir.x);
                        for (tip, inward) in [(a, dir), (b, -dir)] {
                            let base = tip + inward * 11.0;
                            painter.add(egui::Shape::convex_polygon(
                                vec![tip, base + perp * 3.2, base - perp * 3.2],
                                color,
                                egui::Stroke::NONE,
                            ));
                        }
                        let dist = (end.x - start.x).hypot(end.y - start.y);
                        let text_pos = self.dimension_text_screen_pos(rect, *start, *end, *offset, *text_offset);
                        painter.text(
                            text_pos,
                            egui::Align2::CENTER_CENTER,
                            format!("{dist:.1}"),
                            egui::FontId::proportional(13.0),
                            color,
                        );
                    }
                }
            }

            if let (Some(p1), Some(p2)) = (self.pending_point, hover_world) {
                let a = self.to_screen(rect, p1);
                let b = self.to_screen(rect, p2);
                match self.tool {
                    ToolMode::Line => {
                        painter.line_segment([a, b], egui::Stroke::new(1.5_f32, egui::Color32::LIGHT_BLUE));
                    }
                    ToolMode::XLine => {
                        let dx = p2.x - p1.x;
                        let dy = p2.y - p1.y;
                        let len = dx.hypot(dy).max(1e-6);
                        let ux = dx / len * 5000.0;
                        let uy = dy / len * 5000.0;
                        painter.line_segment(
                            [self.to_screen(rect, Vec2 { x: p1.x - ux, y: p1.y - uy }), self.to_screen(rect, Vec2 { x: p1.x + ux, y: p1.y + uy })],
                            egui::Stroke::new(1.2_f32, egui::Color32::LIGHT_BLUE),
                        );
                    }
                    ToolMode::Circle => {
                        let r = (p2.x - p1.x).hypot(p2.y - p1.y) as f32 * self.zoom;
                        painter.circle_stroke(a, r, egui::Stroke::new(1.5_f32, egui::Color32::LIGHT_BLUE));
                    }
                    _ => {}
                }
            }

            if self.tool == ToolMode::Dimension && !self.dim_points.is_empty() {
                for dp in &self.dim_points {
                    let sp = self.to_screen(rect, *dp);
                    painter.circle_filled(sp, 3.5, egui::Color32::YELLOW);
                }
                if self.dim_points.len() == 2 {
                    if let Some(hw) = hover_world {
                        let (start, end) = (self.dim_points[0], self.dim_points[1]);
                        let dx = end.x - start.x;
                        let dy = end.y - start.y;
                        let len = dx.hypot(dy).max(1e-9);
                        let offset = (-dy * (hw.x - start.x) + dx * (hw.y - start.y)) / len;
                        let (da, db) = dimension_line_points(start, end, offset);
                        painter.line_segment(
                            [self.to_screen(rect, da), self.to_screen(rect, db)],
                            egui::Stroke::new(1.2_f32, egui::Color32::LIGHT_BLUE),
                        );
                    }
                }
            }

            if self.tool == ToolMode::Offset && self.offset_stage == OffsetStage::Side {
                if let (Some(target_id), Some(hw)) = (self.offset_target.clone(), hover_world) {
                    if let Some(src) = self.entities.iter().find(|e| e.id == target_id).cloned() {
                        if let Some(kind) = self.offset_kind_toward(&src, hw) {
                            let preview = egui::Stroke::new(1.5_f32, egui::Color32::LIGHT_BLUE);
                            match kind {
                                EntityKind::Line { start, end } => {
                                    painter.line_segment([self.to_screen(rect, start), self.to_screen(rect, end)], preview);
                                }
                                EntityKind::Circle { center, radius } => {
                                    painter.circle_stroke(self.to_screen(rect, center), radius as f32 * self.zoom, preview);
                                }
                                EntityKind::Arc { center, radius, start_angle, end_angle } => {
                                    let mut pts = Vec::new();
                                    for i in 0..=32 {
                                        let a = start_angle + (end_angle - start_angle) * (i as f64 / 32.0);
                                        pts.push(self.to_screen(rect, Vec2 { x: center.x + a.cos() * radius, y: center.y + a.sin() * radius }));
                                    }
                                    painter.add(egui::Shape::line(pts, preview));
                                }
                                EntityKind::XLine { origin, dir } => {
                                    let len = dir.x.hypot(dir.y).max(1e-9);
                                    let a = Vec2 { x: origin.x - dir.x / len * 5000.0, y: origin.y - dir.y / len * 5000.0 };
                                    let b = Vec2 { x: origin.x + dir.x / len * 5000.0, y: origin.y + dir.y / len * 5000.0 };
                                    if let Some((a, b)) = clip_segment_to_rect(self.to_screen(rect, a), self.to_screen(rect, b), rect) {
                                        painter.line_segment([a, b], preview);
                                    }
                                }
                                EntityKind::Dimension { .. } | EntityKind::Text { .. } | EntityKind::RadiusDim { .. } | EntityKind::DiameterDim { .. } | EntityKind::AngleDim { .. } => {}
                            }
                        }
                    }
                }
            }

            // 作図プレビュー: 1点目のあとマウスに追従して一時描画
            if let (Some(a), Some(hw)) = (self.pending_point, hover_world) {
                let preview = egui::Stroke::new(1.8_f32, egui::Color32::LIGHT_BLUE);
                let sa = self.to_screen(rect, a);
                let sb = self.to_screen(rect, hw);
                match self.tool {
                    ToolMode::Line | ToolMode::XLine | ToolMode::Mirror | ToolMode::Move | ToolMode::Copy => {
                        painter.line_segment([sa, sb], preview);
                        painter.circle_filled(sa, 3.0, egui::Color32::LIGHT_BLUE);
                    }
                    ToolMode::RectCenter => {
                        let other = egui::pos2(2.0 * sa.x - sb.x, 2.0 * sa.y - sb.y);
                        let r = egui::Rect::from_two_pos(other, sb);
                        painter.rect_filled(r, 0.0, egui::Color32::from_rgba_unmultiplied(120, 200, 255, 35));
                        painter.rect_stroke(r, 0.0, preview);
                        painter.circle_filled(sa, 3.0, egui::Color32::LIGHT_BLUE);
                        let w = (hw.x - a.x).abs() * 2.0;
                        let h = (hw.y - a.y).abs() * 2.0;
                        painter.text(sb + egui::vec2(10.0, -10.0), egui::Align2::LEFT_BOTTOM, format!("{w:.1} × {h:.1}"), egui::FontId::proportional(13.0), egui::Color32::LIGHT_BLUE);
                    }
                    ToolMode::Rect => {
                        let r = egui::Rect::from_two_pos(sa, sb);
                        painter.rect_filled(r, 0.0, egui::Color32::from_rgba_unmultiplied(120, 200, 255, 35));
                        painter.rect_stroke(r, 0.0, preview);
                        let w = (hw.x - a.x).abs();
                        let h = (hw.y - a.y).abs();
                        painter.text(sb + egui::vec2(10.0, -10.0), egui::Align2::LEFT_BOTTOM, format!("{w:.1} × {h:.1}"), egui::FontId::proportional(13.0), egui::Color32::LIGHT_BLUE);
                    }
                    ToolMode::Circle => {
                        let radius = (hw.x - a.x).hypot(hw.y - a.y);
                        painter.circle_stroke(sa, radius as f32 * self.zoom, preview);
                        painter.line_segment([sa, sb], egui::Stroke::new(1.0_f32, egui::Color32::LIGHT_BLUE));
                        painter.circle_filled(sa, 3.0, egui::Color32::LIGHT_BLUE);
                        painter.text(sb + egui::vec2(10.0, -10.0), egui::Align2::LEFT_BOTTOM, format!("R{radius:.1}"), egui::FontId::proportional(13.0), egui::Color32::LIGHT_BLUE);
                    }
                    _ => {}
                }
            }
            if let (Some(start), Some(cur)) = (self.drag_select_start, pointer_pos) {
                if self.tool == ToolMode::Select {
                    let sel = egui::Rect::from_two_pos(start, cur);
                    let crossing = cur.x < start.x;
                    let col = if crossing { egui::Color32::from_rgb(80, 220, 120) } else { egui::Color32::from_rgb(80, 160, 255) };
                    painter.rect_filled(sel, 0.0, egui::Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 40));
                    painter.rect_stroke(sel, 0.0, egui::Stroke::new(1.5_f32, col));
                }
            }
            if let Some((tag, sp)) = self.active_snap {
                let s = self.to_screen(rect, sp);
                painter.rect_stroke(egui::Rect::from_center_size(s, egui::vec2(14.0, 14.0)), 2.0, egui::Stroke::new(2.0_f32, egui::Color32::YELLOW));
                painter.text(s + egui::vec2(10.0, -10.0), egui::Align2::LEFT_BOTTOM, tag, egui::FontId::proportional(11.0), egui::Color32::YELLOW);
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([1024.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Manual-CAD v1.22",
        options,
        Box::new(|cc| {
            install_japanese_font(&cc.egui_ctx);
            Ok(Box::new(CadApp::default()))
        }),
    )
}
