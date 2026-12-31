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

// Neramit Planner brand accents
const NERAMIT_FOREST: Color32 = Color32::from_rgb(0x1E, 0x5F, 0x30);
const NERAMIT_SAGE_LIGHT: Color32 = Color32::from_rgb(0xEE, 0xF6, 0xF0);
const NERAMIT_SAGE_DARK: Color32 = Color32::from_rgb(0x18, 0x26, 0x1D);
const NERAMIT_GOLD: Color32 = Color32::from_rgb(0xD9, 0x9B, 0x1E);
const NERAMIT_RED: Color32 = Color32::from_rgb(0xC6, 0x28, 0x28);

fn fg_ink() -> Color32 {
    if theme::is_dark() {
        Color32::from_rgb(0xE6, 0xEC, 0xF4)
    } else {
        theme::TEXT
    }
}

fn muted_ink() -> Color32 {
    if theme::is_dark() {
        Color32::from_rgb(0x9A, 0xA7, 0xB8)
    } else {
        theme::TEXT_DIM
    }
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

fn kpi_chip(ui: &mut Ui, label: &str, value: String, accent: Color32, dark: bool) {
    let bg = if dark {
        Color32::from_rgb(0x22, 0x29, 0x32)
    } else {
        Color32::WHITE
    };
    let border = if dark {
        Color32::from_rgb(0x34, 0x3F, 0x4C)
    } else {
        Color32::from_rgb(0xC9, 0xDD, 0xCE)
    };
    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new(label).size(11.0).color(muted_ink()));
                ui.label(RichText::new(value).size(11.5).strong().color(accent));
            });
        });
}

/// Sticky Project KPI Strip displayed at the top of the workspace.
pub fn kpi_strip(app: &mut App, ui: &mut Ui, _cmds: &mut Vec<Cmd>) {
    let dark = theme::is_dark();
    let thai = is_thai();
    let rect = ui.max_rect();
    let p = ui.painter();
    p.rect_filled(rect, 0.0, if dark { NERAMIT_SAGE_DARK } else { NERAMIT_SAGE_LIGHT });
    p.line_segment(
        [egui::pos2(rect.left(), rect.bottom()), egui::pos2(rect.right(), rect.bottom())],
        Stroke::new(1.0, if dark { Color32::from_rgb(0x2B, 0x3A, 0x30) } else { Color32::from_rgb(0xC7, 0xDB, 0xCC) }),
    );

    let (plan_pct, actual_pct, variance, spi, contract, days_left) = compute_kpis(app);
    let sym = if app.doc.options.currency_symbol.is_empty() {
        "฿"
    } else {
        app.doc.options.currency_symbol.as_str()
    };

    ui.horizontal_centered(|ui| {
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing.x = 6.0;

        kpi_chip(ui, if thai { "แผน" } else { "Plan" }, format!("{plan_pct:.1}%"), if dark { Color32::from_rgb(0x7C, 0xC6, 0x91) } else { NERAMIT_FOREST }, dark);
        kpi_chip(ui, if thai { "จริง" } else { "Actual" }, format!("{actual_pct:.1}%"), if dark { Color32::from_rgb(0x60, 0xA5, 0xFA) } else { Color32::from_rgb(0x1D, 0x4E, 0xD8) }, dark);

        let var_col = if variance >= -0.05 {
            if dark { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { NERAMIT_FOREST }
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
            if dark { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { NERAMIT_FOREST }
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
            if thai { format!("{} วัน", days_left) } else { format!("{}d", days_left) }
        } else if thai {
            format!("เลยกำหนด {} วัน", -days_left)
        } else {
            format!("Overdue {}d", -days_left)
        };
        kpi_chip(
            ui,
            if thai { "คงเหลือ" } else { "Left" },
            days_str,
            if days_left < 0 { NERAMIT_RED } else { fg_ink() },
            dark,
        );

        // Right-aligned UX toggles: Quick Mode + Side Inspector
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.x = 6.0;

            let insp_lbl = if thai {
                if app.show_inspector { "ปิด Inspector ▸" } else { "◂ Inspector (แผงขวา)" }
            } else if app.show_inspector {
                "Hide Inspector ▸"
            } else {
                "◂ Inspector"
            };
            let insp_btn = egui::Button::new(
                RichText::new(insp_lbl)
                    .size(11.5)
                    .strong()
                    .color(if app.show_inspector { Color32::WHITE } else { fg_ink() }),
            )
            .fill(if app.show_inspector {
                NERAMIT_FOREST
            } else if dark {
                Color32::from_rgb(0x28, 0x30, 0x3A)
            } else {
                Color32::WHITE
            })
            .stroke(Stroke::new(1.0, NERAMIT_FOREST))
            .corner_radius(5.0);
            if ui.add(insp_btn).clicked() {
                app.show_inspector = !app.show_inspector;
            }

            let qm_lbl = if thai {
                if app.quick_ribbon_mode { "โหมดแถบเต็ม (Ribbon)" } else { "⚡ โหมดก่อสร้างด่วน" }
            } else if app.quick_ribbon_mode {
                "Classic Ribbon"
            } else {
                "⚡ Quick Mode"
            };
            let qm_btn = egui::Button::new(
                RichText::new(qm_lbl)
                    .size(11.5)
                    .strong()
                    .color(if app.quick_ribbon_mode { Color32::WHITE } else { fg_ink() }),
            )
            .fill(if app.quick_ribbon_mode {
                NERAMIT_GOLD
            } else if dark {
                Color32::from_rgb(0x28, 0x30, 0x3A)
            } else {
                Color32::WHITE
            })
            .stroke(Stroke::new(1.0, if app.quick_ribbon_mode { NERAMIT_GOLD } else { Color32::from_rgb(0xA6, 0xB8, 0xAC) }))
            .corner_radius(5.0);
            if ui.add(qm_btn).clicked() {
                app.quick_ribbon_mode = !app.quick_ribbon_mode;
            }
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
            if quick_btn(ui, if thai { "+ วันหยุดไทย" } else { "+ TH Holidays" }, false, NERAMIT_GOLD) {
                crate::thai_holidays::apply_to_project(app);
            }
            ui.separator();

            if quick_btn(ui, if thai { "ส่งออก 4-Sheet (.html)" } else { "4-Sheet Pack (.html)" }, true, NERAMIT_FOREST) {
                app.cmd_export_4sheet_html();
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
