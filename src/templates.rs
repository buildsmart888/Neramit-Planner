//! Built-in Thai construction project templates (WBS, durations, links, BOQ, resources/manpower,
//! baselines, mid-project progress, payment schedules, VO, risks, daily site logs, Make-Ready checks,
//! Last Planner constraint logs, and financial forecast worksheets).

use crate::model::{
    Assignment, Baseline, ConstraintItem, ConstraintStatus, Link, LinkType, MakeReadyCheck, Payment, PaymentPlan, Project, Resource, RiskItem, RiskStatus,
    SiteLogEntry, VariationOrder, VoStatus, WeatherKind,
};
use chrono::{Duration, NaiveDate};

pub struct TemplateSpec {
    pub id: u8,
    pub name: &'static str,
}

pub const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec { id: 10, name: "2-Story House" },
    TemplateSpec { id: 11, name: "Office Building (4F)" },
    TemplateSpec { id: 12, name: "Interior Fit-Out" },
    TemplateSpec { id: 13, name: "Road & Infrastructure" },
    TemplateSpec { id: 14, name: "Steel Factory & Warehouse" },
    TemplateSpec { id: 15, name: "Low-Rise Condo (8F)" },
    TemplateSpec { id: 16, name: "Shophouse Renovation" },
    TemplateSpec { id: 17, name: "Solar Rooftop EPC (500kWp)" },
];

struct RowDef {
    level: u8,
    th: &'static str,
    en: &'static str,
    days: f64,
    cost: f64,
    /// 1-based row index of primary predecessor in this template (0 = none)
    pred: usize,
    /// Optional 1-based secondary predecessor (0 = none)
    pred2: usize,
    milestone: bool,
    /// BOQ quantity (0.0 for summary/milestone)
    qty: f64,
    unit_th: &'static str,
    unit_en: &'static str,
    /// Resource index into template's resource table (None for summary/milestone)
    res_idx: Option<usize>,
    /// Assigned crew size / units (e.g. 6.0 = 6 workers)
    crew: f64,
}

impl RowDef {
    const fn summary(th: &'static str, en: &'static str) -> Self {
        Self {
            level: 1,
            th,
            en,
            days: 1.0,
            cost: 0.0,
            pred: 0,
            pred2: 0,
            milestone: false,
            qty: 0.0,
            unit_th: "",
            unit_en: "",
            res_idx: None,
            crew: 0.0,
        }
    }

    const fn task(
        th: &'static str,
        en: &'static str,
        days: f64,
        cost: f64,
        pred: usize,
        qty: f64,
        unit_th: &'static str,
        unit_en: &'static str,
        res_idx: usize,
        crew: f64,
    ) -> Self {
        Self {
            level: 2,
            th,
            en,
            days,
            cost,
            pred,
            pred2: 0,
            milestone: false,
            qty,
            unit_th,
            unit_en,
            res_idx: Some(res_idx),
            crew,
        }
    }

    const fn task2(
        th: &'static str,
        en: &'static str,
        days: f64,
        cost: f64,
        pred: usize,
        pred2: usize,
        qty: f64,
        unit_th: &'static str,
        unit_en: &'static str,
        res_idx: usize,
        crew: f64,
    ) -> Self {
        Self {
            level: 2,
            th,
            en,
            days,
            cost,
            pred,
            pred2,
            milestone: false,
            qty,
            unit_th,
            unit_en,
            res_idx: Some(res_idx),
            crew,
        }
    }

    const fn milestone(th: &'static str, en: &'static str, pred: usize, pred2: usize) -> Self {
        Self {
            level: 2,
            th,
            en,
            days: 0.0,
            cost: 0.0,
            pred,
            pred2,
            milestone: true,
            qty: 0.0,
            unit_th: "",
            unit_en: "",
            res_idx: None,
            crew: 0.0,
        }
    }
}

struct MetaSpec {
    title_th: &'static str,
    title_en: &'static str,
    owner_th: &'static str,
    owner_en: &'static str,
    contractor_th: &'static str,
    contractor_en: &'static str,
    consultant_th: &'static str,
    consultant_en: &'static str,
    location_th: &'static str,
    location_en: &'static str,
    manager_th: &'static str,
    manager_en: &'static str,
    advance_pct: f64,
    retention_pct: f64,
    prelim_budget: f64,
    op_pct: f64,
}

/// (th_name, en_name, trade_group, std_rate_per_hr, max_units)
type ResSpec = (&'static str, &'static str, &'static str, f64, f64);

struct ProgressSpec {
    /// Calendar days from project start to Cut-Off Date
    cutoff_days: i64,
    /// Target look-ahead window from Cut-Off Date (days)
    target_offset: i64,
    /// Optional delay injected on a 1-based task row after Baseline 0: (row1, extra_days)
    delay_row: Option<(usize, i64)>,
    /// 1-based rows that are 100% completed
    done_rows: &'static [usize],
    /// In-progress rows: (row1, pct_complete, physical_pct)
    wip_rows: &'static [(usize, u8, u8)],
    /// Number of paid installments from the beginning
    paid_installments: usize,
    /// Make-Ready statuses for upcoming rows: (row1, drawing, material, area, hse)
    /// 0 = Ready, 1 = Waiting, 2 = Blocked
    make_ready: &'static [(usize, u8, u8, u8, u8)],
}

struct VoSpec {
    code: &'static str,
    th: &'static str,
    en: &'static str,
    amount: f64,
    days_impact: i32,
    approved: bool,
    day_offset: i64,
    note_th: &'static str,
    note_en: &'static str,
}

struct RiskSpec {
    th: &'static str,
    en: &'static str,
    category: &'static str,
    prob: u8,
    impact: u8,
    owner_th: &'static str,
    owner_en: &'static str,
    mit_th: &'static str,
    mit_en: &'static str,
    mitigated: bool,
    row1: usize,
}

struct LogSpec {
    days_before_cutoff: i64,
    weather: WeatherKind,
    rain_hrs: f64,
    workers: u32,
    equip: u32,
    done_th: &'static str,
    done_en: &'static str,
    issue_th: &'static str,
    issue_en: &'static str,
}

struct ConstraintSpec {
    code: &'static str,
    zone_th: &'static str,
    zone_en: &'static str,
    issue_th: &'static str,
    issue_en: &'static str,
    owner_th: &'static str,
    owner_en: &'static str,
    days_from_cutoff: i64,
    status: ConstraintStatus,
}

#[allow(clippy::too_many_arguments)]
fn build_rich_template(
    meta: &MetaSpec,
    start: NaiveDate,
    thai: bool,
    rows: &[RowDef],
    resources: &[ResSpec],
    payments: &[(&str, &str, f64, usize)],
    prog: &ProgressSpec,
    vos: &[VoSpec],
    risks: &[RiskSpec],
    logs: &[LogSpec],
    constraints: &[ConstraintSpec],
) -> Project {
    let mut p = Project::new();
    p.tasks.clear();
    p.start = start;
    p.title = if thai { meta.title_th } else { meta.title_en }.into();
    p.owner = if thai { meta.owner_th } else { meta.owner_en }.into();
    p.contractor = if thai { meta.contractor_th } else { meta.contractor_en }.into();
    p.consultant = if thai { meta.consultant_th } else { meta.consultant_en }.into();
    p.location = if thai { meta.location_th } else { meta.location_en }.into();
    p.manager = if thai { meta.manager_th } else { meta.manager_en }.into();

    // Thai construction site default: Mon-Sat
    p.calendar.working_days = [true, true, true, true, true, true, false];
    if thai {
        p.options.currency_symbol = "฿".into();
        p.options.currency_position = 0;
    }

    // 1. Add Resources
    let mut r_uids = Vec::with_capacity(resources.len());
    for &(th, en, grp, rate, max_u) in resources {
        let uid = p.next_res_uid;
        p.next_res_uid += 1;
        let mut r = Resource::new(uid, if thai { th } else { en });
        r.group = grp.into();
        r.std_rate = rate;
        r.max_units = max_u;
        p.resources.push(r);
        r_uids.push(uid);
    }

    // 2. Add Tasks with WBS, Predecessors, BOQ & Resource Assignments
    let mpd = p.calendar.minutes_per_day().max(1);
    let mut uids = Vec::with_capacity(rows.len());
    for r in rows {
        let mut t = p.new_task(if thai { r.th } else { r.en });
        t.outline_level = r.level;
        t.set_duration_minutes((r.days * mpd as f64).round() as i64, crate::model::DurUnit::Days, false, mpd);
        t.milestone = r.milestone;
        t.fixed_cost = r.cost;
        if r.qty > 0.0 {
            t.boq_qty = r.qty;
            t.boq_unit = if thai { r.unit_th } else { r.unit_en }.into();
            t.boq_unit_price = r.cost / r.qty;
        }
        if let Some(ri) = r.res_idx {
            if let Some(&ruid) = r_uids.get(ri) {
                t.assignments.push(Assignment {
                    res_uid: ruid,
                    units: r.crew.max(1.0),
                    work_min: -1,
                    cost: 0.0,
                });
            }
        }
        if r.pred > 0 && r.pred <= uids.len() {
            t.predecessors.push(Link::new(uids[r.pred - 1], LinkType::FS));
        }
        if r.pred2 > 0 && r.pred2 <= uids.len() {
            t.predecessors.push(Link::new(uids[r.pred2 - 1], LinkType::FS));
        }
        uids.push(t.uid);
        p.tasks.push(t);
    }
    let _ = crate::schedule::schedule(&mut p);

    // 3. Save Baseline 0 across all tasks
    let saved_at = start.and_hms_opt(8, 0, 0).unwrap();
    for t in &mut p.tasks {
        let bs = t.start_dt.or_else(|| Some(t.start.and_hms_opt(8, 0, 0).unwrap()));
        let bf = t.finish_dt.or_else(|| Some(t.finish.and_hms_opt(17, 0, 0).unwrap()));
        t.set_baseline(Baseline {
            number: 0,
            start: bs,
            finish: bf,
            dur_min: Some(t.dur_min),
            work_min: Some(t.work_min),
            cost: Some(t.cost),
            ..Default::default()
        });
    }
    p.baseline_saved.push((0, saved_at));

    // 4. Apply realistic mid-project schedule variance + Cut-Off / Target dates + Progress
    if let Some((row1, extra_days)) = prog.delay_row {
        if row1 > 0 && row1 <= p.tasks.len() {
            let t = &mut p.tasks[row1 - 1];
            t.dur_min += extra_days * mpd;
            t.duration += extra_days as i32;
        }
        let _ = crate::schedule::schedule(&mut p);
    }

    let cut_off = start + Duration::days(prog.cutoff_days);
    p.status_date = Some(cut_off);
    p.target_date = Some(cut_off + Duration::days(prog.target_offset));

    for &row1 in prog.done_rows {
        if row1 > 0 && row1 <= p.tasks.len() {
            p.tasks[row1 - 1].percent_complete = 100;
            p.tasks[row1 - 1].physical_percent = 100;
        }
    }
    for &(row1, pct, phys) in prog.wip_rows {
        if row1 > 0 && row1 <= p.tasks.len() {
            p.tasks[row1 - 1].percent_complete = pct;
            p.tasks[row1 - 1].physical_percent = phys;
        }
    }
    let _ = crate::schedule::schedule(&mut p);

    // 5. Payment Schedule (Thai contract standard: VAT 7%, WHT 3%, Advance, Retention)
    let total_cost: f64 = rows.iter().map(|r| r.cost).sum();
    p.payments = PaymentPlan {
        contract_value: total_cost,
        vat_pct: 7.0,
        wht_pct: 3.0,
        advance_pct: meta.advance_pct,
        retention_pct: meta.retention_pct,
        items: payments
            .iter()
            .enumerate()
            .map(|(idx, (th, en, pct, row1))| Payment {
                name: if thai { *th } else { *en }.into(),
                percent: *pct,
                task_uid: (*row1 > 0 && *row1 <= uids.len()).then(|| uids[*row1 - 1]),
                paid: idx < prog.paid_installments,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };

    // 6. Variation Orders
    for (idx, v) in vos.iter().enumerate() {
        p.variations.push(VariationOrder {
            id: (idx + 1) as u32,
            code: v.code.into(),
            title: if thai { v.th } else { v.en }.into(),
            amount: v.amount,
            days_impact: v.days_impact,
            status: if v.approved { VoStatus::Approved } else { VoStatus::Proposed },
            date: Some(start + Duration::days(v.day_offset)),
            note: if thai { v.note_th } else { v.note_en }.into(),
        });
    }

    // 7. Risk Register
    for (idx, r) in risks.iter().enumerate() {
        let task_uid = (r.row1 > 0 && r.row1 <= uids.len()).then(|| uids[r.row1 - 1]);
        p.risks.push(RiskItem {
            id: (idx + 1) as u32,
            title: if thai { r.th } else { r.en }.into(),
            category: r.category.into(),
            probability: r.prob,
            impact: r.impact,
            owner: if thai { r.owner_th } else { r.owner_en }.into(),
            mitigation: if thai { r.mit_th } else { r.mit_en }.into(),
            status: if r.mitigated { RiskStatus::Mitigated } else { RiskStatus::Open },
            task_uid,
        });
    }

    // 8. Daily Site Logs
    for (idx, l) in logs.iter().enumerate() {
        p.site_logs.push(SiteLogEntry {
            id: (idx + 1) as u32,
            date: cut_off - Duration::days(l.days_before_cutoff),
            weather: l.weather,
            rain_delay_hours: l.rain_hrs,
            workers_count: l.workers,
            equipment_count: l.equip,
            work_done: if thai { l.done_th } else { l.done_en }.into(),
            issues: if thai { l.issue_th } else { l.issue_en }.into(),
        });
    }

    // 9. Make-Ready Checks (Sheet 4/4)
    for &(row1, drawing, material, area, hse) in prog.make_ready {
        if row1 > 0 && row1 <= uids.len() {
            p.make_ready.insert(
                uids[row1 - 1],
                MakeReadyCheck {
                    drawing,
                    material,
                    area,
                    hse,
                },
            );
        }
    }

    // 10. Last Planner Constraint & Action Log (Sheet 4/4)
    for c in constraints {
        let due = cut_off + Duration::days(c.days_from_cutoff);
        p.constraints.push(ConstraintItem {
            code: c.code.into(),
            zone: if thai { c.zone_th } else { c.zone_en }.into(),
            issue: if thai { c.issue_th } else { c.issue_en }.into(),
            owner: if thai { c.owner_th } else { c.owner_en }.into(),
            due_date: due.format("%d/%m/%Y").to_string(),
            status: c.status,
        });
    }

    // 11. Forecast Worksheet
    p.forecast.prelim_budget = meta.prelim_budget;
    p.forecast.op_pct = meta.op_pct;
    p.forecast.vat_pct = 7.0;
    p.forecast.show_scurve = true;
    crate::forecast::sync_from_payments(&mut p);

    // 12. Save Baseline 1 (Rev.1 / Catch-up Plan at Cut-Off Date) so Multi-Baseline Compare works immediately
    let rev1_at = cut_off.and_hms_opt(17, 0, 0).unwrap();
    for t in &mut p.tasks {
        let bs = t.start_dt.or_else(|| Some(t.start.and_hms_opt(8, 0, 0).unwrap()));
        // Simulate a slight 1-2 day catch-up compression on remaining unstarted tasks in Rev.1
        let catchup_fin = if t.percent_complete == 0 && !t.is_summary && !t.is_milestone() && t.dur_min > mpd * 4 {
            Some((t.finish - Duration::days(2)).and_hms_opt(17, 0, 0).unwrap())
        } else {
            t.finish_dt.or_else(|| Some(t.finish.and_hms_opt(17, 0, 0).unwrap()))
        };
        t.set_baseline(Baseline {
            number: 1,
            start: bs,
            finish: catchup_fin,
            dur_min: Some(t.dur_min),
            work_min: Some(t.work_min),
            cost: Some(t.cost),
            ..Default::default()
        });
    }
    p.baseline_saved.push((1, rev1_at));

    // 13. Populate realistic Shop Drawing / Material / Method Statement Submittals linked to key leaf tasks
    populate_template_submittals(&mut p, cut_off, thai);

    p
}

fn populate_template_submittals(p: &mut Project, cut_off: NaiveDate, thai: bool) {
    use crate::model::{SubmittalItem, SubmittalKind, SubmittalStatus};
    let leaf_uids: Vec<(u32, String)> = p
        .tasks
        .iter()
        .filter(|t| t.active && !t.is_summary && !t.is_milestone())
        .map(|t| (t.uid, t.name.clone()))
        .collect();
    if leaf_uids.is_empty() {
        return;
    }
    let pick = |idx: usize| -> (Option<u32>, String) {
        let clamped = idx.min(leaf_uids.len() - 1);
        (Some(leaf_uids[clamped].0), leaf_uids[clamped].1.clone())
    };
    let (u0, n0) = pick(1);
    let (u1, n1) = pick(leaf_uids.len() / 3);
    let (u2, n2) = pick(leaf_uids.len() / 2);
    let (u3, n3) = pick((leaf_uids.len() * 2) / 3);
    let (u4, n4) = pick(leaf_uids.len().saturating_sub(2));

    let specs = [
        (
            "SUB-001",
            SubmittalKind::MethodStatement,
            "STR",
            if thai { format!("ขั้นตอนการทำงานและแผนความปลอดภัย: {n0}") } else { format!("Method Statement & HSE Plan: {n0}") },
            (cut_off - Duration::days(14)).format("%d/%m/%Y").to_string(),
            SubmittalStatus::Approved,
            u0,
        ),
        (
            "SUB-002",
            SubmittalKind::ShopDrawing,
            "STR",
            if thai { format!("แบบขยาย Shop Drawing: {n1}") } else { format!("Shop Drawing Rev.01: {n1}") },
            (cut_off - Duration::days(3)).format("%d/%m/%Y").to_string(),
            SubmittalStatus::ApprovedWithComment,
            u1,
        ),
        (
            "SUB-003",
            SubmittalKind::Material,
            "ARCH",
            if thai { format!("ขออนุมัติตัวอย่างวัสดุและสเปก: {n2}") } else { format!("Material Sample & Spec Approval: {n2}") },
            (cut_off + Duration::days(5)).format("%d/%m/%Y").to_string(),
            SubmittalStatus::Submitted,
            u2,
        ),
        (
            "SUB-004",
            SubmittalKind::ShopDrawing,
            "MEP",
            if thai { format!("แบบรวมระบบ Combined MEP Drawing: {n3}") } else { format!("Combined MEP Shop Drawing: {n3}") },
            (cut_off + Duration::days(9)).format("%d/%m/%Y").to_string(),
            SubmittalStatus::ReviseResubmit,
            u3,
        ),
        (
            "SUB-005",
            SubmittalKind::Material,
            "FIN",
            if thai { format!("ขออนุมัติวัสดุตกแต่งและอุปกรณ์หลัก: {n4}") } else { format!("Finishing & Equipment Submittal: {n4}") },
            (cut_off + Duration::days(18)).format("%d/%m/%Y").to_string(),
            SubmittalStatus::Draft,
            u4,
        ),
    ];

    for (code, kind, disc, title, due, status, task_uid) in specs {
        p.submittals.push(SubmittalItem {
            code: code.into(),
            kind,
            title,
            discipline: disc.into(),
            due_date: due,
            status,
            task_uid,
            note: String::new(),
        });
    }
}

pub fn build_template(id: u8, start: NaiveDate, thai: bool) -> Option<Project> {
    match id {
        // =====================================================================
        // 10: บ้านพักอาศัย 2 ชั้น (2-Story Residential House) ~5.15 ล้านบาท
        // =====================================================================
        10 => {
            let meta = MetaSpec {
                title_th: "โครงการก่อสร้างบ้านพักอาศัย คสล. 2 ชั้น (240 ตร.ม.)",
                title_en: "2-Story RC Residential House (240 sq.m.)",
                owner_th: "คุณสมชาย ใจดี (เจ้าของโครงการ)",
                owner_en: "Mr. Somchai Jaidee (Owner)",
                contractor_th: "บจก. บิลด์สมาร์ท คอนสตรัคชั่น",
                contractor_en: "BuildSmart Construction Co., Ltd.",
                consultant_th: "บจก. สยาม เอ็นจิเนียริ่ง คอนซัลแตนท์",
                consultant_en: "Siam Engineering Consultant",
                location_th: "อ.บางใหญ่ จ.นนทบุรี",
                location_en: "Bang Yai, Nonthaburi, Thailand",
                manager_th: "วิศวกร วิชัย",
                manager_en: "Eng. Wichai",
                advance_pct: 10.0,
                retention_pct: 5.0,
                prelim_budget: 220_000.0,
                op_pct: 10.0,
            };
            let res: &[ResSpec] = &[
                ("ทีมฐานรากและเสาเข็ม", "Foundation & Piling Crew", "Civil", 400.0, 6.0),
                ("ทีมโครงสร้าง คสล.", "RC Structure Crew", "Structure", 550.0, 10.0),
                ("ทีมสถาปัตย์และก่อฉาบ", "Masonry & Arch Crew", "Arch", 500.0, 10.0),
                ("ทีมงานระบบไฟฟ้า-ประปา", "MEP Systems Crew", "MEP", 650.0, 6.0),
                ("ทีมตกแต่งและทาสี", "Finishing & Paint Crew", "Finishing", 520.0, 8.0),
            ];
            let rows = [
                // 1
                RowDef::summary("1. งานเตรียมพื้นที่และฐานราก", "1. Site Prep & Foundation"),
                // 2
                RowDef::task("เคลียร์พื้นที่ ล้อมรั้วชั่วคราว และวางผัง", "Site clearing, hoarding & survey", 5.0, 85_000.0, 0, 1.0, "งาน", "LS", 0, 4.0),
                // 3
                RowDef::task("ตอก/เจาะเสาเข็ม คสล. 28 ต้น และทดสอบ Seismic", "Piling (28 piles) & Seismic test", 10.0, 390_000.0, 2, 28.0, "ต้น", "Piles", 0, 6.0),
                // 4
                RowDef::task("ขุดดิน ทำฐานราก ตอม่อ และคานคอดิน", "Excavation, footings & ground beams", 12.0, 340_000.0, 3, 42.0, "ลบ.ม.", "cu.m.", 1, 8.0),
                // 5
                RowDef::milestone("แล้วเสร็จงานฐานรากและคานคอดิน (งวด 1)", "Foundation & Ground Beam Complete (M1)", 4, 0),
                // 6
                RowDef::summary("2. งานโครงสร้าง คสล. และหลังคา", "2. RC Structure & Roof"),
                // 7
                RowDef::task("เทพื้นชั้น 1 และหล่อเสา-คาน-พื้นชั้น 2", "1F slab & 2F columns/beams/slab", 20.0, 680_000.0, 5, 135.0, "ตร.ม.", "sq.m.", 1, 10.0),
                // 8
                RowDef::task("หล่อเสาชั้น 2 คานอะเส และบันได คสล.", "2F columns, roof beams & RC stair", 16.0, 540_000.0, 7, 120.0, "ตร.ม.", "sq.m.", 1, 10.0),
                // 9
                RowDef::task("ติดตั้งโครงหลังคาเหล็กสำเร็จรูปและมุงกระเบื้อง", "Steel roof truss & tile roofing", 14.0, 460_000.0, 8, 175.0, "ตร.ม.", "sq.m.", 1, 8.0),
                // 10
                RowDef::milestone("แล้วเสร็จโครงสร้างและมุงหลังคา (งวด 2)", "Structure & Roof Complete (M2)", 9, 0),
                // 11
                RowDef::summary("3. งานสถาปัตยกรรมและงานระบบ MEP", "3. Architecture & MEP"),
                // 12
                RowDef::task("ก่อผนังอิฐมวลเบา ทับหลัง และเอ็น คสล.", "AAC block masonry & lintels", 16.0, 320_000.0, 10, 340.0, "ตร.ม.", "sq.m.", 2, 8.0),
                // 13
                RowDef::task("เดินท่อร้อยสายไฟ ท่อประปา-น้ำทิ้ง และบ่อบำบัด", "Electrical conduit, plumbing & septic", 15.0, 410_000.0, 10, 1.0, "ระบบ", "Sys", 3, 6.0),
                // 14
                RowDef::task2("ฉาบปูนผนังภายใน-ภายนอก และเทปรับระดับพื้น", "Internal/external plastering & screed", 16.0, 295_000.0, 12, 13, 680.0, "ตร.ม.", "sq.m.", 2, 10.0),
                // 15
                RowDef::milestone("แล้วเสร็จก่อฉาบและงานระบบฝังผนัง (งวด 3)", "Masonry & MEP Rough-in Complete (M3)", 14, 0),
                // 16
                RowDef::summary("4. งานตกแต่งภายใน ภายนอก และส่งมอบ", "4. Finishing & Handover"),
                // 17
                RowDef::task("งานฝ้าเพดานยิปซั่ม ปูกระเบื้องพื้น-ห้องน้ำ", "Gypsum ceiling & floor/wall tiling", 18.0, 560_000.0, 15, 290.0, "ตร.ม.", "sq.m.", 4, 8.0),
                // 18
                RowDef::task("ติดตั้งประตู-หน้าต่างอลูมิเนียม และราวบันได", "Aluminum doors/windows & railings", 12.0, 380_000.0, 15, 22.0, "ชุด", "Sets", 2, 5.0),
                // 19
                RowDef::task2("ทาสีรองพื้น-สีจริง ติดตั้งสุขภัณฑ์ และดวงโคม", "Painting, sanitary ware & lighting", 14.0, 390_000.0, 17, 18, 1.0, "งาน", "LS", 4, 8.0),
                // 20
                RowDef::milestone("แล้วเสร็จงานตกแต่ง (งวด 4)", "Finishing Complete (M4)", 19, 0),
                // 21
                RowDef::task("งานรั้ว ลานจอดรถ ตรวจรับ Defect และส่งมอบ", "Fence, driveway, defect & handover", 10.0, 300_000.0, 20, 1.0, "งาน", "LS", 2, 6.0),
                // 22
                RowDef::milestone("ส่งมอบบ้านแล้วเสร็จ 100% (งวด 5)", "Final Handover 100% (M5)", 21, 0),
            ];
            let pays = [
                ("งวดที่ 1: ฐานรากและคานคอดิน", "Installment 1: Foundation", 15.0, 5),
                ("งวดที่ 2: โครงสร้างและมุงหลังคา", "Installment 2: Structure & Roof", 30.0, 10),
                ("งวดที่ 3: ก่อฉาบและงานระบบ", "Installment 3: Masonry & MEP", 20.0, 15),
                ("งวดที่ 4: งานตกแต่งและสุขภัณฑ์", "Installment 4: Finishing", 25.0, 20),
                ("งวดที่ 5: เก็บงานและส่งมอบ 100%", "Installment 5: Final Handover", 10.0, 22),
            ];
            let prog = ProgressSpec {
                cutoff_days: 42,
                target_offset: 21,
                delay_row: Some((7, 4)),
                done_rows: &[2, 3, 4, 5],
                wip_rows: &[(7, 65, 60), (8, 15, 15)],
                paid_installments: 1,
                make_ready: &[
                    (7, 0, 0, 0, 0),
                    (8, 0, 1, 0, 0),
                    (9, 1, 2, 1, 0),
                    (12, 0, 1, 1, 0),
                ],
            };
            let vos = [
                VoSpec {
                    code: "VO-001",
                    th: "ขยายระเบียงชั้น 2 และเพิ่มกันสาดเหล็ก",
                    en: "2nd Floor Balcony Extension & Steel Canopy",
                    amount: 185_000.0,
                    days_impact: 4,
                    approved: true,
                    day_offset: 28,
                    note_th: "เจ้าของบ้านอนุมัติแบบปรับปรุง Rev.02",
                    note_en: "Owner approved revised drawing Rev.02",
                },
                VoSpec {
                    code: "VO-002",
                    th: "อัปเกรดกระเบื้องแกรนิตโต้และชุดครัวบิวท์อิน",
                    en: "Granito Tile & Built-In Kitchen Upgrade",
                    amount: 95_000.0,
                    days_impact: 0,
                    approved: false,
                    day_offset: 40,
                    note_th: "อยู่ระหว่างเสนอราคาขออนุมัติ",
                    note_en: "Pending owner quotation approval",
                },
            ];
            let risks = [
                RiskSpec {
                    th: "ฝนตกหนักช่วงเทคอนกรีตพื้นชั้น 2",
                    en: "Heavy rain during 2F slab concrete pour",
                    category: "Weather",
                    prob: 4,
                    impact: 4,
                    owner_th: "โฟร์แมนโครงสร้าง",
                    owner_en: "Structure Foreman",
                    mit_th: "เตรียมผ้าใบคลุมและนัดรถปูนช่วงเช้า 07:30 น.",
                    mit_en: "Prepare tarps & schedule morning concrete delivery",
                    mitigated: false,
                    row1: 7,
                },
                RiskSpec {
                    th: "กระเบื้องหลังคารุ่นที่เลือกขาดสต็อกชั่วคราว",
                    en: "Selected roof tile model temporarily out of stock",
                    category: "Supply",
                    prob: 3,
                    impact: 4,
                    owner_th: "ฝ่ายจัดซื้อ",
                    owner_en: "Procurement",
                    mit_th: "สั่งจองล่วงหน้า 3 สัปดาห์พร้อมวางมัดจำ",
                    mit_en: "Pre-order 3 weeks ahead with deposit",
                    mitigated: false,
                    row1: 9,
                },
                RiskSpec {
                    th: "รอ กฟน. อนุมัติติดตั้งมิเตอร์ไฟฟ้าถาวร",
                    en: "MEA permanent electrical meter approval delay",
                    category: "Permit",
                    prob: 2,
                    impact: 3,
                    owner_th: "วิศวกรระบบ MEP",
                    owner_en: "MEP Engineer",
                    mit_th: "ยื่นเอกสารล่วงหน้า 45 วันก่อนวันส่งมอบ",
                    mit_en: "Submit MEA application 45 days before handover",
                    mitigated: true,
                    row1: 13,
                },
            ];
            let logs = [
                LogSpec {
                    days_before_cutoff: 2,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 14,
                    equip: 2,
                    done_th: "ผูกเหล็กคานชั้น 2 ครบ 85% และตั้งค้ำยันพื้น",
                    done_en: "2F beam rebar 85% & slab shoring complete",
                    issue_th: "",
                    issue_en: "",
                },
                LogSpec {
                    days_before_cutoff: 1,
                    weather: WeatherKind::HeavyRain,
                    rain_hrs: 3.5,
                    workers: 12,
                    equip: 2,
                    done_th: "ตรวจระดับท้องคานและสูบน้ำขังรอบบ้าน",
                    done_en: "Beam soffit level check & site dewatering",
                    issue_th: "ฝนตกหนักช่วงบ่าย เลื่อนเทปูนเป็นเช้าวันถัดไป",
                    issue_en: "Afternoon heavy rain postponed concrete pour",
                },
                LogSpec {
                    days_before_cutoff: 0,
                    weather: WeatherKind::Cloudy,
                    rain_hrs: 0.0,
                    workers: 16,
                    equip: 3,
                    done_th: "เทคอนกรีตพื้นและคานชั้น 2 (28 ลบ.ม.) เก็บลูกปูน 6 ก้อน",
                    done_en: "Poured 2F slab & beams (28 cu.m.), 6 cylinder samples",
                    issue_th: "",
                    issue_en: "",
                },
            ];
            let constraints = [
                ConstraintSpec {
                    code: "C-01",
                    zone_th: "หลังคา",
                    zone_en: "Roof",
                    issue_th: "รอเจ้าของบ้านยืนยันสีกระเบื้องหลังคาเพื่อสั่งผลิต",
                    issue_en: "Waiting owner confirmation on roof tile color",
                    owner_th: "วิศวกร วิชัย",
                    owner_en: "Eng. Wichai",
                    days_from_cutoff: 4,
                    status: ConstraintStatus::Urgent,
                },
                ConstraintSpec {
                    code: "C-02",
                    zone_th: "ชั้น 2",
                    zone_en: "2nd Floor",
                    issue_th: "ตรวจสอบ Shop Drawing แนวท่อห้องน้ำชั้น 2 ก่อนวาง Sleeve",
                    issue_en: "Verify 2F bathroom pipe sleeve shop drawing",
                    owner_th: "วิศวกร MEP",
                    owner_en: "MEP Engineer",
                    days_from_cutoff: 7,
                    status: ConstraintStatus::InProgress,
                },
                ConstraintSpec {
                    code: "C-03",
                    zone_th: "งานระบบ",
                    zone_en: "MEP",
                    issue_th: "สั่งซื้อถังบำบัดน้ำเสีย 1,600 ลิตร เข้าหน้างาน",
                    issue_en: "Procure 1,600L septic tank to site",
                    owner_th: "ฝ่ายจัดซื้อ",
                    owner_en: "Procurement",
                    days_from_cutoff: 12,
                    status: ConstraintStatus::Action,
                },
            ];
            Some(build_rich_template(&meta, start, thai, &rows, res, &pays, &prog, &vos, &risks, &logs, &constraints))
        }

        // =====================================================================
        // 11: อาคารสำนักงาน 4 ชั้น (4-Story Office Building) ~24.8 ล้านบาท
        // =====================================================================
        11 => {
            let meta = MetaSpec {
                title_th: "โครงการก่อสร้างอาคารสำนักงาน คสล. 4 ชั้น (1,450 ตร.ม.)",
                title_en: "4-Story RC Office Building (1,450 sq.m.)",
                owner_th: "บจก. สยามเทค โฮลดิ้งส์",
                owner_en: "SiamTech Holdings Co., Ltd.",
                contractor_th: "บจก. เนรมิต วิศวกรรมและก่อสร้าง",
                contractor_en: "Neramit Engineering & Construction",
                consultant_th: "บจก. ไทย พีเอ็ม คอนซัลแตนท์",
                consultant_en: "Thai PM Consultant Co., Ltd.",
                location_th: "เขตลาดกระบัง กรุงเทพมหานคร",
                location_en: "Lat Krabang, Bangkok, Thailand",
                manager_th: "วศ. ธนพล (PM)",
                manager_en: "Eng. Thanapol (PM)",
                advance_pct: 15.0,
                retention_pct: 5.0,
                prelim_budget: 1_250_000.0,
                op_pct: 12.0,
            };
            let res: &[ResSpec] = &[
                ("ทีมเสาเข็มเจาะและโยธา", "Bored Piling & Civil Crew", "Civil", 480.0, 14.0),
                ("ทีมโครงสร้าง คสล.", "RC Structure Crew", "Structure", 580.0, 24.0),
                ("ทีมสถาปัตย์และฟาซาด", "Architecture & Facade Crew", "Arch", 540.0, 20.0),
                ("ทีมงานระบบ MEP & ลิฟต์", "MEP & Elevator Crew", "MEP", 720.0, 18.0),
                ("ทีมตกแต่งและทดสอบระบบ", "Finishing & T&C Crew", "Finishing", 600.0, 16.0),
            ];
            let rows = [
                // 1
                RowDef::summary("1. งานเตรียมการ เสาเข็มเจาะ และฐานราก", "1. Mobilization, Bored Piling & Foundation"),
                // 2
                RowDef::task("ล้อมรั้วเมทัลชีท สำนักงานสนาม และระบบไฟฟ้าชั่วคราว", "Site hoarding, office & temp power", 8.0, 320_000.0, 0, 1.0, "งาน", "LS", 0, 8.0),
                // 3
                RowDef::task("งานเสาเข็มเจาะ Ø0.60 ม. ลึก 21 ม. (48 ต้น) + Dynamic Load Test", "Bored piling Ø0.60m x 21m (48 piles)", 24.0, 2_850_000.0, 2, 48.0, "ต้น", "Piles", 0, 12.0),
                // 4
                RowDef::task("ขุดดิน สกัดหัวเข็ม ทำฐานราก ตอม่อ และคานคอดิน", "Excavation, pile caps & ground beams", 18.0, 1_650_000.0, 3, 210.0, "ลบ.ม.", "cu.m.", 1, 18.0),
                // 5
                RowDef::milestone("แล้วเสร็จงานฐานรากและคานคอดิน (งวด 1)", "Foundation Complete (M1)", 4, 0),
                // 6
                RowDef::summary("2. งานโครงสร้างอาคาร 4 ชั้น และดาดฟ้า", "2. 4-Story RC Structure & Roof Deck"),
                // 7
                RowDef::task("โครงสร้างเสา-คาน-พื้น ชั้น 1 และชั้น 2", "Floors 1-2 columns, beams & slabs", 28.0, 3_400_000.0, 5, 720.0, "ตร.ม.", "sq.m.", 1, 24.0),
                // 8
                RowDef::task("โครงสร้างเสา-คาน-พื้น ชั้น 3 และชั้น 4", "Floors 3-4 columns, beams & slabs", 28.0, 3_350_000.0, 7, 730.0, "ตร.ม.", "sq.m.", 1, 24.0),
                // 9
                RowDef::task("โครงสร้างดาดฟ้า ปล่องลิฟต์ และกันซึมดาดฟ้า", "Roof slab, lift shaft & waterproofing", 16.0, 1_280_000.0, 8, 380.0, "ตร.ม.", "sq.m.", 1, 16.0),
                // 10
                RowDef::milestone("แล้วเสร็จโครงสร้างอาคาร Top-Out (งวด 2)", "Structure Top-Out (M2)", 9, 0),
                // 11
                RowDef::summary("3. งานสถาปัตยกรรมและเปลือกอาคาร (Facade)", "3. Architecture & Building Envelope"),
                // 12
                RowDef::task("ก่อผนังอิฐมวลเบาและฉาบปูน ชั้น 1-4", "AAC block masonry & plastering 1F-4F", 26.0, 1_850_000.0, 8, 1_650.0, "ตร.ม.", "sq.m.", 2, 18.0),
                // 13
                RowDef::task("ติดตั้งกระจกอลูมิเนียม Curtain Wall และแผง Facade", "Aluminum Curtain Wall & Facade cladding", 28.0, 2_750_000.0, 10, 460.0, "ตร.ม.", "sq.m.", 2, 14.0),
                // 14
                RowDef::milestone("แล้วเสร็จผนังและฟาซาดปิดอาคาร (งวด 3)", "Building Envelope Closed (M3)", 12, 13),
                // 15
                RowDef::summary("4. งานระบบ MEP (ไฟฟ้า แอร์ ดับเพลิง) และลิฟต์", "4. MEP Systems & Passenger Elevator"),
                // 16
                RowDef::task("ติดตั้งตู้ MDB หม้อแปลง และระบบไฟฟ้า-สื่อสาร ชั้น 1-4", "MDB, transformer, electrical & ELV", 28.0, 2_150_000.0, 10, 1.0, "ระบบ", "Sys", 3, 14.0),
                // 17
                RowDef::task("ติดตั้งระบบปรับอากาศ VRF สุขาภิบาล และดับเพลิง Sprinkler", "VRF HVAC, plumbing & fire sprinkler", 28.0, 2_350_000.0, 10, 1.0, "ระบบ", "Sys", 3, 16.0),
                // 18
                RowDef::task("ติดตั้งลิฟต์โดยสาร 1,000 กก. (4 จุดจอด)", "Passenger elevator installation (4 stops)", 22.0, 1_450_000.0, 10, 1.0, "ชุด", "Unit", 3, 6.0),
                // 19
                RowDef::milestone("แล้วเสร็จงานระบบหลักและลิฟต์ (งวด 4)", "MEP & Elevator Complete (M4)", 16, 17),
                // 20
                RowDef::summary("5. งานตกแต่งภายใน ภายนอก T&C และส่งมอบ", "5. Finishing, T&C & Handover"),
                // 21
                RowDef::task2("งานฝ้าเพดาน พื้นกระเบื้อง/พรม ทาสี และสุขภัณฑ์", "Ceiling, flooring, painting & sanitary", 24.0, 1_950_000.0, 14, 19, 1_450.0, "ตร.ม.", "sq.m.", 4, 16.0),
                // 22
                RowDef::milestone("แล้วเสร็จงานตกแต่งภายใน (งวด 5)", "Interior Finishing Complete (M5)", 21, 0),
                // 23
                RowDef::task2("Testing & Commissioning ระบบอาคาร ลานจอดรถ และส่งมอบ", "Building T&C, parking lot & handover", 14.0, 720_000.0, 22, 18, 1.0, "งาน", "LS", 4, 10.0),
                // 24
                RowDef::milestone("ตรวจรับและส่งมอบอาคาร 100% (งวด 6)", "Final Handover 100% (M6)", 23, 0),
            ];
            let pays = [
                ("งวดที่ 1: เสาเข็มเจาะและฐานราก", "Installment 1: Piling & Foundation", 15.0, 5),
                ("งวดที่ 2: โครงสร้าง 4 ชั้นและดาดฟ้า", "Installment 2: 4F Structure", 25.0, 10),
                ("งวดที่ 3: ผนังและฟาซาด", "Installment 3: Masonry & Facade", 15.0, 14),
                ("งวดที่ 4: งานระบบ MEP และลิฟต์", "Installment 4: MEP & Elevator", 20.0, 19),
                ("งวดที่ 5: งานตกแต่งภายใน", "Installment 5: Interior Finishing", 15.0, 22),
                ("งวดที่ 6: T&C และส่งมอบ 100%", "Installment 6: T&C & Handover", 10.0, 24),
            ];
            let prog = ProgressSpec {
                cutoff_days: 78,
                target_offset: 21,
                delay_row: Some((7, 5)),
                done_rows: &[2, 3, 4, 5],
                wip_rows: &[(7, 80, 75), (8, 10, 10)],
                paid_installments: 1,
                make_ready: &[
                    (7, 0, 0, 0, 0),
                    (8, 0, 0, 1, 0),
                    (12, 0, 1, 1, 0),
                    (13, 2, 1, 1, 1),
                    (16, 1, 2, 1, 0),
                ],
            };
            let vos = [
                VoSpec {
                    code: "VO-001",
                    th: "เพิ่มจุดชาร์จรถไฟฟ้า EV Charger 4 จุด บริเวณลานจอดรถ",
                    en: "Add 4 EV Charger Stations at Parking Area",
                    amount: 420_000.0,
                    days_impact: 3,
                    approved: true,
                    day_offset: 45,
                    note_th: "อนุมัติตามมติประชุม Site Meeting #08",
                    note_en: "Approved per Site Meeting #08 minutes",
                },
                VoSpec {
                    code: "VO-002",
                    th: "เปลี่ยนกระจก Curtain Wall เป็น Low-E Insulated Glass",
                    en: "Upgrade Curtain Wall to Low-E Insulated Glass",
                    amount: 680_000.0,
                    days_impact: 7,
                    approved: false,
                    day_offset: 72,
                    note_th: "รอคอนซัลต์ตรวจสเปกและ Lead Time การผลิต",
                    note_en: "Pending consultant spec & lead-time review",
                },
            ];
            let risks = [
                RiskSpec {
                    th: "Lead Time ตู้ MDB และหม้อแปลงไฟฟ้า 6-8 สัปดาห์",
                    en: "MDB & transformer procurement lead time (6-8 wks)",
                    category: "Supply",
                    prob: 4,
                    impact: 5,
                    owner_th: "วิศวกร MEP",
                    owner_en: "MEP Engineer",
                    mit_th: "เร่งอนุมัติ Shop Drawing และออก PO ภายในสัปดาห์นี้",
                    mit_en: "Expedite Shop Drawing approval & issue PO this week",
                    mitigated: false,
                    row1: 16,
                },
                RiskSpec {
                    th: "พื้นที่หน้างานจำกัด ช่วงติดตั้งนั่งร้าน Curtain Wall",
                    en: "Tight site perimeter during Curtain Wall scaffolding",
                    category: "Safety",
                    prob: 3,
                    impact: 4,
                    owner_th: "จป. วิชาชีพ",
                    owner_en: "Safety Officer",
                    mit_th: "ติดตั้งตาข่ายกันของตกและจัดแผนจราจรรถส่งของ",
                    mit_en: "Install debris netting & delivery traffic plan",
                    mitigated: false,
                    row1: 13,
                },
            ];
            let logs = [
                LogSpec {
                    days_before_cutoff: 2,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 32,
                    equip: 4,
                    done_th: "ตั้งแบบหล่อพื้นชั้น 2 โซน B และผูกเหล็กคานแล้วเสร็จ 90%",
                    done_en: "2F Zone B slab formwork & beam rebar 90%",
                    issue_th: "",
                    issue_en: "",
                },
                LogSpec {
                    days_before_cutoff: 1,
                    weather: WeatherKind::LightRain,
                    rain_hrs: 2.0,
                    workers: 28,
                    equip: 4,
                    done_th: "ตรวจเช็กเหล็กเสริมร่วมกับคอนซัลต์และวาง Sleeve MEP",
                    done_en: "Joint rebar inspection with consultant & MEP sleeves",
                    issue_th: "ฝนตกปรอยๆ ช่วงเย็น หยุดงานเชื่อมเหล็ก 2 ชม.",
                    issue_en: "Light evening rain paused welding for 2 hrs",
                },
                LogSpec {
                    days_before_cutoff: 0,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 36,
                    equip: 5,
                    done_th: "เทคอนกรีตพื้นชั้น 2 โซน B (85 ลบ.ม.) ใช้รถปั๊มบูม",
                    done_en: "Poured 2F Zone B slab (85 cu.m.) with boom pump",
                    issue_th: "",
                    issue_en: "",
                },
            ];
            let constraints = [
                ConstraintSpec {
                    code: "C-01",
                    zone_th: "ฟาซาด",
                    zone_en: "Facade",
                    issue_th: "รอคอนซัลต์อนุมัติ Shop Drawing กระจก Curtain Wall Rev.03",
                    issue_en: "Pending consultant approval on Curtain Wall Shop Drawing Rev.03",
                    owner_th: "สถาปนิกโครงการ",
                    owner_en: "Project Architect",
                    days_from_cutoff: 5,
                    status: ConstraintStatus::Urgent,
                },
                ConstraintSpec {
                    code: "C-02",
                    zone_th: "ห้องไฟฟ้า",
                    zone_en: "MDB Room",
                    issue_th: "สั่งซื้อตู้ MDB และเครื่องปรับอากาศ VRF ล่วงหน้า",
                    issue_en: "Issue PO for MDB panel & VRF HVAC units",
                    owner_th: "ฝ่ายจัดซื้อ",
                    owner_en: "Procurement",
                    days_from_cutoff: 10,
                    status: ConstraintStatus::Action,
                },
                ConstraintSpec {
                    code: "C-03",
                    zone_th: "ชั้น 3",
                    zone_en: "3rd Floor",
                    issue_th: "ตรวจสอบใบรับรองนั่งร้านและ Work Permit งานที่สูง",
                    issue_en: "Inspect scaffolding tags & working-at-height permit",
                    owner_th: "จป. วิชาชีพ",
                    owner_en: "HSE Officer",
                    days_from_cutoff: 3,
                    status: ConstraintStatus::Ready,
                },
            ];
            Some(build_rich_template(&meta, start, thai, &rows, res, &pays, &prog, &vos, &risks, &logs, &constraints))
        }

        // =====================================================================
        // 12: ตกแต่งภายในสำนักงาน (Commercial Interior Fit-Out) ~3.45 ล้านบาท
        // =====================================================================
        12 => {
            let meta = MetaSpec {
                title_th: "โครงการตกแต่งภายในสำนักงาน 350 ตร.ม. (อาคารเกรด A)",
                title_en: "Grade-A Office Interior Fit-Out (350 sq.m.)",
                owner_th: "บจก. นวัตกรรม ดิจิทัล ไทยแลนด์",
                owner_en: "Digital Innovation Thailand Co., Ltd.",
                contractor_th: "บจก. อาร์ตแอนด์บิลด์ อินทีเรีย",
                contractor_en: "Art & Build Interior Co., Ltd.",
                consultant_th: "ฝ่ายบริหารอาคาร (Building Management)",
                consultant_en: "Building Management Office",
                location_th: "ถ.สาทร เขตบางรัก กรุงเทพฯ",
                location_en: "Sathorn Rd, Bangkok, Thailand",
                manager_th: "คุณกิตติ (Interior PM)",
                manager_en: "Khun Kitti (Interior PM)",
                advance_pct: 15.0,
                retention_pct: 5.0,
                prelim_budget: 140_000.0,
                op_pct: 12.0,
            };
            let res: &[ResSpec] = &[
                ("ทีมรื้อถอนและป้องกันพื้นที่", "Demolition & Protection Crew", "Civil", 450.0, 6.0),
                ("ทีมผนังเบาและฝ้าเพดาน", "Drywall & Ceiling Crew", "Arch", 550.0, 10.0),
                ("ทีมระบบไฟฟ้า แอร์ LAN & ดับเพลิง", "MEP, HVAC & Fire Crew", "MEP", 720.0, 10.0),
                ("ทีมเฟอร์นิเจอร์บิวท์อินและกระจก", "Built-in & Glass Crew", "Finishing", 680.0, 10.0),
                ("ทีมพื้น ทาสี และทำความสะอาด", "Flooring, Paint & Clean Crew", "Finishing", 520.0, 8.0),
            ];
            let rows = [
                RowDef::summary("1. ขออนุญาตอาคาร เตรียมพื้นที่ และรื้อถอน", "1. Building Permit, Protection & Demolition"),
                RowDef::task("ยื่นแบบขออนุญาตนิติบุคคลอาคารและวางเงินประกัน", "Building permit submission & deposit", 4.0, 60_000.0, 0, 1.0, "งาน", "LS", 0, 2.0),
                RowDef::task("ป้องกันพื้น-ลิฟต์ขนของ รื้อถอนผนังเดิม (งานกลางคืน)", "Floor/lift protection & night demolition", 5.0, 145_000.0, 2, 350.0, "ตร.ม.", "sq.m.", 0, 6.0),
                RowDef::milestone("พื้นที่พร้อมเริ่มงานตกแต่ง (งวด 1)", "Site Ready for Fit-Out (M1)", 3, 0),
                RowDef::summary("2. งานผนังเบา ฝ้าเพดาน และงานระบบ MEP", "2. Partition, Ceiling & MEP"),
                RowDef::task("ตีผังกั้นผนังเบายิปซั่มกันเสียงและโครงฝ้าเพดาน", "Acoustic drywall & ceiling framing", 10.0, 420_000.0, 4, 350.0, "ตร.ม.", "sq.m.", 1, 8.0),
                RowDef::task("เดินระบบไฟฟ้า แสงสว่าง LAN/CCTV และปรับหัว Sprinkler", "Electrical, lighting, LAN & sprinkler", 11.0, 640_000.0, 4, 1.0, "ระบบ", "Sys", 2, 8.0),
                RowDef::task("ปรับแก้ท่อลมแอร์ VAV และทดสอบแรงดันท่อดับเพลิง", "HVAC ducting & sprinkler pressure test", 8.0, 380_000.0, 4, 1.0, "ระบบ", "Sys", 2, 6.0),
                RowDef::task2("ปิดแผ่นยิปซั่มฝ้าเพดานและฉาบรอยต่อเรียบ", "Close gypsum ceiling & joint taping", 6.0, 195_000.0, 6, 7, 350.0, "ตร.ม.", "sq.m.", 1, 8.0),
                RowDef::milestone("แล้วเสร็จผนัง ฝ้า และงานระบบ (งวด 2)", "Partition, Ceiling & MEP Closed (M2)", 8, 9),
                RowDef::summary("3. งานพื้น กระจกห้องประชุม และเฟอร์นิเจอร์บิวท์อิน", "3. Flooring, Glass & Built-In Furniture"),
                RowDef::task("ปูพื้นพรมแผ่น (Carpet Tile) และกระเบื้องยาง SPC", "Carpet tile & SPC vinyl flooring", 7.0, 360_000.0, 10, 350.0, "ตร.ม.", "sq.m.", 4, 6.0),
                RowDef::task("ติดตั้งผนังกระจก Tempered ห้องประชุมและบานประตู", "Tempered glass partitions & doors", 8.0, 410_000.0, 10, 65.0, "ตร.ม.", "sq.m.", 3, 6.0),
                RowDef::task("ติดตั้งเคาน์เตอร์ต้อนรับ ตู้เอกสาร และ Pantry บิวท์อิน", "Reception counter, cabinets & pantry", 11.0, 690_000.0, 12, 1.0, "ชุด", "Lot", 3, 10.0),
                RowDef::milestone("แล้วเสร็จงานพื้น กระจก และบิวท์อิน (งวด 3)", "Flooring & Built-In Complete (M3)", 13, 14),
                RowDef::summary("4. ทาสี ทดสอบระบบ Big Cleaning และส่งมอบ", "4. Paint, T&C, Deep Clean & Handover"),
                RowDef::task("ทาสีเก็บงาน ติดตั้งโคมไฟ ทดสอบระบบ และ Big Cleaning", "Final paint, fixtures, T&C & deep clean", 6.0, 150_000.0, 15, 1.0, "งาน", "LS", 4, 8.0),
                RowDef::milestone("ส่งมอบพื้นที่สำนักงาน 100% (งวด 4)", "Final Handover 100% (M4)", 17, 0),
            ];
            let pays = [
                ("งวดที่ 1: เตรียมพื้นที่และรื้อถอน", "Installment 1: Site Prep & Demo", 15.0, 4),
                ("งวดที่ 2: ผนัง ฝ้า และงานระบบ", "Installment 2: Ceiling & MEP", 35.0, 10),
                ("งวดที่ 3: งานพื้น กระจก และบิวท์อิน", "Installment 3: Flooring & Built-In", 35.0, 15),
                ("งวดที่ 4: ส่งมอบงาน 100%", "Installment 4: Final Handover", 15.0, 18),
            ];
            let prog = ProgressSpec {
                cutoff_days: 19,
                target_offset: 21,
                delay_row: Some((7, 2)),
                done_rows: &[2, 3, 4],
                wip_rows: &[(6, 70, 65), (7, 50, 45), (8, 40, 40)],
                paid_installments: 1,
                make_ready: &[
                    (6, 0, 0, 0, 0),
                    (7, 0, 0, 0, 1),
                    (12, 0, 1, 1, 0),
                    (13, 1, 2, 1, 0),
                    (14, 0, 1, 1, 0),
                ],
            };
            let vos = [
                VoSpec {
                    code: "VO-001",
                    th: "เพิ่มระบบ Access Control สแกนใบหน้าประตูหลัก",
                    en: "Add Face-Scan Access Control at Main Entrance",
                    amount: 75_000.0,
                    days_impact: 0,
                    approved: true,
                    day_offset: 14,
                    note_th: "สั่งซื้อเครื่องและเดินสายพร้อมระบบ LAN",
                    note_en: "Cabling combined with LAN installation",
                },
            ];
            let risks = [
                RiskSpec {
                    th: "อาคารจำกัดเวลาทำงานเสียงดังได้เฉพาะ 18:00-22:00 น.",
                    en: "Building restricts noisy work to 18:00-22:00 only",
                    category: "Permit",
                    prob: 4,
                    impact: 3,
                    owner_th: "คุณกิตติ (PM)",
                    owner_en: "Khun Kitti (PM)",
                    mit_th: "วางแผนเจาะพุก/ตัดเหล็กเป็นกะกลางคืนทั้งหมด",
                    mit_en: "Schedule all drilling/cutting in night shifts",
                    mitigated: true,
                    row1: 6,
                },
                RiskSpec {
                    th: "กระจก Tempered 12 มม. ต้องรอโรงงานอบ 10 วัน",
                    en: "12mm Tempered glass requires 10-day factory lead time",
                    category: "Supply",
                    prob: 3,
                    impact: 4,
                    owner_th: "โฟร์แมนอินทีเรีย",
                    owner_en: "Interior Foreman",
                    mit_th: "วัดขนาดหน้างานจริงทันทีหลังตั้งโครงผนังเสร็จ",
                    mit_en: "Take final laser measurements right after framing",
                    mitigated: false,
                    row1: 12,
                },
            ];
            let logs = [
                LogSpec {
                    days_before_cutoff: 1,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 18,
                    equip: 2,
                    done_th: "ขึ้นโครงคร่าวผนังเบาห้องประชุม 1-3 และร้อยสายไฟเมน",
                    done_en: "Meeting room drywall framing & main electrical conduit",
                    issue_th: "รอนิติบุคคลอาคารปิดวาล์วน้ำ Sprinkler คืนวันเสาร์",
                    issue_en: "Waiting building mgmt sprinkler drain-down Sat night",
                },
                LogSpec {
                    days_before_cutoff: 0,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 20,
                    equip: 2,
                    done_th: "ติดตั้งท่อลมแอร์ VAV โซนทำงานและทดสอบระบบไฟฉุกเฉิน",
                    done_en: "Installed VAV ducts & tested emergency lighting",
                    issue_th: "",
                    issue_en: "",
                },
            ];
            let constraints = [
                ConstraintSpec {
                    code: "C-01",
                    zone_th: "ห้องประชุม",
                    zone_en: "Meeting Rm",
                    issue_th: "ยืนยันแบบเจาะรูกระจก Tempered และมือจับสแตนเลส",
                    issue_en: "Confirm Tempered glass cutout & handle shop drawing",
                    owner_th: "ดีไซเนอร์",
                    owner_en: "Interior Designer",
                    days_from_cutoff: 3,
                    status: ConstraintStatus::Urgent,
                },
                ConstraintSpec {
                    code: "C-02",
                    zone_th: "ระบบดับเพลิง",
                    zone_en: "Fire System",
                    issue_th: "ขออนุมัติ Work Permit ระบายน้ำท่อ Sprinkler คืนวันเสาร์",
                    issue_en: "Approve Saturday night sprinkler drain-down permit",
                    owner_th: "นิติบุคคลอาคาร",
                    owner_en: "Building Mgmt",
                    days_from_cutoff: 2,
                    status: ConstraintStatus::InProgress,
                },
            ];
            Some(build_rich_template(&meta, start, thai, &rows, res, &pays, &prog, &vos, &risks, &logs, &constraints))
        }

        // =====================================================================
        // 13: ถนน คสล. / แอสฟัลต์ และระบบระบายน้ำ (Road & Drainage) ~13.8 ล้านบาท
        // =====================================================================
        13 => {
            let meta = MetaSpec {
                title_th: "โครงการก่อสร้างถนน คสล. และระบบระบายน้ำ ระยะทาง 1.8 กม.",
                title_en: "RC Road & Stormwater Drainage Construction (1.8 km)",
                owner_th: "เทศบาลตำบลบางพลี (งานราชการ)",
                owner_en: "Bang Phli Subdistrict Municipality",
                contractor_th: "หจก. สุวรรณภูมิ การโยธา",
                contractor_en: "Suvarnabhumi Civil Works LP",
                consultant_th: "คณะกรรมการตรวจรับพัสดุ / ผู้ควบคุมงาน",
                consultant_en: "Inspection Committee & Site Supervisor",
                location_th: "อ.บางพลี จ.สมุทรปราการ",
                location_en: "Bang Phli, Samut Prakan, Thailand",
                manager_th: "วศ. ประสิทธิ์ (ผู้จัดการโครงการ)",
                manager_en: "Eng. Prasit (Project Manager)",
                advance_pct: 15.0,
                retention_pct: 5.0,
                prelim_budget: 520_000.0,
                op_pct: 10.0,
            };
            let res: &[ResSpec] = &[
                ("ทีมสำรวจและงานดิน-เครื่องจักรหนัก", "Survey & Earthwork Crew", "Civil", 520.0, 14.0),
                ("ทีมวางท่อระบายน้ำและบ่อพัก", "Drainage & Manhole Crew", "Civil", 480.0, 16.0),
                ("ทีมชั้นพื้นทางและทดสอบวัสดุ", "Base Course & QA/QC Crew", "Structure", 500.0, 12.0),
                ("ทีมเทผิวจราจร คสล./แอสฟัลต์", "Paving & Concrete Crew", "Structure", 580.0, 18.0),
                ("ทีมจราจรและไฟส่องสว่าง", "Road Furniture & Lighting Crew", "MEP", 550.0, 10.0),
            ];
            let rows = [
                RowDef::summary("1. งานสำรวจ ปักหมุด และเคลียร์พื้นที่", "1. Survey, Traffic Mgmt & Clearing"),
                RowDef::task("สำรวจแนวเส้นทาง ปักหมุดระดับ และติดตั้งป้ายจราจรงานก่อสร้าง", "Route survey, benchmarks & traffic signage", 7.0, 260_000.0, 0, 1.8, "กม.", "km", 0, 6.0),
                RowDef::task("ถางป่าขุดตอ รื้อผิวทางเดิม และขนย้ายวัสดุส่วนเกิน", "Clearing, grubbing & existing pavement removal", 8.0, 420_000.0, 2, 12_600.0, "ตร.ม.", "sq.m.", 0, 10.0),
                RowDef::milestone("แล้วเสร็จงานเตรียมพื้นที่และเบี่ยงจราจร (งวด 1)", "Site Clearing Complete (M1)", 3, 0),
                RowDef::summary("2. งานดินคันทางและระบบระบายน้ำ คสล.", "2. Earthwork & RC Stormwater Drainage"),
                RowDef::task("งานดินตัด-ดินถม บดอัดชั้นคันทาง และทดสอบ Field Density", "Cut/fill, subgrade compaction & FDT", 18.0, 1_450_000.0, 4, 8_400.0, "ลบ.ม.", "cu.m.", 0, 14.0),
                RowDef::task("วางท่อระบายน้ำ คสล. มอก.ชั้น 3 Ø0.80 ม. และบ่อพัก", "RC pipe Ø0.80m Class 3 & manholes", 22.0, 2_650_000.0, 4, 1_800.0, "ม.", "m", 1, 16.0),
                RowDef::milestone("แล้วเสร็จงานดินและท่อระบายน้ำ (งวด 2)", "Earthwork & Drainage Complete (M2)", 6, 7),
                RowDef::summary("3. งานชั้นรองพื้นทางและชั้นพื้นทาง (Subbase & Base)", "3. Subbase & Crushed Rock Base"),
                RowDef::task("ลงลูกรังชั้นรองพื้นทางหนา 20 ซม. บดอัดและทดสอบ CBR", "Laterite subbase 20cm compaction & CBR", 14.0, 1_380_000.0, 8, 2_520.0, "ลบ.ม.", "cu.m.", 2, 12.0),
                RowDef::task("ลงหินคลุกชั้นพื้นทางหนา 15 ซม. บดอัด 95% Modified Proctor", "Crushed rock base 15cm & 95% Proctor", 14.0, 1_620_000.0, 10, 1_890.0, "ลบ.ม.", "cu.m.", 2, 12.0),
                RowDef::milestone("ผ่านการตรวจรับชั้นพื้นทาง (งวด 3)", "Base Course Approved (M3)", 11, 0),
                RowDef::summary("4. งานผิวจราจร คสล. และอำนวยความปลอดภัย", "4. RC Pavement & Road Safety"),
                RowDef::task("ตั้งแบบ วางตะแกรงเหล็ก Wire Mesh และเทผิวทาง คสล. หนา 20 ซม.", "Formwork, wire mesh & 20cm RC paving", 22.0, 4_250_000.0, 12, 12_600.0, "ตร.ม.", "sq.m.", 3, 18.0),
                RowDef::task("ตัดรอยต่อ Joint หยอดยางมะตอย และเจาะ Core Test คอนกรีต", "Saw-cut joints, sealing & core test", 8.0, 420_000.0, 14, 1.8, "กม.", "km", 3, 8.0),
                RowDef::milestone("แล้วเสร็จผิวจราจรและผ่าน Core Test (งวด 4)", "Paving & Core Test Passed (M4)", 15, 0),
                RowDef::task("ตีเส้นจราจรเทอร์โมพลาสติก ป้าย และเสาไฟ LED โซลาร์", "Thermoplastic markings, signs & LED poles", 12.0, 1_350_000.0, 16, 45.0, "ต้น", "Poles", 4, 10.0),
                RowDef::milestone("คณะกรรมการตรวจรับและส่งมอบถนน 100% (งวด 5)", "Final Handover 100% (M5)", 17, 0),
            ];
            let pays = [
                ("งวดที่ 1: สำรวจและเคลียร์พื้นที่", "Installment 1: Clearing", 10.0, 4),
                ("งวดที่ 2: งานดินและท่อระบายน้ำ", "Installment 2: Earthwork & Drainage", 25.0, 8),
                ("งวดที่ 3: ชั้นรองพื้นทางและพื้นทาง", "Installment 3: Subbase & Base", 20.0, 12),
                ("งวดที่ 4: ผิวจราจร คสล. และ Core Test", "Installment 4: RC Paving", 30.0, 16),
                ("งวดที่ 5: งานจราจร ไฟถนน และส่งมอบ", "Installment 5: Handover", 15.0, 18),
            ];
            let prog = ProgressSpec {
                cutoff_days: 38,
                target_offset: 21,
                delay_row: Some((7, 4)),
                done_rows: &[2, 3, 4, 6],
                wip_rows: &[(7, 65, 60)],
                paid_installments: 1,
                make_ready: &[
                    (7, 0, 0, 1, 0),
                    (10, 0, 1, 1, 0),
                    (11, 0, 1, 2, 0),
                ],
            };
            let vos = [
                VoSpec {
                    code: "VO-001",
                    th: "เพิ่มบ่อพักระบายน้ำและรางวีเชื่อมต่อซอยแยก 3 จุด",
                    en: "Add 3 Side-Soi Catch Basins & V-Ditches",
                    amount: 340_000.0,
                    days_impact: 5,
                    approved: true,
                    day_offset: 30,
                    note_th: "อนุมัติแก้ไขสัญญาครั้งที่ 1 ตามหนังสือเทศบาล",
                    note_en: "Approved Contract Amendment #1",
                },
            ];
            let risks = [
                RiskSpec {
                    th: "แนวท่อประปาภูมิภาคและสายไฟใต้ดินกีดขวางแนวขุดวางท่อ",
                    en: "Underground PWA water main conflicts with trench",
                    category: "Utility",
                    prob: 4,
                    impact: 4,
                    owner_th: "วศ. ประสิทธิ์",
                    owner_en: "Eng. Prasit",
                    mit_th: "ขุดเปิดหน้าดินตรวจสอบแนวท่อร่วมกับ กปภ. ล่วงหน้า",
                    mit_en: "Conduct trial pit survey with PWA ahead of trenching",
                    mitigated: false,
                    row1: 7,
                },
                RiskSpec {
                    th: "ฝนตกชุกทำให้ความชื้นดินสูง ไม่ผ่านเกณฑ์บดอัด FDT",
                    en: "Rain raises soil moisture above FDT compaction limit",
                    category: "Weather",
                    prob: 4,
                    impact: 4,
                    owner_th: "วิศวกร QA/QC",
                    owner_en: "QA/QC Engineer",
                    mit_th: "ทำร่องระบายน้ำชั่วคราวและบดอัดปิดผิวทันทีหลังเกลี่ย",
                    mit_en: "Cut temp side drains & seal-roll before rain",
                    mitigated: false,
                    row1: 10,
                },
            ];
            let logs = [
                LogSpec {
                    days_before_cutoff: 1,
                    weather: WeatherKind::LightRain,
                    rain_hrs: 2.5,
                    workers: 26,
                    equip: 6,
                    done_th: "วางท่อ คสล. กม. 0+950 ถึง กม. 1+150 และกลบทรายบดอัด",
                    done_en: "Laid RC pipe Sta. 0+950 to 1+150 & sand bedding",
                    issue_th: "ฝนตกช่วงบ่าย สูบน้ำออกจากร่องท่อ 2 ชม.",
                    issue_en: "Afternoon rain required 2 hrs trench dewatering",
                },
                LogSpec {
                    days_before_cutoff: 0,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 30,
                    equip: 7,
                    done_th: "หล่อบ่อพัก คสล. 4 บ่อ และทดสอบ Field Density ชั้นคันทางผ่าน 96.2%",
                    done_en: "Cast 4 manholes & subgrade FDT passed at 96.2%",
                    issue_th: "",
                    issue_en: "",
                },
            ];
            let constraints = [
                ConstraintSpec {
                    code: "C-01",
                    zone_th: "กม. 1+200",
                    zone_en: "Sta. 1+200",
                    issue_th: "ประสาน กปภ. ย้ายแนวท่อเมนประปาเดิมออกนอกแนวบ่อพัก",
                    issue_en: "Coordinate PWA relocation of existing water main",
                    owner_th: "วศ. ประสิทธิ์",
                    owner_en: "Eng. Prasit",
                    days_from_cutoff: 5,
                    status: ConstraintStatus::Urgent,
                },
                ConstraintSpec {
                    code: "C-02",
                    zone_th: "ชั้นพื้นทาง",
                    zone_en: "Base Course",
                    issue_th: "ส่งตัวอย่างหินคลุกทดสอบ CBR ที่แล็บก่อนขนเข้าหน้างาน",
                    issue_en: "Submit crushed rock sample for lab CBR approval",
                    owner_th: "วิศวกร QA/QC",
                    owner_en: "QA/QC Engineer",
                    days_from_cutoff: 8,
                    status: ConstraintStatus::InProgress,
                },
            ];
            Some(build_rich_template(&meta, start, thai, &rows, res, &pays, &prog, &vos, &risks, &logs, &constraints))
        }

        // =====================================================================
        // 14: โรงงานและคลังสินค้าโครงสร้างเหล็ก (Steel Factory & Warehouse) ~38.5 ล้านบาท
        // =====================================================================
        14 => {
            let meta = MetaSpec {
                title_th: "โครงการก่อสร้างโรงงานและคลังสินค้าโครงสร้างเหล็ก 2,400 ตร.ม. (นิคมฯ EEC)",
                title_en: "Steel-Frame Factory & Warehouse 2,400 sq.m. (EEC)",
                owner_th: "บจก. อีสเทิร์น โลจิสติกส์ แอนด์ แมนูแฟคเจอริ่ง",
                owner_en: "Eastern Logistics & Manufacturing Co., Ltd.",
                contractor_th: "บจก. ไทย สตีล บิลด์ เอ็นจิเนียริ่ง",
                contractor_en: "Thai Steel Build Engineering Co., Ltd.",
                consultant_th: "บจก. อีอีซี โปรเจกต์ คอนโทรล",
                consultant_en: "EEC Project Control Co., Ltd.",
                location_th: "นิคมอุตสาหกรรมอมตะซิตี้ จ.ชลบุรี",
                location_en: "Amata City Industrial Estate, Chonburi",
                manager_th: "วศ. อนุชา (Sr. PM)",
                manager_en: "Eng. Anucha (Sr. PM)",
                advance_pct: 15.0,
                retention_pct: 5.0,
                prelim_budget: 1_800_000.0,
                op_pct: 11.0,
            };
            let res: &[ResSpec] = &[
                ("ทีมเสาเข็มและงานฐานราก", "Piling & Civil Crew", "Civil", 500.0, 18.0),
                ("ทีมโครงสร้างเหล็ก & เครน", "Steel Fabrication & Erection", "Structure", 680.0, 26.0),
                ("ทีมพื้นโรงงานขัดมัน Burnished", "Industrial Floor & RC Crew", "Structure", 620.0, 20.0),
                ("ทีมเมทัลชีท ผนัง และออฟฟิศ", "Cladding & Office Arch Crew", "Arch", 560.0, 18.0),
                ("ทีมระบบไฟฟ้า 500kVA & Fire Pump", "HV Electrical & Fire MEP Crew", "MEP", 780.0, 16.0),
            ];
            let rows = [
                RowDef::summary("1. เตรียมพื้นที่ เสาเข็ม และฐานรากโรงงาน", "1. Mobilization, Piling & Foundation"),
                RowDef::task("เคลียร์พื้นที่ ถมดินบดอัด และขออนุญาตนิคมอุตสาหกรรม", "Site prep, earthfill & IEAT permit", 10.0, 750_000.0, 0, 1.0, "งาน", "LS", 0, 10.0),
                RowDef::task("ตอกเสาเข็ม I-30 (180 ต้น) สำหรับฐานรากและพื้น Slab-on-Pile", "Driven piles I-30 (180 piles) for slab & columns", 24.0, 4_600_000.0, 2, 180.0, "ต้น", "Piles", 0, 16.0),
                RowDef::task("งานฐานราก ตอม่อ วาง Anchor Bolt และคานคอดินรอบโรงงาน", "Footings, pedestals, anchor bolts & tie beams", 20.0, 3_400_000.0, 3, 420.0, "ลบ.ม.", "cu.m.", 2, 20.0),
                RowDef::milestone("แล้วเสร็จงานเสาเข็มและฐานราก (งวด 1)", "Piling & Foundation Complete (M1)", 4, 0),
                RowDef::summary("2. งานโครงสร้างเหล็ก PEB หลังคา และเครนโรงงาน", "2. Steel Structure, Roofing & Crane"),
                RowDef::task("แปรรูปโครงสร้างเหล็ก H-Beam & Truss ที่โรงงาน (Fabrication)", "Off-site steel H-Beam & truss fabrication", 26.0, 6_800_000.0, 3, 145.0, "ตัน", "Tons", 1, 18.0),
                RowDef::task2("ติดตั้งโครงสร้างเหล็กเสา-จั่ว-แป และคานรางเครน 5 ตัน", "Steel erection & 5-Ton crane runway girder", 22.0, 3_200_000.0, 5, 7, 145.0, "ตัน", "Tons", 1, 26.0),
                RowDef::task("มุงหลังคาเมทัลชีท PU Foam 50 มม. ผนังเกล็ดระบายอากาศ", "PU-Foam metal sheet roofing & wall cladding", 18.0, 3_450_000.0, 8, 3_600.0, "ตร.ม.", "sq.m.", 3, 18.0),
                RowDef::milestone("แล้วเสร็จโครงสร้างเหล็กและหลังคา (งวด 2)", "Steel Frame & Roof Complete (M2)", 9, 0),
                RowDef::summary("3. งานพื้นโรงงานรับน้ำหนัก 3 ตัน/ตร.ม. และสำนักงาน 2 ชั้น", "3. Heavy-Duty Floor & 2F Office"),
                RowDef::task("เทพื้นคอนกรีต Slab-on-Pile ขัดมัน Burnished + Floor Hardener", "Heavy-duty slab (3T/sq.m.) with floor hardener", 20.0, 4_800_000.0, 9, 2_400.0, "ตร.ม.", "sq.m.", 2, 20.0),
                RowDef::task("ก่อสร้างและตกแต่งส่วนสำนักงาน 2 ชั้น + ห้องน้ำคนงาน", "2-Story internal office & worker restrooms", 26.0, 2_950_000.0, 9, 360.0, "ตร.ม.", "sq.m.", 3, 16.0),
                RowDef::milestone("แล้วเสร็จพื้นโรงงานและสำนักงาน (งวด 3)", "Factory Floor & Office Complete (M3)", 12, 13),
                RowDef::summary("4. งานระบบไฟฟ้าแรงสูง 500kVA ดับเพลิง และเครน", "4. 500kVA Electrical, Fire Pump & Overhead Crane"),
                RowDef::task("ติดตั้งหม้อแปลง 500kVA ตู้ MDB High-Bay LED และระบบกราวด์", "500kVA transformer, MDB & High-Bay LED", 24.0, 3_850_000.0, 10, 1.0, "ระบบ", "Sys", 4, 14.0),
                RowDef::task("ติดตั้งระบบ Fire Pump ถังเก็บน้ำดับเพลิง และ Fire Alarm", "Fire pump, water tank & fire alarm system", 22.0, 2_400_000.0, 10, 1.0, "ระบบ", "Sys", 4, 12.0),
                RowDef::task("ติดตั้งและทดสอบโหลด Overhead Crane 5 ตัน (ปจ.1)", "Install & load-test 5-Ton overhead crane", 12.0, 1_150_000.0, 12, 1.0, "ชุด", "Unit", 1, 8.0),
                RowDef::milestone("แล้วเสร็จงานระบบและทดสอบเครน (งวด 4)", "MEP & Crane Load Test Complete (M4)", 16, 17),
                RowDef::summary("5. ถนนรอบโรงงาน รั้ว ทดสอบระบบ และส่งมอบ (ร.ง.4)", "5. External Works, T&C & Handover"),
                RowDef::task2("เทถนนคอนกรีตรอบโรงงาน รางระบายน้ำ และประตูรั้วไฟฟ้า", "External RC road, drains & motorized gate", 16.0, 1_150_000.0, 14, 18, 1_100.0, "ตร.ม.", "sq.m.", 0, 14.0),
                RowDef::milestone("ตรวจรับและส่งมอบโรงงาน 100% (งวด 5)", "Final Factory Handover 100% (M5)", 21, 19),
            ];
            let pays = [
                ("งวดที่ 1: เสาเข็มและฐานราก", "Installment 1: Piling & Foundation", 20.0, 5),
                ("งวดที่ 2: โครงสร้างเหล็กและหลังคา", "Installment 2: Steel & Roof", 30.0, 10),
                ("งวดที่ 3: พื้นโรงงานและสำนักงาน", "Installment 3: Floor & Office", 20.0, 14),
                ("งวดที่ 4: ระบบไฟฟ้า 500kVA และดับเพลิง", "Installment 4: HV & Fire MEP", 20.0, 19),
                ("งวดที่ 5: ถนนรอบโรงงานและส่งมอบ", "Installment 5: Final Handover", 10.0, 22),
            ];
            let prog = ProgressSpec {
                cutoff_days: 64,
                target_offset: 21,
                delay_row: Some((8, 4)),
                done_rows: &[2, 3, 4, 5, 7],
                wip_rows: &[(8, 60, 55)],
                paid_installments: 1,
                make_ready: &[
                    (8, 0, 0, 0, 0),
                    (9, 0, 1, 0, 1),
                    (12, 0, 0, 1, 0),
                    (16, 1, 2, 1, 0),
                    (17, 1, 1, 1, 0),
                ],
            };
            let vos = [
                VoSpec {
                    code: "VO-001",
                    th: "อัปเกรดเคลือบผิวพื้น Epoxy Self-Leveling โซนไลน์ผลิต 800 ตร.ม.",
                    en: "Upgrade 800 sq.m. Production Zone to Epoxy Flooring",
                    amount: 640_000.0,
                    days_impact: 4,
                    approved: true,
                    day_offset: 52,
                    note_th: "อนุมัติเพื่อรองรับมาตรฐาน ISO/GMP",
                    note_en: "Approved for ISO/GMP compliance",
                },
            ];
            let risks = [
                RiskSpec {
                    th: "ลมกระโชกแรงระหว่างยกติดตั้งโครงเหล็ก Truss และแผ่นเมทัลชีทยาว",
                    en: "High wind gusts during steel truss & long-sheet lifting",
                    category: "Safety",
                    prob: 3,
                    impact: 5,
                    owner_th: "จป. วิชาชีพ",
                    owner_en: "HSE Officer",
                    mit_th: "วัดความเร็วลมก่อนยก (ห้ามเกิน 35 กม./ชม.) และตรวจใบ ปจ.2 เครน",
                    mit_en: "Monitor wind speed (<35 km/h) & verify crane cert",
                    mitigated: false,
                    row1: 7,
                },
                RiskSpec {
                    th: "ระยะเวลารอคิว กฟภ. เชื่อมต่อหม้อแปลง 500kVA",
                    en: "PEA 500kVA transformer tie-in queue delay",
                    category: "Permit",
                    prob: 4,
                    impact: 4,
                    owner_th: "วิศวกรไฟฟ้า",
                    owner_en: "Electrical Engineer",
                    mit_th: "ยื่นแบบขออนุญาต กฟภ. ล่วงหน้า 60 วันพร้อมผลทดสอบ",
                    mit_en: "Submit PEA application 60 days early",
                    mitigated: false,
                    row1: 15,
                },
            ];
            let logs = [
                LogSpec {
                    days_before_cutoff: 1,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 54,
                    equip: 6,
                    done_th: "ยกติดตั้งเสาเหล็ก Grid A-F ครบ 12 ต้น และยึดสลักเกลียว High-Strength",
                    done_en: "Erected Grid A-F steel columns (12 pcs) & torqued bolts",
                    issue_th: "แรงงานเกิน 50 คน จัด จป. วิชาชีพประจำไซท์ 2 ท่าน",
                    issue_en: "Workforce >50; 2 certified HSE officers on site",
                },
                LogSpec {
                    days_before_cutoff: 0,
                    weather: WeatherKind::Cloudy,
                    rain_hrs: 0.0,
                    workers: 58,
                    equip: 6,
                    done_th: "ยกโครงจั่ว Truss ช่วง Grid 1-4 ด้วยเครน 50 ตัน + ตรวจดิ่ง",
                    done_en: "Lifted Grid 1-4 roof trusses with 50T mobile crane",
                    issue_th: "",
                    issue_en: "",
                },
            ];
            let constraints = [
                ConstraintSpec {
                    code: "C-01",
                    zone_th: "หลังคา",
                    zone_en: "Roofing",
                    issue_th: "ติดตั้ง Lifeline กันตกตลอดแนวแปหลังคาก่อนมุงเมทัลชีท",
                    issue_en: "Install full-length roof lifelines prior to sheeting",
                    owner_th: "จป. วิชาชีพ",
                    owner_en: "HSE Officer",
                    days_from_cutoff: 4,
                    status: ConstraintStatus::Urgent,
                },
                ConstraintSpec {
                    code: "C-02",
                    zone_th: "ห้องไฟฟ้า",
                    zone_en: "Substation",
                    issue_th: "เร่งโรงงานส่งมอบหม้อแปลง 500kVA และผลทดสอบ Type Test",
                    issue_en: "Expedite 500kVA transformer delivery & type test",
                    owner_th: "ฝ่ายจัดซื้อ",
                    owner_en: "Procurement",
                    days_from_cutoff: 14,
                    status: ConstraintStatus::Action,
                },
            ];
            Some(build_rich_template(&meta, start, thai, &rows, res, &pays, &prog, &vos, &risks, &logs, &constraints))
        }

        // =====================================================================
        // 15: คอนโดมิเนียม Low-Rise 8 ชั้น (8-Story Condo) ~142 ล้านบาท
        // =====================================================================
        15 => {
            let meta = MetaSpec {
                title_th: "โครงการคอนโดมิเนียม Low-Rise 8 ชั้น 160 ยูนิต (6,800 ตร.ม.)",
                title_en: "8-Story Low-Rise Condominium 160 Units (6,800 sq.m.)",
                owner_th: "บมจ. แกรนด์ เรสซิเดนซ์ ดีเวลลอปเมนท์",
                owner_en: "Grand Residence Development PCL",
                contractor_th: "บจก. สยาม เมนคอนแทรคเตอร์",
                contractor_en: "Siam Main Contractor Co., Ltd.",
                consultant_th: "บจก. โปรเจกต์ คอนโทรล แอสโซซิเอทส์",
                consultant_en: "Project Control Associates Co., Ltd.",
                location_th: "เขตจตุจักร กรุงเทพมหานคร",
                location_en: "Chatuchak, Bangkok, Thailand",
                manager_th: "วศ. ศักดิ์ชัย (Project Director)",
                manager_en: "Eng. Sakchai (Project Director)",
                advance_pct: 15.0,
                retention_pct: 5.0,
                prelim_budget: 7_500_000.0,
                op_pct: 10.0,
            };
            let res: &[ResSpec] = &[
                ("ทีมเสาเข็มเจาะและ Sheet Pile", "Bored Piling & Shoring Crew", "Civil", 550.0, 24.0),
                ("ทีมโครงสร้าง Post-Tension", "Post-Tension RC Crew", "Structure", 650.0, 55.0),
                ("ทีมสถาปัตย์ ก่อฉาบ และฟาซาด", "Masonry, Plaster & Facade", "Arch", 560.0, 48.0),
                ("ทีมงานระบบ MEP Riser & ลิฟต์", "MEP Riser, HVAC & Lifts", "MEP", 750.0, 42.0),
                ("ทีมตกแต่งห้องชุดและส่วนกลาง", "Unit Fit-Out & Facilities", "Finishing", 620.0, 45.0),
            ];
            let rows = [
                RowDef::summary("1. งานป้องกันดิน เสาเข็มเจาะ และฐานราก", "1. Shoring, Bored Piling & Foundation"),
                RowDef::task("ล้อมรั้ว EIA สำนักงานสนาม และติดตั้ง Tower Crane", "EIA hoarding, site office & tower crane", 14.0, 2_800_000.0, 0, 1.0, "งาน", "LS", 0, 16.0),
                RowDef::task("งาน Sheet Pile ป้องกันดิน และเสาเข็มเจาะ Ø0.80 ม. (110 ต้น)", "Sheet pile shoring & 110 bored piles Ø0.80m", 42.0, 16_500_000.0, 2, 110.0, "ต้น", "Piles", 0, 24.0),
                RowDef::task("ขุดดิน งานฐานราก Mat/Pile Cap บ่อบำบัด และชั้นจอดรถใต้ดิน", "Excavation, pile caps, WWTP & basement", 34.0, 12_800_000.0, 3, 1_450.0, "ลบ.ม.", "cu.m.", 1, 40.0),
                RowDef::milestone("แล้วเสร็จงานฐานรากและชั้นล่าง (งวด 1)", "Substructure Complete (M1)", 4, 0),
                RowDef::summary("2. งานโครงสร้าง Post-Tension ชั้น 1-8 และดาดฟ้า", "2. Post-Tension Structure 1F-8F & Roof"),
                RowDef::task("โครงสร้าง Post-Tension ชั้น 1-4 (Cycle 10 วัน/ชั้น)", "Post-Tension structure 1F-4F (10d/floor)", 44.0, 18_600_000.0, 5, 3_400.0, "ตร.ม.", "sq.m.", 1, 55.0),
                RowDef::task("โครงสร้าง Post-Tension ชั้น 5-8 และดาดฟ้า + สระว่ายน้ำ", "Post-Tension structure 5F-8F & roof pool", 46.0, 19_400_000.0, 7, 3_400.0, "ตร.ม.", "sq.m.", 1, 55.0),
                RowDef::milestone("แล้วเสร็จโครงสร้างอาคาร Top-Out 8 ชั้น (งวด 2)", "8F Structure Top-Out (M2)", 8, 0),
                RowDef::summary("3. งานสถาปัตยกรรม ผนัง ประตู-หน้าต่าง และ Mock-Up Room", "3. Architecture, Envelope & Mock-Up"),
                RowDef::task("ก่อฉาบผนังอิฐมวลเบา ชั้น 2-5 และจัดทำห้องตัวอย่าง Mock-Up", "AAC masonry 2F-5F & Mock-Up Unit approval", 36.0, 10_200_000.0, 7, 6_200.0, "ตร.ม.", "sq.m.", 2, 42.0),
                RowDef::task("ก่อฉาบผนัง ชั้น 6-8 ติดตั้งอลูมิเนียมกระจก และทาสีภายนอก", "Masonry 6F-8F, aluminum glazing & ext. paint", 40.0, 12_500_000.0, 9, 6_400.0, "ตร.ม.", "sq.m.", 2, 48.0),
                RowDef::milestone("แล้วเสร็จงานผนังและเปลือกอาคาร (งวด 3)", "Masonry & Facade Complete (M3)", 11, 12),
                RowDef::summary("4. งานระบบ MEP (Riser, ดับเพลิง, ลิฟต์ 2 ตัว)", "4. MEP Riser, Fire Protection & 2 Elevators"),
                RowDef::task("เดินท่อ Riser ไฟฟ้า ประปา น้ำทิ้ง และ Fire Protection ชั้น 1-8", "Electrical, sanitary & fire risers 1F-8F", 48.0, 16_800_000.0, 7, 1.0, "ระบบ", "Sys", 3, 40.0),
                RowDef::task("ติดตั้งลิฟต์โดยสาร 2 ตัว และเครื่องกำเนิดไฟฟ้าสำรอง Generator", "2 Passenger elevators & standby generator", 36.0, 6_400_000.0, 9, 2.0, "ชุด", "Units", 3, 14.0),
                RowDef::milestone("แล้วเสร็จงานระบบหลักและลิฟต์ (งวด 4)", "MEP & Elevators Complete (M4)", 15, 16),
                RowDef::summary("5. งานตกแต่งห้องชุด 160 ยูนิต ส่วนกลาง และขอ อ.6", "5. 160-Unit Fit-Out, Facilities & Handover"),
                RowDef::task2("ตกแต่งห้องชุด ชั้น 2-8 (ฝ้า พื้นลามิเนต สุขภัณฑ์ ชุดครัว)", "160-unit finishing (ceiling, floor, kitchen)", 52.0, 16_200_000.0, 13, 17, 160.0, "ยูนิต", "Units", 4, 45.0),
                RowDef::task("ตกแต่ง Lobby ฟิตเนส สระว่ายน้ำดาดฟ้า และภูมิทัศน์", "Lobby, fitness, rooftop pool & landscape", 32.0, 6_800_000.0, 13, 1.0, "งาน", "LS", 4, 24.0),
                RowDef::task2("ทดสอบ T&C ยื่นขอใบรับรองอาคาร อ.6 และตรวจรับห้องชุด", "T&C, BMA Aor-6 permit & unit snagging", 22.0, 3_000_000.0, 19, 20, 160.0, "ยูนิต", "Units", 4, 20.0),
                RowDef::milestone("ส่งมอบโครงการพร้อมโอนกรรมสิทธิ์ 100% (งวด 5)", "Final Handover & Transfer Ready (M5)", 21, 0),
            ];
            let pays = [
                ("งวดที่ 1: เสาเข็มเจาะและฐานราก", "Installment 1: Substructure", 20.0, 5),
                ("งวดที่ 2: โครงสร้าง Post-Tension 8 ชั้น", "Installment 2: 8F Structure", 25.0, 9),
                ("งวดที่ 3: งานสถาปัตย์และฟาซาด", "Installment 3: Arch & Facade", 15.0, 13),
                ("งวดที่ 4: งานระบบ MEP และลิฟต์", "Installment 4: MEP & Lifts", 20.0, 17),
                ("งวดที่ 5: ตกแต่ง 160 ยูนิตและใบ อ.6", "Installment 5: Handover & Aor-6", 20.0, 22),
            ];
            let prog = ProgressSpec {
                cutoff_days: 145,
                target_offset: 21,
                delay_row: Some((7, 6)),
                done_rows: &[2, 3, 4, 5],
                wip_rows: &[(7, 85, 80), (11, 25, 20), (15, 30, 25)],
                paid_installments: 1,
                make_ready: &[
                    (7, 0, 0, 0, 0),
                    (8, 0, 0, 1, 0),
                    (11, 0, 1, 0, 0),
                    (15, 1, 1, 0, 0),
                    (16, 2, 1, 1, 0),
                ],
            };
            let vos = [
                VoSpec {
                    code: "VO-001",
                    th: "ปรับดีไซน์สระว่ายน้ำดาดฟ้าเป็นระบบเกลือ + Jacuzzi",
                    en: "Upgrade Rooftop Pool to Saltwater System + Jacuzzi",
                    amount: 1_250_000.0,
                    days_impact: 5,
                    approved: true,
                    day_offset: 110,
                    note_th: "อนุมัติโดยคณะกรรมการโครงการเพื่อเพิ่มมูลค่าขาย",
                    note_en: "Approved by developer board for sales value",
                },
                VoSpec {
                    code: "VO-002",
                    th: "เพิ่มจุด Digital Door Lock ทุกยูนิต (160 ชุด)",
                    en: "Upgrade All 160 Units to Digital Door Locks",
                    amount: 1_440_000.0,
                    days_impact: 0,
                    approved: false,
                    day_offset: 138,
                    note_th: "รอเปรียบเทียบราคาซัพพลายเออร์ 3 ราย",
                    note_en: "Comparing 3 vendor quotations",
                },
            ];
            let risks = [
                RiskSpec {
                    th: "ข้อร้องเรียนเรื่องเสียงและฝุ่น PM2.5 จากชุมชนข้างเคียง (เงื่อนไข EIA)",
                    en: "Neighbor noise & PM2.5 dust complaints (EIA condition)",
                    category: "Permit",
                    prob: 3,
                    impact: 5,
                    owner_th: "จป. วิชาชีพ & EIA Officer",
                    owner_en: "HSE & EIA Officer",
                    mit_th: "ตรวจวัดเสียง/ฝุ่นทุกเดือนและเปิดระบบพ่นละอองน้ำตลอดวัน",
                    mit_en: "Monthly EIA monitoring & continuous misting sprays",
                    mitigated: true,
                    row1: 7,
                },
                RiskSpec {
                    th: "แรงงานช่วง Peak โครงสร้าง + ก่อฉาบ + MEP พร้อมกันเกิน 100 คน",
                    en: "Peak workforce >100 across Structure, Arch & MEP",
                    category: "Safety",
                    prob: 4,
                    impact: 4,
                    owner_th: "วศ. ศักดิ์ชัย",
                    owner_en: "Eng. Sakchai",
                    mit_th: "จัด จป. วิชาชีพ 3 ท่าน (อัตราส่วน 1:50) และแยกโซนขึ้น-ลงลิฟต์ก่อสร้าง",
                    mit_en: "Deploy 3 HSE officers (1:50 ratio) & stagger hoist schedule",
                    mitigated: false,
                    row1: 8,
                },
            ];
            let logs = [
                LogSpec {
                    days_before_cutoff: 1,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 112,
                    equip: 8,
                    done_th: "ดึงลวด Post-Tension พื้นชั้น 4 และก่อผนังอิฐมวลเบาชั้น 2 ครบ 60%",
                    done_en: "4F Post-Tension stressing & 2F AAC masonry 60%",
                    issue_th: "จัดอบรม Toolbox Talk เรื่องงานที่สูงและช่องเปิดลิฟต์",
                    issue_en: "Conducted Toolbox Talk on floor openings & fall protection",
                },
                LogSpec {
                    days_before_cutoff: 0,
                    weather: WeatherKind::Cloudy,
                    rain_hrs: 0.0,
                    workers: 118,
                    equip: 8,
                    done_th: "ตั้งแบบเสาชั้น 5 และเดินท่อ Riser ประปา-ดับเพลิงชั้น 2-3",
                    done_en: "5F column formwork & 2F-3F plumbing/fire risers",
                    issue_th: "",
                    issue_en: "",
                },
            ];
            let constraints = [
                ConstraintSpec {
                    code: "C-01",
                    zone_th: "ปล่องลิฟต์",
                    zone_en: "Lift Shaft",
                    issue_th: "รออนุมัติแบบ Shop Drawing ลิฟต์โดยสารเพื่อฝังเพลทเหล็กราง",
                    issue_en: "Approve elevator shop drawing for embedded bracket plates",
                    owner_th: "ผู้รับเหมาลิฟต์",
                    owner_en: "Elevator Subcon",
                    days_from_cutoff: 5,
                    status: ConstraintStatus::Urgent,
                },
                ConstraintSpec {
                    code: "C-02",
                    zone_th: "ชั้น 2 (Mock-Up)",
                    zone_en: "2F Mock-Up",
                    issue_th: "อนุมัติวัสดุกระเบื้องและสุขภัณฑ์ห้องตัวอย่างก่อนสั่งล็อตใหญ่",
                    issue_en: "Sign off Mock-Up Unit tiles & sanitary ware for bulk order",
                    owner_th: "เจ้าของโครงการ",
                    owner_en: "Developer",
                    days_from_cutoff: 7,
                    status: ConstraintStatus::InProgress,
                },
            ];
            Some(build_rich_template(&meta, start, thai, &rows, res, &pays, &prog, &vos, &risks, &logs, &constraints))
        }

        // =====================================================================
        // 16: รีโนเวทอาคารพาณิชย์ / คลินิก-คาเฟ่ (Shophouse Renovation) ~2.55 ล้านบาท
        // =====================================================================
        16 => {
            let meta = MetaSpec {
                title_th: "โครงการรีโนเวทอาคารพาณิชย์ 3.5 ชั้น (คลินิก/คาเฟ่ 210 ตร.ม.)",
                title_en: "3.5-Story Shophouse Renovation (Clinic/Cafe 210 sq.m.)",
                owner_th: "คุณแพรวา ศิริวัฒน์ (เจ้าของกิจการ)",
                owner_en: "Ms. Praewa Siriwat (Business Owner)",
                contractor_th: "บจก. รีโนเวท โปร ไทยแลนด์",
                contractor_en: "Renovate Pro Thailand Co., Ltd.",
                consultant_th: "ทีมสถาปนิกออกแบบ",
                consultant_en: "Design Architect Team",
                location_th: "ย่านอารีย์ เขตพญาไท กรุงเทพฯ",
                location_en: "Ari, Phaya Thai, Bangkok",
                manager_th: "ช่างเอก (Site Supervisor)",
                manager_en: "Khun Ek (Site Supervisor)",
                advance_pct: 20.0,
                retention_pct: 5.0,
                prelim_budget: 95_000.0,
                op_pct: 12.0,
            };
            let res: &[ResSpec] = &[
                ("ทีมรื้อถอนและเสริมโครงสร้าง", "Demo & Structural Repair Crew", "Civil", 450.0, 6.0),
                ("ทีมก่อฉาบ กันซึม และฟาซาด", "Masonry, Waterproof & Facade", "Arch", 520.0, 8.0),
                ("ทีมไฟฟ้า 3 เฟส ประปา และแอร์", "3-Phase Electrical, Plumbing & AC", "MEP", 650.0, 6.0),
                ("ทีมตกแต่ง บิวท์อิน และป้ายร้าน", "Finishing, Built-in & Signage", "Finishing", 600.0, 8.0),
            ];
            let rows = [
                RowDef::summary("1. สำรวจอาคารเดิม ทุบรื้อ และเสริมโครงสร้าง", "1. Survey, Demolition & Structural Repair"),
                RowDef::task("สำรวจโครงสร้าง-แนวท่อเดิม และแจ้งซ่อมแซมต่อสำนักงานเขต", "As-built survey & district renovation notice", 3.0, 45_000.0, 0, 1.0, "งาน", "LS", 0, 2.0),
                RowDef::task("ทุบรื้อผนังเดิม สกัดกระเบื้อง และขนเศษวัสดุก่อสร้างทิ้ง", "Demolition, tile hacking & debris disposal", 6.0, 165_000.0, 2, 210.0, "ตร.ม.", "sq.m.", 0, 6.0),
                RowDef::task("ซ่อมรอยร้าว เสริมกำลังคาน และทำกันซึมดาดฟ้า/ห้องน้ำ", "Structural repair & roof/bath waterproofing", 7.0, 240_000.0, 3, 95.0, "ตร.ม.", "sq.m.", 1, 6.0),
                RowDef::milestone("แล้วเสร็จรื้อถอนและกันซึม (งวด 1)", "Demo & Waterproofing Complete (M1)", 4, 0),
                RowDef::summary("2. เดินระบบไฟฟ้า 3 เฟส ประปาใหม่ และปรับโฉมหน้าตึก", "2. New MEP Systems & Facade Makeover"),
                RowDef::task("เดินสายไฟใหม่ทั้งอาคาร ตู้ Consumer 3 เฟส และท่อประปา PPR", "Full rewiring, 3-phase DB & PPR plumbing", 10.0, 420_000.0, 5, 1.0, "ระบบ", "Sys", 2, 6.0),
                RowDef::task("ติดตั้งแอร์ 4 ทิศทาง/แขวน และระบบระบายอากาศ", "Cassette AC & ventilation installation", 7.0, 310_000.0, 5, 6.0, "ชุด", "Units", 2, 4.0),
                RowDef::task("ปรับโฉม Facade หน้าตึก โครงเหล็กฟินอลูมิเนียม และกระจกหน้าร้าน", "Storefront glass & aluminum fin facade", 11.0, 380_000.0, 5, 48.0, "ตร.ม.", "sq.m.", 1, 6.0),
                RowDef::milestone("แล้วเสร็จงานระบบและฟาซาดหน้าตึก (งวด 2)", "MEP & Facade Complete (M2)", 7, 9),
                RowDef::summary("3. งานตกแต่งภายใน บิวท์อิน ป้ายร้าน และส่งมอบ", "3. Interior Fit-Out, Signage & Handover"),
                RowDef::task2("กั้นห้องตรวจ/โซนร้าน ปูพื้น SPC ฝ้าเพดาน และทาสี", "Partitions, SPC flooring, ceiling & paint", 12.0, 430_000.0, 10, 8, 210.0, "ตร.ม.", "sq.m.", 3, 8.0),
                RowDef::task("ติดตั้งเคาน์เตอร์บิวท์อิน ป้ายไฟหน้าร้าน และ Big Cleaning", "Built-in counter, illuminated sign & deep clean", 8.0, 560_000.0, 12, 1.0, "ชุด", "Lot", 3, 8.0),
                RowDef::milestone("ส่งมอบร้านพร้อมเปิดกิจการ 100% (งวด 3)", "Ready for Grand Opening (M3)", 13, 0),
            ];
            let pays = [
                ("งวดที่ 1: รื้อถอนและกันซึม", "Installment 1: Demo & Waterproof", 25.0, 5),
                ("งวดที่ 2: งานระบบและหน้าตึก", "Installment 2: MEP & Facade", 40.0, 10),
                ("งวดที่ 3: ตกแต่ง บิวท์อิน และส่งมอบ", "Installment 3: Handover", 35.0, 14),
            ];
            let prog = ProgressSpec {
                cutoff_days: 18,
                target_offset: 21,
                delay_row: Some((4, 2)),
                done_rows: &[2, 3, 4, 5],
                wip_rows: &[(7, 45, 45), (9, 30, 30)],
                paid_installments: 1,
                make_ready: &[
                    (7, 0, 0, 0, 0),
                    (8, 0, 1, 0, 0),
                    (9, 0, 0, 0, 1),
                    (12, 1, 1, 1, 0),
                ],
            };
            let vos = [
                VoSpec {
                    code: "VO-001",
                    th: "เพิ่มถังดักไขมันสแตนเลสใต้ซิงก์และเดินท่อน้ำทิ้งแยก",
                    en: "Add Stainless Grease Trap & Dedicated Drain Line",
                    amount: 42_000.0,
                    days_impact: 1,
                    approved: true,
                    day_offset: 12,
                    note_th: "ปรับตามข้อกำหนดสุขาภิบาลร้านอาหาร/คาเฟ่",
                    note_en: "Per local F&B sanitation requirement",
                },
            ];
            let risks = [
                RiskSpec {
                    th: "พบท่อประปาเหล็กเดิมผุกร่อนในผนังร่วมกับตึกข้างเคียง",
                    en: "Corroded legacy galvanized pipes in shared party wall",
                    category: "Technical",
                    prob: 3,
                    impact: 4,
                    owner_th: "ช่างเอก",
                    owner_en: "Khun Ek",
                    mit_th: "เดินท่อประปา PPR ลอยในกล่องชาร์ปใหม่ทั้งหมด หลีกเลี่ยงผนังร่วม",
                    mit_en: "Route new PPR pipes in dedicated chase away from party wall",
                    mitigated: true,
                    row1: 7,
                },
            ];
            let logs = [
                LogSpec {
                    days_before_cutoff: 0,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 12,
                    equip: 2,
                    done_th: "ทดสอบขังน้ำกันซึมดาดฟ้าครบ 48 ชม. ไม่พบรอยรั่วซึม และเริ่มเดินท่อไฟชั้น 1",
                    done_en: "48-hr roof flood test passed; started 1F electrical conduit",
                    issue_th: "",
                    issue_en: "",
                },
            ];
            let constraints = [
                ConstraintSpec {
                    code: "C-01",
                    zone_th: "หน้าร้าน",
                    zone_en: "Storefront",
                    issue_th: "ตั้งนั่งร้านหน้าตึกพร้อมผ้าใบคลุมกันฝุ่นไม่ให้กระทบทางเท้า",
                    issue_en: "Erect covered facade scaffold with pedestrian protection",
                    owner_th: "ช่างเอก",
                    owner_en: "Khun Ek",
                    days_from_cutoff: 2,
                    status: ConstraintStatus::InProgress,
                },
            ];
            Some(build_rich_template(&meta, start, thai, &rows, res, &pays, &prog, &vos, &risks, &logs, &constraints))
        }

        // =====================================================================
        // 17: โซลาร์รูฟท็อปโรงงาน 500 kWp (Solar Rooftop EPC) ~13.5 ล้านบาท
        // =====================================================================
        17 => {
            let meta = MetaSpec {
                title_th: "โครงการติดตั้งระบบ Solar Rooftop 500 kWp (EPC Turnkey)",
                title_en: "500 kWp Industrial Solar Rooftop EPC Project",
                owner_th: "บจก. ไทยฟู้ดส์ โปรเซสซิ่ง",
                owner_en: "Thai Foods Processing Co., Ltd.",
                contractor_th: "บจก. กรีนเพาเวอร์ โซลาร์ เอ็นจิเนียริ่ง",
                contractor_en: "GreenPower Solar Engineering Co., Ltd.",
                consultant_th: "วิศวกรตรวจสอบโครงสร้าง & กฟภ.",
                consultant_en: "Structural Auditor & PEA Inspector",
                location_th: "อ.วังน้อย จ.พระนครศรีอยุธยา",
                location_en: "Wang Noi, Phra Nakhon Si Ayutthaya",
                manager_th: "วศ. นภัส (Solar EPC PM)",
                manager_en: "Eng. Naphat (Solar EPC PM)",
                advance_pct: 20.0,
                retention_pct: 5.0,
                prelim_budget: 450_000.0,
                op_pct: 12.0,
            };
            let res: &[ResSpec] = &[
                ("ทีมวิศวกรออกแบบและขออนุญาต", "Engineering & Permitting Team", "Civil", 750.0, 4.0),
                ("ทีมติดตั้งโครงรางและแผง PV", "Roof Mounting & PV Crew", "Structure", 580.0, 18.0),
                ("ทีมไฟฟ้า DC/AC Inverter & MDB", "DC/AC Electrical & MDB Crew", "MEP", 720.0, 12.0),
                ("ทีมทดสอบ Commissioning & COD", "T&C & Grid Tie-in Team", "MEP", 850.0, 6.0),
            ];
            let rows = [
                RowDef::summary("1. สำรวจ ออกแบบ และขออนุญาต กกพ./กฟภ./อ.1", "1. Survey, Design & Regulatory Permits"),
                RowDef::task("สำรวจหลังคา ตรวจรับรองโครงสร้างโดยสามัญวิศวกร และออกแบบ Single Line", "Roof audit, PE structural cert & SLD design", 8.0, 420_000.0, 0, 1.0, "งาน", "LS", 0, 4.0),
                RowDef::task("ยื่นขออนุญาต อ.1 (อบต./เทศบาล) แจ้งยกเว้น ร.ง.4 และขอขนานไฟ กฟภ.", "Submit Aor-1, ERC & PEA grid-connection permit", 16.0, 380_000.0, 2, 1.0, "งาน", "LS", 0, 3.0),
                RowDef::milestone("อนุมัติแบบโครงสร้างและยื่นขออนุญาตครบถ้วน (งวด 1)", "Design & Permits Submitted (M1)", 3, 0),
                RowDef::summary("2. จัดหาอุปกรณ์หลักและติดตั้งบนหลังคา", "2. Procurement & Rooftop PV Installation"),
                RowDef::task("จัดหาและส่งมอบแผง PV Tier-1 (860 แผง) & String Inverter 4x125kW", "Procure & deliver 860 PV panels & 4x125kW inverters", 18.0, 8_600_000.0, 2, 500.0, "kWp", "kWp", 0, 2.0),
                RowDef::task2("ติดตั้ง Lifeline กันตก ราง Mounting Rail และวางแผงโซลาร์ 860 แผง", "Safety lifeline, mounting rail & 860 PV panels", 18.0, 1_650_000.0, 4, 6, 860.0, "แผง", "Panels", 1, 18.0),
                RowDef::milestone("แล้วเสร็จติดตั้งแผงโซลาร์บนหลังคา 100% (งวด 2)", "Rooftop PV Installation Complete (M2)", 7, 0),
                RowDef::summary("3. งานระบบไฟฟ้า DC/AC, Inverter และเชื่อมต่อ MDB", "3. DC/AC Electrical, Inverter & MDB Tie-In"),
                RowDef::task("เดินราง Wireway สาย PV1-F ติดตั้ง Inverter 4 เครื่อง และ DC/AC Surge", "Wireway, PV cabling, 4 inverters & SPD", 14.0, 1_350_000.0, 6, 1.0, "ระบบ", "Sys", 2, 12.0),
                RowDef::task2("ติดตั้งระบบ Zero Export, Monitoring และดับไฟเชื่อมต่อตู้ MDB (วันอาทิตย์)", "Zero Export, SCADA & Sunday MDB tie-in", 6.0, 650_000.0, 8, 10, 1.0, "ระบบ", "Sys", 2, 10.0),
                RowDef::milestone("เชื่อมต่อระบบไฟฟ้า MDB แล้วเสร็จ (งวด 3)", "MDB Tie-In Complete (M3)", 11, 0),
                RowDef::summary("4. ทดสอบ Commissioning ขนานไฟ กฟภ. และส่งมอบ (COD)", "4. Commissioning, PEA Witness & COD"),
                RowDef::task("ทดสอบ IV-Curve, Insulation, Zero Export และร่วมตรวจขนานไฟกับ กฟภ.", "IV-Curve, Zero Export & PEA witness test", 7.0, 450_000.0, 12, 1.0, "งาน", "LS", 3, 6.0),
                RowDef::milestone("จ่ายไฟฟ้าเชิงพาณิชย์ COD และส่งมอบ 100% (งวด 4)", "Commercial Operation Date - COD (M4)", 14, 0),
            ];
            let pays = [
                ("งวดที่ 1: ออกแบบและยื่นขออนุญาต", "Installment 1: Design & Permits", 20.0, 4),
                ("งวดที่ 2: ส่งมอบอุปกรณ์และติดตั้งแผง PV", "Installment 2: PV Panels Installed", 45.0, 8),
                ("งวดที่ 3: งานระบบ Inverter และเชื่อม MDB", "Installment 3: Inverter & MDB", 25.0, 12),
                ("งวดที่ 4: ทดสอบขนานไฟ COD และส่งมอบ", "Installment 4: COD Handover", 10.0, 15),
            ];
            let prog = ProgressSpec {
                cutoff_days: 30,
                target_offset: 21,
                delay_row: Some((7, 3)),
                done_rows: &[2, 3, 4, 6],
                wip_rows: &[(7, 55, 50), (10, 35, 30)],
                paid_installments: 1,
                make_ready: &[
                    (7, 0, 0, 0, 0),
                    (10, 0, 0, 0, 0),
                    (11, 0, 1, 2, 1),
                    (14, 1, 0, 1, 0),
                ],
            };
            let vos = [
                VoSpec {
                    code: "VO-001",
                    th: "เพิ่ม Walkway ทางเดินซ่อมบำรุงและระบบท่อน้ำล้างแผงบนหลังคา",
                    en: "Add Rooftop Maintenance Walkway & Panel Washing Piping",
                    amount: 390_000.0,
                    days_impact: 3,
                    approved: true,
                    day_offset: 22,
                    note_th: "ลูกค้าอนุมัติเพื่อความปลอดภัยในการบำรุงรักษาระยะยาว",
                    note_en: "Owner approved for safe long-term O&M",
                },
            ];
            let risks = [
                RiskSpec {
                    th: "การทำงานบนหลังคาเมทัลชีทที่สูง 14 เมตร เสี่ยงตกจากที่สูงและแสงสะท้อน",
                    en: "Working at 14m roof height — fall hazard & heat stress",
                    category: "Safety",
                    prob: 3,
                    impact: 5,
                    owner_th: "จป. วิชาชีพ",
                    owner_en: "HSE Officer",
                    mit_th: "บังคับ Full Body Harness เกี่ยว Lifeline 100% และพักดื่มน้ำทุก 1.5 ชม.",
                    mit_en: "100% Full Body Harness tie-off & heat-break protocol",
                    mitigated: true,
                    row1: 7,
                },
                RiskSpec {
                    th: "โรงงานอนุญาตให้ดับไฟเพื่อเชื่อมตู้ MDB ได้เฉพาะวันอาทิตย์เดียว",
                    en: "Factory allows MDB power shutdown on one Sunday only",
                    category: "Schedule",
                    prob: 3,
                    impact: 4,
                    owner_th: "วศ. นภัส",
                    owner_en: "Eng. Naphat",
                    mit_th: "เตรียม Busbar และ Pre-assemble สายไฟทั้งหมดล่วงหน้า 100%",
                    mit_en: "Pre-fabricate busbars & terminate cables before shutdown",
                    mitigated: false,
                    row1: 11,
                },
            ];
            let logs = [
                LogSpec {
                    days_before_cutoff: 1,
                    weather: WeatherKind::Clear,
                    rain_hrs: 0.0,
                    workers: 26,
                    equip: 3,
                    done_th: "ยกแผง PV ขึ้นหลังคาด้วยลิฟต์รอก 240 แผง และยึดแคลมป์ครบ 450 แผง",
                    done_en: "Hoisted 240 PV panels; clamped 450/860 panels total",
                    issue_th: "อากาศร้อนจัด 38°C ปรับเวลาทำงานเช้าเริ่ม 07:00 น.",
                    issue_en: "38°C peak heat; shifted start time to 07:00",
                },
                LogSpec {
                    days_before_cutoff: 0,
                    weather: WeatherKind::Cloudy,
                    rain_hrs: 0.0,
                    workers: 28,
                    equip: 3,
                    done_th: "ติดตั้ง Inverter 4 เครื่องที่ห้องไฟฟ้าและเริ่มเดินราง Wireway DC",
                    done_en: "Mounted 4x125kW inverters & started DC wireway",
                    issue_th: "",
                    issue_en: "",
                },
            ];
            let constraints = [
                ConstraintSpec {
                    code: "C-01",
                    zone_th: "ห้อง MDB",
                    zone_en: "MDB Room",
                    issue_th: "ยืนยันตารางดับไฟโรงงาน (Shutdown Permit) วันอาทิตย์ที่ 18",
                    issue_en: "Confirm Sunday 18th factory power shutdown permit",
                    owner_th: "ฝ่ายวิศวกรรมโรงงาน",
                    owner_en: "Plant Engineering",
                    days_from_cutoff: 6,
                    status: ConstraintStatus::Urgent,
                },
                ConstraintSpec {
                    code: "C-02",
                    zone_th: "กฟภ. วังน้อย",
                    zone_en: "PEA Wang Noi",
                    issue_th: "นัดคิวเจ้าหน้าที่ กฟภ. ร่วมทดสอบ Zero Export & Witness Test",
                    issue_en: "Book PEA inspector for Zero Export witness test",
                    owner_th: "วศ. นภัส",
                    owner_en: "Eng. Naphat",
                    days_from_cutoff: 12,
                    status: ConstraintStatus::Action,
                },
            ];
            Some(build_rich_template(&meta, start, thai, &rows, res, &pays, &prog, &vos, &risks, &logs, &constraints))
        }

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_templates_build_and_schedule_cleanly() {
        let start = NaiveDate::from_ymd_opt(2026, 4, 1).unwrap();
        for spec in TEMPLATES {
            let p = build_template(spec.id, start, true).unwrap();
            assert!(!p.tasks.is_empty(), "{}", spec.name);
            assert!(p.finish_date() > start, "{}", spec.name);
            assert!(!p.payments.items.is_empty(), "{}", spec.name);
            assert!(!p.resources.is_empty(), "resources: {}", spec.name);
            assert!(!p.constraints.is_empty(), "constraints: {}", spec.name);
            let sum_pct: f64 = p.payments.items.iter().map(|i| i.percent).sum();
            assert!((sum_pct - 100.0).abs() < 0.01, "{}: {sum_pct}", spec.name);
        }
    }

    #[test]
    fn user_template_roundtrip_sanitizes_name_and_loads() {
        let dir = std::env::temp_dir().join(format!("neramit-tpl-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let start = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
        let p = build_template(10, start, true).unwrap();
        let saved = save_user_template_in(&dir, &p, "My House / Standard *1*").unwrap();
        assert!(saved.is_file());
        let list = list_user_templates_in(&dir);
        assert_eq!(list.len(), 1);
        let loaded = load_user_template(&list[0].1).unwrap();
        assert_eq!(loaded.tasks.len(), p.tasks.len());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Directory storing user-saved custom project templates (`%APPDATA%\Neramit Planner\templates` on Windows).
pub fn user_templates_dir() -> Option<std::path::PathBuf> {
    crate::platform::app_data_dir().map(|d| d.join("templates"))
}

pub fn list_user_templates() -> Vec<(String, std::path::PathBuf)> {
    user_templates_dir().map(|d| list_user_templates_in(&d)).unwrap_or_default()
}

pub fn list_user_templates_in(dir: &std::path::Path) -> Vec<(String, std::path::PathBuf)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<(String, std::path::PathBuf)> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("neramit")))
        .map(|p| {
            let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            (name, p)
        })
        .collect();
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    out
}

pub fn save_user_template(doc: &Project, name: &str) -> Result<std::path::PathBuf, String> {
    let dir = user_templates_dir().ok_or_else(|| "Could not determine templates directory".to_string())?;
    save_user_template_in(&dir, doc, name)
}

pub fn save_user_template_in(dir: &std::path::Path, doc: &Project, name: &str) -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let clean: String = name
        .trim()
        .chars()
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
        .collect();
    let stem = if clean.is_empty() { "Custom Template".to_string() } else { clean };
    let path = dir.join(format!("{stem}.neramit"));
    crate::fileio::save(&path, doc).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn load_user_template(path: &std::path::Path) -> Result<Project, String> {
    crate::fileio::load(path).map_err(|e| e.to_string())
}
