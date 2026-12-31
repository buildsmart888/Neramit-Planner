//! Phase 1 UX/UI Upgrade:
//! 1. Sticky Project KPI Strip (Plan %, Actual %, Variance, SPI, Contract Value, Days Left)
//! 2. Construction Quick Mode (compact 1-row toolbar tailored for Thai construction workflows)
//! 3. Side Inspector Drawer (edit Task Name, Duration, % Complete, Physical %, BOQ, Make-Ready 4-point
//!    checks, Resources, and Site Notes without covering the Gantt chart).

use crate::app::{App, Backstage, View};
use crate::i18n::{is_thai, tr};
use crate::model::{DurUnit, MakeReadyCheck};
use crate::reports::ReportKind;
use crate::ribbon::Cmd;
use crate::theme;
use chrono::{Local, NaiveDate};
use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, Ui, Vec2};

// Minimal Engineering CAD accents (Movastruct / Notion / Linear inspired)
const NERAMIT_FOREST: Color32 = Color32::from_rgb(0x0F, 0x17, 0x2A); // Obsidian primary
const NERAMIT_SAGE_LIGHT: Color32 = Color32::from_rgb(0xF8, 0xFA, 0xFC); // Slate-50
const NERAMIT_SAGE_DARK: Color32 = Color32::from_rgb(0x0B, 0x0F, 0x19); // Dark canvas
const NERAMIT_GOLD: Color32 = Color32::from_rgb(0xD9, 0x77, 0x06); // Engineering Amber
const NERAMIT_RED: Color32 = Color32::from_rgb(0xDC, 0x26, 0x26); // Alert Red
const NERAMIT_OK: Color32 = Color32::from_rgb(0x16, 0xA3, 0x4A); // On-Track Emerald

fn fg_ink() -> Color32 {
    theme::text_color()
}

fn muted_ink() -> Color32 {
    theme::text_dim()
}

/// Compute live project KPIs: (plan_pct, actual_pct, variance, spi, contract_val, days_left)
fn compute_kpis(app: &App) -> (f64, f64, f64, f64, f64, i64) {
    let doc = &app.doc;
    let status = doc.status_date.unwrap_or_else(|| Local::now().date_naive());

    let mut total_w = 0.0_f64;
    let mut plan_w = 0.0_f64;
    let mut actual_w = 0.0_f64;
    let mut total_cost = 0.0_f64;

    for t in &doc.tasks {
        if !t.active || t.is_summary || t.is_milestone() {
            continue;
        }
        let cost = t.cost.max(t.fixed_cost).max(0.0);
        total_cost += cost;
        let w = if cost > 0.0 { cost } else { (t.dur_min.max(1) as f64) / 480.0 };
        total_w += w;

        let act = (t.percent_complete.min(100) as f64) / 100.0;
        actual_w += w * act;

        let pl = if status < t.start {
            0.0
        } else if status >= t.finish {
            1.0
        } else {
            let span = (t.finish - t.start).num_days().max(1) as f64;
            let done = ((status - t.start).num_days() + 1).max(0) as f64;
            (done / span).clamp(0.0, 1.0)
        };
        plan_w += w * pl;
    }

    let plan_pct = if total_w > 0.0 { (plan_w / total_w) * 100.0 } else { 0.0 };
    let actual_pct = if total_w > 0.0 { (actual_w / total_w) * 100.0 } else { 0.0 };
    let variance = actual_pct - plan_pct;
    let spi = if plan_pct > 0.1 { actual_pct / plan_pct } else if actual_pct > 0.0 { 1.0 } else { 0.0 };
    let contract = if doc.payments.contract_value > 0.0 {
        doc.payments.contract_value
    } else {
        total_cost
    };
    let finish: NaiveDate = doc.finish_date();
    let days_left = (finish - status).num_days();
    (plan_pct, actual_pct, variance, spi, contract, days_left)
}

fn format_short_money(v: f64, sym: &str) -> String {
    if v >= 1_000_000.0 {
        format!("{}{:.2}M", sym, v / 1_000_000.0)
    } else if v >= 1_000.0 {
        format!("{}{:.0}K", sym, v / 1_000.0)
    } else {
        format!("{}{:.0}", sym, v)
    }
}

fn kpi_chip(ui: &mut Ui, label: &str, value: String, accent: Color32, _dark: bool) {
    egui::Frame::NONE
        .fill(theme::card_bg())
        .stroke(Stroke::new(1.0, theme::border()))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(RichText::new(label).size(10.5).color(muted_ink()));
                ui.label(RichText::new(value).font(theme::mono(11.5)).strong().color(accent));
            });
        });
}

/// Sticky Project KPI Strip displayed at the top of the workspace.
pub fn kpi_strip(app: &mut App, ui: &mut Ui, _cmds: &mut Vec<Cmd>) {
    let dark = theme::is_dark();
    let thai = is_thai();
    let rect = ui.max_rect();
    let p = ui.painter();
    p.rect_filled(rect, 0.0, theme::surface());
    p.line_segment(
        [egui::pos2(rect.left(), rect.bottom() - 0.5), egui::pos2(rect.right(), rect.bottom() - 0.5)],
        Stroke::new(1.0, theme::border()),
    );

    let (plan_pct, actual_pct, variance, spi, contract, days_left) = compute_kpis(app);
    let sym = if app.doc.options.currency_symbol.is_empty() {
        "฿"
    } else {
        app.doc.options.currency_symbol.as_str()
    };

    egui::ScrollArea::horizontal().id_salt("kpi_strip_scroll").show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            ui.add_space(10.0);
            ui.spacing_mut().item_spacing.x = 6.0;

            kpi_chip(ui, if thai { "แผน" } else { "Plan" }, format!("{plan_pct:.1}%"), fg_ink(), dark);
            kpi_chip(ui, if thai { "จริง" } else { "Actual" }, format!("{actual_pct:.1}%"), if dark { Color32::from_rgb(0x60, 0xA5, 0xFA) } else { Color32::from_rgb(0x25, 0x63, 0xEB) }, dark);

            let var_col = if variance >= -0.05 {
                if dark { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { NERAMIT_OK }
            } else {
                NERAMIT_RED
            };
            kpi_chip(
                ui,
                if thai { "ผลต่าง" } else { "Var" },
                format!("{:+.1}%", variance),
                var_col,
                dark,
            );

            let spi_col = if spi >= 0.98 {
                if dark { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { NERAMIT_OK }
            } else if spi >= 0.85 {
                NERAMIT_GOLD
            } else {
                NERAMIT_RED
            };
            kpi_chip(ui, "SPI", format!("{spi:.2}"), spi_col, dark);

            kpi_chip(
                ui,
                if thai { "มูลค่า" } else { "Contract" },
                format_short_money(contract, sym),
                fg_ink(),
                dark,
            );

            let days_str = if days_left >= 0 {
                format!("{}d", days_left)
            } else {
                format!("-{}d", -days_left)
            };
            kpi_chip(
                ui,
                if thai { "คงเหลือ" } else { "Left" },
                days_str,
                if days_left < 0 { NERAMIT_RED } else { fg_ink() },
                dark,
            );

            ui.separator();

            // Responsive Table | Split | Gantt switcher (Obsidian active pill)
            if matches!(app.view, View::Gantt | View::TrackingGantt) {
                for (mode, lbl_th, lbl_en) in [(1u8, "ตาราง", "Table"), (0, "แบ่งครึ่ง", "Split"), (2, "Gantt", "Gantt")] {
                    let active = app.responsive_pane == mode;
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(if thai { lbl_th } else { lbl_en })
                                    .size(11.0)
                                    .strong()
                                    .color(if active { theme::obsidian_ink() } else { fg_ink() }),
                            )
                            .fill(if active { theme::obsidian() } else { theme::card_bg() })
                            .stroke(Stroke::new(1.0, if active { theme::obsidian() } else { theme::border() }))
                            .corner_radius(5.0),
                        )
                        .clicked()
                    {
                        app.responsive_pane = mode;
                    }
                }
                ui.separator();
            }

            let tm_lbl = if app.touch_mode { "Touch: ON" } else { "Touch" };
            let tm_btn = egui::Button::new(
                RichText::new(tm_lbl)
                    .size(11.0)
                    .strong()
                    .color(if app.touch_mode { theme::obsidian_ink() } else { fg_ink() }),
            )
            .fill(if app.touch_mode { theme::obsidian() } else { theme::card_bg() })
            .stroke(Stroke::new(1.0, if app.touch_mode { theme::obsidian() } else { theme::border() }))
            .corner_radius(5.0);
            if ui.add(tm_btn).clicked() {
                app.touch_mode = !app.touch_mode;
                if app.touch_mode {
                    app.quick_ribbon_mode = true;
                }
            }

            let qm_lbl = if thai {
                if app.quick_ribbon_mode { "Ribbon เต็ม" } else { "Quick Mode" }
            } else if app.quick_ribbon_mode {
                "Classic Ribbon"
            } else {
                "Quick Mode"
            };
            let qm_btn = egui::Button::new(
                RichText::new(qm_lbl)
                    .size(11.0)
                    .strong()
                    .color(if app.quick_ribbon_mode { theme::obsidian_ink() } else { fg_ink() }),
            )
            .fill(if app.quick_ribbon_mode { theme::obsidian() } else { theme::card_bg() })
            .stroke(Stroke::new(1.0, if app.quick_ribbon_mode { theme::obsidian() } else { theme::border() }))
            .corner_radius(5.0);
            if ui.add(qm_btn).clicked() {
                app.quick_ribbon_mode = !app.quick_ribbon_mode;
            }

            let insp_lbl = if app.show_inspector { "Inspector ✓" } else { "Inspector" };
            let insp_btn = egui::Button::new(
                RichText::new(insp_lbl)
                    .size(11.0)
                    .strong()
                    .color(if app.show_inspector { theme::obsidian_ink() } else { fg_ink() }),
            )
            .fill(if app.show_inspector { theme::obsidian() } else { theme::card_bg() })
            .stroke(Stroke::new(1.0, if app.show_inspector { theme::obsidian() } else { theme::border() }))
            .corner_radius(5.0);
            if ui.add(insp_btn).clicked() {
                app.show_inspector = !app.show_inspector;
            }
            ui.add_space(10.0);
        });
    });
}

fn quick_btn(ui: &mut Ui, label: &str, active: bool, accent: Color32) -> bool {
    let dark = theme::is_dark();
    let fill = if active {
        accent
    } else if dark {
        Color32::from_rgb(0x26, 0x2E, 0x38)
    } else {
        Color32::WHITE
    };
    let fg = if active { Color32::WHITE } else { fg_ink() };
    let stroke = if active {
        Stroke::new(1.0, accent)
    } else {
        Stroke::new(1.0, if dark { Color32::from_rgb(0x3D, 0x47, 0x54) } else { Color32::from_rgb(0xCE, 0xD8, 0xD1) })
    };
    ui.add(
        egui::Button::new(RichText::new(label).size(11.5).strong().color(fg))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(5.0)
            .min_size(Vec2::new(0.0, 26.0)),
    )
    .clicked()
}

/// Construction Quick Mode: compact 1-row toolbar replacing the tall 7-tab Ribbon.
pub fn quick_mode_bar(app: &mut App, ui: &mut Ui, cmds: &mut Vec<Cmd>) {
    let dark = theme::is_dark();
    let thai = is_thai();
    let rect = ui.max_rect();
    let p = ui.painter();
    p.rect_filled(rect, 0.0, if dark { Color32::from_rgb(0x1B, 0x22, 0x2A) } else { Color32::from_rgb(0xF6, 0xF9, 0xF7) });
    p.line_segment(
        [egui::pos2(rect.left(), rect.bottom()), egui::pos2(rect.right(), rect.bottom())],
        Stroke::new(1.0, if dark { Color32::from_rgb(0x2E, 0x38, 0x44) } else { Color32::from_rgb(0xD5, 0xE0, 0xD8) }),
    );

    egui::ScrollArea::horizontal().id_salt("quick_mode_scroll").show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.x = 5.0;

            if quick_btn(ui, if thai { "ไฟล์" } else { "File" }, false, NERAMIT_FOREST) {
                cmds.push(Cmd::ShowBackstage(Backstage::Home));
            }
            if quick_btn(ui, if thai { "บันทึก" } else { "Save" }, false, NERAMIT_FOREST) {
                cmds.push(Cmd::Save);
            }
            #[cfg(target_arch = "wasm32")]
            if quick_btn(ui, if thai { "เซฟลงเบราว์เซอร์" } else { "Save in Browser" }, false, NERAMIT_GOLD) {
                app.save_to_browser_db(false);
            }
            ui.separator();

            if quick_btn(ui, if thai { "+ งาน" } else { "+ Task" }, false, NERAMIT_FOREST) {
                cmds.push(Cmd::InsertTask);
            }
            if quick_btn(ui, if thai { "เชื่อมงาน" } else { "Link" }, false, NERAMIT_FOREST) {
                cmds.push(Cmd::Link);
            }
            if quick_btn(ui, if thai { "อัปเดต %" } else { "Update %" }, false, NERAMIT_FOREST) {
                cmds.push(Cmd::UpdateTasks);
            }
            ui.separator();

            let is_gantt = matches!(app.view, View::Gantt | View::TrackingGantt);
            if quick_btn(ui, "Gantt", is_gantt, NERAMIT_FOREST) {
                cmds.push(Cmd::View(View::Gantt));
            }
            let dual = app.doc.formatting.master_colors.dual_row_bars;
            if quick_btn(ui, if thai { "2 แถว Plan/Actual" } else { "2-Row Bars" }, dual, NERAMIT_GOLD) {
                app.doc.formatting.master_colors.dual_row_bars = !dual;
                app.dirty = true;
            }
            ui.separator();

            let is_scurve = app.view == View::Report && app.report == ReportKind::SCurve;
            if quick_btn(ui, "S-Curve (2/4)", is_scurve, NERAMIT_FOREST) {
                cmds.push(Cmd::Report(ReportKind::SCurve));
            }
            let is_mp = app.view == View::Report && app.report == ReportKind::ManpowerPlan;
            if quick_btn(ui, if thai { "แรงงาน & จป. (3/4)" } else { "Manpower (3/4)" }, is_mp, NERAMIT_FOREST) {
                cmds.push(Cmd::Report(ReportKind::ManpowerPlan));
            }
            let is_la = app.view == View::Report && app.report == ReportKind::Lookahead;
            if quick_btn(ui, if thai { "แผน 3 สัปดาห์ (4/4)" } else { "3W Look-Ahead (4/4)" }, is_la, NERAMIT_FOREST) {
                cmds.push(Cmd::Report(ReportKind::Lookahead));
            }
            ui.separator();

            if quick_btn(ui, if thai { "งวดงาน" } else { "Payments" }, false, NERAMIT_FOREST) {
                cmds.push(Cmd::Payments);
            }
            let is_fc = app.view == View::Report && app.report == ReportKind::ForecastWorksheet;
            if quick_btn(ui, "Forecast", is_fc, NERAMIT_FOREST) {
                cmds.push(Cmd::Report(ReportKind::ForecastWorksheet));
            }
            if quick_btn(ui, "Site Log / EOT", false, NERAMIT_FOREST) {
                crate::sitelog::open(app);
            }
            if quick_btn(ui, if thai { "แบบ/วัสดุ (Submittals)" } else { "Submittals" }, false, NERAMIT_FOREST) {
                crate::submittals::open_submittals(app);
            }
            if quick_btn(ui, if thai { "เทียบ Baseline" } else { "Baselines" }, false, NERAMIT_FOREST) {
                crate::submittals::open_baseline_compare(app);
            }
            if quick_btn(ui, if thai { "+ วันหยุดไทย" } else { "+ TH Holidays" }, false, NERAMIT_GOLD) {
                crate::thai_holidays::apply_to_project(app);
            }
            let has_logo = !app.doc.company_logo_data_url.is_empty();
            if quick_btn(ui, if thai { if has_logo { "โลโก้บริษัท ✓" } else { "+ โลโก้บริษัท" } } else if has_logo { "Logo ✓" } else { "+ Logo" }, has_logo, NERAMIT_GOLD) {
                crate::submittals::pick_company_logo(app);
            }
            ui.separator();

            if quick_btn(ui, if thai { "ส่งออก 4-Sheet (.html)" } else { "4-Sheet Pack (.html)" }, true, NERAMIT_FOREST) {
                app.cmd_export_4sheet_html();
            }
            if quick_btn(ui, if thai { "ฟอร์มโฟร์แมน (.html)" } else { "Field Form (.html)" }, false, NERAMIT_FOREST) {
                let html = crate::field_update::export_field_form_html(&app.doc, app.status_instant().date(), thai);
                save_html_file(app, "Field-Update-Form.html", html);
            }
            if quick_btn(ui, if thai { "สรุปส่ง LINE (.html)" } else { "Mobile Snapshot (.html)" }, false, Color32::from_rgb(0x06, 0x94, 0x45)) {
                let html = export_mobile_snapshot_html(app);
                save_html_file(app, "Executive-Mobile-Snapshot.html", html);
            }
            #[cfg(target_arch = "wasm32")]
            if quick_btn(ui, if thai { "แชร์ลิงก์โครงการ" } else { "Share Link" }, false, Color32::from_rgb(0x1D, 0x4E, 0xD8)) {
                app.cmd_copy_share_link();
            }
            ui.add_space(8.0);
        });
    });
}

fn mr_badge_color(state: u8) -> (Color32, Color32, &'static str, &'static str) {
    match state {
        0 => (Color32::from_rgb(0xE6, 0xF4, 0xEA), NERAMIT_FOREST, "✓ พร้อม", "✓ Ready"),
        1 => (Color32::from_rgb(0xFE, 0xF3, 0xC7), Color32::from_rgb(0x92, 0x40, 0x0E), "⏳ รอ", "⏳ Wait"),
        _ => (Color32::from_rgb(0xFD, 0xEC, 0xEC), NERAMIT_RED, "✕ ติดขัด", "✕ Blocked"),
    }
}

/// Right-hand Side Inspector Drawer for editing the selected task live beside the Gantt chart.
pub fn inspector_drawer(app: &mut App, ui: &mut Ui, cmds: &mut Vec<Cmd>) {
    let dark = theme::is_dark();
    let thai = is_thai();
    let rect = ui.max_rect();
    ui.painter().rect_filled(
        rect,
        0.0,
        if dark { Color32::from_rgb(0x18, 0x1E, 0x26) } else { Color32::from_rgb(0xFA, 0xFC, 0xFA) },
    );

    // Drawer header
    egui::Frame::NONE
        .fill(NERAMIT_FOREST)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if thai { "รายละเอียดงาน (Inspector)" } else { "Task Inspector" })
                        .strong()
                        .size(13.0)
                        .color(Color32::WHITE),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("×").size(14.0).strong().color(Color32::WHITE))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        app.show_inspector = false;
                    }
                });
            });
        });

    let sel = app.selected_tasks();
    let Some(&idx) = sel.first() else {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(if thai {
                    "คลิกเลือกแถวงานในตาราง\nเพื่อแก้ไขรายละเอียดด้านขวาได้ทันที"
                } else {
                    "Select a task row to inspect\nand edit details live"
                })
                .size(12.5)
                .color(muted_ink()),
            );
        });
        return;
    };
    if idx >= app.doc.tasks.len() {
        return;
    }

    let mpd = app.doc.calendar.minutes_per_day().max(1);
    let mut need_reschedule = false;

    egui::ScrollArea::vertical().id_salt("inspector_scroll").show(ui, |ui| {
        ui.add_space(8.0);
        egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 4)).show(ui, |ui| {
            let (uid, is_summary, is_milestone, is_critical, start_d, finish_d) = {
                let t = &app.doc.tasks[idx];
                (t.uid, t.is_summary, t.is_milestone(), t.critical, t.start, t.finish)
            };

            // 1. Identity + badges
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("#{} (UID {})", idx + 1, uid)).size(11.0).color(muted_ink()));
                if is_summary {
                    ui.label(RichText::new(if thai { "หัวข้อกลุ่ม" } else { "Summary" }).size(10.5).strong().color(NERAMIT_FOREST));
                } else if is_milestone {
                    ui.label(RichText::new(if thai { "◆ งวดงาน/Milestone" } else { "◆ Milestone" }).size(10.5).strong().color(NERAMIT_GOLD));
                } else if is_critical {
                    ui.label(RichText::new(if thai { "● งานวิกฤต (Critical)" } else { "● Critical" }).size(10.5).strong().color(NERAMIT_RED));
                }
            });
            ui.add_space(4.0);

            ui.label(RichText::new(if thai { "ชื่องาน" } else { "Task Name" }).size(11.5).strong().color(fg_ink()));
            let name_resp = ui.add(
                egui::TextEdit::singleline(&mut app.doc.tasks[idx].name)
                    .desired_width(f32::INFINITY)
                    .font(FontId::proportional(12.5)),
            );
            if name_resp.changed() {
                app.dirty = true;
            }

            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{}: {}  →  {}",
                    if thai { "ช่วงเวลา" } else { "Dates" },
                    start_d.format("%d/%m/%Y"),
                    finish_d.format("%d/%m/%Y")
                ))
                .size(11.5)
                .color(muted_ink()),
            );

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            // 2. Duration & Progress (for non-summary tasks)
            if !is_summary {
                ui.label(RichText::new(if thai { "ระยะเวลาและความคืบหน้า" } else { "Duration & Progress" }).size(12.0).strong().color(NERAMIT_FOREST));
                ui.add_space(4.0);

                if !is_milestone {
                    let mut days = (app.doc.tasks[idx].dur_min as f64) / (mpd as f64);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if thai { "ระยะเวลา (วัน):" } else { "Duration (days):" }).size(11.5).color(fg_ink()));
                        if ui.add(egui::DragValue::new(&mut days).speed(0.5).range(0.0..=3650.0).fixed_decimals(1)).changed() {
                            let mins = (days * mpd as f64).round() as i64;
                            app.doc.tasks[idx].set_duration_minutes(mins, DurUnit::Days, false, mpd);
                            app.dirty = true;
                            need_reschedule = true;
                        }
                    });
                }

                let mut pct = app.doc.tasks[idx].percent_complete as u32;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if thai { "% เสร็จ:" } else { "% Complete:" }).size(11.5).color(fg_ink()));
                    if ui.add(egui::Slider::new(&mut pct, 0..=100).suffix("%")).changed() {
                        app.doc.tasks[idx].percent_complete = pct as u8;
                        app.dirty = true;
                        need_reschedule = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for p_val in [0u8, 25, 50, 75, 100] {
                        let active = app.doc.tasks[idx].percent_complete == p_val;
                        if quick_btn(ui, &format!("{p_val}%"), active, NERAMIT_FOREST) {
                            app.doc.tasks[idx].percent_complete = p_val;
                            app.doc.tasks[idx].physical_percent = p_val;
                            app.dirty = true;
                            need_reschedule = true;
                        }
                    }
                });

                let mut phys = app.doc.tasks[idx].physical_percent as u32;
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if thai { "Physical %:" } else { "Physical %:" }).size(11.5).color(fg_ink()));
                    if ui.add(egui::Slider::new(&mut phys, 0..=100).suffix("%")).changed() {
                        app.doc.tasks[idx].physical_percent = phys as u8;
                        app.dirty = true;
                    }
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);

                // 3. BOQ & Cost
                ui.label(RichText::new(if thai { "ปริมาณงาน BOQ และงบประมาณ" } else { "BOQ & Cost" }).size(12.0).strong().color(NERAMIT_FOREST));
                ui.add_space(4.0);
                let mut boq_changed = false;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if thai { "ปริมาณ:" } else { "Qty:" }).size(11.5).color(fg_ink()));
                    if ui.add(egui::DragValue::new(&mut app.doc.tasks[idx].boq_qty).speed(1.0).range(0.0..=1e9)).changed() {
                        boq_changed = true;
                    }
                    ui.label(RichText::new(if thai { "หน่วย:" } else { "Unit:" }).size(11.5).color(fg_ink()));
                    if ui.add(egui::TextEdit::singleline(&mut app.doc.tasks[idx].boq_unit).desired_width(64.0)).changed() {
                        app.dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if thai { "ราคา/หน่วย:" } else { "Unit Price:" }).size(11.5).color(fg_ink()));
                    if ui.add(egui::DragValue::new(&mut app.doc.tasks[idx].boq_unit_price).speed(50.0).range(0.0..=1e12).fixed_decimals(2)).changed() {
                        boq_changed = true;
                    }
                });
                if boq_changed {
                    let q = app.doc.tasks[idx].boq_qty;
                    let up = app.doc.tasks[idx].boq_unit_price;
                    if q > 0.0 && up > 0.0 {
                        app.doc.tasks[idx].fixed_cost = q * up;
                    }
                    app.dirty = true;
                    need_reschedule = true;
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if thai { "งบคงที่ (Fixed):" } else { "Fixed Cost:" }).size(11.5).color(fg_ink()));
                    if ui.add(egui::DragValue::new(&mut app.doc.tasks[idx].fixed_cost).speed(500.0).range(0.0..=1e13).fixed_decimals(0)).changed() {
                        app.dirty = true;
                        need_reschedule = true;
                    }
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);

                // 4. Make-Ready 4-Point Check (synced directly with Sheet 4/4 Look-Ahead!)
                ui.label(
                    RichText::new(if thai { "ความพร้อมหน้างาน 4 ด้าน (Make-Ready)" } else { "Make-Ready Check (4-Point)" })
                        .size(12.0)
                        .strong()
                        .color(NERAMIT_FOREST),
                );
                ui.label(
                    RichText::new(if thai { "คลิกเพื่อสลับ: พร้อม → รอ → ติดขัด" } else { "Click to cycle: Ready → Wait → Blocked" })
                        .size(10.5)
                        .color(muted_ink()),
                );
                ui.add_space(4.0);

                let mut mr: MakeReadyCheck = app.doc.make_ready.get(&uid).cloned().unwrap_or_default();
                let mut mr_changed = false;
                egui::Grid::new("insp_mr_grid").num_columns(2).spacing([6.0, 6.0]).show(ui, |ui| {
                    let items: [(&str, &str, u8); 4] = [
                        ("แบบ (Drawing)", "Drawing", mr.drawing),
                        ("วัสดุ (Material)", "Material", mr.material),
                        ("พื้นที่ (Area)", "Area", mr.area),
                        ("ความปลอดภัย (HSE)", "HSE", mr.hse),
                    ];
                    for (k, (l_th, l_en, st)) in items.iter().enumerate() {
                        let (bg, fg, s_th, s_en) = mr_badge_color(*st);
                        let text = format!("{}: {}", if thai { *l_th } else { *l_en }, if thai { s_th } else { s_en });
                        let resp = ui.add(
                            egui::Button::new(RichText::new(text).size(11.0).strong().color(fg))
                                .fill(bg)
                                .stroke(Stroke::new(1.0, fg.linear_multiply(0.5)))
                                .corner_radius(5.0)
                                .min_size(Vec2::new(128.0, 26.0)),
                        );
                        if resp.clicked() {
                            let next = (*st + 1) % 3;
                            match k {
                                0 => mr.drawing = next,
                                1 => mr.material = next,
                                2 => mr.area = next,
                                _ => mr.hse = next,
                            }
                            mr_changed = true;
                        }
                        if k % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
                if mr_changed {
                    app.doc.make_ready.insert(uid, mr);
                    app.dirty = true;
                }

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);

                // 5. Assigned Resources / Crews
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if thai { "ทีมช่าง / ทรัพยากร" } else { "Assigned Crews" }).size(12.0).strong().color(NERAMIT_FOREST));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button(if thai { "จัดการ..." } else { "Assign..." }).clicked() {
                            cmds.push(Cmd::AssignResources);
                        }
                    });
                });
                let assigns = app.doc.tasks[idx].assignments.clone();
                if assigns.is_empty() {
                    ui.label(RichText::new(if thai { "ยังไม่ได้มอบหมายทีมงาน" } else { "No resources assigned" }).size(11.0).color(muted_ink()));
                } else {
                    for a in &assigns {
                        let rname = app
                            .doc
                            .resources
                            .iter()
                            .find(|r| r.uid == a.res_uid)
                            .map(|r| r.name.as_str())
                            .unwrap_or("?");
                        ui.label(
                            RichText::new(format!("• {} ({:.0} {})", rname, a.units, if thai { "คน/หน่วย" } else { "units" }))
                                .size(11.5)
                                .color(fg_ink()),
                        );
                    }
                }
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            // 6. Notes
            ui.label(RichText::new(if thai { "หมายเหตุหน้างาน" } else { "Task Notes" }).size(12.0).strong().color(NERAMIT_FOREST));
            ui.add_space(4.0);
            let note_resp = ui.add(
                egui::TextEdit::multiline(&mut app.doc.tasks[idx].notes)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY)
                    .hint_text(tr("Add site notes or instructions...")),
            );
            if note_resp.changed() {
                app.dirty = true;
            }
            ui.add_space(12.0);
        });
    });

    if need_reschedule {
        let _ = crate::schedule::schedule(&mut app.doc);
    }
}

fn save_html_file(app: &mut App, fname: &str, html: String) {
    #[cfg(target_arch = "wasm32")]
    {
        match crate::web_io::download_bytes(fname, "text/html;charset=utf-8", html.as_bytes()) {
            Ok(()) => app.status = format!("Exported {fname}"),
            Err(e) => app.status = format!("Export failed: {e}"),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(p) = rfd::FileDialog::new().add_filter("HTML", &["html"]).set_file_name(fname).save_file() {
        match std::fs::write(&p, html) {
            Ok(()) => app.status = format!("Exported {}", p.display()),
            Err(e) => app.status = format!("Export failed: {e}"),
        }
    }
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Generate a lightweight, mobile-first Read-Only Executive Snapshot (.html)
/// designed for sharing directly in LINE groups with Owners and Consultants.
pub fn export_mobile_snapshot_html(app: &App) -> String {
    let thai = is_thai();
    let doc = &app.doc;
    let status = doc.status_date.unwrap_or_else(|| Local::now().date_naive());
    let (plan_pct, actual_pct, variance, spi, contract, days_left) = compute_kpis(app);
    let sym = if doc.options.currency_symbol.is_empty() { "฿" } else { doc.options.currency_symbol.as_str() };
    let title = if doc.title.trim().is_empty() {
        if thai { "โครงการก่อสร้าง" } else { "Construction Project" }
    } else {
        doc.title.trim()
    };

    // Payment progress
    let paid_pct: f64 = doc.payments.items.iter().filter(|i| i.paid).map(|i| i.percent).sum();
    let paid_cnt = doc.payments.items.iter().filter(|i| i.paid).count();
    let total_pay = doc.payments.items.len();

    // Active / upcoming tasks (next 21 days or in progress)
    let horizon = status + chrono::Duration::days(21);
    let mut task_cards = String::new();
    for t in doc.tasks.iter().filter(|t| t.active && !t.is_summary && t.percent_complete < 100 && t.start <= horizon).take(12) {
        let mr = doc.make_ready.get(&t.uid).cloned().unwrap_or_default();
        let mr_ok = mr.is_all_ready();
        let badge = if mr_ok {
            format!("<span class=\"b ok\">{}</span>", if thai { "Make-Ready พร้อม" } else { "Ready" })
        } else {
            format!("<span class=\"b warn\">{}</span>", if thai { "รอความพร้อม" } else { "Action Needed" })
        };
        let crit = if t.critical {
            format!("<span class=\"b red\">{}</span>", if thai { "งานวิกฤต" } else { "Critical" })
        } else {
            String::new()
        };
        task_cards.push_str(&format!(
            "<div class=\"tcard\"><div class=\"trow\"><strong>{}</strong><span class=\"pct\">{}%</span></div><div class=\"sub\">{} → {} {crit} {badge}</div><div class=\"bar\"><div class=\"fill\" style=\"width:{}%\"></div></div></div>\n",
            html_esc(t.name.trim()),
            t.percent_complete,
            t.start.format("%d/%m/%Y"),
            t.finish.format("%d/%m/%Y"),
            t.percent_complete.min(100),
        ));
    }
    if task_cards.is_empty() {
        task_cards.push_str(&format!(
            "<div class=\"sub\">{}</div>",
            if thai { "ไม่มีงานค้างในช่วง 21 วันข้างหน้า" } else { "No pending tasks in the next 21 days" }
        ));
    }

    // Open constraints
    let mut cons_html = String::new();
    for c in doc.constraints.iter().filter(|c| c.status != crate::model::ConstraintStatus::Ready).take(8) {
        cons_html.push_str(&format!(
            "<div class=\"crow\"><strong>[{}] {}</strong> — {} <span class=\"sub\">({} · {})</span></div>\n",
            html_esc(&c.code),
            html_esc(&c.zone),
            html_esc(&c.issue),
            html_esc(&c.owner),
            html_esc(&c.due_date),
        ));
    }
    if cons_html.is_empty() {
        cons_html.push_str(&format!(
            "<div class=\"sub\">{}</div>",
            if thai { "ไม่มีอุปสรรคค้างดำเนินการ" } else { "No open site constraints" }
        ));
    }

    format!(
        r#"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{proj} — Executive Snapshot</title>
<style>
  body{{font-family:'Sarabun','Noto Sans Thai','Segoe UI',system-ui,sans-serif;margin:0;background:#f3f6f4;color:#1b2a1e}}
  header{{background:linear-gradient(135deg,#1E5F30,#144221);color:#fff;padding:18px 16px}}
  header h1{{margin:0;font-size:18px;line-height:1.3}}
  header .meta{{margin-top:6px;font-size:12px;opacity:.9}}
  main{{max-width:680px;margin:0 auto;padding:14px 12px 36px}}
  .kpis{{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:14px}}
  .kpi{{background:#fff;border-radius:10px;padding:12px;border:1px solid #d5e3d9;box-shadow:0 1px 3px rgba(0,0,0,.05)}}
  .kpi .lbl{{font-size:11.5px;color:#526658}}
  .kpi .val{{font-size:21px;font-weight:800;color:#1E5F30;margin-top:2px}}
  .kpi .sub{{font-size:11.5px;color:#64748b;margin-top:2px}}
  .card{{background:#fff;border-radius:10px;padding:14px;border:1px solid #d5e3d9;margin-bottom:14px;box-shadow:0 1px 3px rgba(0,0,0,.05)}}
  .card h2{{margin:0 0 10px;font-size:14.5px;color:#1E5F30}}
  .tcard{{padding:8px 0;border-bottom:1px solid #edf2ee}}
  .tcard:last-child{{border-bottom:none}}
  .trow{{display:flex;justify-content:space-between;gap:8px;font-size:13.5px}}
  .pct{{font-weight:700;color:#1E5F30}}
  .sub{{font-size:11.5px;color:#64748b;margin-top:2px}}
  .bar{{height:7px;background:#e4ede6;border-radius:99px;overflow:hidden;margin-top:6px}}
  .fill{{height:100%;background:#1E5F30;border-radius:99px}}
  .fill.gold{{background:#D99B1E}}
  .b{{display:inline-block;padding:1px 7px;border-radius:10px;font-size:10.5px;font-weight:700;margin-left:4px}}
  .b.ok{{background:#E6F4EA;color:#1E5F30}}
  .b.warn{{background:#FEF3C7;color:#92400E}}
  .b.red{{background:#FDECEC;color:#C62828}}
  .crow{{font-size:13px;padding:6px 0;border-bottom:1px solid #edf2ee}}
  .crow:last-child{{border-bottom:none}}
  footer{{text-align:center;font-size:11px;color:#64748b;margin-top:18px}}
</style>
</head>
<body>
<header>
  <div style="display:flex;align-items:center;">{logo}<div>
    <h1>{proj}</h1>
    <div class="meta">{l_owner}: {owner} &nbsp;•&nbsp; {l_date}: {status_d}</div>
  </div></div>
</header>
<main>
  <div class="kpis">
    <div class="kpi"><div class="lbl">{l_plan} / {l_act}</div><div class="val">{actual_pct:.1}%</div><div class="sub">{l_plan}: {plan_pct:.1}% ({var:+.1}%)</div></div>
    <div class="kpi"><div class="lbl">SPI ({l_perf})</div><div class="val" style="color:{spi_col}">{spi:.2}</div><div class="sub">{days_txt}</div></div>
    <div class="kpi"><div class="lbl">{l_contract}</div><div class="val">{contract_str}</div><div class="sub">{l_finish}: {fin_d}</div></div>
    <div class="kpi"><div class="lbl">{l_pay}</div><div class="val">{paid_pct:.0}%</div><div class="sub">{paid_cnt}/{total_pay} {l_inst}</div></div>
  </div>
  <div class="card">
    <h2>{l_pay_bar}</h2>
    <div class="bar" style="height:12px;"><div class="fill gold" style="width:{paid_pct:.1}%"></div></div>
    <div class="sub" style="margin-top:6px;">{l_contractor}: {contractor} &nbsp;|&nbsp; {l_loc}: {location}</div>
  </div>
  <div class="card">
    <h2>{l_upcoming}</h2>
    {task_cards}
  </div>
  <div class="card">
    <h2>{l_cons}</h2>
    {cons_html}
  </div>
  <footer>Generated by Neramit Planner • Read-Only Mobile Executive Snapshot</footer>
</main>
</body>
</html>"#,
        lang = if thai { "th" } else { "en" },
        logo = crate::submittals::logo_img_html(doc, 40),
        proj = html_esc(title),
        l_owner = if thai { "เจ้าของโครงการ" } else { "Owner" },
        owner = html_esc(if doc.owner.trim().is_empty() { "-" } else { doc.owner.trim() }),
        l_date = if thai { "อัปเดต ณ วันที่" } else { "As of" },
        status_d = status.format("%d/%m/%Y"),
        l_plan = if thai { "แผน" } else { "Plan" },
        l_act = if thai { "ความคืบหน้าจริง" } else { "Actual" },
        actual_pct = actual_pct,
        plan_pct = plan_pct,
        var = variance,
        l_perf = if thai { "ดัชนีความเร็วงาน" } else { "Schedule Perf." },
        spi = spi,
        spi_col = if spi >= 0.98 { "#1E5F30" } else if spi >= 0.85 { "#D99B1E" } else { "#C62828" },
        days_txt = if days_left >= 0 {
            if thai { format!("เหลือเวลาอีก {days_left} วัน") } else { format!("{days_left} days remaining") }
        } else if thai {
            format!("เลยกำหนด {} วัน", -days_left)
        } else {
            format!("Overdue by {} days", -days_left)
        },
        l_contract = if thai { "มูลค่าสัญญา" } else { "Contract Value" },
        contract_str = format_short_money(contract, sym),
        l_finish = if thai { "กำหนดแล้วเสร็จ" } else { "Finish" },
        fin_d = doc.finish_date().format("%d/%m/%Y"),
        l_pay = if thai { "เบิกจ่ายแล้ว" } else { "Paid Progress" },
        paid_pct = paid_pct.clamp(0.0, 100.0),
        paid_cnt = paid_cnt,
        total_pay = total_pay,
        l_inst = if thai { "งวด" } else { "installments" },
        l_pay_bar = if thai { "ความคืบหน้าการเบิกงวดงาน" } else { "Payment Progress" },
        l_contractor = if thai { "ผู้รับเหมา" } else { "Contractor" },
        contractor = html_esc(if doc.contractor.trim().is_empty() { "-" } else { doc.contractor.trim() }),
        l_loc = if thai { "สถานที่" } else { "Location" },
        location = html_esc(if doc.location.trim().is_empty() { "-" } else { doc.location.trim() }),
        l_upcoming = if thai { "งานสำคัญที่กำลังทำ / แผน 3 สัปดาห์ข้างหน้า" } else { "Active & Upcoming 3-Week Tasks" },
        task_cards = task_cards,
        l_cons = if thai { "อุปสรรคหน้างานที่ต้องเร่งติดตาม (Constraints)" } else { "Open Site Constraints" },
        cons_html = cons_html,
    )
}

/// Minimal Engineering CAD collapsible & side-swappable Tools Sidebar.
pub fn left_tools_rail(app: &mut App, ui: &mut Ui, cmds: &mut Vec<Cmd>) {
    let thai = is_thai();
    let rect = ui.max_rect();
    let p = ui.painter();
    p.rect_filled(rect, 0.0, theme::surface());
    let edge_x = if app.swap_sidebars { rect.left() + 0.5 } else { rect.right() - 0.5 };
    p.line_segment(
        [egui::pos2(edge_x, rect.top()), egui::pos2(edge_x, rect.bottom())],
        Stroke::new(1.0, theme::border()),
    );

    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(10, 10))
        .show(ui, |ui| {
            // Header row: TOOLS + Swap Side + Collapse
            ui.horizontal(|ui| {
                ui.label(RichText::new(if thai { "เครื่องมือ" } else { "TOOLS" }).font(theme::mono(10.5)).strong().color(muted_ink()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("×").size(12.0).color(muted_ink()))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .on_hover_text(if thai { "ยุบแถบเครื่องมือ" } else { "Collapse Tools" })
                        .clicked()
                    {
                        app.show_left_tools = false;
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new("⇄").size(11.5).color(muted_ink()))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .on_hover_text(if thai { "สลับฝั่งซ้าย ↔ ขวา" } else { "Swap Left ↔ Right" })
                        .clicked()
                    {
                        app.swap_sidebars = !app.swap_sidebars;
                    }
                });
            });
            ui.add_space(4.0);
            ui.separator();

            egui::ScrollArea::vertical().id_salt("cad_tools_rail_scroll").show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;

                let rail_btn = |ui: &mut Ui, label: &str, active: bool| -> bool {
                    let fill = if active { theme::obsidian() } else { Color32::TRANSPARENT };
                    let fg = if active { theme::obsidian_ink() } else { fg_ink() };
                    let stroke = if active {
                        Stroke::new(1.0, theme::obsidian())
                    } else {
                        Stroke::new(1.0, Color32::TRANSPARENT)
                    };
                    ui.add_sized(
                        Vec2::new(ui.available_width(), 28.0),
                        egui::Button::new(RichText::new(label).size(11.5).strong().color(fg))
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(5.0),
                    )
                    .clicked()
                };

                ui.add_space(4.0);
                ui.label(RichText::new(if thai { "มุมมอง (VIEWS)" } else { "VIEWS" }).font(theme::mono(9.5)).color(muted_ink()));
                if rail_btn(ui, if thai { "Gantt Chart" } else { "Gantt Chart" }, app.view == View::Gantt) {
                    cmds.push(Cmd::View(View::Gantt));
                }
                if rail_btn(ui, if thai { "Tracking Gantt" } else { "Tracking Gantt" }, app.view == View::TrackingGantt) {
                    cmds.push(Cmd::View(View::TrackingGantt));
                }
                if rail_btn(ui, if thai { "ตารางงาน (Sheet)" } else { "Task Sheet" }, app.view == View::TaskSheet) {
                    cmds.push(Cmd::View(View::TaskSheet));
                }
                if rail_btn(ui, if thai { "ทรัพยากร (Crew)" } else { "Resources" }, app.view == View::ResourceSheet) {
                    cmds.push(Cmd::View(View::ResourceSheet));
                }
                if rail_btn(ui, if thai { "ชุดรายงาน 4-Sheet" } else { "4-Sheet Pack" }, false) {
                    app.cmd_export_4sheet_html();
                }

                ui.add_space(8.0);
                ui.label(RichText::new(if thai { "ควบคุมงาน (CONTROL)" } else { "CONTROL" }).font(theme::mono(9.5)).color(muted_ink()));
                if rail_btn(ui, if thai { "อัปเดต % งาน" } else { "Update Progress" }, false) {
                    cmds.push(Cmd::UpdateTasks);
                }
                if rail_btn(ui, if thai { "อนุมัติวัสดุ (Submittals)" } else { "Submittals" }, false) {
                    crate::submittals::open_submittals(app);
                }
                if rail_btn(ui, if thai { "เทียบ Baseline / S-Curve" } else { "Baseline & S-Curve" }, false) {
                    crate::submittals::open_baseline_compare(app);
                }
                if rail_btn(ui, if thai { "งวดงาน & ใบเบิก IPC" } else { "Payments & IPC" }, false) {
                    cmds.push(Cmd::Payments);
                }
                if rail_btn(ui, if thai { "บันทึกหน้างาน / EOT" } else { "Site Log & EOT" }, false) {
                    crate::sitelog::open(app);
                }

                ui.add_space(8.0);
                ui.label(RichText::new(if thai { "ส่งออก & แชร์" } else { "EXPORT & SHARE" }).font(theme::mono(9.5)).color(muted_ink()));
                if rail_btn(ui, if thai { "ฟอร์มหน้างาน (.html)" } else { "Field Form (.html)" }, false) {
                    let html = crate::field_update::export_field_form_html(&app.doc, app.status_instant().date(), thai);
                    save_html_file(app, "Field-Update-Form.html", html);
                }
                if rail_btn(ui, if thai { "สรุปผู้บริหาร (.html)" } else { "Exec Snapshot" }, false) {
                    let html = export_mobile_snapshot_html(app);
                    save_html_file(app, "Executive-Mobile-Snapshot.html", html);
                }
                #[cfg(target_arch = "wasm32")]
                if rail_btn(ui, if thai { "แชร์ลิงก์โปรเจกต์" } else { "Share URL Link" }, false) {
                    app.cmd_copy_share_link();
                }
                if rail_btn(ui, if thai { "วันหยุดไทย 2568–73" } else { "Thai Holidays" }, false) {
                    crate::thai_holidays::apply_to_project(app);
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);
                if rail_btn(ui, if thai { "คู่มือการใช้งาน (F1)" } else { "User Manual (F1)" }, app.show_manual) {
                    app.show_manual = true;
                }
            });
        });
}

/// Sleek Floating CAD Toolbar anchored over the white central Viewport (1px crisp border).
pub fn floating_cad_toolbar(app: &mut App, ctx: &egui::Context, vp_rect: egui::Rect, cmds: &mut Vec<Cmd>) {
    if vp_rect.width() < 260.0 || vp_rect.height() < 160.0 {
        return;
    }
    let thai = is_thai();
    let dark = theme::is_dark();
    let pos = egui::pos2(vp_rect.right() - 18.0, vp_rect.bottom() - 22.0);

    egui::Area::new(egui::Id::unique("floating_cad_toolbar"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(theme::card_bg())
                .stroke(Stroke::new(1.0, theme::border()))
                .corner_radius(8.0)
                .shadow(egui::epaint::Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 0,
                    color: Color32::from_black_alpha(if dark { 110 } else { 22 }),
                })
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;

                        if matches!(app.view, View::Gantt | View::TrackingGantt) {
                            for (mode, l_th, l_en) in [(1u8, "ตาราง", "Table"), (0, "แบ่งครึ่ง", "Split"), (2, "Gantt", "Gantt")] {
                                let active = app.responsive_pane == mode;
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(if thai { l_th } else { l_en })
                                                .size(11.0)
                                                .strong()
                                                .color(if active { theme::obsidian_ink() } else { fg_ink() }),
                                        )
                                        .fill(if active { theme::obsidian() } else { Color32::TRANSPARENT })
                                        .stroke(Stroke::NONE)
                                        .corner_radius(5.0),
                                    )
                                    .clicked()
                                {
                                    app.responsive_pane = mode;
                                }
                            }
                            ui.separator();
                        }

                        if ui
                            .add(egui::Button::new(RichText::new("−").font(theme::mono(12.0)).color(fg_ink())).fill(Color32::TRANSPARENT).stroke(Stroke::NONE))
                            .on_hover_text(if thai { "ซูมออก" } else { "Zoom Out" })
                            .clicked()
                        {
                            cmds.push(Cmd::ZoomOut);
                        }
                        if ui
                            .add(egui::Button::new(RichText::new("Fit").font(theme::mono(10.5)).color(muted_ink())).fill(Color32::TRANSPARENT).stroke(Stroke::NONE))
                            .on_hover_text(if thai { "พอดีทั้งโครงการ" } else { "Entire Project" })
                            .clicked()
                        {
                            cmds.push(Cmd::EntireProject);
                        }
                        if ui
                            .add(egui::Button::new(RichText::new("+").font(theme::mono(12.0)).color(fg_ink())).fill(Color32::TRANSPARENT).stroke(Stroke::NONE))
                            .on_hover_text(if thai { "ซูมเข้า" } else { "Zoom In" })
                            .clicked()
                        {
                            cmds.push(Cmd::ZoomIn);
                        }

                        if vp_rect.width() > 480.0 {
                            ui.separator();
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("⇄").size(12.0).color(if app.swap_sidebars { theme::obsidian_ink() } else { fg_ink() }))
                                        .fill(if app.swap_sidebars { theme::obsidian() } else { Color32::TRANSPARENT })
                                        .stroke(Stroke::NONE)
                                        .corner_radius(5.0),
                                )
                                .on_hover_text(if thai { "สลับฝั่งแถบเครื่องมือซ้าย ↔ ขวา" } else { "Swap Left ↔ Right Sidebars" })
                                .clicked()
                            {
                                app.swap_sidebars = !app.swap_sidebars;
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(if thai { "คู่มือ" } else { "Guide" }).size(11.0).strong().color(if app.show_manual { theme::obsidian_ink() } else { fg_ink() }))
                                        .fill(if app.show_manual { theme::obsidian() } else { Color32::TRANSPARENT })
                                        .stroke(Stroke::NONE)
                                        .corner_radius(5.0),
                                )
                                .on_hover_text("F1")
                                .clicked()
                            {
                                app.show_manual = !app.show_manual;
                            }
                        }
                    });
                });
        });
}

