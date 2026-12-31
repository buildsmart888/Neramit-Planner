//! Phase 5 (P2/P3):
//! 1. Submittal & Shop Drawing / Material Approval Tracker (linked to 4-Point Make-Ready)
//! 2. Multi-Baseline / Catch-up Plan Compare (Baseline 0 Original / Baseline 1 Rev.1 / Baseline 2 Catch-up)
//! 3. Company Logo Data-URL helper for print/HTML headers across 4-Sheet, IPC, EOT, and Mobile Snapshot.

use crate::app::App;
use crate::i18n::is_thai;
use crate::model::{Baseline, Project, SubmittalItem, SubmittalKind, SubmittalStatus};
use crate::theme;
use eframe::egui::{self, Color32, RichText, Stroke};

const NERAMIT_FOREST: Color32 = Color32::from_rgb(0x1E, 0x5F, 0x30);
const NERAMIT_GOLD: Color32 = Color32::from_rgb(0xD9, 0x9B, 0x1E);
const NERAMIT_RED: Color32 = Color32::from_rgb(0xC6, 0x28, 0x28);

/// Minimal zero-dependency base64 encoder for embedding uploaded company logos into HTML reports.
pub fn bytes_to_data_url(filename: &str, bytes: &[u8]) -> String {
    let lower = filename.to_lowercase();
    let mime = if lower.ends_with(".svg") {
        "image/svg+xml"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else {
        "image/png"
    };
    const LUT: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(mime.len() + 16 + (bytes.len() * 4) / 3 + 4);
    out.push_str("data:");
    out.push_str(mime);
    out.push_str(";base64,");
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | (bytes[i + 2] as u32);
        out.push(LUT[((n >> 18) & 63) as usize] as char);
        out.push(LUT[((n >> 12) & 63) as usize] as char);
        out.push(LUT[((n >> 6) & 63) as usize] as char);
        out.push(LUT[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = bytes.len() - i;
    if rem == 1 {
        let n = (bytes[i] as u32) << 16;
        out.push(LUT[((n >> 18) & 63) as usize] as char);
        out.push(LUT[((n >> 12) & 63) as usize] as char);
        out.push('=');
        out.push('=');
    } else if rem == 2 {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8);
        out.push(LUT[((n >> 18) & 63) as usize] as char);
        out.push(LUT[((n >> 12) & 63) as usize] as char);
        out.push(LUT[((n >> 6) & 63) as usize] as char);
        out.push('=');
    }
    out
}

/// Render an HTML `<img>` tag for the project's company logo if configured.
pub fn logo_img_html(doc: &Project, max_h_px: u32) -> String {
    let url = doc.company_logo_data_url.trim();
    if url.starts_with("data:image/") {
        format!(
            r#"<img src="{}" alt="Company Logo" style="max-height:{}px;max-width:160px;object-fit:contain;margin-right:12px;vertical-align:middle;border-radius:4px;">"#,
            url.replace('"', ""),
            max_h_px
        )
    } else {
        String::new()
    }
}

/// Trigger company logo image selection (Web File Picker or Desktop rfd).
pub fn pick_company_logo(app: &mut App) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = app;
        crate::web_io::pick_file("image/png,image/jpeg,image/webp,image/svg+xml", false, crate::web_io::PickKind::CompanyLogo);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Image", &["png", "jpg", "jpeg", "webp", "svg"])
            .pick_file()
        {
            if let Ok(bytes) = std::fs::read(&p) {
                let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "logo.png".into());
                app.doc.company_logo_data_url = bytes_to_data_url(&name, &bytes);
                app.dirty = true;
                app.status = if is_thai() {
                    format!("อัปโหลดโลโก้บริษัท ({name}) เรียบร้อย — จะแสดงบนหัวเอกสารพิมพ์ทุกฉบับ")
                } else {
                    format!("Loaded company logo ({name}) for print headers")
                };
            }
        }
    }
}

// =============================================================================
// 1. Submittal & Shop Drawing / Material Approval Tracker Dialog
// =============================================================================

#[derive(Clone, Debug, Default)]
pub struct SubmittalState {
    pub items: Vec<SubmittalItem>,
    pub new_code: String,
    pub new_kind: SubmittalKind,
    pub new_title: String,
    pub new_disc: String,
    pub new_due: String,
    pub new_task_uid: Option<u32>,
}

pub fn open_submittals(app: &mut App) {
    let next_n = app.doc.submittals.len() + 1;
    let due = (app.status_instant().date() + chrono::Duration::days(7)).format("%d/%m/%Y").to_string();
    app.dialog = Some(crate::dialogs::Dialog::Submittals(SubmittalState {
        items: app.doc.submittals.clone(),
        new_code: format!("SUB-{next_n:03}"),
        new_kind: SubmittalKind::ShopDrawing,
        new_title: String::new(),
        new_disc: "STR".into(),
        new_due: due,
        new_task_uid: None,
    }));
}

fn status_colors(st: SubmittalStatus) -> (Color32, Color32) {
    match st {
        SubmittalStatus::Approved | SubmittalStatus::ApprovedWithComment => (Color32::from_rgb(0xE6, 0xF4, 0xEA), NERAMIT_FOREST),
        SubmittalStatus::Submitted | SubmittalStatus::Draft => (Color32::from_rgb(0xFE, 0xF3, 0xC7), Color32::from_rgb(0x92, 0x40, 0x0E)),
        SubmittalStatus::ReviseResubmit => (Color32::from_rgb(0xFD, 0xEC, 0xEC), NERAMIT_RED),
    }
}

pub fn submittals_dialog(app: &mut App, ctx: &egui::Context, st: &mut SubmittalState) -> Option<bool> {
    let mut done = None;
    let thai = is_thai();
    let leaf_tasks: Vec<(u32, String)> = app
        .doc
        .tasks
        .iter()
        .filter(|t| t.active && !t.is_summary)
        .map(|t| (t.uid, t.name.clone()))
        .collect();

    crate::theme::modal(egui::Id::unique("submittals_dlg")).show(ctx, |ui| {
        crate::theme::dialog_spacing(ui);
        let dlg_w = (ctx.content_rect().width() - 32.0).clamp(300.0, 920.0);
        ui.set_width(dlg_w);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(if thai {
                    "ทะเบียนขออนุมัติแบบก่อสร้างและวัสดุ (Submittal & Approval Tracker)"
                } else {
                    "Submittal & Shop Drawing / Material Approval Tracker"
                })
                .strong()
                .size(15.0)
                .color(NERAMIT_FOREST),
            );
            let approved = st.items.iter().filter(|i| matches!(i.status, SubmittalStatus::Approved | SubmittalStatus::ApprovedWithComment)).count();
            ui.label(
                RichText::new(format!(
                    "  •  {}: {}/{}",
                    if thai { "อนุมัติแล้ว" } else { "Approved" },
                    approved,
                    st.items.len()
                ))
                .strong()
                .color(NERAMIT_FOREST),
            );
        });
        ui.add_space(4.0);

        // Add row (wraps cleanly on narrow screens)
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([76.0, 22.0], egui::TextEdit::singleline(&mut st.new_code).hint_text("SUB-001"));
            egui::ComboBox::from_id_salt("sub_new_kind")
                .width(145.0)
                .selected_text(st.new_kind.label(thai))
                .show_ui(ui, |ui| {
                    for k in [SubmittalKind::ShopDrawing, SubmittalKind::Material, SubmittalKind::MethodStatement, SubmittalKind::AsBuilt] {
                        ui.selectable_value(&mut st.new_kind, k, k.label(thai));
                    }
                });
            ui.add_sized([54.0, 22.0], egui::TextEdit::singleline(&mut st.new_disc).hint_text("STR/MEP"));
            ui.add_sized(
                [220.0, 22.0],
                egui::TextEdit::singleline(&mut st.new_title).hint_text(if thai { "ชื่อเอกสาร/วัสดุที่ขออนุมัติ..." } else { "Submittal title..." }),
            );
            ui.add_sized([82.0, 22.0], egui::TextEdit::singleline(&mut st.new_due).hint_text("dd/mm/yyyy"));
            let sel_lbl = st
                .new_task_uid
                .and_then(|u| leaf_tasks.iter().find(|(id, _)| *id == u).map(|(_, n)| n.as_str()))
                .unwrap_or(if thai { "(ไม่ผูกงาน)" } else { "(No task)" });
            egui::ComboBox::from_id_salt("sub_new_task").width(145.0).selected_text(sel_lbl).show_ui(ui, |ui| {
                ui.selectable_value(&mut st.new_task_uid, None, if thai { "(ไม่ผูกงาน)" } else { "(No task)" });
                for (uid, name) in &leaf_tasks {
                    ui.selectable_value(&mut st.new_task_uid, Some(*uid), name);
                }
            });
            if ui.button(if thai { "+ เพิ่ม" } else { "+ Add" }).clicked() && !st.new_title.trim().is_empty() {
                st.items.push(SubmittalItem {
                    code: st.new_code.trim().to_string(),
                    kind: st.new_kind,
                    title: st.new_title.trim().to_string(),
                    discipline: st.new_disc.trim().to_string(),
                    due_date: st.new_due.trim().to_string(),
                    status: SubmittalStatus::Submitted,
                    task_uid: st.new_task_uid,
                    note: String::new(),
                });
                let nxt = st.items.len() + 1;
                st.new_code = format!("SUB-{nxt:03}");
                st.new_title.clear();
            }
        });
        ui.separator();

        let mut remove = None;
        egui::ScrollArea::both().id_salt("sub_scroll").max_height(310.0).auto_shrink([false, true]).show(ui, |ui| {
            if st.items.is_empty() {
                ui.label(
                    RichText::new(if thai {
                        "ยังไม่มีรายการ Submittal — เพิ่มรายการด้านบนแล้วผูกกับงานเพื่อซิงก์สถานะเข้า Make-Ready 4 ด้านอัตโนมัติ"
                    } else {
                        "No submittals yet. Add items above and link to tasks to sync into 4-Point Make-Ready."
                    })
                    .color(theme::text_dim()),
                );
                return;
            }
            egui::Grid::new("sub_grid").striped(true).num_columns(7).spacing([8.0, 5.0]).show(ui, |ui| {
                for h in [
                    if thai { "รหัส" } else { "Code" },
                    if thai { "ประเภท" } else { "Type" },
                    if thai { "หมวด" } else { "Disc." },
                    if thai { "รายการเอกสาร / วัสดุ" } else { "Title" },
                    if thai { "กำหนดอนุมัติ" } else { "Due" },
                    if thai { "สถานะ (คลิกเปลี่ยน)" } else { "Status (Click)" },
                    "",
                ] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for (k, item) in st.items.iter_mut().enumerate() {
                    ui.add_sized([72.0, 22.0], egui::TextEdit::singleline(&mut item.code));
                    ui.label(RichText::new(item.kind.label(thai)).size(11.5));
                    ui.add_sized([48.0, 22.0], egui::TextEdit::singleline(&mut item.discipline));
                    ui.add_sized([280.0, 22.0], egui::TextEdit::singleline(&mut item.title));
                    ui.add_sized([80.0, 22.0], egui::TextEdit::singleline(&mut item.due_date));
                    let (bg, fg) = status_colors(item.status);
                    if ui
                        .add(
                            egui::Button::new(RichText::new(item.status.label(thai)).size(11.5).strong().color(fg))
                                .fill(bg)
                                .stroke(Stroke::new(1.0, fg.linear_multiply(0.5)))
                                .corner_radius(5.0),
                        )
                        .clicked()
                    {
                        item.status = item.status.next();
                    }
                    if ui.small_button("×").clicked() {
                        remove = Some(k);
                    }
                    ui.end_row();
                }
            });
        });
        if let Some(k) = remove {
            st.items.remove(k);
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(if thai { "ซิงก์สถานะเข้า Make-Ready 4 ด้าน" } else { "Sync Status → Make-Ready" })
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(NERAMIT_FOREST)
                    .corner_radius(5.0),
                )
                .clicked()
            {
                let mut synced = 0usize;
                for item in &st.items {
                    if let Some(uid) = item.task_uid {
                        let entry = app.doc.make_ready.entry(uid).or_default();
                        let mr_val = item.status.to_make_ready();
                        match item.kind {
                            SubmittalKind::Material => entry.material = mr_val,
                            SubmittalKind::ShopDrawing | SubmittalKind::MethodStatement | SubmittalKind::AsBuilt => entry.drawing = mr_val,
                        }
                        synced += 1;
                    }
                }
                app.dirty = true;
                app.status = if thai {
                    format!("ซิงก์สถานะ Submittal เข้า Make-Ready แล้ว {synced} รายการ")
                } else {
                    format!("Synced {synced} linked submittals into Make-Ready")
                };
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(if thai { "ส่งออกทะเบียน (.html)" } else { "Export Register (.html)" })
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(NERAMIT_GOLD)
                    .corner_radius(5.0),
                )
                .clicked()
            {
                let html = export_submittals_html(&app.doc, &st.items, thai);
                let fname = "Submittal-Register.html";
                #[cfg(target_arch = "wasm32")]
                {
                    let _ = crate::web_io::download_bytes(fname, "text/html;charset=utf-8", html.as_bytes());
                    app.status = format!("Exported {fname}");
                }
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(p) = rfd::FileDialog::new().add_filter("HTML", &["html"]).set_file_name(fname).save_file() {
                    let _ = std::fs::write(&p, html);
                    app.status = format!("Exported {}", p.display());
                }
            }
        });

        ui.add_space(4.0);
        let (ok, cancel) = crate::dialogs::buttons(ui, "OK");
        if ok {
            done = Some(true);
        } else if cancel {
            done = Some(false);
        }
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        done = Some(false);
    }
    if done == Some(true) && app.doc.submittals != st.items {
        app.checkpoint();
        app.doc.submittals = st.items.clone();
    }
    done
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn export_submittals_html(doc: &Project, items: &[SubmittalItem], thai: bool) -> String {
    let logo = logo_img_html(doc, 46);
    let title = if doc.title.trim().is_empty() { "Construction Project" } else { doc.title.trim() };
    let mut rows = String::new();
    for (i, it) in items.iter().enumerate() {
        rows.push_str(&format!(
            "<tr><td>{}</td><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            i + 1,
            html_esc(&it.code),
            html_esc(it.kind.label(thai)),
            html_esc(&it.discipline),
            html_esc(&it.title),
            html_esc(&it.due_date),
            html_esc(it.status.label(thai)),
        ));
    }
    format!(
        r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8"><title>Submittal Register — {proj}</title>
<style>@page{{size:A4 landscape;margin:12mm}}body{{font-family:'Sarabun','Noto Sans Thai',sans-serif;color:#1b2a1e;margin:0;padding:18px}}
.hdr{{display:flex;align-items:center;justify-content:space-between;border-bottom:3px solid #1E5F30;padding-bottom:10px;margin-bottom:14px}}
h1{{margin:0;font-size:18px;color:#1E5F30}}table{{width:100%;border-collapse:collapse;font-size:12.5px}}
th{{background:#1E5F30;color:#fff;text-align:left;padding:7px 8px}}td{{border-bottom:1px solid #d5e2d8;padding:6px 8px}}
@media print{{button{{display:none}}}}</style></head><body>
<div class="hdr"><div style="display:flex;align-items:center;">{logo}<div><h1>{hdr}</h1><div style="font-size:12px;color:#526658;">{proj}</div></div></div>
<button onclick="window.print()" style="background:#1E5F30;color:#fff;border:0;padding:7px 14px;border-radius:6px;cursor:pointer;">Print / PDF</button></div>
<table><thead><tr><th>#</th><th>Code</th><th>Type</th><th>Disc.</th><th>Title</th><th>Due</th><th>Status</th></tr></thead><tbody>{rows}</tbody></table>
</body></html>"#,
        lang = if thai { "th" } else { "en" },
        logo = logo,
        hdr = if thai { "ทะเบียนคุมการขออนุมัติแบบและวัสดุ (Submittal Register)" } else { "Shop Drawing & Material Submittal Register" },
        proj = html_esc(title),
        rows = rows,
    )
}

// =============================================================================
// 2. Multi-Baseline / Catch-up Plan Compare Dialog
// =============================================================================

#[derive(Clone, Debug)]
pub struct BaselineCompareState {
    pub baseline_num: u8,
}

pub fn open_baseline_compare(app: &mut App) {
    app.dialog = Some(crate::dialogs::Dialog::BaselineCompare(BaselineCompareState { baseline_num: 0 }));
}

fn save_baseline_snapshot(app: &mut App, num: u8) {
    app.checkpoint();
    let now = chrono::Local::now().naive_local();
    for t in &mut app.doc.tasks {
        let bs = t.start_dt.or_else(|| Some(t.start.and_hms_opt(8, 0, 0).unwrap()));
        let bf = t.finish_dt.or_else(|| Some(t.finish.and_hms_opt(17, 0, 0).unwrap()));
        t.set_baseline(Baseline {
            number: num,
            start: bs,
            finish: bf,
            dur_min: Some(t.dur_min),
            work_min: Some(t.work_min),
            cost: Some(t.cost),
            ..Default::default()
        });
    }
    app.doc.baseline_saved.retain(|(n, _)| *n != num);
    app.doc.baseline_saved.push((num, now));
    app.dirty = true;
}

pub fn baseline_compare_dialog(app: &mut App, ctx: &egui::Context, st: &mut BaselineCompareState) -> Option<bool> {
    let mut done = None;
    let thai = is_thai();
    crate::theme::modal(egui::Id::unique("baseline_compare_dlg")).show(ctx, |ui| {
        crate::theme::dialog_spacing(ui);
        let dlg_w = (ctx.content_rect().width() - 32.0).clamp(300.0, 900.0);
        ui.set_width(dlg_w);
        ui.label(
            RichText::new(if thai {
                "เปรียบเทียบแผนงานหลายเวอร์ชัน (Multi-Baseline & Catch-up Plan Compare)"
            } else {
                "Multi-Baseline & Catch-up Plan Compare"
            })
            .strong()
            .size(15.0)
            .color(NERAMIT_FOREST),
        );
        ui.add_space(6.0);

        // Snapshot buttons
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(if thai { "บันทึกแผนปัจจุบันเป็น:" } else { "Save current as:" }).strong());
            for (n, lbl_th, lbl_en) in [
                (0u8, "Baseline 0 (แผนสัญญาเดิม)", "Baseline 0 (Original)"),
                (1u8, "Baseline 1 (Rev.1)", "Baseline 1 (Rev.1)"),
                (2u8, "Baseline 2 (Catch-up Plan)", "Baseline 2 (Catch-up)"),
            ] {
                if ui.button(if thai { lbl_th } else { lbl_en }).clicked() {
                    save_baseline_snapshot(app, n);
                    st.baseline_num = n;
                }
            }
        });
        ui.add_space(4.0);

        // Select which baseline to compare
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(if thai { "เลือกแผนเทียบ:" } else { "Compare Current vs:" }).strong());
            for (n, lbl) in [(0u8, "Baseline 0 (Original)"), (1, "Baseline 1 (Rev.1)"), (2, "Baseline 2 (Catch-up)")] {
                let saved = app.doc.baseline_saved.iter().find(|(b, _)| *b == n).map(|(_, d)| d.format("%d/%m/%Y").to_string());
                let text = match saved {
                    Some(d) => format!("{lbl} [{d}]"),
                    None => format!("{lbl} (—)"),
                };
                ui.selectable_value(&mut st.baseline_num, n, text);
            }
        });
        ui.separator();

        // Compute summary
        let mut compared = 0usize;
        let mut delayed = 0usize;
        let mut ahead = 0usize;
        let mut max_delay = 0i64;
        let mut cost_var = 0.0_f64;
        let mut rows = Vec::new();
        for t in app.doc.tasks.iter().filter(|t| t.active && !t.is_summary) {
            if let Some(b) = t.baseline(st.baseline_num) {
                let bs = b.start.map(|d| d.date()).unwrap_or(t.start);
                let bf = b.finish.map(|d| d.date()).unwrap_or(t.finish);
                let fvar = (t.finish - bf).num_days();
                let bc = b.cost.unwrap_or(t.cost);
                let cvar = t.cost - bc;
                compared += 1;
                if fvar > 0 {
                    delayed += 1;
                    max_delay = max_delay.max(fvar);
                } else if fvar < 0 {
                    ahead += 1;
                }
                cost_var += cvar;
                rows.push((t.name.clone(), bs, bf, t.start, t.finish, fvar, cvar));
            }
        }

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(if thai {
                    format!(
                        "เทียบได้: {compared} งาน  |  ล่าช้า: {delayed} งาน (สูงสุด +{max_delay} วัน)  |  เร็วกว่าแผน: {ahead} งาน  |  ผลต่างงบ: {:+.0}",
                        cost_var
                    )
                } else {
                    format!(
                        "Compared: {compared} tasks  |  Delayed: {delayed} (max +{max_delay}d)  |  Ahead: {ahead}  |  Cost Var: {:+.0}",
                        cost_var
                    )
                })
                .strong()
                .color(if delayed > 0 { NERAMIT_RED } else { NERAMIT_FOREST }),
            );
        });
        ui.add_space(6.0);

        // Multi-Baseline S-Curve comparison chart (Selected Baseline vs Current Plan vs Actual)
        let curve = compute_baseline_scurve(&app.doc, st.baseline_num);
        if !rows.is_empty() && curve.len() >= 2 {
            draw_baseline_scurve_chart(ui, &curve, st.baseline_num, (dlg_w - 24.0).max(260.0), thai);
            ui.add_space(6.0);
        }

        if rows.is_empty() {
            ui.label(
                RichText::new(if thai {
                    "ยังไม่ได้บันทึก Baseline หมายเลขนี้ — กดปุ่ม 'บันทึกแผนปัจจุบันเป็น...' ด้านบนก่อนครับ"
                } else {
                    "No snapshot saved for this baseline slot yet — click a 'Save current as...' button above."
                })
                .color(theme::text_dim()),
            );
        } else {
            egui::ScrollArea::both().id_salt("bl_cmp_scroll").max_height(240.0).auto_shrink([false, true]).show(ui, |ui| {
                egui::Grid::new("bl_cmp_grid").striped(true).num_columns(6).spacing([10.0, 4.0]).show(ui, |ui| {
                    for h in [
                        if thai { "รายการงาน" } else { "Task" },
                        if thai { "แผนเดิม (Finish)" } else { "Baseline Finish" },
                        if thai { "แผนปัจจุบัน (Finish)" } else { "Current Finish" },
                        if thai { "ผลต่าง (วัน)" } else { "Variance (d)" },
                        if thai { "ผลต่างงบ" } else { "Cost Var." },
                        if thai { "สถานะ" } else { "Status" },
                    ] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (name, _bs, bf, _cs, cf, fvar, cvar) in &rows {
                        ui.label(name);
                        ui.label(bf.format("%d/%m/%Y").to_string());
                        ui.label(cf.format("%d/%m/%Y").to_string());
                        let col = if *fvar > 0 {
                            NERAMIT_RED
                        } else if *fvar < 0 {
                            NERAMIT_FOREST
                        } else {
                            theme::text_dim()
                        };
                        ui.label(RichText::new(format!("{:+}", fvar)).strong().color(col));
                        ui.label(format!("{:+.0}", cvar));
                        ui.label(
                            RichText::new(if *fvar > 0 {
                                if thai { "ล่าช้า" } else { "Delayed" }
                            } else if *fvar < 0 {
                                if thai { "เร็วกว่าแผน" } else { "Ahead" }
                            } else if thai {
                                "ตามแผน"
                            } else {
                                "On Plan"
                            })
                            .color(col),
                        );
                        ui.end_row();
                    }
                });
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if !rows.is_empty()
                && ui
                    .add(
                        egui::Button::new(
                            RichText::new(if thai {
                                "พิมพ์รายงานเทียบแผน + S-Curve (Baseline Compare .html)"
                            } else {
                                "Export Baseline Compare Report (.html)"
                            })
                            .strong()
                            .color(Color32::WHITE),
                        )
                        .fill(NERAMIT_FOREST)
                        .corner_radius(5.0),
                    )
                    .clicked()
            {
                let html = export_baseline_compare_html(&app.doc, st.baseline_num, &curve, &rows, delayed, ahead, max_delay, cost_var, thai);
                let fname = format!("Baseline-{}-Compare.html", st.baseline_num);
                #[cfg(target_arch = "wasm32")]
                {
                    let _ = crate::web_io::download_bytes(&fname, "text/html;charset=utf-8", html.as_bytes());
                    app.status = format!("Exported {fname}");
                }
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(p) = rfd::FileDialog::new().add_filter("HTML", &["html"]).set_file_name(&fname).save_file() {
                    let _ = std::fs::write(&p, html);
                    app.status = format!("Exported {}", p.display());
                }
            }
            if ui.button(if thai { "ปิด" } else { "Close" }).clicked() {
                done = Some(false);
            }
        });
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        done = Some(false);
    }
    done
}

struct CurvePt {
    date: chrono::NaiveDate,
    baseline_pct: f64,
    current_pct: f64,
    actual_pct: Option<f64>,
}

fn compute_baseline_scurve(doc: &Project, baseline_num: u8) -> Vec<CurvePt> {
    let mut min_d = doc.start;
    let mut max_d = doc.finish_date();
    for t in doc.tasks.iter().filter(|t| t.active && !t.is_summary) {
        min_d = min_d.min(t.start);
        max_d = max_d.max(t.finish);
        if let Some(b) = t.baseline(baseline_num) {
            if let Some(bs) = b.start {
                min_d = min_d.min(bs.date());
            }
            if let Some(bf) = b.finish {
                max_d = max_d.max(bf.date());
            }
        }
    }
    let span = (max_d - min_d).num_days().max(1);
    let steps = 12usize;
    let status = doc.status_date.unwrap_or_else(|| chrono::Local::now().date_naive());

    let mut total_w = 0.0_f64;
    let mut total_bw = 0.0_f64;
    for t in doc.tasks.iter().filter(|t| t.active && !t.is_summary && !t.is_milestone()) {
        let w = t.cost.max(t.fixed_cost).max((t.dur_min.max(1) as f64) / 480.0);
        total_w += w;
        let bw = t.baseline(baseline_num).and_then(|b| b.cost).unwrap_or(w).max(0.01);
        total_bw += bw;
    }
    if total_w <= 0.0 {
        return Vec::new();
    }

    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let d = min_d + chrono::Duration::days((span * i as i64) / steps as i64);
        let mut cur_acc = 0.0_f64;
        let mut bl_acc = 0.0_f64;
        let mut act_acc = 0.0_f64;
        for t in doc.tasks.iter().filter(|t| t.active && !t.is_summary && !t.is_milestone()) {
            let w = t.cost.max(t.fixed_cost).max((t.dur_min.max(1) as f64) / 480.0);
            let frac = if d < t.start {
                0.0
            } else if d >= t.finish {
                1.0
            } else {
                let ts = (t.finish - t.start).num_days().max(1) as f64;
                ((d - t.start).num_days() as f64 / ts).clamp(0.0, 1.0)
            };
            cur_acc += w * frac;

            let bw = t.baseline(baseline_num).and_then(|b| b.cost).unwrap_or(w).max(0.01);
            let (bs, bf) = t
                .baseline(baseline_num)
                .map(|b| (b.start.map(|x| x.date()).unwrap_or(t.start), b.finish.map(|x| x.date()).unwrap_or(t.finish)))
                .unwrap_or((t.start, t.finish));
            let bfrac = if d < bs {
                0.0
            } else if d >= bf {
                1.0
            } else {
                let ts = (bf - bs).num_days().max(1) as f64;
                ((d - bs).num_days() as f64 / ts).clamp(0.0, 1.0)
            };
            bl_acc += bw * bfrac;

            if d <= status {
                let done_frac = (t.percent_complete.min(100) as f64) / 100.0;
                act_acc += w * (frac.min(done_frac));
            }
        }
        pts.push(CurvePt {
            date: d,
            baseline_pct: (bl_acc / total_bw.max(1e-6) * 100.0).clamp(0.0, 100.0),
            current_pct: (cur_acc / total_w * 100.0).clamp(0.0, 100.0),
            actual_pct: (d <= status).then(|| (act_acc / total_w * 100.0).clamp(0.0, 100.0)),
        });
    }
    pts
}

fn draw_baseline_scurve_chart(ui: &mut egui::Ui, pts: &[CurvePt], baseline_num: u8, chart_w: f32, thai: bool) {
    let dark = theme::is_dark();
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::new(chart_w, 155.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 6.0, if dark { Color32::from_rgb(0x16, 0x1D, 0x24) } else { Color32::from_rgb(0xF7, 0xFB, 0xF8) });
    p.rect_stroke(rect, 6.0, Stroke::new(1.0, if dark { Color32::from_rgb(0x2D, 0x3A, 0x32) } else { Color32::from_rgb(0xCE, 0xDF, 0xD3) }), egui::StrokeKind::Inside);

    let pad_l = 42.0;
    let pad_r = 16.0;
    let pad_t = 24.0;
    let pad_b = 22.0;
    let plot = egui::Rect::from_min_max(
        egui::pos2(rect.left() + pad_l, rect.top() + pad_t),
        egui::pos2(rect.right() - pad_r, rect.bottom() - pad_b),
    );

    // Legend
    let ly = rect.top() + 12.0;
    let leg_items = [
        (NERAMIT_GOLD, format!("Baseline {baseline_num}")),
        (NERAMIT_FOREST, if thai { "แผนปัจจุบัน".to_string() } else { "Current".to_string() }),
        (Color32::from_rgb(0x1D, 0x4E, 0xD8), if thai { "จริง (Actual)".to_string() } else { "Actual".to_string() }),
    ];
    let step_x = (plot.width() / 3.0).clamp(88.0, 165.0);
    let mut lx = plot.left();
    for (col, lbl) in leg_items {
        p.line_segment([egui::pos2(lx, ly), egui::pos2(lx + 14.0, ly)], Stroke::new(2.5, col));
        p.text(egui::pos2(lx + 18.0, ly), egui::Align2::LEFT_CENTER, lbl, egui::FontId::proportional(10.0), theme::text_color());
        lx += step_x;
    }

    // Horizontal gridlines 0..100%
    let grid_col = if dark { Color32::from_rgb(0x28, 0x32, 0x3C) } else { Color32::from_rgb(0xDF, 0xEA, 0xE2) };
    for pct in [0, 25, 50, 75, 100] {
        let y = plot.bottom() - (pct as f32 / 100.0) * plot.height();
        p.line_segment([egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)], Stroke::new(0.8, grid_col));
        p.text(egui::pos2(plot.left() - 6.0, y), egui::Align2::RIGHT_CENTER, format!("{pct}%"), egui::FontId::proportional(9.5), theme::text_dim());
    }

    let n = (pts.len() - 1).max(1) as f32;
    let map_pt = |i: usize, pct: f64| -> egui::Pos2 {
        let x = plot.left() + (i as f32 / n) * plot.width();
        let y = plot.bottom() - (pct as f32 / 100.0) * plot.height();
        egui::pos2(x, y)
    };

    let bl_line: Vec<egui::Pos2> = pts.iter().enumerate().map(|(i, c)| map_pt(i, c.baseline_pct)).collect();
    let cur_line: Vec<egui::Pos2> = pts.iter().enumerate().map(|(i, c)| map_pt(i, c.current_pct)).collect();
    let act_line: Vec<egui::Pos2> = pts
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.actual_pct.map(|v| map_pt(i, v)))
        .collect();

    p.add(egui::Shape::line(bl_line, Stroke::new(2.2, NERAMIT_GOLD)));
    p.add(egui::Shape::line(cur_line, Stroke::new(2.4, NERAMIT_FOREST)));
    if act_line.len() >= 2 {
        p.add(egui::Shape::line(act_line, Stroke::new(2.4, Color32::from_rgb(0x1D, 0x4E, 0xD8))));
    }

    // X-axis date ticks (Start, Mid, End)
    for idx in [0, pts.len() / 2, pts.len() - 1] {
        let x = plot.left() + (idx as f32 / n) * plot.width();
        p.text(
            egui::pos2(x, plot.bottom() + 11.0),
            egui::Align2::CENTER_CENTER,
            pts[idx].date.format("%d/%m/%y").to_string(),
            egui::FontId::proportional(9.5),
            theme::text_dim(),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn export_baseline_compare_html(
    doc: &Project,
    baseline_num: u8,
    curve: &[CurvePt],
    rows: &[(String, chrono::NaiveDate, chrono::NaiveDate, chrono::NaiveDate, chrono::NaiveDate, i64, f64)],
    delayed: usize,
    ahead: usize,
    max_delay: i64,
    cost_var: f64,
    thai: bool,
) -> String {
    let logo = logo_img_html(doc, 44);
    let title = if doc.title.trim().is_empty() { "Construction Project" } else { doc.title.trim() };

    // Build inline SVG S-Curve (width 880, height 200)
    let w = 880.0_f64;
    let h = 200.0_f64;
    let (pl, pr, pt, pb) = (44.0, 20.0, 18.0, 26.0);
    let pw = w - pl - pr;
    let ph = h - pt - pb;
    let n = (curve.len().saturating_sub(1)).max(1) as f64;
    let to_xy = |i: usize, pct: f64| -> String {
        let x = pl + (i as f64 / n) * pw;
        let y = pt + ph - (pct / 100.0) * ph;
        format!("{x:.1},{y:.1}")
    };
    let bl_pts: String = curve.iter().enumerate().map(|(i, c)| to_xy(i, c.baseline_pct)).collect::<Vec<_>>().join(" ");
    let cur_pts: String = curve.iter().enumerate().map(|(i, c)| to_xy(i, c.current_pct)).collect::<Vec<_>>().join(" ");
    let act_pts: String = curve
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.actual_pct.map(|v| to_xy(i, v)))
        .collect::<Vec<_>>()
        .join(" ");

    let mut table_rows = String::new();
    for (i, (name, bs, bf, cs, cf, fvar, cvar)) in rows.iter().enumerate() {
        let cls = if *fvar > 0 { " class=\"late\"" } else if *fvar < 0 { " class=\"ahead\"" } else { "" };
        table_rows.push_str(&format!(
            "<tr{cls}><td>{}</td><td>{}</td><td>{} – {}</td><td>{} – {}</td><td class=\"num\"><strong>{:+}</strong></td><td class=\"num\">{:+.0}</td></tr>\n",
            i + 1,
            html_esc(name),
            bs.format("%d/%m/%y"),
            bf.format("%d/%m/%y"),
            cs.format("%d/%m/%y"),
            cf.format("%d/%m/%y"),
            fvar,
            cvar,
        ));
    }

    format!(
        r##"<!doctype html><html lang="{lang}"><head><meta charset="utf-8"><title>Baseline {bnum} Compare — {proj}</title>
<style>@page{{size:A4 landscape;margin:12mm}}body{{font-family:'Sarabun','Noto Sans Thai',sans-serif;color:#1b2a1e;margin:0;padding:18px;background:#f4f7f5}}
.sheet{{max-width:1060px;margin:0 auto;background:#fff;padding:22px 26px;border-top:6px solid #1E5F30;box-shadow:0 2px 10px rgba(0,0,0,.07)}}
.hdr{{display:flex;align-items:center;justify-content:space-between;border-bottom:2px solid #1E5F30;padding-bottom:10px;margin-bottom:14px}}
h1{{margin:0;font-size:18px;color:#1E5F30}}.kpis{{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;margin-bottom:14px}}
.kpi{{border:1px solid #cde0d2;border-radius:6px;padding:9px 12px;background:#fafdfb}}.kpi .l{{font-size:11px;color:#526658}}.kpi .v{{font-size:17px;font-weight:700;color:#1E5F30}}
.chart-box{{border:1px solid #cde0d2;border-radius:6px;padding:10px;margin-bottom:14px;background:#fafdfb}}
table{{width:100%;border-collapse:collapse;font-size:12px}}th{{background:#1E5F30;color:#fff;text-align:left;padding:7px 8px}}
td{{border-bottom:1px solid #dce6df;padding:6px 8px}}.num{{text-align:right;font-variant-numeric:tabular-nums}}
tr.late td{{background:#FEF2F2}}tr.ahead td{{background:#EEF6F0}}@media print{{body{{background:#fff;padding:0}}.sheet{{box-shadow:none}}button{{display:none}}}}</style></head>
<body><div class="sheet">
<div class="hdr"><div style="display:flex;align-items:center;">{logo}<div><h1>{heading}</h1><div style="font-size:12px;color:#526658;">{proj}</div></div></div>
<button onclick="window.print()" style="background:#1E5F30;color:#fff;border:0;padding:7px 14px;border-radius:6px;cursor:pointer;">Print / Save PDF</button></div>
<div class="kpis">
  <div class="kpi"><div class="l">{k1}</div><div class="v">{cnt}</div></div>
  <div class="kpi"><div class="l">{k2}</div><div class="v" style="color:#C62828;">{delayed} (max +{max_delay}d)</div></div>
  <div class="kpi"><div class="l">{k3}</div><div class="v">{ahead}</div></div>
  <div class="kpi"><div class="l">{k4}</div><div class="v">{cost_var:+.0}</div></div>
</div>
<div class="chart-box">
  <div style="font-size:12px;font-weight:700;color:#1E5F30;margin-bottom:4px;">{chart_title} &nbsp;|&nbsp; <span style="color:#D99B1E;">━ Baseline {bnum}</span> &nbsp; <span style="color:#1E5F30;">━ Current Plan</span> &nbsp; <span style="color:#1D4ED8;">━ Actual</span></div>
  <svg viewBox="0 0 880 200" style="width:100%;height:auto;display:block;">
    <line x1="44" y1="18" x2="860" y2="18" stroke="#e2ece5"/><text x="38" y="22" font-size="10" text-anchor="end" fill="#64748b">100%</text>
    <line x1="44" y1="96" x2="860" y2="96" stroke="#e2ece5"/><text x="38" y="100" font-size="10" text-anchor="end" fill="#64748b">50%</text>
    <line x1="44" y1="174" x2="860" y2="174" stroke="#cbd5e1"/><text x="38" y="178" font-size="10" text-anchor="end" fill="#64748b">0%</text>
    <polyline fill="none" stroke="#D99B1E" stroke-width="2.5" stroke-dasharray="6,3" points="{bl_pts}"/>
    <polyline fill="none" stroke="#1E5F30" stroke-width="2.8" points="{cur_pts}"/>
    <polyline fill="none" stroke="#1D4ED8" stroke-width="2.8" points="{act_pts}"/>
  </svg>
</div>
<table><thead><tr><th>#</th><th>{c1}</th><th>{c2}</th><th>{c3}</th><th class="num">{c4}</th><th class="num">{c5}</th></tr></thead><tbody>{table_rows}</tbody></table>
</div></body></html>"##,
        lang = if thai { "th" } else { "en" },
        bnum = baseline_num,
        proj = html_esc(title),
        logo = logo,
        heading = if thai {
            format!("รายงานเปรียบเทียบแผนงาน (Current Plan vs Baseline {baseline_num})")
        } else {
            format!("Multi-Baseline Schedule Comparison (Current vs Baseline {baseline_num})")
        },
        k1 = if thai { "จำนวนงานที่เปรียบเทียบ" } else { "Tasks Compared" },
        k2 = if thai { "งานล่าช้ากว่าแผน" } else { "Delayed Tasks" },
        k3 = if thai { "งานเร็วกว่าแผน" } else { "Ahead of Plan" },
        k4 = if thai { "ผลต่างงบประมาณ" } else { "Cost Variance" },
        cnt = rows.len(),
        delayed = delayed,
        max_delay = max_delay,
        ahead = ahead,
        cost_var = cost_var,
        chart_title = if thai { "กราฟ S-Curve เปรียบเทียบแผน" } else { "Multi-Baseline S-Curve Comparison" },
        bl_pts = bl_pts,
        cur_pts = cur_pts,
        act_pts = act_pts,
        c1 = if thai { "รายการงาน" } else { "Task Name" },
        c2 = if thai { "แผน Baseline (เริ่ม – เสร็จ)" } else { "Baseline (Start – Finish)" },
        c3 = if thai { "แผนปัจจุบัน (เริ่ม – เสร็จ)" } else { "Current (Start – Finish)" },
        c4 = if thai { "ผลต่างวัน (d)" } else { "Finish Var (d)" },
        c5 = if thai { "ผลต่างงบ" } else { "Cost Var" },
        table_rows = table_rows,
    )
}
