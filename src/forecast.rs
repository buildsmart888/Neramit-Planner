//! Financial Forecast Worksheet (Phase 4):
//! Time-phased % Weight Cost grid per WBS row + S-Curve overlay + editable PRELIM row +
//! OP % / VAT % adjustments + Net Forecast + Actual Cash Flow (monthly / weekly).

use crate::app::App;
use crate::i18n::tr;
use crate::model::Project;
use crate::theme;
use crate::util::fmt_money;
use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Clone, Debug)]
pub struct ForecastPeriod {
    pub label: String,
    pub start: NaiveDate,
    pub end: NaiveDate, // inclusive
}

#[derive(Clone, Debug)]
pub struct ForecastRow {
    pub uid: u32,
    pub wbs: String,
    pub name: String,
    pub level: u8,
    pub summary: bool,
    pub start: NaiveDate,
    pub finish: NaiveDate,
    pub budget: f64,
    pub weight_pct: f64,
    /// Per-period % of TOTAL project budget contributed by this row
    pub period_pct: Vec<f64>,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ForecastWorksheet {
    pub periods: Vec<ForecastPeriod>,
    pub rows: Vec<ForecastRow>,
    pub task_budget_total: f64,
    pub prelim_budget: f64,
    pub total_budget: f64,
    pub prelim_weight_pct: f64,
    pub prelim_period_pct: Vec<f64>,
    pub prelim_period_thb: Vec<f64>,
    /// Cumulative % Baseline (ACC) per period (manual override if set, else auto Baseline 0 if saved)
    pub baseline_acc_pct: Vec<Option<f64>>,
    /// Bottom 8 summary series (length == periods.len())
    pub forecast_pct: Vec<f64>,
    pub acc_forecast_pct: Vec<f64>,
    pub task_plus_prelim_thb: Vec<f64>,
    pub adjustment_thb: Vec<f64>,
    pub net_forecast_thb: Vec<f64>,
    pub acc_net_forecast_thb: Vec<f64>,
    pub actual_cf_thb: Vec<f64>,
    pub acc_actual_cf_thb: Vec<f64>,
}

fn month_start(d: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap_or(d)
}

fn next_month(d: NaiveDate) -> NaiveDate {
    if d.month() == 12 {
        NaiveDate::from_ymd_opt(d.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(d.year(), d.month() + 1, 1)
    }
    .unwrap_or(d + Duration::days(31))
}

fn month_label(d: NaiveDate) -> String {
    const M: [&str; 12] = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];
    format!("{} {:02}", M[(d.month() as usize).saturating_sub(1).min(11)], d.year() % 100)
}

fn build_periods(min_d: NaiveDate, max_d: NaiveDate, mode: u8) -> Vec<ForecastPeriod> {
    let mut out = Vec::new();
    match mode {
        2 => {
            // Daily (capped at 180 days)
            let mut cur = min_d;
            let mut idx = 1usize;
            while cur <= max_d && out.len() < 180 {
                out.push(ForecastPeriod { label: format!("D{idx}"), start: cur, end: cur });
                cur += Duration::days(1);
                idx += 1;
            }
        }
        1 => {
            // Weekly
            let mut cur = min_d - Duration::days(min_d.weekday().num_days_from_monday() as i64);
            let mut idx = 1usize;
            while cur <= max_d && out.len() < 156 {
                let end = cur + Duration::days(6);
                out.push(ForecastPeriod { label: format!("W{idx}"), start: cur, end });
                cur += Duration::days(7);
                idx += 1;
            }
        }
        3 => {
            // Quarterly (3M)
            let qm = ((min_d.month() - 1) / 3) * 3 + 1;
            let mut cur = NaiveDate::from_ymd_opt(min_d.year(), qm, 1).unwrap_or(min_d);
            while cur <= max_d && out.len() < 40 {
                let nqm = cur.month() + 3;
                let nx = if nqm > 12 {
                    NaiveDate::from_ymd_opt(cur.year() + 1, 1, 1)
                } else {
                    NaiveDate::from_ymd_opt(cur.year(), nqm, 1)
                }
                .unwrap_or(cur + Duration::days(92));
                let q = (cur.month() - 1) / 3 + 1;
                out.push(ForecastPeriod { label: format!("Q{q} {:02}", cur.year() % 100), start: cur, end: nx - Duration::days(1) });
                cur = nx;
            }
        }
        4 => {
            // Half-Yearly (6M)
            let hm = if min_d.month() <= 6 { 1 } else { 7 };
            let mut cur = NaiveDate::from_ymd_opt(min_d.year(), hm, 1).unwrap_or(min_d);
            while cur <= max_d && out.len() < 24 {
                let nx = if cur.month() <= 6 {
                    NaiveDate::from_ymd_opt(cur.year(), 7, 1)
                } else {
                    NaiveDate::from_ymd_opt(cur.year() + 1, 1, 1)
                }
                .unwrap_or(cur + Duration::days(183));
                let h = if cur.month() <= 6 { 1 } else { 2 };
                out.push(ForecastPeriod { label: format!("H{h} {:02}", cur.year() % 100), start: cur, end: nx - Duration::days(1) });
                cur = nx;
            }
        }
        5 => {
            // Yearly (1Y)
            let mut cur = NaiveDate::from_ymd_opt(min_d.year(), 1, 1).unwrap_or(min_d);
            while cur <= max_d && out.len() < 20 {
                let nx = NaiveDate::from_ymd_opt(cur.year() + 1, 1, 1).unwrap_or(cur + Duration::days(366));
                out.push(ForecastPeriod { label: format!("{}", cur.year()), start: cur, end: nx - Duration::days(1) });
                cur = nx;
            }
        }
        _ => {
            // Monthly (default 0)
            let mut cur = month_start(min_d);
            while cur <= max_d && out.len() < 72 {
                let nx = next_month(cur);
                out.push(ForecastPeriod { label: month_label(cur), start: cur, end: nx - Duration::days(1) });
                cur = nx;
            }
        }
    }
    if out.is_empty() {
        out.push(ForecastPeriod { label: month_label(min_d), start: min_d, end: max_d.max(min_d) });
    }
    out
}

/// Computes the complete Financial Forecast Worksheet from the project tasks and `doc.forecast`.
pub fn compute_worksheet(doc: &Project) -> ForecastWorksheet {
    let leaves: Vec<usize> = (0..doc.tasks.len()).filter(|&i| !doc.tasks[i].is_summary && doc.tasks[i].active).collect();
    let min_d = leaves.iter().map(|&i| doc.tasks[i].start).min().unwrap_or(doc.start);
    let max_d = leaves.iter().map(|&i| doc.tasks[i].finish).max().unwrap_or(min_d).max(min_d);
    let periods = build_periods(min_d, max_d, doc.forecast.period_mode);
    let np = periods.len();

    let use_cost = leaves.iter().any(|&i| doc.tasks[i].cost > 0.0);
    let task_val = |i: usize| -> f64 {
        let t = &doc.tasks[i];
        if use_cost { t.cost.max(0.0) } else { t.dur_min.max(1) as f64 }
    };
    let task_budget_total: f64 = leaves.iter().map(|&i| task_val(i)).sum();
    let prelim_budget = doc.forecast.prelim_budget.max(0.0);
    let total_budget = (task_budget_total + prelim_budget).max(0.0);

    // Precompute per-leaf period distribution (in budget units)
    let mut leaf_dist: Vec<Vec<f64>> = vec![vec![0.0; np]; doc.tasks.len()];
    for &i in &leaves {
        let t = &doc.tasks[i];
        let val = task_val(i);
        if val <= 0.0 {
            continue;
        }
        // Count working days in each period for this leaf task
        let mut p_days = vec![0u32; np];
        let mut total_days = 0u32;
        for (k, per) in periods.iter().enumerate() {
            let s = t.start.max(per.start);
            let f = t.finish.min(per.end);
            if f < s {
                continue;
            }
            let mut d = s;
            while d <= f {
                if doc.calendar.is_working(d) {
                    p_days[k] += 1;
                    total_days += 1;
                }
                d += Duration::days(1);
            }
        }
        if total_days == 0 {
            // Milestone or non-working days only: place on period containing start
            if let Some(k) = periods.iter().position(|per| t.start >= per.start && t.start <= per.end) {
                leaf_dist[i][k] = val;
            } else {
                leaf_dist[i][0] = val;
            }
        } else {
            for k in 0..np {
                leaf_dist[i][k] = val * (p_days[k] as f64 / total_days as f64);
            }
        }
        // Apply manual per-period % overrides if the user edited any cell for this task
        if let Some(ov) = doc.forecast.task_period_pct.get(&t.uid) {
            for (k, cell) in ov.iter().enumerate().take(np) {
                if let Some(pct) = cell {
                    leaf_dist[i][k] = (pct.clamp(0.0, 100.0) / 100.0) * total_budget;
                }
            }
        }
    }

    let numbers = doc.outline_numbers();
    let max_lvl = doc.forecast.wbs_level;
    let mut rows = Vec::new();
    for i in 0..doc.tasks.len() {
        let t = &doc.tasks[i];
        if !t.active {
            continue;
        }
        if max_lvl > 0 && t.outline_level > max_lvl {
            continue;
        }
        let mut per_thb = vec![0.0; np];
        let mut budget = 0.0;
        if t.is_summary {
            let base = t.outline_level;
            for j in (i + 1)..doc.tasks.len() {
                if doc.tasks[j].outline_level <= base {
                    break;
                }
                if !doc.tasks[j].is_summary && doc.tasks[j].active {
                    budget += task_val(j);
                    for k in 0..np {
                        per_thb[k] += leaf_dist[j][k];
                    }
                }
            }
        } else {
            budget = task_val(i);
            per_thb = leaf_dist[i].clone();
        }
        let weight_pct = if total_budget > 0.0 { budget / total_budget * 100.0 } else { 0.0 };
        let period_pct: Vec<f64> = per_thb.iter().map(|&v| if total_budget > 0.0 { v / total_budget * 100.0 } else { 0.0 }).collect();
        rows.push(ForecastRow {
            uid: t.uid,
            wbs: if t.wbs.is_empty() { numbers[i].clone() } else { t.wbs.clone() },
            name: t.name.clone(),
            level: t.outline_level,
            summary: t.is_summary,
            start: t.start,
            finish: t.finish,
            budget,
            weight_pct,
            period_pct,
        });
    }

    // Prelim distribution across periods
    let mut p_weights: Vec<f64> = (0..np)
        .map(|k| doc.forecast.prelim_weights.get(k).copied().unwrap_or(1.0).max(0.0))
        .collect();
    let pw_sum: f64 = p_weights.iter().sum();
    if pw_sum <= 0.0 && np > 0 {
        p_weights.fill(1.0);
    }
    let pw_sum: f64 = p_weights.iter().sum::<f64>().max(1.0);
    let prelim_period_thb: Vec<f64> = p_weights.iter().map(|&w| prelim_budget * (w / pw_sum)).collect();
    let prelim_weight_pct = if total_budget > 0.0 { prelim_budget / total_budget * 100.0 } else { 0.0 };
    let prelim_period_pct: Vec<f64> = prelim_period_thb.iter().map(|&v| if total_budget > 0.0 { v / total_budget * 100.0 } else { 0.0 }).collect();

    // Bottom 8 financial summary series
    let mut task_plus_prelim_thb = vec![0.0; np];
    for &i in &leaves {
        for k in 0..np {
            task_plus_prelim_thb[k] += leaf_dist[i][k];
        }
    }
    for k in 0..np {
        task_plus_prelim_thb[k] += prelim_period_thb[k];
    }

    let forecast_pct: Vec<f64> = task_plus_prelim_thb.iter().map(|&v| if total_budget > 0.0 { v / total_budget * 100.0 } else { 0.0 }).collect();
    let mut acc_forecast_pct = Vec::with_capacity(np);
    let mut running_pct = 0.0;
    for &p in &forecast_pct {
        running_pct += p;
        acc_forecast_pct.push(running_pct.min(100.0));
    }

    // Cumulative % Baseline (ACC): prefer manual_baseline_acc[k], else auto Baseline 0 if saved
    let has_auto_bl = leaves.iter().any(|&i| doc.tasks[i].baseline(0).is_some_and(|b| b.start.is_some() && b.finish.is_some()));
    let auto_bl_sc = has_auto_bl.then(|| {
        let sc_code = match doc.forecast.period_mode {
            2 => 3,
            1 => 1,
            3 => 4,
            4 => 5,
            5 => 6,
            _ => 2,
        };
        crate::scurve::compute(doc, doc.cut_off_date(), 0, sc_code)
    });
    let baseline_acc_pct: Vec<Option<f64>> = (0..np)
        .map(|k| {
            if let Some(Some(v)) = doc.forecast.manual_baseline_acc.get(k) {
                return Some(v.clamp(0.0, 100.0));
            }
            if let Some(ref sc) = auto_bl_sc {
                let end_dt = periods[k].end + Duration::days(1);
                let idx = sc.ends.iter().rposition(|&d| d <= end_dt).unwrap_or(0);
                return sc.plan.get(idx).copied();
            }
            None
        })
        .collect();

    let op_rate = doc.forecast.op_pct.max(0.0) / 100.0;
    let vat_rate = doc.forecast.vat_pct.max(0.0) / 100.0;
    let mut adjustment_thb = Vec::with_capacity(np);
    let mut net_forecast_thb = Vec::with_capacity(np);
    let mut acc_net_forecast_thb = Vec::with_capacity(np);
    let mut running_net = 0.0;
    for &base in &task_plus_prelim_thb {
        let op = base * op_rate;
        let vat = (base + op) * vat_rate;
        let adj = op + vat;
        let net = base + adj;
        running_net += net;
        adjustment_thb.push(adj);
        net_forecast_thb.push(net);
        acc_net_forecast_thb.push(running_net);
    }

    let actual_cf_thb: Vec<f64> = (0..np).map(|k| doc.forecast.actual_cashflow.get(k).copied().unwrap_or(0.0).max(0.0)).collect();
    let mut acc_actual_cf_thb = Vec::with_capacity(np);
    let mut running_cf = 0.0;
    for &v in &actual_cf_thb {
        running_cf += v;
        acc_actual_cf_thb.push(running_cf);
    }

    ForecastWorksheet {
        periods,
        rows,
        task_budget_total,
        prelim_budget,
        total_budget,
        prelim_weight_pct,
        prelim_period_pct,
        prelim_period_thb,
        baseline_acc_pct,
        forecast_pct,
        acc_forecast_pct,
        task_plus_prelim_thb,
        adjustment_thb,
        net_forecast_thb,
        acc_net_forecast_thb,
        actual_cf_thb,
        acc_actual_cf_thb,
    }
}

/// If the user entered manual `% Baseline (ACC)` values in `Forecast Worksheet`, maps them onto
/// any Gantt / PDF S-Curve boundary array `ends[0..]`. Returns `None` if no manual overrides exist.
pub fn manual_baseline_for_ends(doc: &Project, ends: &[NaiveDate]) -> Option<Vec<f64>> {
    if !doc.forecast.manual_baseline_acc.iter().any(|x| x.is_some()) {
        return None;
    }
    let ws = compute_worksheet(doc);
    let mut pts: Vec<(NaiveDate, f64)> = Vec::new();
    if let Some(first) = ws.periods.first() {
        pts.push((first.start, 0.0));
    }
    let mut last_v = 0.0;
    for (k, per) in ws.periods.iter().enumerate() {
        if let Some(Some(v)) = doc.forecast.manual_baseline_acc.get(k) {
            last_v = v.clamp(0.0, 100.0);
        }
        pts.push((per.end + Duration::days(1), last_v));
    }
    if pts.len() < 2 {
        return None;
    }
    let out: Vec<f64> = ends
        .iter()
        .map(|&d| {
            if d <= pts[0].0 {
                return pts[0].1;
            }
            if d >= pts[pts.len() - 1].0 {
                return pts[pts.len() - 1].1;
            }
            for w in pts.windows(2) {
                if d >= w[0].0 && d <= w[1].0 {
                    let span = (w[1].0 - w[0].0).num_days().max(1) as f64;
                    let t = (d - w[0].0).num_days() as f64 / span;
                    return (w[0].1 + (w[1].1 - w[0].1) * t).clamp(0.0, 100.0);
                }
            }
            pts[pts.len() - 1].1
        })
        .collect();
    Some(out)
}

/// Exports the computed Forecast Worksheet as UTF-8 BOM CSV (Excel-friendly for Thai text).
pub fn export_csv(ws: &ForecastWorksheet) -> String {
    let mut out = String::from("\u{FEFF}WBS,Task Name,Start,Finish,Budget,% Weight");
    for p in &ws.periods {
        out.push(',');
        out.push_str(&p.label);
    }
    out.push('\n');
    let esc = |s: &str| {
        if s.contains(',') || s.contains('"') || s.contains('\n') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };
    for r in &ws.rows {
        out.push_str(&format!("{},{},{},{},{:.2},{:.2}%", esc(&r.wbs), esc(&r.name), r.start, r.finish, r.budget, r.weight_pct));
        for &pct in &r.period_pct {
            out.push_str(&format!(",{pct:.2}%"));
        }
        out.push('\n');
    }
    out.push_str(&format!(",PRELIM,,,{:.2},{:.2}%", ws.prelim_budget, ws.prelim_weight_pct));
    for &pct in &ws.prelim_period_pct {
        out.push_str(&format!(",{pct:.2}%"));
    }
    out.push('\n');
    let push_series = |out: &mut String, title: &str, total: &str, vals: &[f64], is_pct: bool| {
        out.push_str(&format!(",{title},,,{total},"));
        for &v in vals {
            if is_pct {
                out.push_str(&format!(",{v:.2}%"));
            } else {
                out.push_str(&format!(",{v:.2}"));
            }
        }
        out.push('\n');
    };
    push_series(&mut out, "FORECAST PROGRESS (%)", "100.00%", &ws.forecast_pct, true);
    push_series(&mut out, "ACC. FORECAST PROGRESS (%)", "100.00%", &ws.acc_forecast_pct, true);
    push_series(&mut out, "TASK + PRELIM FORECAST (THB)", &format!("{:.2}", ws.total_budget), &ws.task_plus_prelim_thb, false);
    push_series(&mut out, "ADJUSTMENT (OP + VAT)", &format!("{:.2}", ws.adjustment_thb.iter().sum::<f64>()), &ws.adjustment_thb, false);
    let net_tot = ws.acc_net_forecast_thb.last().copied().unwrap_or(0.0);
    push_series(&mut out, "NET FORECAST (THB)", &format!("{net_tot:.2}"), &ws.net_forecast_thb, false);
    push_series(&mut out, "ACC. NET FORECAST (THB)", &format!("{net_tot:.2}"), &ws.acc_net_forecast_thb, false);
    let cf_tot = ws.acc_actual_cf_thb.last().copied().unwrap_or(0.0);
    push_series(&mut out, "CASH FLOW ACTUAL (THB)", &format!("{cf_tot:.2}"), &ws.actual_cf_thb, false);
    push_series(&mut out, "CASH FLOW ACTUAL (ACC.)", &format!("{cf_tot:.2}"), &ws.acc_actual_cf_thb, false);
    out
}

/// Pulls paid installment net amounts (and VAT %) from `doc.payments` into `doc.forecast.actual_cashflow`.
/// Returns the number of paid installments synced.
pub fn sync_from_payments(doc: &mut Project) -> usize {
    let ws = compute_worksheet(doc);
    let np = ws.periods.len();
    if np == 0 {
        return 0;
    }
    if doc.payments.vat_pct > 0.0 {
        doc.forecast.vat_pct = doc.payments.vat_pct;
    }
    let sched = crate::payments::schedule(doc, doc.cut_off_date());
    let mut cf = vec![0.0; np];
    let mut count = 0usize;
    for r in &sched.rows {
        if r.status != crate::payments::Status::Paid {
            continue;
        }
        let dt = r.due.unwrap_or(doc.start);
        let idx = ws
            .periods
            .iter()
            .position(|per| dt >= per.start && dt <= per.end)
            .unwrap_or_else(|| if dt < ws.periods[0].start { 0 } else { np - 1 });
        cf[idx] += r.net.max(0.0);
        count += 1;
    }
    if sched.advance_amount > 0.0 && count > 0 {
        cf[0] += sched.advance_amount;
    }
    doc.forecast.actual_cashflow = cf;
    count
}

/// Computes synchronized `(forecast_acc_thb, cashflow_acc_thb)` for each period boundary `ends[0..]`
/// so Gantt Bottom % Table and Printed Master Schedule PDF reflect Forecast Worksheet Prelim/OP/VAT
/// and user-entered / Payment-synced Actual Cash Flow.
pub fn bottom_table_financials(doc: &Project, ends: &[NaiveDate], plan_pct: &[f64], actual_pct: &[f64]) -> (Vec<f64>, Vec<Option<f64>>) {
    let task_cost: f64 = doc.tasks.iter().filter(|t| !t.is_summary && t.active).map(|t| t.cost.max(0.0)).sum();
    let base_total = task_cost + doc.forecast.prelim_budget.max(0.0);
    let op_mul = 1.0 + doc.forecast.op_pct.max(0.0) / 100.0;
    let vat_mul = 1.0 + doc.forecast.vat_pct.max(0.0) / 100.0;
    let net_total = base_total * op_mul * vat_mul;

    let forecast_acc: Vec<f64> = (0..ends.len())
        .map(|k| {
            let p = plan_pct.get(k).copied().unwrap_or(0.0);
            if net_total > 0.0 { net_total * p / 100.0 } else { 0.0 }
        })
        .collect();

    // Check if user has entered actual_cashflow in Forecast Worksheet
    let has_manual_cf = doc.forecast.actual_cashflow.iter().any(|&v| v > 0.0);
    let has_paid_inst = !doc.payments.items.is_empty() && doc.payments.items.iter().any(|it| it.paid);

    let cashflow_acc: Vec<Option<f64>> = if has_manual_cf {
        let ws = compute_worksheet(doc);
        (0..ends.len())
            .map(|k| {
                if k == 0 {
                    return Some(0.0);
                }
                let boundary = ends[k];
                let sum: f64 = ws
                    .periods
                    .iter()
                    .enumerate()
                    .filter(|(_, per)| per.start < boundary)
                    .map(|(j, _)| doc.forecast.actual_cashflow.get(j).copied().unwrap_or(0.0).max(0.0))
                    .sum();
                if actual_pct.get(k).is_some() || sum > 0.0 { Some(sum) } else { None }
            })
            .collect()
    } else if has_paid_inst {
        let sched = crate::payments::schedule(doc, doc.cut_off_date());
        (0..ends.len())
            .map(|k| {
                if k == 0 {
                    return Some(0.0);
                }
                let boundary = ends[k];
                let mut sum = sched.advance_amount;
                for r in &sched.rows {
                    if r.status == crate::payments::Status::Paid && r.due.unwrap_or(doc.start) < boundary {
                        sum += r.net.max(0.0);
                    }
                }
                if actual_pct.get(k).is_some() || sum > 0.0 { Some(sum) } else { None }
            })
            .collect()
    } else {
        (0..ends.len())
            .map(|k| actual_pct.get(k).copied().map(|av| if task_cost > 0.0 { task_cost * av / 100.0 } else { 0.0 }))
            .collect()
    };

    (forecast_acc, cashflow_acc)
}

/// Interactive Financial Forecast Worksheet UI (Report > Cost > Forecast Worksheet).
pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let mut want_csv = false;
    let mut want_sync_pay = false;
    let mut want_reset_all = false;
    let mut want_reset_bl = false;
    // Top toolbar
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(tr("FORECAST WORKSHEET")).size(16.0).strong().color(theme::accent()));
        ui.separator();
        let wbs_lbl = match app.doc.forecast.wbs_level {
            1 => "WBS L1",
            2 => "WBS L2",
            _ => "WBS All",
        };
        egui::ComboBox::from_id_salt("fw_wbs").width(82.0).selected_text(wbs_lbl).show_ui(ui, |ui| {
            ui.selectable_value(&mut app.doc.forecast.wbs_level, 0, "WBS All");
            ui.selectable_value(&mut app.doc.forecast.wbs_level, 1, "WBS L1");
            ui.selectable_value(&mut app.doc.forecast.wbs_level, 2, "WBS L2");
        });
        if ui.selectable_label(app.doc.forecast.show_scurve, "S-Curve").clicked() {
            app.doc.forecast.show_scurve = !app.doc.forecast.show_scurve;
        }
        if ui.selectable_label(app.doc.forecast.edit_cells, tr("Edit % Cells")).on_hover_text(tr("Enable manual per-period % editing on leaf task rows")).clicked() {
            app.doc.forecast.edit_cells = !app.doc.forecast.edit_cells;
        }
        let has_manual = !app.doc.forecast.task_period_pct.is_empty() || app.doc.forecast.manual_baseline_acc.iter().any(|x| x.is_some());
        if has_manual && ui.small_button(tr("Reset Auto")).on_hover_text(tr("Clear all manual % cell & % Baseline overrides back to automatic calculation")).clicked() {
            want_reset_all = true;
        }
        ui.separator();
        for (m, lbl) in [(2u8, "Day"), (1, "Week"), (0, "Month"), (3, "3M"), (4, "6M"), (5, "1Y")] {
            if ui.selectable_label(app.doc.forecast.period_mode == m, tr(lbl)).clicked() {
                app.doc.forecast.period_mode = m;
            }
        }
        ui.separator();
        ui.label("OP %:");
        if ui.add(egui::DragValue::new(&mut app.doc.forecast.op_pct).range(0.0..=50.0).speed(0.5).fixed_decimals(2)).changed() {
            app.dirty = true;
        }
        ui.label("VAT %:");
        if ui.add(egui::DragValue::new(&mut app.doc.forecast.vat_pct).range(0.0..=20.0).speed(0.5).fixed_decimals(2)).changed() {
            app.dirty = true;
        }
        ui.separator();
        if ui.button(tr("Sync from Payments")).on_hover_text(tr("Pull paid installments & VAT % from Payment Schedule into Actual Cash Flow")).clicked() {
            want_sync_pay = true;
        }
        if ui.button(tr("Export CSV")).clicked() {
            want_csv = true;
        }
    });
    ui.add_space(4.0);

    if want_reset_all {
        app.doc.forecast.task_period_pct.clear();
        app.doc.forecast.manual_baseline_acc.clear();
        app.dirty = true;
        app.status = tr("Reset Forecast Worksheet % cells & Baseline to Auto").into();
    }
    if want_sync_pay {
        let n = sync_from_payments(&mut app.doc);
        app.dirty = true;
        app.status = format!("Synced {n} paid installment(s) from Payment Schedule");
    }
    let ws = compute_worksheet(&app.doc);
    if want_csv {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name("Forecast-Worksheet.csv").save_file() {
            match std::fs::write(&path, export_csv(&ws)) {
                Ok(()) => app.status = format!("Exported {}", path.display()),
                Err(e) => app.show_error(format!("Cannot export CSV: {e}")),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let csv = export_csv(&ws);
            match crate::web_io::download_bytes("Forecast-Worksheet.csv", "text/csv;charset=utf-8", csv.as_bytes()) {
                Ok(()) => app.status = "Downloaded Forecast-Worksheet.csv".into(),
                Err(e) => app.show_error(format!("Cannot export CSV: {e}")),
            }
        }
    }
    let np = ws.periods.len();
    // Ensure editable vectors match period count
    if app.doc.forecast.prelim_weights.len() < np {
        app.doc.forecast.prelim_weights.resize(np, 1.0);
    }
    if app.doc.forecast.actual_cashflow.len() < np {
        app.doc.forecast.actual_cashflow.resize(np, 0.0);
    }
    if app.doc.forecast.manual_baseline_acc.len() < np {
        app.doc.forecast.manual_baseline_acc.resize(np, None);
    }

    // Top summary banner
    let net_total = ws.acc_net_forecast_thb.last().copied().unwrap_or(0.0);
    let cf_total = ws.acc_actual_cf_thb.last().copied().unwrap_or(0.0);
    let contract_vo = crate::payments::contract_value(&app.doc);
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(format!("Tasks BOQ: {}", fmt_money(ws.task_budget_total))).small());
        ui.separator();
        ui.label(egui::RichText::new(format!("Prelim: {}", fmt_money(ws.prelim_budget))).small());
        if contract_vo > 0.0 {
            ui.separator();
            ui.label(egui::RichText::new(format!("Contract + VO: {}", fmt_money(contract_vo))).small().color(Color32::from_rgb(0x25, 0x63, 0xEB)));
        }
        ui.separator();
        ui.label(egui::RichText::new(format!("Net Forecast: {}", fmt_money(net_total))).small().strong().color(Color32::from_rgb(0x10, 0x98, 0x5C)));
        ui.separator();
        ui.label(egui::RichText::new(format!("Actual Cash Flow: {}", fmt_money(cf_total))).small().strong().color(Color32::from_rgb(0x0F, 0x76, 0x6E)));
    });
    ui.add_space(4.0);

    let per_col_w = 68.0;
    let left_w = 50.0 + 190.0 + 78.0 + 78.0 + 96.0 + 66.0; // WBS, Name, Start, Finish, Budget, % Weight
    let mut grid_top_y: Option<f32> = None;
    let mut grid_bot_y: Option<f32> = None;
    let mut period_x0: Option<f32> = None;
    let edit_cells = app.doc.forecast.edit_cells;

    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
        let dark = theme::is_dark();
        let row_h = 22.0;
        let bg_head = if dark { Color32::from_rgb(0x16, 0x3A, 0x24) } else { Color32::from_rgb(0x1E, 0x5F, 0x30) };
        let fg_head = if dark { Color32::from_rgb(0xE6, 0xF7, 0xEC) } else { Color32::WHITE };
        let head_border = if dark { Color32::from_rgb(0x28, 0x52, 0x38) } else { Color32::from_rgb(0x2E, 0x77, 0x32) };
        let border = if dark { Color32::from_rgb(0x2E, 0x3A, 0x34) } else { Color32::from_rgb(0xD5, 0xDF, 0xD8) };

        // Header row (Neramit Planner signature forest green)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (lbl, w) in [("WBS", 50.0), ("TASK NAME", 190.0), ("START", 78.0), ("FINISH", 78.0), ("BUDGET", 96.0), ("% WEIGHT", 66.0)] {
                let (r, _) = ui.allocate_exact_size(Vec2::new(w, row_h + 4.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 0.0, bg_head);
                ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, head_border), egui::StrokeKind::Inside);
                ui.painter().text(r.center(), Align2::CENTER_CENTER, lbl, theme::bold(10.0), fg_head);
            }
            for per in &ws.periods {
                let (r, _) = ui.allocate_exact_size(Vec2::new(per_col_w, row_h + 4.0), egui::Sense::hover());
                if period_x0.is_none() {
                    period_x0 = Some(r.left());
                }
                ui.painter().rect_filled(r, 0.0, bg_head);
                ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, head_border), egui::StrokeKind::Inside);
                ui.painter().text(r.center(), Align2::CENTER_CENTER, &per.label, theme::bold(10.0), fg_head);
            }
        });

        // WBS Task rows
        for row in &ws.rows {
            let resp = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let indent = "  ".repeat(row.level.saturating_sub(1) as usize);
                let name_lbl = format!("{indent}{}", row.name);
                let cells: [(String, f32, Align2); 6] = [
                    (row.wbs.clone(), 50.0, Align2::CENTER_CENTER),
                    (name_lbl, 190.0, Align2::LEFT_CENTER),
                    (app.fmt_date(row.start), 78.0, Align2::CENTER_CENTER),
                    (app.fmt_date(row.finish), 78.0, Align2::CENTER_CENTER),
                    (fmt_money(row.budget), 96.0, Align2::RIGHT_CENTER),
                    (format!("{:.2}%", row.weight_pct), 66.0, Align2::RIGHT_CENTER),
                ];
                let row_bg = if row.summary {
                    if dark { Color32::from_rgb(0x1B, 0x29, 0x21) } else { Color32::from_rgb(0xF0, 0xF6, 0xF1) }
                } else {
                    Color32::TRANSPARENT
                };
                let fg = if row.summary {
                    if dark { Color32::from_rgb(0xD9, 0xF3, 0xE2) } else { Color32::from_rgb(0x14, 0x53, 0x2D) }
                } else if dark {
                    Color32::from_rgb(0xE6, 0xEC, 0xF4)
                } else {
                    theme::TEXT
                };
                for (txt, w, al) in &cells {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(*w, row_h), egui::Sense::hover());
                    if row_bg != Color32::TRANSPARENT {
                        ui.painter().rect_filled(r, 0.0, row_bg);
                    }
                    ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
                    let pos = match *al {
                        Align2::LEFT_CENTER => Pos2::new(r.left() + 4.0, r.center().y),
                        Align2::RIGHT_CENTER => Pos2::new(r.right() - 4.0, r.center().y),
                        _ => r.center(),
                    };
                    let font = if row.summary { theme::bold(10.0) } else { FontId::proportional(10.0) };
                    ui.painter().with_clip_rect(r).text(pos, *al, txt, font, fg);
                }
                for (k, &pct) in row.period_pct.iter().enumerate() {
                    let is_overridden = !row.summary && app.doc.forecast.task_period_pct.get(&row.uid).and_then(|v| v.get(k)).is_some_and(|x| x.is_some());
                    if edit_cells && !row.summary {
                        let mut val = pct;
                        ui.allocate_ui_with_layout(Vec2::new(per_col_w, row_h), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                            if is_overridden {
                                ui.painter().rect_filled(ui.max_rect().shrink(1.0), 2.0, Color32::from_rgba_unmultiplied(245, 184, 61, 45));
                            }
                            if ui.add(egui::DragValue::new(&mut val).range(0.0..=100.0).speed(0.1).fixed_decimals(2).suffix("%")).changed() {
                                let entry = app.doc.forecast.task_period_pct.entry(row.uid).or_default();
                                if entry.len() < np {
                                    entry.resize(np, None);
                                }
                                entry[k] = Some(val);
                                app.dirty = true;
                            }
                        });
                    } else {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(per_col_w, row_h), egui::Sense::hover());
                        if is_overridden {
                            ui.painter().rect_filled(r.shrink(1.0), 2.0, Color32::from_rgba_unmultiplied(245, 184, 61, 55));
                        } else if row.summary {
                            ui.painter().rect_filled(r, 0.0, row_bg);
                        } else if pct > 0.001 {
                            let tint = if dark { Color32::from_rgba_unmultiplied(30, 122, 68, 36) } else { Color32::from_rgb(0xF3, 0xF8, 0xF4) };
                            ui.painter().rect_filled(r.shrink(1.0), 2.0, tint);
                        }
                        ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
                        if pct > 0.001 || is_overridden {
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, format!("{pct:.2}%"), FontId::proportional(9.5), fg);
                        }
                    }
                }
            });
            if grid_top_y.is_none() {
                grid_top_y = Some(resp.response.rect.top());
            }
            grid_bot_y = Some(resp.response.rect.bottom());
        }

        // Overlay cumulative S-Curve (+ Baseline curve if set) directly over the WBS period grid
        if app.doc.forecast.show_scurve && np >= 2 {
            if let (Some(px0), Some(gy0), Some(gy1)) = (period_x0, grid_top_y, grid_bot_y) {
                if gy1 - gy0 >= 24.0 {
                    let p = ui.painter();
                    let pad = 8.0;
                    let usable_h = (gy1 - gy0 - pad * 2.0).max(16.0);
                    let y_of = |pct: f64| gy1 - pad - (pct.clamp(0.0, 100.0) as f32 / 100.0) * usable_h;
                    // Optional warm-gold/slate Baseline curve when manual or Baseline 0 exists
                    let bl_pts: Vec<Pos2> = ws
                        .baseline_acc_pct
                        .iter()
                        .enumerate()
                        .filter_map(|(k, v)| v.map(|pct| Pos2::new(px0 + (k as f32 + 0.5) * per_col_w, y_of(pct))))
                        .collect();
                    if bl_pts.len() >= 2 {
                        let bcol = if dark { Color32::from_rgb(0xF5, 0xC4, 0x51) } else { Color32::from_rgb(0xB4, 0x7B, 0x00) };
                        p.add(Shape::line(bl_pts, Stroke::new(1.6, bcol)));
                    }
                    let col = if dark { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { theme::GREEN };
                    let pts: Vec<Pos2> = ws
                        .acc_forecast_pct
                        .iter()
                        .enumerate()
                        .map(|(k, &v)| Pos2::new(px0 + (k as f32 + 0.5) * per_col_w, y_of(v)))
                        .collect();
                    p.add(Shape::line(pts.clone(), Stroke::new(2.2, col)));
                    for (k, (&pt, &v)) in pts.iter().zip(ws.acc_forecast_pct.iter()).enumerate() {
                        p.circle_filled(pt, 3.0, Color32::WHITE);
                        p.circle_stroke(pt, 3.0, Stroke::new(1.5, col));
                        if k == 0 || k + 1 == pts.len() || k % 2 == 0 {
                            let pill = Rect::from_center_size(Pos2::new(pt.x, pt.y - 11.0), Vec2::new(40.0, 13.0));
                            let pill_bg = if dark { Color32::from_rgba_unmultiplied(22, 46, 35, 235) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 235) };
                            p.rect_filled(pill, 3.0, pill_bg);
                            p.rect_stroke(pill, 3.0, Stroke::new(0.8, col), egui::StrokeKind::Inside);
                            p.text(pill.center(), Align2::CENTER_CENTER, format!("{v:.1}%"), FontId::proportional(8.5), col);
                        }
                    }
                }
            }
        }

        // Editable PRELIM row (Neramit sage accent)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let pre_bg = if dark { Color32::from_rgb(0x1B, 0x2E, 0x23) } else { Color32::from_rgb(0xEE, 0xF6, 0xF0) };
            let pre_fg = if dark { Color32::from_rgb(0x6E, 0xD9, 0x9A) } else { Color32::from_rgb(0x14, 0x6C, 0x3A) };
            let (r, _) = ui.allocate_exact_size(Vec2::new(left_w - 162.0, row_h + 2.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 0.0, pre_bg);
            ui.painter().rect_filled(Rect::from_min_max(r.min, Pos2::new(r.left() + 3.0, r.bottom())), 0.0, theme::GREEN);
            ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
            ui.painter().text(Pos2::new(r.left() + 9.0, r.center().y), Align2::LEFT_CENTER, "PRELIM (Site Overhead / Editable Weights)", theme::bold(9.5), pre_fg);
            ui.allocate_ui_with_layout(Vec2::new(96.0, row_h + 2.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::DragValue::new(&mut app.doc.forecast.prelim_budget).range(0.0..=1e12).speed(1000.0).fixed_decimals(0)).changed() {
                    app.dirty = true;
                }
            });
            let (rw, _) = ui.allocate_exact_size(Vec2::new(66.0, row_h + 2.0), egui::Sense::hover());
            ui.painter().rect_filled(rw, 0.0, pre_bg);
            ui.painter().text(Pos2::new(rw.right() - 4.0, rw.center().y), Align2::RIGHT_CENTER, format!("{:.2}%", ws.prelim_weight_pct), FontId::proportional(10.0), pre_fg);
            for k in 0..np {
                ui.allocate_ui_with_layout(Vec2::new(per_col_w, row_h + 2.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                    if ui.add(egui::DragValue::new(&mut app.doc.forecast.prelim_weights[k]).range(0.0..=100.0).speed(0.25).fixed_decimals(2)).changed() {
                        app.dirty = true;
                    }
                });
            }
        });

        // Editable % BASELINE (ACC) row (overrides Baseline 0 on Gantt Bottom % Table & PDF when entered!)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let bl_bg = if dark { Color32::from_rgb(0x1E, 0x24, 0x22) } else { Color32::from_rgb(0xF6, 0xF8, 0xF6) };
            let bl_fg = if dark { Color32::from_rgb(0xA3, 0xB3, 0xAA) } else { Color32::from_rgb(0x4B, 0x55, 0x63) };
            let (r, _) = ui.allocate_exact_size(Vec2::new(left_w - 96.0, row_h + 2.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 0.0, bl_bg);
            ui.painter().rect_filled(Rect::from_min_max(r.min, Pos2::new(r.left() + 3.0, r.bottom())), 0.0, Color32::from_rgb(0x6B, 0x72, 0x80));
            ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
            ui.painter().text(Pos2::new(r.left() + 9.0, r.center().y), Align2::LEFT_CENTER, "% BASELINE (ACC - Editable Override)", FontId::proportional(9.5), bl_fg);
            ui.allocate_ui_with_layout(Vec2::new(96.0, row_h + 2.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                let has_mbl = app.doc.forecast.manual_baseline_acc.iter().any(|x| x.is_some());
                if has_mbl {
                    if ui.small_button(tr("Reset BL")).on_hover_text(tr("Clear manual % Baseline overrides and revert to Baseline 0")).clicked() {
                        want_reset_bl = true;
                    }
                } else {
                    ui.label(egui::RichText::new("Auto").small().color(theme::text_dim()));
                }
            });
            for k in 0..np {
                let mut val = ws.baseline_acc_pct.get(k).copied().flatten().unwrap_or(0.0);
                let is_man = app.doc.forecast.manual_baseline_acc.get(k).is_some_and(|x| x.is_some());
                ui.allocate_ui_with_layout(Vec2::new(per_col_w, row_h + 2.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                    if is_man {
                        ui.painter().rect_filled(ui.max_rect().shrink(1.0), 2.0, Color32::from_rgba_unmultiplied(245, 184, 61, 45));
                    }
                    if ui.add(egui::DragValue::new(&mut val).range(0.0..=100.0).speed(0.5).fixed_decimals(2).suffix("%")).changed() {
                        app.doc.forecast.manual_baseline_acc[k] = Some(val);
                        app.dirty = true;
                    }
                });
            }
        });
        if want_reset_bl {
            app.doc.forecast.manual_baseline_acc.clear();
            app.dirty = true;
        }

        // Bottom 6 Financial Summary rows — Neramit Planner Forest Green / Sage / Warm Gold Editorial Theme
        // (title, total_str, period_vals, row_bg, text_fg, left_accent, bold)
        let summary_rows: [(&str, String, Vec<String>, Color32, Color32, Color32, bool); 6] = [
            (
                "FORECAST PROGRESS (%)",
                "100.00%".into(),
                ws.forecast_pct.iter().map(|v| format!("{v:.2}%")).collect(),
                if dark { Color32::from_rgb(0x18, 0x20, 0x1D) } else { Color32::WHITE },
                if dark { Color32::from_rgb(0x6E, 0xD9, 0x9A) } else { Color32::from_rgb(0x14, 0x6C, 0x3A) },
                Color32::from_rgb(0x1B, 0x7A, 0x43),
                false,
            ),
            (
                "ACC. FORECAST PROGRESS (%)",
                "100.00%".into(),
                ws.acc_forecast_pct.iter().map(|v| format!("{v:.2}%")).collect(),
                if dark { Color32::from_rgb(0x1B, 0x2D, 0x24) } else { Color32::from_rgb(0xEE, 0xF6, 0xF0) },
                if dark { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { Color32::from_rgb(0x0D, 0x7A, 0x43) },
                Color32::from_rgb(0x2E, 0x9B, 0x57),
                true,
            ),
            (
                "TASK + PRELIM FORECAST (THB)",
                fmt_money(ws.total_budget),
                ws.task_plus_prelim_thb.iter().map(|v| format!("{v:.0}")).collect(),
                if dark { Color32::from_rgb(0x26, 0x22, 0x18) } else { Color32::from_rgb(0xFA, 0xF7, 0xEE) },
                if dark { Color32::from_rgb(0xF5, 0xC4, 0x51) } else { Color32::from_rgb(0x8A, 0x5A, 0x00) },
                Color32::from_rgb(0xD9, 0x9B, 0x1E),
                false,
            ),
            (
                "ADJUSTMENT (OP + VAT)",
                fmt_money(ws.adjustment_thb.iter().sum()),
                ws.adjustment_thb.iter().map(|v| format!("{v:.0}")).collect(),
                if dark { Color32::from_rgb(0x1E, 0x24, 0x22) } else { Color32::from_rgb(0xF5, 0xF7, 0xF5) },
                if dark { Color32::from_rgb(0xB5, 0xC2, 0xB9) } else { Color32::from_rgb(0x4D, 0x5B, 0x52) },
                Color32::from_rgb(0x74, 0x85, 0x79),
                false,
            ),
            (
                "NET FORECAST (THB)",
                fmt_money(net_total),
                ws.net_forecast_thb.iter().map(|v| format!("{v:.0}")).collect(),
                if dark { Color32::from_rgb(0x18, 0x2E, 0x22) } else { Color32::from_rgb(0xE6, 0xF3, 0xEA) },
                if dark { Color32::from_rgb(0x86, 0xEF, 0xAC) } else { Color32::from_rgb(0x14, 0x53, 0x2D) },
                Color32::from_rgb(0x14, 0x7A, 0x42),
                false,
            ),
            (
                "ACC. NET FORECAST (THB)",
                fmt_money(net_total),
                ws.acc_net_forecast_thb.iter().map(|v| format!("{v:.0}")).collect(),
                if dark { Color32::from_rgb(0x16, 0x3A, 0x24) } else { Color32::from_rgb(0x1E, 0x5F, 0x30) },
                if dark { Color32::from_rgb(0xE6, 0xF7, 0xEC) } else { Color32::WHITE },
                Color32::from_rgb(0xF5, 0xB8, 0x3D),
                true,
            ),
        ];

        for (title, tot, vals, rbg, fg, accent, is_bold) in &summary_rows {
            let font = if *is_bold { theme::bold(9.5) } else { FontId::proportional(9.5) };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (r, _) = ui.allocate_exact_size(Vec2::new(left_w - 96.0, row_h), egui::Sense::hover());
                ui.painter().rect_filled(r, 0.0, *rbg);
                ui.painter().rect_filled(Rect::from_min_max(r.min, Pos2::new(r.left() + 3.0, r.bottom())), 0.0, *accent);
                ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
                ui.painter().text(Pos2::new(r.left() + 9.0, r.center().y), Align2::LEFT_CENTER, *title, font.clone(), *fg);
                let (rt, _) = ui.allocate_exact_size(Vec2::new(96.0, row_h), egui::Sense::hover());
                ui.painter().rect_filled(rt, 0.0, *rbg);
                ui.painter().rect_stroke(rt, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
                ui.painter().text(Pos2::new(rt.right() - 4.0, rt.center().y), Align2::RIGHT_CENTER, tot, font.clone(), *fg);
                for v in vals {
                    let (rc, _) = ui.allocate_exact_size(Vec2::new(per_col_w, row_h), egui::Sense::hover());
                    ui.painter().rect_filled(rc, 0.0, *rbg);
                    ui.painter().rect_stroke(rc, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
                    ui.painter().text(rc.center(), Align2::CENTER_CENTER, v, font.clone(), *fg);
                }
            });
        }

        // Editable CASH FLOW: ACTUAL (THB) row + ACC row (Neramit warm-gold & deep-forest accent)
        let cf_bg = if dark { Color32::from_rgb(0x1B, 0x26, 0x22) } else { Color32::from_rgb(0xF7, 0xFA, 0xF8) };
        let cf_acc_bg = if dark { Color32::from_rgb(0x16, 0x2E, 0x23) } else { Color32::from_rgb(0xE4, 0xF2, 0xE8) };
        let cf_fg = if dark { Color32::from_rgb(0x86, 0xEF, 0xAC) } else { Color32::from_rgb(0x14, 0x53, 0x2D) };
        let cf_accent = Color32::from_rgb(0x0F, 0x70, 0x3B);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (r, _) = ui.allocate_exact_size(Vec2::new(left_w - 96.0, row_h + 2.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 0.0, cf_bg);
            ui.painter().rect_filled(Rect::from_min_max(r.min, Pos2::new(r.left() + 3.0, r.bottom())), 0.0, cf_accent);
            ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
            ui.painter().text(Pos2::new(r.left() + 9.0, r.center().y), Align2::LEFT_CENTER, "CASH FLOW: ACTUAL (THB - Editable)", FontId::proportional(9.5), cf_fg);
            let (rt, _) = ui.allocate_exact_size(Vec2::new(96.0, row_h + 2.0), egui::Sense::hover());
            ui.painter().rect_filled(rt, 0.0, cf_bg);
            ui.painter().rect_stroke(rt, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
            ui.painter().text(Pos2::new(rt.right() - 4.0, rt.center().y), Align2::RIGHT_CENTER, fmt_money(cf_total), FontId::proportional(9.5), cf_fg);
            for k in 0..np {
                ui.allocate_ui_with_layout(Vec2::new(per_col_w, row_h + 2.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                    if ui.add(egui::DragValue::new(&mut app.doc.forecast.actual_cashflow[k]).range(0.0..=1e12).speed(1000.0).fixed_decimals(0)).changed() {
                        app.dirty = true;
                    }
                });
            }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (r, _) = ui.allocate_exact_size(Vec2::new(left_w - 96.0, row_h), egui::Sense::hover());
            ui.painter().rect_filled(r, 0.0, cf_acc_bg);
            ui.painter().rect_filled(Rect::from_min_max(r.min, Pos2::new(r.left() + 3.0, r.bottom())), 0.0, Color32::from_rgb(0x14, 0x53, 0x2D));
            ui.painter().rect_stroke(r, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
            ui.painter().text(Pos2::new(r.left() + 9.0, r.center().y), Align2::LEFT_CENTER, "CASH FLOW: ACTUAL (ACC.)", theme::bold(9.5), cf_fg);
            let (rt, _) = ui.allocate_exact_size(Vec2::new(96.0, row_h), egui::Sense::hover());
            ui.painter().rect_filled(rt, 0.0, cf_acc_bg);
            ui.painter().rect_stroke(rt, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
            ui.painter().text(Pos2::new(rt.right() - 4.0, rt.center().y), Align2::RIGHT_CENTER, fmt_money(cf_total), theme::bold(9.5), cf_fg);
            for &v in &ws.acc_actual_cf_thb {
                let (rc, _) = ui.allocate_exact_size(Vec2::new(per_col_w, row_h), egui::Sense::hover());
                ui.painter().rect_filled(rc, 0.0, cf_acc_bg);
                ui.painter().rect_stroke(rc, 0.0, Stroke::new(0.5, border), egui::StrokeKind::Inside);
                ui.painter().text(rc.center(), Align2::CENTER_CENTER, if v > 0.0 { format!("{v:.0}") } else { "-".into() }, theme::bold(9.5), cf_fg);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forecast_worksheet_totals_and_adjustments_are_accurate() {
        let mut p = Project::new();
        p.tasks.clear();
        let d0 = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
        p.start = d0;
        let mut t1 = p.new_task("Structure");
        t1.manual = true;
        t1.start = d0;
        t1.finish = NaiveDate::from_ymd_opt(2026, 2, 27).unwrap();
        t1.cost = 800_000.0;
        let mut t2 = p.new_task("Architecture");
        t2.manual = true;
        t2.start = NaiveDate::from_ymd_opt(2026, 3, 2).unwrap();
        t2.finish = NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();
        t2.cost = 200_000.0;
        p.tasks.push(t1);
        p.tasks.push(t2);
        p.forecast.prelim_budget = 200_000.0;
        p.forecast.prelim_weights = vec![1.0, 2.0, 1.0];
        p.forecast.op_pct = 10.0;
        p.forecast.vat_pct = 7.0;
        p.forecast.actual_cashflow = vec![100_000.0, 250_000.0, 0.0];

        let ws = compute_worksheet(&p);
        assert_eq!(ws.periods.len(), 3);
        assert!((ws.total_budget - 1_200_000.0).abs() < 1e-6);
        assert!((ws.acc_forecast_pct.last().copied().unwrap() - 100.0).abs() < 1e-3);
        // 1,200,000 * 1.10 (OP) * 1.07 (VAT) = 1,412,400
        assert!((ws.acc_net_forecast_thb.last().copied().unwrap() - 1_412_400.0).abs() < 1.0);
        assert!((ws.acc_actual_cf_thb.last().copied().unwrap() - 350_000.0).abs() < 1e-6);
        let csv = export_csv(&ws);
        assert!(csv.starts_with('\u{FEFF}'));
        assert!(csv.contains("PRELIM"));
        assert!(csv.contains("NET FORECAST (THB)"));
        assert!(csv.contains("1412400.00"));
    }

    #[test]
    fn sync_from_payments_and_bottom_table_financials_work() {
        use crate::model::{Payment, PaymentPlan};
        let mut p = Project::new();
        p.tasks.clear();
        let d0 = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
        p.start = d0;
        let mut t1 = p.new_task("Phase 1");
        t1.manual = true;
        t1.start = d0;
        t1.finish = NaiveDate::from_ymd_opt(2026, 2, 27).unwrap();
        t1.cost = 1_000_000.0;
        t1.percent_complete = 100;
        let uid1 = t1.uid;
        p.tasks.push(t1);
        p.payments = PaymentPlan {
            contract_value: 1_000_000.0,
            vat_pct: 7.0,
            items: vec![Payment { name: "Ngoad 1".into(), percent: 40.0, task_uid: Some(uid1), paid: true, ..Default::default() }],
            ..Default::default()
        };
        let synced = sync_from_payments(&mut p);
        assert_eq!(synced, 1);
        assert!((p.forecast.vat_pct - 7.0).abs() < 1e-6);
        let cf_sum: f64 = p.forecast.actual_cashflow.iter().sum();
        assert!(cf_sum > 400_000.0, "paid net with 7% VAT should exceed 400k, got {cf_sum}");

        let sc = crate::scurve::compute(&p, NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(), 0, 2);
        let (fore, cf) = bottom_table_financials(&p, &sc.ends, &sc.plan, &sc.actual);
        assert!((fore.last().copied().unwrap() - 1_070_000.0).abs() < 1.0);
        assert!(cf.last().copied().flatten().unwrap_or(0.0) > 400_000.0);
    }

    #[test]
    fn manual_task_pct_and_manual_baseline_overrides_work() {
        let mut p = Project::new();
        p.tasks.clear();
        let d0 = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
        p.start = d0;
        let mut t1 = p.new_task("Foundation");
        t1.manual = true;
        t1.start = d0;
        t1.finish = NaiveDate::from_ymd_opt(2026, 2, 27).unwrap();
        t1.cost = 1_000_000.0;
        let uid1 = t1.uid;
        p.tasks.push(t1);

        // Override period 0 to 20% and period 1 to 80% manually
        p.forecast.task_period_pct.insert(uid1, vec![Some(20.0), Some(80.0)]);
        // Override % Baseline (ACC) manually
        p.forecast.manual_baseline_acc = vec![Some(25.0), Some(100.0)];

        let ws = compute_worksheet(&p);
        assert_eq!(ws.periods.len(), 2);
        assert!((ws.forecast_pct[0] - 20.0).abs() < 1e-6);
        assert!((ws.forecast_pct[1] - 80.0).abs() < 1e-6);
        assert!((ws.acc_forecast_pct[1] - 100.0).abs() < 1e-6);
        assert_eq!(ws.baseline_acc_pct, vec![Some(25.0), Some(100.0)]);

        let sc = crate::scurve::compute(&p, NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(), 0, 2);
        let mbl = manual_baseline_for_ends(&p, &sc.ends).expect("manual baseline mapped");
        assert_eq!(mbl.len(), sc.ends.len());
        assert!((mbl.last().copied().unwrap() - 100.0).abs() < 1e-6);
    }
}
