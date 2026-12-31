//! 4-Sheet Construction Project Control Package (Neramit Planner Signature Theme):
//! - Sheet 1/4: Master Construction Plan (WBS, Wt.%, Critical Path, Thai Monsoon context)
//! - Sheet 2/4: Project S-Curve & Weighting Plan (Monthly bars + Peak highlight + Cum. S-Curve + WBS Breakdown + Control Table)
//! - Sheet 3/4: Manpower & Resource Histogram Plan (Stacked bars by trade + Cum. Man-Months + HSE 1:50 + Loading Table)
//! - Sheet 4/4: 3-Week Look-Ahead & Make-Ready Constraint Log (21-day rolling grid + 4-point badges + Last Planner action log)

use crate::app::App;
use crate::i18n::{is_thai, tr};
use crate::model::{thai_monsoon_label, ConstraintItem, ConstraintStatus, MakeReadyCheck, Project};
use crate::theme;
use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, RichText, Shape, Stroke, Ui, Vec2};
use std::collections::BTreeMap;
use std::fmt::Write as _;

// Neramit Planner Forest Green / Sage / Gold palette for Control Package charts & tables
const NERAMIT_FOREST: Color32 = Color32::from_rgb(0x1E, 0x5F, 0x30);
const NERAMIT_GREEN: Color32 = Color32::from_rgb(0x14, 0x7A, 0x42);
const NERAMIT_SAGE: Color32 = Color32::from_rgb(0xEE, 0xF6, 0xF0);
const NERAMIT_GOLD: Color32 = Color32::from_rgb(0xD9, 0x9B, 0x1E);
const NERAMIT_CRIT: Color32 = Color32::from_rgb(0xDC, 0x26, 0x26);
const NERAMIT_MONSOON_BG: Color32 = Color32::from_rgba_premultiplied(219, 234, 254, 90);
const NERAMIT_DRY_BG: Color32 = Color32::from_rgba_premultiplied(254, 249, 231, 90);

const STACK_PALETTE: [Color32; 7] = [
    Color32::from_rgb(0x1E, 0x5F, 0x30), // Deep Forest (CM / Staff)
    Color32::from_rgb(0xD9, 0x9B, 0x1E), // Warm Gold (Earthworks)
    Color32::from_rgb(0xDC, 0x3E, 0x3E), // Crimson (Structure / Box)
    Color32::from_rgb(0x0F, 0x76, 0x6E), // Deep Teal (MEP / Sewer)
    Color32::from_rgb(0x25, 0x63, 0xEB), // Royal Blue (Water / Duct)
    Color32::from_rgb(0x2E, 0x9B, 0x57), // Emerald (Architecture / Pavement)
    Color32::from_rgb(0x6D, 0x4C, 0xA8), // Slate Violet (Finishing / T&C)
];

const STACK_HEX: [&str; 7] = ["#1E5F30", "#D99B1E", "#DC3E3E", "#0F766E", "#2563EB", "#2E9B57", "#6D4CA8"];

const THAI_MONTHS_SHORT: [&str; 12] = ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย.", "ก.ค.", "ส.ค.", "ก.ย.", "ต.ค.", "พ.ย.", "ธ.ค."];
const EN_MONTHS_SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn month_short(d: NaiveDate, th: bool) -> String {
    let m = (d.month() as usize).saturating_sub(1).min(11);
    if th {
        let be = (d.year() + 543) % 100;
        format!("{} {:02}", THAI_MONTHS_SHORT[m], be)
    } else {
        format!("{} {:02}", EN_MONTHS_SHORT[m], d.year() % 100)
    }
}

fn month_spans(doc: &Project) -> Vec<(NaiveDate, NaiveDate)> {
    let leaves: Vec<_> = doc.tasks.iter().filter(|t| !t.is_summary && t.active).collect();
    let Some(min_d) = leaves.iter().map(|t| t.start).min() else { return Vec::new() };
    let Some(max_d) = leaves.iter().map(|t| t.finish).max() else { return Vec::new() };
    let mut cur = NaiveDate::from_ymd_opt(min_d.year(), min_d.month(), 1).unwrap_or(min_d);
    let mut out = Vec::new();
    while cur <= max_d && out.len() < 36 {
        let next = if cur.month() == 12 {
            NaiveDate::from_ymd_opt(cur.year() + 1, 1, 1)
        } else {
            NaiveDate::from_ymd_opt(cur.year(), cur.month() + 1, 1)
        }
        .unwrap_or(cur + Duration::days(31));
        out.push((cur, next - Duration::days(1)));
        cur = next;
    }
    out
}

/// Task weight (uses task.cost when any leaf has cost > 0, else duration in days).
fn task_weights(doc: &Project) -> (Vec<f64>, f64) {
    let use_cost = doc.tasks.iter().any(|t| !t.is_summary && t.active && t.cost > 0.0);
    let mut w = vec![0.0; doc.tasks.len()];
    let mut tot = 0.0;
    for (i, t) in doc.tasks.iter().enumerate() {
        if !t.is_summary && t.active {
            let v = if use_cost { t.cost.max(0.0) } else { t.duration.max(1) as f64 };
            w[i] = v;
            tot += v;
        }
    }
    (w, tot.max(1e-9))
}

// ============================================================================
// Sheet 2/4: S-Curve & Weighting Breakdown + Thai Monsoon Control Table
// ============================================================================

pub struct MonthlySCurveData {
    pub spans: Vec<(NaiveDate, NaiveDate)>,
    pub plan_m: Vec<f64>,
    pub plan_cum: Vec<f64>,
    pub act_m: Vec<f64>,
    pub act_cum: Vec<f64>,
    pub peak_idx: usize,
    pub wbs_l1: Vec<(String, f64)>,
    pub top_leaves: Vec<(String, f64)>,
}

pub fn compute_monthly_scurve(doc: &Project, status_date: NaiveDate) -> MonthlySCurveData {
    let spans = month_spans(doc);
    let n = spans.len();
    let (weights, total_w) = task_weights(doc);
    let mut plan_m = vec![0.0; n];
    let mut act_m = vec![0.0; n];

    for (i, t) in doc.tasks.iter().enumerate() {
        if t.is_summary || !t.active || weights[i] <= 0.0 {
            continue;
        }
        let wt_pct = weights[i] / total_w * 100.0;
        let t_days = (t.finish - t.start).num_days().max(0) + 1;
        let act_pct = t.percent_complete as f64 / 100.0;
        for (k, &(ms, me)) in spans.iter().enumerate() {
            let ov_s = t.start.max(ms);
            let ov_e = t.finish.min(me);
            if ov_e >= ov_s {
                let frac = ((ov_e - ov_s).num_days() + 1) as f64 / t_days as f64;
                plan_m[k] += wt_pct * frac;
                if ms <= status_date {
                    act_m[k] += wt_pct * frac * act_pct;
                }
            }
        }
    }

    let mut plan_cum = vec![0.0; n];
    let mut act_cum = vec![0.0; n];
    let (mut pc, mut ac) = (0.0, 0.0);
    for k in 0..n {
        pc = (pc + plan_m[k]).min(100.0);
        ac = (ac + act_m[k]).min(100.0);
        plan_cum[k] = pc;
        act_cum[k] = ac;
    }

    let peak_idx = plan_m
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(k, _)| k)
        .unwrap_or(0);

    // WBS Level-1 Weighting Breakdown
    let mut wbs_l1: Vec<(String, f64)> = Vec::new();
    let mut cur_l1: Option<(String, f64)> = None;
    for (i, t) in doc.tasks.iter().enumerate() {
        if !t.active {
            continue;
        }
        if t.outline_level <= 1 && t.is_summary {
            if let Some(prev) = cur_l1.take() {
                wbs_l1.push(prev);
            }
            cur_l1 = Some((t.name.clone(), 0.0));
        } else if !t.is_summary {
            let pct = weights[i] / total_w * 100.0;
            if let Some((_, ref mut acc)) = cur_l1 {
                *acc += pct;
            } else {
                wbs_l1.push((t.name.clone(), pct));
            }
        }
    }
    if let Some(prev) = cur_l1 {
        wbs_l1.push(prev);
    }

    let mut top_leaves: Vec<(String, f64)> = doc
        .tasks
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.is_summary && t.active)
        .map(|(i, t)| (t.name.clone(), weights[i] / total_w * 100.0))
        .collect();
    top_leaves.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    top_leaves.truncate(8);

    MonthlySCurveData { spans, plan_m, plan_cum, act_m, act_cum, peak_idx, wbs_l1, top_leaves }
}

/// Renders the enhanced Sheet 2/4 S-Curve & Weighting Plan section inside ReportKind::SCurve.
pub fn s_curve_weighting_section(app: &App, ui: &mut Ui) {
    let th = is_thai();
    let dark = theme::is_dark();
    let status = app.status_instant().date();
    let data = compute_monthly_scurve(&app.doc, status);
    if data.spans.is_empty() {
        return;
    }

    ui.add_space(12.0);
    ui.separator();
    ui.add_space(6.0);
    ui.label(RichText::new(tr("Monthly Progress Bars, Peak Month, WBS Weighting & Monsoon Control Table")).strong().size(13.5).color(if dark { Color32::from_rgb(0x6E, 0xD9, 0x9A) } else { NERAMIT_FOREST }));
    ui.add_space(6.0);

    // Top KPI badges
    let peak_lbl = format!("{} ({:.1}%)", month_short(data.spans[data.peak_idx].0, th), data.plan_m[data.peak_idx]);
    let cur_k = data.spans.iter().rposition(|&(ms, _)| ms <= status).unwrap_or(0);
    let cur_plan = data.plan_cum.get(cur_k).copied().unwrap_or(0.0);
    let cur_act = data.act_cum.get(cur_k).copied().unwrap_or(0.0);
    let cur_var = cur_act - cur_plan;

    ui.horizontal_wrapped(|ui| {
        kpi_pill(ui, if th { "น้ำหนักรวม" } else { "TOTAL WEIGHT" }, "100.0%", NERAMIT_FOREST);
        kpi_pill(ui, if th { "เดือนงานชุกสูงสุด" } else { "PEAK MONTH" }, &peak_lbl, NERAMIT_GOLD);
        kpi_pill(ui, if th { "แผนสะสมปัจจุบัน" } else { "PLAN CUM." }, &format!("{cur_plan:.1}%"), Color32::from_rgb(0x25, 0x63, 0xEB));
        kpi_pill(ui, if th { "ผลงานสะสมจริง" } else { "ACTUAL CUM." }, &format!("{cur_act:.1}%"), NERAMIT_GREEN);
        kpi_pill(
            ui,
            if th { "ผลต่าง (VAR)" } else { "VARIANCE" },
            &format!("{cur_var:+.1}%"),
            if cur_var < -5.0 { NERAMIT_CRIT } else if cur_var < 0.0 { NERAMIT_GOLD } else { NERAMIT_GREEN },
        );
    });
    ui.add_space(8.0);

    // Side-by-side: Dual-Axis Monthly Bar + Cum S-Curve (left) & WBS Weighting Breakdown (right)
    let avail_w = ui.available_width().max(760.0);
    let left_w = (avail_w * 0.64).max(460.0);
    let right_w = (avail_w - left_w - 16.0).max(240.0);

    ui.horizontal_top(|ui| {
        // Left: Monthly Progress Bars + Cumulative S-Curve + Monsoon Shading
        ui.vertical(|ui| {
            ui.set_width(left_w);
            let h = 230.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(left_w, h), egui::Sense::hover());
            let p = ui.painter();
            let bg = if dark { Color32::from_rgb(0x18, 0x20, 0x1D) } else { Color32::WHITE };
            let bdr = if dark { Color32::from_rgb(0x2E, 0x3A, 0x34) } else { Color32::from_rgb(0xD5, 0xDF, 0xD8) };
            p.rect_filled(rect, 4.0, bg);
            p.rect_stroke(rect, 4.0, Stroke::new(1.0, bdr), egui::StrokeKind::Inside);

            let plot = egui::Rect::from_min_max(
                Pos2::new(rect.left() + 40.0, rect.top() + 26.0),
                Pos2::new(rect.right() - 40.0, rect.bottom() - 36.0),
            );
            let n = data.spans.len();
            let col_w = plot.width() / n.max(1) as f32;
            let max_m = data.plan_m.iter().copied().fold(10.0_f64, f64::max) * 1.2;

            // Monsoon / Dry background strips
            for (k, &(ms, _)) in data.spans.iter().enumerate() {
                let (_, _, rainy) = thai_monsoon_label(ms.month());
                let x0 = plot.left() + k as f32 * col_w;
                let band = egui::Rect::from_min_max(Pos2::new(x0, plot.top()), Pos2::new(x0 + col_w, plot.bottom()));
                if !dark {
                    p.rect_filled(band, 0.0, if rainy { NERAMIT_MONSOON_BG } else { NERAMIT_DRY_BG });
                }
            }

            // Grid lines (0%..100% right axis)
            for step in 0..=4 {
                let f = step as f32 / 4.0;
                let y = plot.bottom() - f * plot.height();
                p.hline(plot.x_range(), y, Stroke::new(0.5, bdr));
                p.text(Pos2::new(plot.right() + 4.0, y), Align2::LEFT_CENTER, format!("{}%", step * 25), FontId::proportional(8.5), theme::text_dim());
                let left_v = max_m * f as f64;
                p.text(Pos2::new(plot.left() - 4.0, y), Align2::RIGHT_CENTER, format!("{left_v:.0}%"), FontId::proportional(8.5), theme::text_dim());
            }

            // Monthly bars + Peak highlight
            let mut cum_pts = Vec::with_capacity(n);
            for k in 0..n {
                let cx = plot.left() + (k as f32 + 0.5) * col_w;
                let bw = (col_w * 0.56).clamp(8.0, 34.0);
                let bh = (data.plan_m[k] / max_m) as f32 * plot.height();
                let bar = egui::Rect::from_min_max(Pos2::new(cx - bw * 0.5, plot.bottom() - bh), Pos2::new(cx + bw * 0.5, plot.bottom()));
                let bar_col = if k == data.peak_idx { NERAMIT_GOLD } else { Color32::from_rgb(0x2E, 0x8B, 0x57) };
                p.rect_filled(bar, 2.0, bar_col);
                if k == data.peak_idx {
                    let pill = egui::Rect::from_center_size(Pos2::new(cx, (bar.top() - 12.0).max(rect.top() + 10.0)), Vec2::new(82.0, 14.0));
                    p.rect_filled(pill, 3.0, NERAMIT_GOLD);
                    p.text(pill.center(), Align2::CENTER_CENTER, format!("PEAK: {:.1}%", data.plan_m[k]), theme::bold(8.5), Color32::WHITE);
                } else if col_w >= 26.0 && data.plan_m[k] >= 0.5 {
                    p.text(Pos2::new(cx, bar.top() - 3.0), Align2::CENTER_BOTTOM, format!("{:.1}%", data.plan_m[k]), FontId::proportional(8.0), theme::text_dim());
                }

                let cy = plot.bottom() - (data.plan_cum[k] as f32 / 100.0) * plot.height();
                cum_pts.push(Pos2::new(cx, cy));

                // Month + Season label
                let ml = month_short(data.spans[k].0, th);
                p.text(Pos2::new(cx, plot.bottom() + 9.0), Align2::CENTER_CENTER, ml, FontId::proportional(8.5), fg_ink());
                let (st_th, st_en, rainy) = thai_monsoon_label(data.spans[k].0.month());
                let sl = if th { st_th } else { st_en };
                let s_col = if rainy { Color32::from_rgb(0x25, 0x63, 0xEB) } else { Color32::from_rgb(0x9A, 0x67, 0x00) };
                p.text(Pos2::new(cx, plot.bottom() + 22.0), Align2::CENTER_CENTER, sl, FontId::proportional(8.0), s_col);
            }

            if cum_pts.len() >= 2 {
                let line_col = if dark { Color32::from_rgb(0x86, 0xEF, 0xAC) } else { NERAMIT_FOREST };
                p.add(Shape::line(cum_pts.clone(), Stroke::new(2.2, line_col)));
                for (k, pt) in cum_pts.iter().enumerate() {
                    p.circle_filled(*pt, 3.2, Color32::WHITE);
                    p.circle_stroke(*pt, 3.2, Stroke::new(1.5, line_col));
                    if k == 0 || k + 1 == cum_pts.len() || k % 2 == 0 {
                        p.text(Pos2::new(pt.x, pt.y - 9.0), Align2::CENTER_BOTTOM, format!("{:.1}%", data.plan_cum[k]), theme::bold(8.0), line_col);
                    }
                }
            }
        });

        ui.add_space(12.0);

        // Right: WBS Weighting Breakdown
        ui.vertical(|ui| {
            ui.set_width(right_w);
            ui.label(RichText::new(if th { "สัดส่วนน้ำหนักงานตามหมวด WBS" } else { "WBS Weighting Breakdown" }).strong().size(11.5));
            ui.add_space(4.0);
            for (idx, (name, pct)) in data.wbs_l1.iter().take(6).enumerate() {
                weight_bar_row(ui, right_w, name, *pct, STACK_PALETTE[idx % STACK_PALETTE.len()]);
            }
            if !data.top_leaves.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(if th { "งานหลักที่มีน้ำหนักสูงสุด (Top Activities)" } else { "Top Weighted Activities" }).strong().size(10.5).color(theme::text_dim()));
                ui.add_space(3.0);
                for (idx, (name, pct)) in data.top_leaves.iter().take(5).enumerate() {
                    weight_bar_row(ui, right_w, name, *pct, STACK_PALETTE[(idx + 2) % STACK_PALETTE.len()]);
                }
            }
        });
    });

    // Bottom: Monthly & Cumulative Control Table (Neramit Forest Green header)
    ui.add_space(8.0);
    let label_w = 175.0;
    let col_w = ((avail_w - label_w - 64.0) / data.spans.len().max(1) as f32).clamp(48.0, 74.0);
    let row_h = 20.0;
    let bdr = if dark { Color32::from_rgb(0x2E, 0x3A, 0x34) } else { Color32::from_rgb(0xD5, 0xDF, 0xD8) };
    let head_bg = if dark { Color32::from_rgb(0x16, 0x3A, 0x24) } else { NERAMIT_FOREST };
    let head_fg = if dark { Color32::from_rgb(0xE6, 0xF7, 0xEC) } else { Color32::WHITE };

    egui::ScrollArea::horizontal().id_salt("sc_ctrl_tbl").show(ui, |ui| {
        // Header row
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            draw_cell(ui, label_w, row_h + 2.0, if th { "รายการตัวชี้วัด (Control Metric)" } else { "Control Metric" }, head_bg, head_fg, bdr, true, Align2::LEFT_CENTER);
            for &(ms, _) in &data.spans {
                draw_cell(ui, col_w, row_h + 2.0, &month_short(ms, th), head_bg, head_fg, bdr, true, Align2::CENTER_CENTER);
            }
            draw_cell(ui, 62.0, row_h + 2.0, if th { "รวม" } else { "Total" }, head_bg, head_fg, bdr, true, Align2::CENTER_CENTER);
        });

        let rows: [(&str, Vec<String>, String, Color32, Color32, bool); 6] = [
            (
                if th { "ฤดูกาล / สภาพอากาศ" } else { "Monsoon Context" },
                data.spans.iter().map(|&(ms, _)| { let (t, e, _) = thai_monsoon_label(ms.month()); if th { t } else { e }.to_string() }).collect(),
                format!("{} {}", data.spans.len(), if th { "เดือน" } else { "mo" }),
                if dark { Color32::from_rgb(0x1E, 0x24, 0x22) } else { Color32::from_rgb(0xF6, 0xF8, 0xF6) },
                theme::text_dim(),
                false,
            ),
            (
                if th { "Plan Monthly (%) — รายเดือน" } else { "Plan Monthly (%)" },
                data.plan_m.iter().map(|v| format!("{v:.2}%")).collect(),
                "100.0%".into(),
                if dark { Color32::from_rgb(0x18, 0x20, 0x1D) } else { Color32::WHITE },
                if dark { Color32::from_rgb(0x6E, 0xD9, 0x9A) } else { Color32::from_rgb(0x14, 0x6C, 0x3A) },
                false,
            ),
            (
                if th { "Plan Cumulative (%) — สะสม" } else { "Plan Cumulative (%)" },
                data.plan_cum.iter().map(|v| format!("{v:.2}%")).collect(),
                "100.0%".into(),
                if dark { Color32::from_rgb(0x1B, 0x2D, 0x24) } else { NERAMIT_SAGE },
                if dark { Color32::from_rgb(0x86, 0xEF, 0xAC) } else { NERAMIT_FOREST },
                true,
            ),
            (
                if th { "Actual Monthly (%) — จริงรายเดือน" } else { "Actual Monthly (%)" },
                data.spans.iter().enumerate().map(|(k, &(ms, _))| if ms <= status { format!("{:.2}%", data.act_m[k]) } else { "-".into() }).collect(),
                format!("{cur_act:.1}%"),
                if dark { Color32::from_rgb(0x26, 0x22, 0x18) } else { Color32::from_rgb(0xFA, 0xF7, 0xEE) },
                if dark { Color32::from_rgb(0xF5, 0xC4, 0x51) } else { Color32::from_rgb(0x8A, 0x5A, 0x00) },
                false,
            ),
            (
                if th { "Actual Cumulative (%) — จริงสะสม" } else { "Actual Cumulative (%)" },
                data.spans.iter().enumerate().map(|(k, &(ms, _))| if ms <= status { format!("{:.2}%", data.act_cum[k]) } else { "-".into() }).collect(),
                format!("{cur_act:.1}%"),
                if dark { Color32::from_rgb(0x18, 0x20, 0x1D) } else { Color32::WHITE },
                if dark { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { NERAMIT_GREEN },
                true,
            ),
            (
                if th { "Cumulative Variance (Actual - Plan)" } else { "Cumulative Variance (%)" },
                data.spans.iter().enumerate().map(|(k, &(ms, _))| if ms <= status { format!("{:+.2}%", data.act_cum[k] - data.plan_cum[k]) } else { "-".into() }).collect(),
                format!("{cur_var:+.1}%"),
                if dark { Color32::from_rgb(0x16, 0x2E, 0x23) } else { Color32::from_rgb(0xE4, 0xF2, 0xE8) },
                if cur_var < -5.0 { NERAMIT_CRIT } else { NERAMIT_FOREST },
                true,
            ),
        ];

        for (lbl, vals, tot, rbg, fg, bold) in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                draw_cell(ui, label_w, row_h, lbl, rbg, fg, bdr, bold, Align2::LEFT_CENTER);
                for v in &vals {
                    draw_cell(ui, col_w, row_h, v, rbg, fg, bdr, bold, Align2::CENTER_CENTER);
                }
                draw_cell(ui, 62.0, row_h, &tot, rbg, fg, bdr, true, Align2::CENTER_CENTER);
            });
        }
    });
}

// ============================================================================
// Sheet 3/4: Manpower & Resource Histogram Plan
// ============================================================================

pub struct ManpowerPlanData {
    pub spans: Vec<(NaiveDate, NaiveDate)>,
    pub groups: Vec<String>,
    /// matrix[group_idx][month_idx] = average daily persons in that month
    pub matrix: Vec<Vec<f64>>,
    pub monthly_total: Vec<f64>,
    pub cum_mm: Vec<f64>,
    pub peak_idx: usize,
    pub peak_val: f64,
    pub avg_val: f64,
    pub total_mm: f64,
    pub hse_officers: usize,
}

pub fn compute_manpower_plan(doc: &Project) -> ManpowerPlanData {
    let spans = month_spans(doc);
    let n = spans.len();
    let mut group_map: BTreeMap<String, Vec<f64>> = BTreeMap::new();

    // Build group lookup from work resources; fallback to Level-1 WBS trade name if no assignments exist
    let has_assignments = doc.tasks.iter().any(|t| !t.is_summary && t.active && !t.assignments.is_empty());

    let mut cur_wbs = "General Construction".to_string();
    for t in &doc.tasks {
        if !t.active {
            continue;
        }
        if t.is_summary && t.outline_level <= 1 {
            cur_wbs = t.name.clone();
            continue;
        }
        if t.is_summary {
            continue;
        }

        if has_assignments && !t.assignments.is_empty() {
            for a in &t.assignments {
                let gname = doc
                    .resources
                    .iter()
                    .find(|r| r.uid == a.res_uid)
                    .map(|r| if !r.group.trim().is_empty() { r.group.clone() } else { r.name.clone() })
                    .unwrap_or_else(|| cur_wbs.clone());
                let heads = (a.units.max(0.5) * 4.0).round().max(1.0); // scale units into realistic crew headcount
                let entry = group_map.entry(gname).or_insert_with(|| vec![0.0; n]);
                for (k, &(ms, me)) in spans.iter().enumerate() {
                    let ov_s = t.start.max(ms);
                    let ov_e = t.finish.min(me);
                    if ov_e >= ov_s {
                        let mdays = ((me - ms).num_days() + 1).max(1) as f64;
                        let odays = ((ov_e - ov_s).num_days() + 1) as f64;
                        entry[k] += heads * (odays / mdays);
                    }
                }
            }
        } else {
            // Estimate crew headcount from task cost or duration under its Level-1 WBS trade
            let est_heads = if t.cost > 0.0 {
                (t.cost / 150_000.0).clamp(4.0, 40.0).round()
            } else {
                (t.duration as f64 / 3.0).clamp(4.0, 24.0).round()
            };
            let entry = group_map.entry(cur_wbs.clone()).or_insert_with(|| vec![0.0; n]);
            for (k, &(ms, me)) in spans.iter().enumerate() {
                let ov_s = t.start.max(ms);
                let ov_e = t.finish.min(me);
                if ov_e >= ov_s {
                    let mdays = ((me - ms).num_days() + 1).max(1) as f64;
                    let odays = ((ov_e - ov_s).num_days() + 1) as f64;
                    entry[k] += est_heads * (odays / mdays);
                }
            }
        }
    }

    let mut pairs: Vec<(String, Vec<f64>)> = group_map.into_iter().collect();
    pairs.sort_by(|a, b| {
        let sa: f64 = a.1.iter().sum();
        let sb: f64 = b.1.iter().sum();
        sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
    });
    pairs.truncate(7);

    let groups: Vec<String> = pairs.iter().map(|(g, _)| g.clone()).collect();
    let matrix: Vec<Vec<f64>> = pairs.into_iter().map(|(_, v)| v.into_iter().map(|x| x.round()).collect()).collect();

    let mut monthly_total = vec![0.0; n];
    for row in &matrix {
        for k in 0..n {
            monthly_total[k] += row[k];
        }
    }
    let mut cum_mm = vec![0.0; n];
    let mut acc = 0.0;
    for k in 0..n {
        acc += monthly_total[k];
        cum_mm[k] = acc;
    }

    let (peak_idx, peak_val) = monthly_total
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, &v)| (i, v))
        .unwrap_or((0, 0.0));
    let total_mm = acc;
    let avg_val = if n > 0 { total_mm / n as f64 } else { 0.0 };
    let hse_officers = ((peak_val / 50.0).ceil() as usize).max(1);

    ManpowerPlanData { spans, groups, matrix, monthly_total, cum_mm, peak_idx, peak_val, avg_val, total_mm, hse_officers }
}

/// Sheet 3/4: Manpower & Resource Histogram Plan report view.
pub fn manpower_plan_report(app: &App, ui: &mut Ui) {
    let th = is_thai();
    let dark = theme::is_dark();
    let mp = compute_manpower_plan(&app.doc);
    if mp.spans.is_empty() {
        ui.label(tr("Add tasks with dates to view the Manpower & Resource Histogram Plan."));
        return;
    }

    let peak_m = month_short(mp.spans[mp.peak_idx].0, th);
    ui.horizontal_wrapped(|ui| {
        kpi_pill(ui, if th { "กำลังคนสูงสุด (PEAK)" } else { "PEAK MANPOWER" }, &format!("{:.0} {} ({peak_m})", mp.peak_val, if th { "คน" } else { "p" }), NERAMIT_CRIT);
        kpi_pill(ui, if th { "เฉลี่ยรายเดือน" } else { "AVG. MANPOWER" }, &format!("{:.0} {}", mp.avg_val, if th { "คน/ด." } else { "p/mo" }), NERAMIT_FOREST);
        kpi_pill(ui, if th { "ยอดสะสม (EFFORT)" } else { "TOTAL EFFORT" }, &format!("{:.0} MM", mp.total_mm), NERAMIT_GREEN);
        kpi_pill(ui, if th { "กลุ่มสายงาน" } else { "TRADE GROUPS" }, &format!("{}", mp.groups.len()), Color32::from_rgb(0x0F, 0x76, 0x6E));
        kpi_pill(ui, if th { "จป. วิชาชีพ (1:50)" } else { "HSE RATIO (1:50)" }, &format!("{} {}", mp.hse_officers, if th { "คน" } else { "HSE" }), NERAMIT_GOLD);
    });
    ui.add_space(6.0);

    // Legend row
    ui.horizontal_wrapped(|ui| {
        for (gi, g) in mp.groups.iter().enumerate() {
            let (dot, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), egui::Sense::hover());
            ui.painter().rect_filled(dot, 2.0, STACK_PALETTE[gi % STACK_PALETTE.len()]);
            ui.label(RichText::new(g).small());
            ui.add_space(6.0);
        }
    });
    ui.add_space(6.0);

    // Stacked Manpower Histogram + Cumulative Man-Months Line
    let avail_w = ui.available_width().max(760.0);
    let h = 250.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, h), egui::Sense::hover());
    let p = ui.painter();
    let bg = if dark { Color32::from_rgb(0x18, 0x20, 0x1D) } else { Color32::WHITE };
    let bdr = if dark { Color32::from_rgb(0x2E, 0x3A, 0x34) } else { Color32::from_rgb(0xD5, 0xDF, 0xD8) };
    p.rect_filled(rect, 4.0, bg);
    p.rect_stroke(rect, 4.0, Stroke::new(1.0, bdr), egui::StrokeKind::Inside);

    let plot = egui::Rect::from_min_max(Pos2::new(rect.left() + 44.0, rect.top() + 28.0), Pos2::new(rect.right() - 52.0, rect.bottom() - 36.0));
    let n = mp.spans.len();
    let col_w = plot.width() / n.max(1) as f32;
    let max_y = (mp.peak_val * 1.2).max(10.0);
    let max_cum = mp.total_mm.max(10.0) * 1.1;

    for (k, &(ms, _)) in mp.spans.iter().enumerate() {
        let (_, _, rainy) = thai_monsoon_label(ms.month());
        let x0 = plot.left() + k as f32 * col_w;
        if !dark {
            p.rect_filled(egui::Rect::from_min_max(Pos2::new(x0, plot.top()), Pos2::new(x0 + col_w, plot.bottom())), 0.0, if rainy { NERAMIT_MONSOON_BG } else { NERAMIT_DRY_BG });
        }
    }

    for step in 0..=4 {
        let f = step as f32 / 4.0;
        let y = plot.bottom() - f * plot.height();
        p.hline(plot.x_range(), y, Stroke::new(0.5, bdr));
        p.text(Pos2::new(plot.left() - 4.0, y), Align2::RIGHT_CENTER, format!("{:.0}", max_y * f as f64), FontId::proportional(8.5), theme::text_dim());
        p.text(Pos2::new(plot.right() + 4.0, y), Align2::LEFT_CENTER, format!("{:.0} MM", max_cum * f as f64), FontId::proportional(8.5), theme::text_dim());
    }

    let mut cum_pts = Vec::with_capacity(n);
    for k in 0..n {
        let cx = plot.left() + (k as f32 + 0.5) * col_w;
        let bw = (col_w * 0.58).clamp(10.0, 42.0);
        let mut y_cur = plot.bottom();
        for (gi, row) in mp.matrix.iter().enumerate() {
            let v = row[k];
            if v <= 0.0 {
                continue;
            }
            let sh = (v / max_y) as f32 * plot.height();
            let seg = egui::Rect::from_min_max(Pos2::new(cx - bw * 0.5, y_cur - sh), Pos2::new(cx + bw * 0.5, y_cur));
            p.rect_filled(seg, 0.0, STACK_PALETTE[gi % STACK_PALETTE.len()]);
            if sh >= 12.0 {
                p.text(seg.center(), Align2::CENTER_CENTER, format!("{v:.0}"), FontId::proportional(8.0), Color32::WHITE);
            }
            y_cur -= sh;
        }
        if k == mp.peak_idx {
            let pill = egui::Rect::from_center_size(Pos2::new(cx, (y_cur - 13.0).max(rect.top() + 11.0)), Vec2::new(82.0, 15.0));
            p.rect_filled(pill, 3.0, NERAMIT_CRIT);
            p.text(pill.center(), Align2::CENTER_CENTER, format!("PEAK: {:.0}", mp.peak_val), theme::bold(8.5), Color32::WHITE);
        } else if mp.monthly_total[k] > 0.0 {
            p.text(Pos2::new(cx, y_cur - 3.0), Align2::CENTER_BOTTOM, format!("{:.0}", mp.monthly_total[k]), theme::bold(8.5), fg_ink());
        }

        let cy = plot.bottom() - (mp.cum_mm[k] / max_cum) as f32 * plot.height();
        cum_pts.push(Pos2::new(cx, cy));

        p.text(Pos2::new(cx, plot.bottom() + 9.0), Align2::CENTER_CENTER, month_short(mp.spans[k].0, th), FontId::proportional(8.5), fg_ink());
        let (st_th, st_en, rainy) = thai_monsoon_label(mp.spans[k].0.month());
        p.text(Pos2::new(cx, plot.bottom() + 22.0), Align2::CENTER_CENTER, if th { st_th } else { st_en }, FontId::proportional(8.0), if rainy { Color32::from_rgb(0x25, 0x63, 0xEB) } else { Color32::from_rgb(0x9A, 0x67, 0x00) });
    }

    if cum_pts.len() >= 2 {
        let lcol = if dark { Color32::from_rgb(0xF5, 0xC4, 0x51) } else { Color32::from_rgb(0x1E, 0x29, 0x3B) };
        p.add(Shape::line(cum_pts.clone(), Stroke::new(1.8, lcol)));
        for pt in &cum_pts {
            p.circle_filled(*pt, 2.8, Color32::WHITE);
            p.circle_stroke(*pt, 2.8, Stroke::new(1.4, lcol));
        }
    }

    // HSE & Welfare Peak Alert Box
    ui.add_space(6.0);
    let hse_bg = if dark { Color32::from_rgb(0x26, 0x22, 0x18) } else { Color32::from_rgb(0xFA, 0xF7, 0xEE) };
    egui::Frame::NONE.fill(hse_bg).stroke(Stroke::new(1.0, NERAMIT_GOLD)).corner_radius(4.0).inner_margin(8.0).show(ui, |ui| {
        let msg = if th {
            format!("ข้อกำหนด HSE & Welfare ช่วง Peak ({:.0} คน ในเดือน {}): ต้องจัดเตรียม จป. วิชาชีพประจำโครงการอย่างน้อย {} คน (อัตราส่วน 1:50) พร้อมจุดพักคนงานและแผนฉุกเฉิน", mp.peak_val, peak_m, mp.hse_officers)
        } else {
            format!("Peak HSE & Welfare Requirement ({:.0} persons in {}): Assign at least {} certified Safety Officers (1:50 ratio) with welfare facilities and emergency rescue readiness.", mp.peak_val, peak_m, mp.hse_officers)
        };
        ui.label(RichText::new(msg).small().color(if dark { Color32::from_rgb(0xF5, 0xC4, 0x51) } else { Color32::from_rgb(0x8A, 0x5A, 0x00) }));
    });

    // Bottom Monthly Manpower Loading Table
    ui.add_space(8.0);
    let label_w = 185.0;
    let col_w = ((avail_w - label_w - 165.0) / n.max(1) as f32).clamp(46.0, 68.0);
    let row_h = 20.0;
    let head_bg = if dark { Color32::from_rgb(0x16, 0x3A, 0x24) } else { NERAMIT_FOREST };
    let head_fg = if dark { Color32::from_rgb(0xE6, 0xF7, 0xEC) } else { Color32::WHITE };

    egui::ScrollArea::horizontal().id_salt("mp_tbl").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            draw_cell(ui, label_w, row_h + 2.0, if th { "กลุ่มบุคลากร / ทีมช่าง" } else { "Resource Group / Trade" }, head_bg, head_fg, bdr, true, Align2::LEFT_CENTER);
            for &(ms, _) in &mp.spans {
                draw_cell(ui, col_w, row_h + 2.0, &month_short(ms, th), head_bg, head_fg, bdr, true, Align2::CENTER_CENTER);
            }
            draw_cell(ui, 50.0, row_h + 2.0, "Peak", head_bg, head_fg, bdr, true, Align2::CENTER_CENTER);
            draw_cell(ui, 60.0, row_h + 2.0, "Total MM", head_bg, head_fg, bdr, true, Align2::CENTER_CENTER);
            draw_cell(ui, 52.0, row_h + 2.0, "% Share", head_bg, head_fg, bdr, true, Align2::CENTER_CENTER);
        });
        for (gi, g) in mp.groups.iter().enumerate() {
            let rbg = if gi % 2 == 0 { bg } else if dark { Color32::from_rgb(0x1B, 0x24, 0x20) } else { NERAMIT_SAGE };
            let g_peak = mp.matrix[gi].iter().copied().fold(0.0_f64, f64::max);
            let g_sum: f64 = mp.matrix[gi].iter().sum();
            let g_share = if mp.total_mm > 0.0 { g_sum / mp.total_mm * 100.0 } else { 0.0 };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                draw_cell(ui, label_w, row_h, g, rbg, fg_ink(), bdr, false, Align2::LEFT_CENTER);
                for &v in &mp.matrix[gi] {
                    draw_cell(ui, col_w, row_h, &if v > 0.0 { format!("{v:.0}") } else { "-".into() }, rbg, fg_ink(), bdr, false, Align2::CENTER_CENTER);
                }
                draw_cell(ui, 50.0, row_h, &format!("{g_peak:.0}"), rbg, STACK_PALETTE[gi % STACK_PALETTE.len()], bdr, true, Align2::CENTER_CENTER);
                draw_cell(ui, 60.0, row_h, &format!("{g_sum:.0}"), rbg, fg_ink(), bdr, true, Align2::CENTER_CENTER);
                draw_cell(ui, 52.0, row_h, &format!("{g_share:.1}%"), rbg, theme::text_dim(), bdr, false, Align2::CENTER_CENTER);
            });
        }
        // Total Monthly & Cum MM footer rows
        let tot_bg = if dark { Color32::from_rgb(0x16, 0x2E, 0x23) } else { Color32::from_rgb(0xE4, 0xF2, 0xE8) };
        let tot_fg = if dark { Color32::from_rgb(0x86, 0xEF, 0xAC) } else { NERAMIT_FOREST };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            draw_cell(ui, label_w, row_h, if th { "รวมกำลังคนรายเดือน (Total)" } else { "Total Monthly Manpower" }, tot_bg, tot_fg, bdr, true, Align2::LEFT_CENTER);
            for (k, &v) in mp.monthly_total.iter().enumerate() {
                let fg = if k == mp.peak_idx { NERAMIT_CRIT } else { tot_fg };
                draw_cell(ui, col_w, row_h, &format!("{v:.0}"), tot_bg, fg, bdr, true, Align2::CENTER_CENTER);
            }
            draw_cell(ui, 50.0, row_h, &format!("{:.0}", mp.peak_val), tot_bg, NERAMIT_CRIT, bdr, true, Align2::CENTER_CENTER);
            draw_cell(ui, 60.0, row_h, &format!("{:.0}", mp.total_mm), tot_bg, tot_fg, bdr, true, Align2::CENTER_CENTER);
            draw_cell(ui, 52.0, row_h, "100.0%", tot_bg, tot_fg, bdr, true, Align2::CENTER_CENTER);
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            draw_cell(ui, label_w, row_h, if th { "ยอดสะสม Man-Months (Cum.)" } else { "Cumulative Man-Months" }, bg, theme::text_dim(), bdr, false, Align2::LEFT_CENTER);
            for &v in &mp.cum_mm {
                draw_cell(ui, col_w, row_h, &format!("{v:.0}"), bg, theme::text_dim(), bdr, false, Align2::CENTER_CENTER);
            }
            draw_cell(ui, 50.0, row_h, "-", bg, theme::text_dim(), bdr, false, Align2::CENTER_CENTER);
            draw_cell(ui, 60.0, row_h, &format!("{:.0}", mp.total_mm), bg, fg_ink(), bdr, true, Align2::CENTER_CENTER);
            draw_cell(ui, 52.0, row_h, "Target", bg, theme::text_dim(), bdr, false, Align2::CENTER_CENTER);
        });
    });
}

// ============================================================================
// Sheet 4/4: 3-Week Look-Ahead & Make-Ready Constraint Log (Last Planner)
// ============================================================================

/// Renders the enhanced Sheet 4/4 3-Week Rolling Look-Ahead & Make-Ready Constraint Log.
pub fn lookahead_makeready_report(app: &mut App, ui: &mut Ui) -> Option<u32> {
    let th = is_thai();
    let dark = theme::is_dark();
    let mut jump: Option<u32> = None;

    let weeks = app.lookahead_weeks.clamp(2, 4);
    let total_days = weeks as i64 * 7;
    let start_d = app.doc.cut_off_date();
    let end_d = start_d + Duration::days(total_days - 1);

    ui.horizontal(|ui| {
        ui.label(RichText::new(if th { "ช่วงแผนล่วงหน้า (Look-Ahead):" } else { "Look-Ahead Window:" }).strong());
        for w in [2u8, 3, 4] {
            if ui.selectable_label(app.lookahead_weeks == w, format!("{w} {}", if th { "สัปดาห์" } else { "Weeks" })).clicked() {
                app.lookahead_weeks = w;
            }
        }
        ui.separator();
        ui.label(RichText::new(format!("{} -> {} ({} {})", app.fmt_date(start_d), app.fmt_date(end_d), total_days, if th { "วัน" } else { "days" })).color(theme::text_dim()));
    });
    ui.add_space(6.0);

    // Gather active tasks intersecting [start_d, end_d]
    let active_tasks: Vec<usize> = app
        .doc
        .tasks
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.is_summary && t.active && t.percent_complete < 100 && t.start <= end_d && t.finish >= start_d)
        .map(|(i, _)| i)
        .collect();

    let ready_cnt = active_tasks
        .iter()
        .filter(|&&i| app.doc.make_ready.get(&app.doc.tasks[i].uid).copied().unwrap_or_default().is_all_ready())
        .count();
    let ready_pct = if active_tasks.is_empty() { 100.0 } else { ready_cnt as f64 / active_tasks.len() as f64 * 100.0 };
    let open_constraints = app.doc.constraints.iter().filter(|c| c.status != ConstraintStatus::Ready).count();

    ui.horizontal_wrapped(|ui| {
        kpi_pill(ui, if th { "ช่วงแผน" } else { "LOOK-AHEAD" }, &format!("{total_days} {}", if th { "วัน" } else { "Days" }), NERAMIT_FOREST);
        kpi_pill(ui, if th { "กิจกรรมในรอบ" } else { "ACTIVE TASKS" }, &format!("{}", active_tasks.len()), NERAMIT_GREEN);
        kpi_pill(ui, if th { "ความพร้อมเข้าทำ" } else { "MAKE-READY" }, &format!("{ready_pct:.0}%"), if ready_pct >= 80.0 { NERAMIT_GREEN } else { NERAMIT_GOLD });
        kpi_pill(ui, if th { "อุปสรรคค้างแก้" } else { "OPEN CONSTRAINTS" }, &format!("{open_constraints}"), if open_constraints > 0 { NERAMIT_CRIT } else { NERAMIT_GREEN });
    });
    ui.add_space(8.0);

    // Rolling Day-by-Day Field Schedule Grid + 4-Point Make-Ready Badges
    let bdr = if dark { Color32::from_rgb(0x2E, 0x3A, 0x34) } else { Color32::from_rgb(0xD5, 0xDF, 0xD8) };
    let head_bg = if dark { Color32::from_rgb(0x16, 0x3A, 0x24) } else { NERAMIT_FOREST };
    let head_fg = if dark { Color32::from_rgb(0xE6, 0xF7, 0xEC) } else { Color32::WHITE };
    let day_w = 24.0_f32;
    let row_h = 24.0_f32;
    let th_days = ["อา", "จ", "อ", "พ", "พฤ", "ศ", "ส"];
    let en_days = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

    egui::ScrollArea::horizontal().id_salt("la_grid_scroll").show(ui, |ui| {
        // Week tier header
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            draw_cell(ui, 44.0, 20.0, "WBS", head_bg, head_fg, bdr, true, Align2::CENTER_CENTER);
            draw_cell(ui, 210.0, 20.0, if th { "รายละเอียดกิจกรรมหน้างาน (Field Activity)" } else { "Field Activity" }, head_bg, head_fg, bdr, true, Align2::LEFT_CENTER);
            draw_cell(ui, 136.0, 20.0, if th { "ความพร้อม (แบบ|วัสดุ|พื้นที่|HSE)" } else { "Make-Ready (D|M|A|H)" }, head_bg, head_fg, bdr, true, Align2::CENTER_CENTER);
            let wk_titles = if th {
                ["สัปดาห์ที่ 1 — Execute", "สัปดาห์ที่ 2 — Prepare", "สัปดาห์ที่ 3 — Plan Ahead", "สัปดาห์ที่ 4 — Look Ahead"]
            } else {
                ["WEEK 1 — Execute", "WEEK 2 — Prepare", "WEEK 3 — Plan Ahead", "WEEK 4 — Look Ahead"]
            };
            for w in 0..weeks as usize {
                let wbg = if w % 2 == 0 { head_bg } else if dark { Color32::from_rgb(0x1E, 0x4A, 0x2E) } else { Color32::from_rgb(0x27, 0x77, 0x36) };
                draw_cell(ui, day_w * 7.0, 20.0, wk_titles[w.min(3)], wbg, head_fg, bdr, true, Align2::CENTER_CENTER);
            }
        });

        // Day tier header
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let sub_bg = if dark { Color32::from_rgb(0x1B, 0x29, 0x21) } else { NERAMIT_SAGE };
            draw_cell(ui, 44.0, 20.0, "", sub_bg, theme::text_dim(), bdr, false, Align2::CENTER_CENTER);
            draw_cell(ui, 210.0, 20.0, if th { "คลิกชื่อเพื่อไปที่งาน / คลิกป้ายเพื่อเปลี่ยนสถานะ" } else { "Click task to jump / Click badge to toggle" }, sub_bg, theme::text_dim(), bdr, false, Align2::LEFT_CENTER);
            draw_cell(ui, 136.0, 20.0, if th { "เขียว=พร้อม | เหลือง=รอ | แดง=ติดขัด" } else { "Grn=OK | Amb=Wait | Red=Blk" }, sub_bg, theme::text_dim(), bdr, false, Align2::CENTER_CENTER);
            for d_off in 0..total_days {
                let d = start_d + Duration::days(d_off);
                let wd = d.weekday().num_days_from_sunday() as usize;
                let wknd = wd == 0 || wd == 6;
                let dbg = if wknd { if dark { Color32::from_rgb(0x2B, 0x1E, 0x1E) } else { Color32::from_rgb(0xFD, 0xEE, 0xEE) } } else { sub_bg };
                let dfg = if wknd { NERAMIT_CRIT } else { fg_ink() };
                let lbl = format!("{}{:02}", if th { th_days[wd] } else { en_days[wd] }, d.day());
                draw_cell(ui, day_w, 20.0, &lbl, dbg, dfg, bdr, false, Align2::CENTER_CENTER);
            }
        });

        if active_tasks.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(if th { "ไม่มีกิจกรรมที่อยู่ในช่วง Look-Ahead นี้ (ลองปรับวัน Cut-Off หรือขยายจำนวนสัปดาห์)" } else { "No incomplete tasks fall inside this Look-Ahead window." }).color(theme::text_dim()));
        }

        let wbs_nums = wbs_labels(&app.doc);
        for (row_idx, &ti) in active_tasks.iter().enumerate() {
            let t = app.doc.tasks[ti].clone();
            let wbs = wbs_nums.get(ti).cloned().unwrap_or_else(|| format!("{}", ti + 1));
            let rbg = if row_idx % 2 == 0 {
                if dark { Color32::from_rgb(0x18, 0x20, 0x1D) } else { Color32::WHITE }
            } else if dark {
                Color32::from_rgb(0x1B, 0x26, 0x21)
            } else {
                Color32::from_rgb(0xF8, 0xFB, 0xF9)
            };

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                draw_cell(ui, 44.0, row_h, &wbs, rbg, theme::text_dim(), bdr, false, Align2::CENTER_CENTER);

                // Clickable task name
                let (nr, nresp) = ui.allocate_exact_size(Vec2::new(210.0, row_h), egui::Sense::click());
                ui.painter().rect_filled(nr, 0.0, rbg);
                ui.painter().rect_stroke(nr, 0.0, Stroke::new(0.5, bdr), egui::StrokeKind::Inside);
                let nfg = if t.critical { NERAMIT_CRIT } else { fg_ink() };
                ui.painter().with_clip_rect(nr).text(Pos2::new(nr.left() + 5.0, nr.center().y), Align2::LEFT_CENTER, crate::thai::shape(&t.name).to_string(), FontId::proportional(9.5), nfg);
                if nresp.clicked() {
                    jump = Some(t.uid);
                }

                // 4-Point Make-Ready interactive badges: แบบ | วัสดุ | พื้นที่ | HSE
                let mut mr = app.doc.make_ready.get(&t.uid).copied().unwrap_or_default();
                let mut mr_changed = false;
                let badge_labels = if th { ["แบบ", "วัสดุ", "พื้นที่", "HSE"] } else { ["Dwg", "Mat", "Area", "HSE"] };
                let mut vals = [mr.drawing, mr.material, mr.area, mr.hse];
                for bi in 0..4 {
                    let (br, bresp) = ui.allocate_exact_size(Vec2::new(34.0, row_h), egui::Sense::click());
                    ui.painter().rect_filled(br, 0.0, rbg);
                    ui.painter().rect_stroke(br, 0.0, Stroke::new(0.5, bdr), egui::StrokeKind::Inside);
                    let (pbg, pfg) = match vals[bi] {
                        0 => (Color32::from_rgb(0xDC, 0xFC, 0xE7), Color32::from_rgb(0x16, 0x65, 0x34)),
                        1 => (Color32::from_rgb(0xFE, 0xF3, 0xC7), Color32::from_rgb(0x92, 0x40, 0x0E)),
                        _ => (Color32::from_rgb(0xFE, 0xE2, 0xE2), Color32::from_rgb(0x99, 0x1B, 0x1B)),
                    };
                    let pill = br.shrink2(Vec2::new(2.0, 3.0));
                    ui.painter().rect_filled(pill, 3.0, pbg);
                    ui.painter().text(pill.center(), Align2::CENTER_CENTER, crate::thai::shape(badge_labels[bi]).to_string(), FontId::proportional(8.5), pfg);
                    if bresp.clicked() {
                        vals[bi] = (vals[bi] + 1) % 3;
                        mr_changed = true;
                    }
                }
                if mr_changed {
                    mr.drawing = vals[0];
                    mr.material = vals[1];
                    mr.area = vals[2];
                    mr.hse = vals[3];
                    app.doc.make_ready.insert(t.uid, mr);
                    app.dirty = true;
                }

                // 21-day bar strip
                let (gr, _) = ui.allocate_exact_size(Vec2::new(day_w * total_days as f32, row_h), egui::Sense::hover());
                let gp = ui.painter();
                gp.rect_filled(gr, 0.0, rbg);
                for d_off in 0..total_days {
                    let x = gr.left() + d_off as f32 * day_w;
                    let d = start_d + Duration::days(d_off);
                    let wd = d.weekday().num_days_from_sunday();
                    if wd == 0 || wd == 6 {
                        gp.rect_filled(egui::Rect::from_min_max(Pos2::new(x, gr.top()), Pos2::new(x + day_w, gr.bottom())), 0.0, if dark { Color32::from_rgb(0x23, 0x1B, 0x1B) } else { Color32::from_rgb(0xFD, 0xF4, 0xF4) });
                    }
                    gp.vline(x, gr.y_range(), Stroke::new(0.4, bdr));
                }
                gp.rect_stroke(gr, 0.0, Stroke::new(0.5, bdr), egui::StrokeKind::Inside);

                let s_off = (t.start - start_d).num_days().clamp(0, total_days - 1);
                let e_off = (t.finish - start_d).num_days().clamp(s_off, total_days - 1);
                let bx0 = gr.left() + s_off as f32 * day_w + 2.0;
                let bx1 = gr.left() + (e_off + 1) as f32 * day_w - 2.0;
                let bar = egui::Rect::from_min_max(Pos2::new(bx0, gr.top() + 4.0), Pos2::new(bx1.max(bx0 + 6.0), gr.bottom() - 4.0));
                let bcol = if t.critical { NERAMIT_CRIT } else { NERAMIT_GREEN };
                gp.rect_filled(bar, 3.0, bcol);
                if bar.width() >= 48.0 {
                    gp.with_clip_rect(bar).text(bar.center(), Align2::CENTER_CENTER, format!("{}%", t.percent_complete), theme::bold(8.5), Color32::WHITE);
                }
            });
        }
    });

    // Bottom: Make-Ready Constraint & Action Log (Last Planner)
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(if th { "ทะเบียนปลดล็อกอุปสรรคก่อนเข้าทำหน้างาน (Make-Ready Constraint & Action Log — Last Planner)" } else { "Make-Ready Constraint & Action Log (Last Planner)" }).strong().size(12.5).color(if dark { Color32::from_rgb(0x6E, 0xD9, 0x9A) } else { NERAMIT_FOREST }));
        ui.add_space(8.0);
        if ui.small_button(if th { "+ เพิ่มรายการอุปสรรค" } else { "+ Add Constraint" }).clicked() {
            let next_num = app.doc.constraints.len() + 1;
            app.doc.constraints.push(ConstraintItem {
                code: format!("C-{next_num:02}"),
                zone: "Z-A".into(),
                issue: if th { "ระบุอุปสรรค & แนวทางแก้ไข..." } else { "Describe constraint & action..." }.into(),
                owner: "Site Eng.".into(),
                due_date: app.fmt_date(start_d + Duration::days(5)),
                status: ConstraintStatus::Action,
            });
            app.dirty = true;
        }
    });
    ui.add_space(4.0);

    let mut del_idx: Option<usize> = None;
    egui::Grid::new("constraint_log_grid").striped(true).num_columns(7).spacing([8.0, 4.0]).show(ui, |ui| {
        for h in [
            if th { "รหัส" } else { "Code" },
            if th { "โซน" } else { "Zone" },
            if th { "ประเด็นอุปสรรค & แนวทางแก้ไขด่วน" } else { "Constraint & Action Plan" },
            if th { "ผู้รับผิดชอบ" } else { "Owner" },
            if th { "กำหนดแล้วเสร็จ" } else { "Due Date" },
            if th { "สถานะ" } else { "Status" },
            "",
        ] {
            ui.label(RichText::new(h).strong().small().color(theme::text_dim()));
        }
        ui.end_row();

        for (idx, c) in app.doc.constraints.iter_mut().enumerate() {
            if ui.add(egui::TextEdit::singleline(&mut c.code).desired_width(48.0)).changed() { app.dirty = true; }
            if ui.add(egui::TextEdit::singleline(&mut c.zone).desired_width(54.0)).changed() { app.dirty = true; }
            if ui.add(egui::TextEdit::singleline(&mut c.issue).desired_width(300.0)).changed() { app.dirty = true; }
            if ui.add(egui::TextEdit::singleline(&mut c.owner).desired_width(95.0)).changed() { app.dirty = true; }
            if ui.add(egui::TextEdit::singleline(&mut c.due_date).desired_width(82.0)).changed() { app.dirty = true; }
            let (sbg, sfg) = match c.status {
                ConstraintStatus::Action => (Color32::from_rgb(0xFE, 0xF3, 0xC7), Color32::from_rgb(0x92, 0x40, 0x0E)),
                ConstraintStatus::InProgress => (Color32::from_rgb(0xDB, 0xEA, 0xFE), Color32::from_rgb(0x1E, 0x40, 0xAF)),
                ConstraintStatus::Urgent => (Color32::from_rgb(0xFE, 0xE2, 0xE2), Color32::from_rgb(0x99, 0x1B, 0x1B)),
                ConstraintStatus::Ready => (Color32::from_rgb(0xDC, 0xFC, 0xE7), Color32::from_rgb(0x16, 0x65, 0x34)),
            };
            if ui.add(egui::Button::new(RichText::new(c.status.label()).small().strong().color(sfg)).fill(sbg).min_size(Vec2::new(64.0, 20.0))).clicked() {
                c.status = c.status.next();
                app.dirty = true;
            }
            if ui.small_button("×").clicked() {
                del_idx = Some(idx);
            }
            ui.end_row();
        }
    });
    if let Some(i) = del_idx {
        app.doc.constraints.remove(i);
        app.dirty = true;
    }

    jump
}

// ============================================================================
// 4-Sheet A3 Landscape Executive Control Package HTML Export (Print-Ready)
// ============================================================================

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Builds a print-ready 4-Sheet A3 Landscape Executive Control Package HTML in Neramit Planner theme.
pub fn export_4sheet_html(app: &App) -> String {
    let th = is_thai();
    let doc = &app.doc;
    let status = app.status_instant().date();
    let sc = compute_monthly_scurve(doc, status);
    let mp = compute_manpower_plan(doc);
    let (weights, total_w) = task_weights(doc);
    let wbs_codes = wbs_labels(doc);
    let title = if doc.title.trim().is_empty() { "Neramit Planner Project" } else { &doc.title };

    let mut out = String::with_capacity(32_000);
    let _ = write!(
        out,
        r#"<!DOCTYPE html>
<html lang="th">
<head>
<meta charset="utf-8"/>
<title>{} — 4-Sheet Executive Control Package</title>
<style>
@page {{ size: A3 landscape; margin: 7mm; }}
* {{ box-sizing: border-box; font-family: "Noto Sans Thai", "Leelawadee UI", "Segoe UI", sans-serif; }}
body {{ margin: 0; padding: 14px; background: #eef3ef; color: #1f2937; }}
.sheet {{ background: #fff; border: 1px solid #c9d8cd; border-radius: 6px; padding: 14px 16px; margin-bottom: 18px; page-break-after: always; }}
.sheet:last-child {{ page-break-after: auto; }}
.hdr {{ display: flex; justify-content: space-between; align-items: center; background: linear-gradient(90deg,#195a28,#20692f,#277736); color: #fff; padding: 10px 14px; border-radius: 5px; margin-bottom: 10px; }}
.hdr h1 {{ margin: 0; font-size: 16px; letter-spacing: .3px; }}
.hdr .sub {{ font-size: 11px; opacity: .88; margin-top: 2px; }}
.badge {{ display: inline-block; background: #f5b83d; color: #1a2e1f; font-weight: 700; font-size: 10px; padding: 2px 7px; border-radius: 3px; margin-right: 8px; }}
.kpis {{ display: flex; gap: 8px; }}
.kpi {{ background: rgba(255,255,255,.14); border: 1px solid rgba(255,255,255,.25); border-radius: 4px; padding: 4px 10px; text-align: center; min-width: 84px; }}
.kpi .k {{ font-size: 9px; opacity: .85; text-transform: uppercase; }}
.kpi .v {{ font-size: 13px; font-weight: 700; }}
table {{ width: 100%; border-collapse: collapse; font-size: 10.5px; }}
th {{ background: #1e5f30; color: #fff; padding: 5px 6px; border: 1px solid #2e7732; text-align: center; font-weight: 600; }}
td {{ padding: 4px 6px; border: 1px solid #d5dfd8; }}
tr.sum td {{ background: #eef6f0; font-weight: 700; color: #14532d; }}
tr.tot td {{ background: #e4f2e8; font-weight: 700; color: #14532d; }}
.pill {{ display: inline-block; padding: 1px 5px; border-radius: 3px; font-size: 9px; font-weight: 600; }}
.ok {{ background: #dcfce7; color: #166534; }}
.wait {{ background: #fef3c7; color: #92400e; }}
.blk {{ background: #fee2e2; color: #991b1b; }}
.grid2 {{ display: grid; grid-template-columns: 1.6fr 1fr; gap: 12px; margin-bottom: 10px; }}
.card {{ border: 1px solid #d5dfd8; border-radius: 5px; padding: 8px 10px; background: #fff; }}
.card h3 {{ margin: 0 0 6px; font-size: 12px; color: #1e5f30; border-bottom: 1px solid #e5efe8; padding-bottom: 4px; }}
.bar-bg {{ height: 9px; background: #eef3ef; border-radius: 4px; overflow: hidden; }}
.bar-fg {{ height: 100%; border-radius: 4px; }}
.alert {{ background: #faf7ee; border: 1px solid #d99b1e; border-radius: 4px; padding: 6px 10px; font-size: 10.5px; color: #8a5a00; margin-top: 6px; }}
.ftr {{ display: flex; justify-content: space-between; font-size: 9.5px; color: #64748b; margin-top: 8px; padding-top: 4px; border-top: 1px solid #e2e8f0; }}
@media print {{ body {{ background: #fff; padding: 0; }} .sheet {{ border: none; margin: 0; padding: 6px; }} }}
</style>
</head>
<body>
"#,
        esc(title)
    );

    // ---- SHEET 1/4: MASTER CONSTRUCTION PLAN ----
    let leaves_cnt = doc.tasks.iter().filter(|t| !t.is_summary && t.active).count();
    let crit_cnt = doc.tasks.iter().filter(|t| !t.is_summary && t.active && t.critical).count();
    let p_start = doc.tasks.iter().filter(|t| t.active).map(|t| t.start).min().unwrap_or(status);
    let p_finish = doc.tasks.iter().filter(|t| t.active).map(|t| t.finish).max().unwrap_or(status);
    let dur_days = (p_finish - p_start).num_days().max(1) + 1;

    let _ = write!(
        out,
        r#"<div class="sheet">
<div class="hdr">
  <div><span class="badge">SHEET 1/4</span><h1 style="display:inline;">MASTER CONSTRUCTION PLAN — {}</h1>
  <div class="sub">Continuous Activity Timeline &amp; Critical Path Method (CPM) | Neramit Planner</div></div>
  <div class="kpis">
    <div class="kpi"><div class="k">START</div><div class="v">{}</div></div>
    <div class="kpi"><div class="k">FINISH</div><div class="v">{}</div></div>
    <div class="kpi"><div class="k">DURATION</div><div class="v">{} d</div></div>
    <div class="kpi"><div class="k">ACTIVITIES</div><div class="v">{} ({} Crit)</div></div>
  </div>
</div>
<table>
<thead><tr><th style="width:46px;">WBS</th><th style="text-align:left;width:240px;">Activity Name</th><th style="width:42px;">Dur</th><th style="width:68px;">Start</th><th style="width:68px;">Finish</th><th style="width:48px;">Wt.%</th><th style="width:42px;">%Act</th><th>Timeline ({} – {})</th></tr></thead>
<tbody>
"#,
        esc(title),
        app.fmt_date(p_start),
        app.fmt_date(p_finish),
        dur_days,
        leaves_cnt,
        crit_cnt,
        app.fmt_date(p_start),
        app.fmt_date(p_finish)
    );

    for (i, t) in doc.tasks.iter().enumerate().take(42) {
        if !t.active {
            continue;
        }
        let wbs = wbs_codes.get(i).map(|s| s.as_str()).unwrap_or("");
        let wt = if t.is_summary { 0.0 } else { weights[i] / total_w * 100.0 };
        let l_pct = ((t.start - p_start).num_days().max(0) as f64 / dur_days as f64 * 100.0).clamp(0.0, 99.0);
        let w_pct = (((t.finish - t.start).num_days().max(0) + 1) as f64 / dur_days as f64 * 100.0).clamp(1.2, 100.0 - l_pct);
        let bcol = if t.is_summary { "#1e5f30" } else if t.critical { "#dc2626" } else { "#147a42" };
        let row_cls = if t.is_summary { " class=\"sum\"" } else { "" };
        let _ = write!(
            out,
            "<tr{row_cls}><td style='text-align:center;'>{}</td><td>{}</td><td style='text-align:center;'>{}d</td><td style='text-align:center;'>{}</td><td style='text-align:center;'>{}</td><td style='text-align:right;'>{}</td><td style='text-align:right;'>{}%</td><td style='padding:2px 4px;'><div style='position:relative;height:12px;background:#f4f7f5;border-radius:2px;'><div style='position:absolute;left:{l_pct:.2}%;width:{w_pct:.2}%;top:2px;height:8px;background:{bcol};border-radius:2px;'></div></div></td></tr>\n",
            esc(wbs),
            esc(&t.name),
            t.duration,
            app.fmt_date(t.start),
            app.fmt_date(t.finish),
            if t.is_summary { "-".into() } else { format!("{wt:.1}%") },
            t.percent_complete
        );
    }
    out.push_str("</tbody></table>\n<div class='ftr'><span>Neramit Planner — Executive 4-Sheet Control Package</span><span>Sheet 1 of 4 — Master Plan</span></div></div>\n");

    // ---- SHEET 2/4: PROJECT S-CURVE & WEIGHTING PLAN ----
    let peak_lbl = if !sc.spans.is_empty() {
        format!("{} ({:.1}%)", month_short(sc.spans[sc.peak_idx].0, th), sc.plan_m[sc.peak_idx])
    } else {
        "-".into()
    };
    let _ = write!(
        out,
        r#"<div class="sheet">
<div class="hdr">
  <div><span class="badge">SHEET 2/4</span><h1 style="display:inline;">PROJECT S-CURVE &amp; WEIGHTING PLAN</h1>
  <div class="sub">Monthly Progress Bars, Peak Month Highlight, Cumulative S-Curve &amp; Thai Monsoon Context</div></div>
  <div class="kpis">
    <div class="kpi"><div class="k">TOTAL WEIGHT</div><div class="v">100.0%</div></div>
    <div class="kpi"><div class="k">PEAK MONTH</div><div class="v">{}</div></div>
    <div class="kpi"><div class="k">MONTHS</div><div class="v">{}</div></div>
  </div>
</div>
<div class="grid2">
<div class="card"><h3>Monthly Progress Bars &amp; Cumulative S-Curve (0% -> 100%)</h3>
"#,
        esc(&peak_lbl),
        sc.spans.len()
    );

    // SVG S-Curve chart
    if !sc.spans.is_empty() {
        let svg_w = 720.0_f64;
        let svg_h = 220.0_f64;
        let pad_l = 36.0;
        let pad_r = 36.0;
        let pad_t = 22.0;
        let pad_b = 34.0;
        let pw = svg_w - pad_l - pad_r;
        let ph = svg_h - pad_t - pad_b;
        let n = sc.spans.len();
        let cw = pw / n as f64;
        let max_m = sc.plan_m.iter().copied().fold(10.0, f64::max) * 1.2;
        let _ = write!(out, "<svg viewBox='0 0 {svg_w} {svg_h}' style='width:100%;height:auto;'>");
        for (k, &(ms, _)) in sc.spans.iter().enumerate() {
            let (_, _, rainy) = thai_monsoon_label(ms.month());
            let x = pad_l + k as f64 * cw;
            let fill = if rainy { "#eff6ff" } else { "#fefce8" };
            let _ = write!(out, "<rect x='{x:.1}' y='{pad_t:.1}' width='{cw:.1}' height='{ph:.1}' fill='{fill}'/>");
        }
        let mut poly = String::new();
        for k in 0..n {
            let cx = pad_l + (k as f64 + 0.5) * cw;
            let bw = (cw * 0.55).clamp(8.0, 34.0);
            let bh = sc.plan_m[k] / max_m * ph;
            let by = pad_t + ph - bh;
            let col = if k == sc.peak_idx { "#d99b1e" } else { "#2e8b57" };
            let _ = write!(out, "<rect x='{:.1}' y='{by:.1}' width='{bw:.1}' height='{bh:.1}' rx='2' fill='{col}'/>", cx - bw * 0.5);
            let cy = pad_t + ph - sc.plan_cum[k] / 100.0 * ph;
            let _ = write!(poly, "{cx:.1},{cy:.1} ");
            let ml = month_short(sc.spans[k].0, th);
            let _ = write!(out, "<text x='{cx:.1}' y='{:.1}' font-size='8.5' text-anchor='middle' fill='#334155'>{}</text>", pad_t + ph + 13.0, esc(&ml));
        }
        let _ = write!(out, "<polyline points='{poly}' fill='none' stroke='#1e5f30' stroke-width='2.4'/>");
        for k in 0..n {
            let cx = pad_l + (k as f64 + 0.5) * cw;
            let cy = pad_t + ph - sc.plan_cum[k] / 100.0 * ph;
            let _ = write!(out, "<circle cx='{cx:.1}' cy='{cy:.1}' r='3' fill='#fff' stroke='#1e5f30' stroke-width='1.5'/>");
        }
        out.push_str("</svg>");
    }
    out.push_str("</div><div class='card'><h3>WBS Weighting Breakdown</h3>");
    for (idx, (name, pct)) in sc.wbs_l1.iter().take(7).enumerate() {
        let col = STACK_HEX[idx % STACK_HEX.len()];
        let _ = write!(
            out,
            "<div style='margin-bottom:6px;'><div style='display:flex;justify-content:space-between;font-size:10px;'><span>{}</span><b>{pct:.1}%</b></div><div class='bar-bg'><div class='bar-fg' style='width:{:.1}%;background:{col};'></div></div></div>",
            esc(name),
            pct.clamp(0.0, 100.0)
        );
    }
    out.push_str("</div></div>\n<table><thead><tr><th style='text-align:left;'>Control Metric</th>");
    for &(ms, _) in &sc.spans {
        let _ = write!(out, "<th>{}</th>", esc(&month_short(ms, th)));
    }
    out.push_str("<th>Total</th></tr></thead><tbody>");
    out.push_str("<tr><td><b>Monsoon Context</b></td>");
    for &(ms, _) in &sc.spans {
        let (t, e, _) = thai_monsoon_label(ms.month());
        let _ = write!(out, "<td style='text-align:center;'>{}</td>", if th { t } else { e });
    }
    let _ = write!(out, "<td style='text-align:center;'>{} mo</td></tr>", sc.spans.len());
    out.push_str("<tr><td><b>Plan Monthly (%)</b></td>");
    for &v in &sc.plan_m {
        let _ = write!(out, "<td style='text-align:center;'>{v:.2}%</td>");
    }
    out.push_str("<td style='text-align:center;'><b>100.0%</b></td></tr><tr class='tot'><td>Plan Cumulative (%)</td>");
    for &v in &sc.plan_cum {
        let _ = write!(out, "<td style='text-align:center;'>{v:.2}%</td>");
    }
    out.push_str("<td style='text-align:center;'>100.0%</td></tr></tbody></table>\n<div class='ftr'><span>Neramit Planner — Weighted S-Curve &amp; Monsoon Control</span><span>Sheet 2 of 4 — S-Curve Plan</span></div></div>\n");

    // ---- SHEET 3/4: MANPOWER & RESOURCE HISTOGRAM PLAN ----
    let _ = write!(
        out,
        r#"<div class="sheet">
<div class="hdr">
  <div><span class="badge">SHEET 3/4</span><h1 style="display:inline;">MANPOWER &amp; RESOURCE HISTOGRAM PLAN</h1>
  <div class="sub">Monthly Manpower Loading by Trade Group, Cumulative Man-Months &amp; HSE Ratio (1:50)</div></div>
  <div class="kpis">
    <div class="kpi"><div class="k">PEAK MANPOWER</div><div class="v">{:.0}</div></div>
    <div class="kpi"><div class="k">AVG. MONTHLY</div><div class="v">{:.0}</div></div>
    <div class="kpi"><div class="k">TOTAL EFFORT</div><div class="v">{:.0} MM</div></div>
    <div class="kpi"><div class="k">HSE (1:50)</div><div class="v">{} HSE</div></div>
  </div>
</div>
<table><thead><tr><th style='text-align:left;'>Resource Group / Trade</th>"#,
        mp.peak_val, mp.avg_val, mp.total_mm, mp.hse_officers
    );
    for &(ms, _) in &mp.spans {
        let _ = write!(out, "<th>{}</th>", esc(&month_short(ms, th)));
    }
    out.push_str("<th>Peak</th><th>Total MM</th><th>% Share</th></tr></thead><tbody>");
    for (gi, g) in mp.groups.iter().enumerate() {
        let g_peak = mp.matrix[gi].iter().copied().fold(0.0, f64::max);
        let g_sum: f64 = mp.matrix[gi].iter().sum();
        let share = if mp.total_mm > 0.0 { g_sum / mp.total_mm * 100.0 } else { 0.0 };
        let col = STACK_HEX[gi % STACK_HEX.len()];
        let _ = write!(out, "<tr><td><span style='display:inline-block;width:8px;height:8px;background:{col};border-radius:2px;margin-right:5px;'></span>{}</td>", esc(g));
        for &v in &mp.matrix[gi] {
            let _ = write!(out, "<td style='text-align:center;'>{}</td>", if v > 0.0 { format!("{v:.0}") } else { "-".into() });
        }
        let _ = write!(out, "<td style='text-align:center;font-weight:700;'>{g_peak:.0}</td><td style='text-align:center;font-weight:700;'>{g_sum:.0}</td><td style='text-align:center;'>{share:.1}%</td></tr>");
    }
    out.push_str("<tr class='tot'><td>Total Monthly Manpower</td>");
    for &v in &mp.monthly_total {
        let _ = write!(out, "<td style='text-align:center;'>{v:.0}</td>");
    }
    let _ = write!(out, "<td style='text-align:center;color:#dc2626;'>{:.0}</td><td style='text-align:center;'>{:.0}</td><td style='text-align:center;'>100.0%</td></tr></tbody></table>", mp.peak_val, mp.total_mm);
    let _ = write!(
        out,
        "<div class='alert'><b>HSE &amp; Welfare Peak Alert:</b> Peak Manpower = {:.0} persons — Minimum <b>{} certified Safety Officers (จป. วิชาชีพ)</b> required under 1:50 ratio.</div><div class='ftr'><span>Neramit Planner — Manpower &amp; Resource Plan</span><span>Sheet 3 of 4 — Manpower Plan</span></div></div>\n",
        mp.peak_val, mp.hse_officers
    );

    // ---- SHEET 4/4: 3-WEEK LOOK-AHEAD & MAKE-READY CONSTRAINT LOG ----
    let weeks = app.lookahead_weeks.clamp(2, 4);
    let total_days = weeks as i64 * 7;
    let end_d = status + Duration::days(total_days - 1);
    let la_tasks: Vec<usize> = doc
        .tasks
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.is_summary && t.active && t.percent_complete < 100 && t.start <= end_d && t.finish >= status)
        .map(|(i, _)| i)
        .collect();

    let _ = write!(
        out,
        r#"<div class="sheet">
<div class="hdr">
  <div><span class="badge">SHEET 4/4</span><h1 style="display:inline;">3-WEEK LOOK-AHEAD CONSTRUCTION PLAN &amp; MAKE-READY LOG</h1>
  <div class="sub">Rolling {}-Day Field Schedule ({} – {}) | Last Planner System</div></div>
  <div class="kpis">
    <div class="kpi"><div class="k">WINDOW</div><div class="v">{} Days</div></div>
    <div class="kpi"><div class="k">ACTIVE TASKS</div><div class="v">{}</div></div>
    <div class="kpi"><div class="k">CONSTRAINTS</div><div class="v">{}</div></div>
  </div>
</div>
<table><thead><tr><th>WBS</th><th style='text-align:left;'>3-Week Field Activity</th><th>Start</th><th>Finish</th><th>%Act</th><th>Make-Ready (D | M | A | H)</th></tr></thead><tbody>
"#,
        total_days,
        app.fmt_date(status),
        app.fmt_date(end_d),
        total_days,
        la_tasks.len(),
        doc.constraints.len()
    );
    let mr_pill = |v: u8, lbl: &str| match v {
        0 => format!("<span class='pill ok'>{lbl}</span>"),
        1 => format!("<span class='pill wait'>{lbl}</span>"),
        _ => format!("<span class='pill blk'>{lbl}</span>"),
    };
    for &ti in &la_tasks {
        let t = &doc.tasks[ti];
        let mr = doc.make_ready.get(&t.uid).copied().unwrap_or(MakeReadyCheck::default());
        let _ = write!(
            out,
            "<tr><td style='text-align:center;'>{}</td><td>{}</td><td style='text-align:center;'>{}</td><td style='text-align:center;'>{}</td><td style='text-align:right;'>{}%</td><td style='text-align:center;'>{} {} {} {}</td></tr>",
            esc(wbs_codes.get(ti).map(|s| s.as_str()).unwrap_or("")),
            esc(&t.name),
            app.fmt_date(t.start),
            app.fmt_date(t.finish),
            t.percent_complete,
            mr_pill(mr.drawing, if th { "แบบ" } else { "Dwg" }),
            mr_pill(mr.material, if th { "วัสดุ" } else { "Mat" }),
            mr_pill(mr.area, if th { "พื้นที่" } else { "Area" }),
            mr_pill(mr.hse, "HSE")
        );
    }
    out.push_str("</tbody></table>");

    if !doc.constraints.is_empty() {
        out.push_str("<h3 style='margin:10px 0 4px;font-size:12px;color:#1e5f30;'>Make-Ready Constraint &amp; Action Log (Last Planner)</h3><table><thead><tr><th>Code</th><th>Zone</th><th style='text-align:left;'>Constraint &amp; Action</th><th>Owner</th><th>Due</th><th>Status</th></tr></thead><tbody>");
        for c in &doc.constraints {
            let cls = match c.status {
                ConstraintStatus::Ready => "ok",
                ConstraintStatus::Urgent => "blk",
                _ => "wait",
            };
            let _ = write!(
                out,
                "<tr><td style='text-align:center;'>{}</td><td style='text-align:center;'>{}</td><td>{}</td><td>{}</td><td style='text-align:center;'>{}</td><td style='text-align:center;'><span class='pill {cls}'>{}</span></td></tr>",
                esc(&c.code),
                esc(&c.zone),
                esc(&c.issue),
                esc(&c.owner),
                esc(&c.due_date),
                c.status.label()
            );
        }
        out.push_str("</tbody></table>");
    }
    out.push_str("<div class='ftr'><span>Neramit Planner — 3-Week Look-Ahead &amp; Last Planner</span><span>Sheet 4 of 4 — 3-Week Plan</span></div></div>\n</body></html>");
    let logo = crate::submittals::logo_img_html(doc, 36);
    if !logo.is_empty() {
        out = out.replace(
            "<div class=\"hdr\">\n  <div><span class=\"badge\">",
            &format!("<div class=\"hdr\">\n  <div style=\"display:flex;align-items:center;\">{logo}<div><span class=\"badge\">"),
        );
        out = out.replace("</div></div>\n  <div class=\"kpis\">", "</div></div></div>\n  <div class=\"kpis\">");
    }
    out
}

// ============================================================================
// UI helpers
// ============================================================================

fn kpi_pill(ui: &mut Ui, label: &str, value: &str, accent: Color32) {
    let dark = theme::is_dark();
    let bg = if dark { Color32::from_rgb(0x1B, 0x26, 0x21) } else { Color32::from_rgb(0xF6, 0xF9, 0xF7) };
    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, accent))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(label).size(9.0).color(theme::text_dim()));
                ui.label(RichText::new(value).strong().size(13.0).color(accent));
            });
        });
}

fn weight_bar_row(ui: &mut Ui, width: f32, name: &str, pct: f64, col: Color32) {
    ui.horizontal(|ui| {
        ui.set_width(width);
        let short_name: String = name.chars().take(28).collect();
        ui.label(RichText::new(crate::thai::shape(&short_name).to_string()).small());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("{pct:.1}%")).small().strong().color(col));
        });
    });
    let (r, _) = ui.allocate_exact_size(Vec2::new(width, 7.0), egui::Sense::hover());
    let bg = if theme::is_dark() { Color32::from_rgb(0x25, 0x30, 0x2A) } else { Color32::from_rgb(0xE8, 0xEF, 0xEA) };
    ui.painter().rect_filled(r, 3.0, bg);
    let fw = (r.width() * (pct.clamp(0.0, 100.0) as f32 / 100.0)).max(2.0);
    ui.painter().rect_filled(egui::Rect::from_min_size(r.min, Vec2::new(fw, r.height())), 3.0, col);
    ui.add_space(3.0);
}

fn fg_ink() -> Color32 {
    if theme::is_dark() { Color32::from_rgb(0xE6, 0xEC, 0xF4) } else { theme::TEXT }
}

fn wbs_labels(doc: &Project) -> Vec<String> {
    let paths = crate::wbs::paths(&doc.tasks);
    doc.tasks
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if !t.wbs.trim().is_empty() {
                t.wbs.clone()
            } else {
                paths
                    .get(i)
                    .map(|p| p.iter().map(|n| n.to_string()).collect::<Vec<_>>().join("."))
                    .unwrap_or_else(|| format!("{}", i + 1))
            }
        })
        .collect()
}

fn draw_cell(ui: &mut Ui, w: f32, h: f32, text: &str, bg: Color32, fg: Color32, border: Color32, bold: bool, align: Align2) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 0.0, bg);
    p.rect_stroke(r, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
    let pos = match align {
        Align2::LEFT_CENTER => Pos2::new(r.left() + 5.0, r.center().y),
        Align2::RIGHT_CENTER => Pos2::new(r.right() - 5.0, r.center().y),
        _ => r.center(),
    };
    let font = if bold { theme::bold(9.2) } else { FontId::proportional(9.2) };
    p.with_clip_rect(r).text(pos, align, crate::thai::shape(text).to_string(), font, fg);
}
