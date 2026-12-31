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
        ui.set_width(920.0);
        ui.horizontal(|ui| {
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
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let approved = st.items.iter().filter(|i| matches!(i.status, SubmittalStatus::Approved | SubmittalStatus::ApprovedWithComment)).count();
                ui.label(
                    RichText::new(format!(
                        "{}: {}/{}",
                        if thai { "อนุมัติแล้ว" } else { "Approved" },
                        approved,
                        st.items.len()
                    ))
                    .strong()
                    .color(NERAMIT_FOREST),
                );
            });
        });
        ui.add_space(4.0);

        // Add row
        ui.horizontal(|ui| {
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
                [240.0, 22.0],
                egui::TextEdit::singleline(&mut st.new_title).hint_text(if thai { "ชื่อเอกสาร/วัสดุที่ขออนุมัติ..." } else { "Submittal title..." }),
            );
            ui.add_sized([82.0, 22.0], egui::TextEdit::singleline(&mut st.new_due).hint_text("dd/mm/yyyy"));
            let sel_lbl = st
                .new_task_uid
                .and_then(|u| leaf_tasks.iter().find(|(id, _)| *id == u).map(|(_, n)| n.as_str()))
                .unwrap_or(if thai { "(ไม่ผูกงาน)" } else { "(No task)" });
            egui::ComboBox::from_id_salt("sub_new_task").width(150.0).selected_text(sel_lbl).show_ui(ui, |ui| {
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
        egui::ScrollArea::vertical().id_salt("sub_scroll").max_height(310.0).auto_shrink([false, true]).show(ui, |ui| {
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
        ui.set_width(900.0);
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
        ui.horizontal(|ui| {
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
        ui.horizontal(|ui| {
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

        ui.horizontal(|ui| {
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
            egui::ScrollArea::vertical().id_salt("bl_cmp_scroll").max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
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
        if ui.button(if thai { "ปิด" } else { "Close" }).clicked() {
            done = Some(false);
        }
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        done = Some(false);
    }
    done
}
