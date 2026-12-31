//! Payment Schedule (งวดงาน / งวดเงิน): the contract's installments, each due when its task
//! (usually a milestone) is complete, with the advance payment recovered and the retention
//! withheld from every installment as Thai construction contracts do.
//!
//! - Project > Payment Schedule edits the terms and the installments; "From milestones" makes one
//!   installment per milestone, sized by the value of the work finished since the one before.
//! - Report > Costs > Payment Schedule lists them with their status and compares the money in
//!   with the cost going out, month by month.

use crate::app::App;
use crate::model::{Payment, PaymentPlan, Project};
use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// marked paid
    Paid,
    /// the work is complete: the installment can be billed
    Due,
    /// the work should have been complete by the status date
    Late,
    Planned,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Paid => "Paid",
            Status::Due => "Ready to bill",
            Status::Late => "Work late",
            Status::Planned => "Not yet due",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Row {
    pub name: String,
    /// the task's name (the condition of the installment)
    pub condition: String,
    pub task: Option<usize>,
    pub due: Option<NaiveDate>,
    pub baseline_due: Option<NaiveDate>,
    /// % of the contract
    pub pct: f64,
    pub amount: f64,
    pub advance: f64,
    pub retention: f64,
    /// amount - advance - retention (before VAT & WHT)
    pub subtotal: f64,
    pub vat: f64,
    pub wht: f64,
    /// net payable = subtotal + vat - wht
    pub net: f64,
    pub status: Status,
}

#[derive(Clone, Debug, Default)]
pub struct Schedule {
    /// original contract value before Variation Orders
    pub base_contract: f64,
    /// sum of approved Variation Orders
    pub vo_total: f64,
    /// approved Extension of Time (EOT) days from VOs
    pub eot_days: i32,
    /// revised contract value = base_contract + vo_total
    pub contract: f64,
    /// the advance payment itself (paid at the start)
    pub advance_amount: f64,
    pub rows: Vec<Row>,
    pub pct_sum: f64,
    pub retention_total: f64,
    pub vat_total: f64,
    pub wht_total: f64,
    pub paid_net: f64,
    pub due_net: f64,
    pub net_total: f64,
}

/// The base contract value before approved Variation Orders.
pub fn base_contract_value(p: &Project) -> f64 {
    if p.payments.contract_value > 0.0 {
        p.payments.contract_value
    } else {
        p.tasks.iter().filter(|t| t.outline_level == 1).map(|t| t.cost).sum()
    }
}

/// The revised contract value: base contract + approved Variation Orders.
pub fn contract_value(p: &Project) -> f64 {
    (base_contract_value(p) + p.approved_vo_total()).max(0.0)
}

pub fn schedule(p: &Project, status_date: NaiveDate) -> Schedule {
    let plan = &p.payments;
    let base_contract = base_contract_value(p);
    let vo_total = p.approved_vo_total();
    let eot_days = p.approved_eot_days();
    let contract = (base_contract + vo_total).max(0.0);
    let mut s = Schedule {
        base_contract,
        vo_total,
        eot_days,
        contract,
        advance_amount: contract * plan.advance_pct / 100.0,
        ..Default::default()
    };
    for it in &plan.items {
        let amount = if it.amount > 0.0 { it.amount } else { contract * it.percent / 100.0 };
        let pct = if contract > 0.0 { amount / contract * 100.0 } else { it.percent };
        let task = it.task_uid.and_then(|u| p.tasks.iter().position(|t| t.uid == u));
        let t = task.map(|i| &p.tasks[i]);
        let status = if it.paid {
            Status::Paid
        } else {
            match t {
                Some(t) if t.percent_complete >= 100 => Status::Due,
                Some(t) if t.finish < status_date => Status::Late,
                _ => Status::Planned,
            }
        };
        let advance = amount * plan.advance_pct / 100.0;
        let retention = amount * plan.retention_pct / 100.0;
        let subtotal = amount - advance - retention;
        let vat = subtotal * plan.vat_pct / 100.0;
        let wht = subtotal * plan.wht_pct / 100.0;
        let net = subtotal + vat - wht;
        s.pct_sum += pct;
        s.retention_total += retention;
        s.vat_total += vat;
        s.wht_total += wht;
        s.net_total += net;
        match status {
            Status::Paid => s.paid_net += net,
            Status::Due => s.due_net += net,
            _ => {}
        }
        s.rows.push(Row {
            name: it.name.clone(),
            condition: t.map(|t| t.name.clone()).unwrap_or_default(),
            task,
            due: t.map(|t| t.finish),
            baseline_due: t.and_then(|t| t.baseline(0)).and_then(|b| b.finish).map(|d| d.date()),
            pct,
            amount,
            advance,
            retention,
            subtotal,
            vat,
            wht,
            net,
            status,
        });
    }
    s
}

/// One installment per milestone, each worth the work finished since the milestone before it
/// (by cost; equal shares when nothing has a cost). The percentages add up to 100.
pub fn from_milestones(p: &Project, thai: bool) -> Vec<Payment> {
    let mut ms: Vec<usize> = (0..p.tasks.len()).filter(|&i| p.tasks[i].active && !p.tasks[i].is_summary && p.tasks[i].is_milestone()).collect();
    ms.sort_by_key(|&i| (p.tasks[i].finish, i));
    if ms.is_empty() {
        return Vec::new();
    }
    let leaves: Vec<&crate::model::Task> = p.tasks.iter().filter(|t| t.active && !t.is_summary).collect();
    let total: f64 = leaves.iter().map(|t| t.cost.max(0.0)).sum();
    let mut shares: Vec<f64> = Vec::new();
    let mut prev: Option<NaiveDate> = None;
    for (k, &m) in ms.iter().enumerate() {
        let f = p.tasks[m].finish;
        let last = k + 1 == ms.len();
        let v: f64 = leaves.iter().filter(|t| prev.is_none_or(|pf| t.finish > pf) && (last || t.finish <= f)).map(|t| t.cost.max(0.0)).sum();
        shares.push(v);
        prev = Some(f);
    }
    let n = ms.len();
    let mut pcts: Vec<f64> = if total > 0.0 { shares.iter().map(|v| (v / total * 10_000.0).round() / 100.0).collect() } else { vec![(10_000.0 / n as f64).floor() / 100.0; n] };
    let sum: f64 = pcts[..n - 1].iter().sum();
    pcts[n - 1] = ((100.0 - sum) * 100.0).round() / 100.0;
    ms.iter()
        .zip(pcts)
        .enumerate()
        .map(|(k, (&m, pct))| Payment {
            name: if thai { format!("งวดที่ {}", k + 1) } else { format!("Installment {}", k + 1) },
            percent: pct,
            amount: 0.0,
            task_uid: Some(p.tasks[m].uid),
            paid: false,
            note: String::new(),
        })
        .collect()
}

// ======================================================================== dialog

#[derive(Clone, Debug)]
pub struct PayState {
    pub plan: PaymentPlan,
    pub variations: Vec<crate::model::VariationOrder>,
    pub error: Option<String>,
}

pub fn open(app: &mut App) {
    app.dialog = Some(crate::dialogs::Dialog::Payments(PayState {
        plan: app.doc.payments.clone(),
        variations: app.doc.variations.clone(),
        error: None,
    }));
}

/// The Payment Schedule & Variation Orders dialog; `Some(true)` keeps the changes, `Some(false)` cancels.
pub fn dialog(app: &mut App, ctx: &eframe::egui::Context, st: &mut PayState) -> Option<bool> {
    use crate::i18n::{tr, trf};
    use crate::model::{VariationOrder, VoStatus};
    use crate::theme;
    use eframe::egui::{self, RichText};
    let mut done = None;
    let thai = crate::i18n::is_thai();
    let cost_total: f64 = app.doc.tasks.iter().filter(|t| t.outline_level == 1).map(|t| t.cost).sum();
    // tasks to choose from: milestones first, then the other tasks
    let mut choices: Vec<(u32, String)> = Vec::new();
    for pass in 0..2 {
        for t in app.doc.tasks.iter().filter(|t| t.active && !t.is_summary && (t.is_milestone() == (pass == 0))) {
            choices.push((t.uid, if pass == 0 { format!("{} ({})", t.name, tr("milestone")) } else { t.name.clone() }));
        }
    }
    let name_of = |u: Option<u32>| u.and_then(|u| choices.iter().find(|c| c.0 == u)).map(|c| c.1.clone()).unwrap_or_else(|| tr("(none)").to_string());
    crate::theme::modal(egui::Id::unique("payments")).show(ctx, |ui| {
        crate::theme::dialog_spacing(ui);
        let dlg_w = (ctx.content_rect().width() - 32.0).clamp(300.0, 860.0);
        ui.set_width(dlg_w);
        ui.label(RichText::new(tr("Payment Schedule")).strong().size(14.0));
        ui.add_space(6.0);
        egui::Grid::new("pay_terms").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Contract value:"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut st.plan.contract_value).range(0.0..=1e12).speed(1000.0).prefix(crate::util::currency_symbol()));
                ui.label(RichText::new(trf("0 = the project's total cost ({})", &[&crate::util::fmt_money(cost_total)])).color(theme::text_dim()));
            });
            ui.end_row();
            ui.label(tr("Advance payment:"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut st.plan.advance_pct).range(0.0..=100.0).speed(0.5).suffix(" %"));
                ui.label(RichText::new(tr("recovered from each installment in the same proportion")).color(theme::text_dim()));
            });
            ui.end_row();
            ui.label(tr("Retention:"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut st.plan.retention_pct).range(0.0..=100.0).speed(0.5).suffix(" %"));
                ui.label(RichText::new(tr("withheld from each installment")).color(theme::text_dim()));
            });
            ui.end_row();
            ui.label(tr("VAT / WHT:"));
            ui.horizontal(|ui| {
                ui.label(tr("VAT"));
                ui.add(egui::DragValue::new(&mut st.plan.vat_pct).range(0.0..=30.0).speed(0.5).suffix(" %"));
                ui.add_space(8.0);
                ui.label(tr("WHT"));
                ui.add(egui::DragValue::new(&mut st.plan.wht_pct).range(0.0..=30.0).speed(0.5).suffix(" %"));
                ui.add_space(8.0);
                if ui.small_button(tr("Thai Standard (7% / 3%)")).clicked() {
                    st.plan.vat_pct = 7.0;
                    st.plan.wht_pct = 3.0;
                }
            });
            ui.end_row();
        });
        ui.add_space(6.0);
        let base_contract = if st.plan.contract_value > 0.0 { st.plan.contract_value } else { cost_total };
        let vo_approved: f64 = st.variations.iter().filter(|v| v.status == VoStatus::Approved).map(|v| v.amount).sum();
        let eot_approved: i32 = st.variations.iter().filter(|v| v.status == VoStatus::Approved).map(|v| v.days_impact).sum();
        let contract = (base_contract + vo_approved).max(0.0);
        if !st.variations.is_empty() {
            ui.label(
                RichText::new(format!(
                    "{}: {}   |   VO: {:+.0}   |   {}: {}   |   EOT: {:+} d",
                    tr("Original Contract"),
                    crate::util::fmt_money(base_contract),
                    vo_approved,
                    tr("Revised Contract"),
                    crate::util::fmt_money(contract),
                    eot_approved
                ))
                .strong()
                .color(theme::accent()),
            );
            ui.add_space(4.0);
        }
        let mut remove = None;
        let mut up = None;
        egui::ScrollArea::vertical().id_salt("pay_items_scroll").max_height(210.0).auto_shrink([false, true]).show(ui, |ui| {
            egui::Grid::new("pay_items").striped(true).num_columns(7).spacing([8.0, 4.0]).show(ui, |ui| {
                for h in ["Installment", "Share of contract", "Fixed amount", "Due when this task is done", "Amount", "Paid", ""] {
                    ui.label(RichText::new(tr(h)).strong());
                }
                ui.end_row();
                for (k, it) in st.plan.items.iter_mut().enumerate() {
                    ui.add_sized([110.0, 22.0], egui::TextEdit::singleline(&mut it.name));
                    ui.add_enabled(it.amount <= 0.0, egui::DragValue::new(&mut it.percent).range(0.0..=100.0).speed(0.1).suffix(" %").max_decimals(2));
                    ui.add(egui::DragValue::new(&mut it.amount).range(0.0..=1e12).speed(1000.0).prefix(crate::util::currency_symbol()));
                    egui::ComboBox::from_id_salt(("pay_task", k)).width(250.0).selected_text(crate::thai::shape(&name_of(it.task_uid)).to_string()).show_ui(ui, |ui| {
                        ui.selectable_value(&mut it.task_uid, None, tr("(none)"));
                        for (u, n) in &choices {
                            ui.selectable_value(&mut it.task_uid, Some(*u), crate::thai::shape(n).to_string());
                        }
                    });
                    let amount = if it.amount > 0.0 { it.amount } else { contract * it.percent / 100.0 };
                    ui.label(crate::util::fmt_money(amount));
                    ui.checkbox(&mut it.paid, "");
                    ui.horizontal(|ui| {
                        if k > 0 && ui.small_button(tr("Move up")).clicked() {
                            up = Some(k);
                        }
                        if ui.small_button("×").clicked() {
                            remove = Some(k);
                        }
                    });
                    ui.end_row();
                }
            });
        });
        if let Some(k) = remove {
            st.plan.items.remove(k);
        }
        if let Some(k) = up {
            st.plan.items.swap(k, k - 1);
        }
        let pct_sum: f64 = st.plan.items.iter().map(|it| if it.amount > 0.0 && contract > 0.0 { it.amount / contract * 100.0 } else { it.percent }).sum();
        ui.horizontal(|ui| {
            if ui.button(tr("+ Add installment")).clicked() {
                let n = st.plan.items.len() + 1;
                let rest = (100.0 - pct_sum).max(0.0);
                st.plan.items.push(Payment { name: if thai { format!("งวดที่ {n}") } else { format!("Installment {n}") }, percent: (rest * 100.0).round() / 100.0, ..Default::default() });
            }
            if ui.button(tr("From milestones")).on_hover_text(tr("One installment per milestone, sized by the value of the work finished since the milestone before")).clicked() {
                let list = from_milestones(&app.doc, thai);
                if list.is_empty() {
                    st.error = Some(tr("The plan has no milestones.").to_string());
                } else {
                    st.plan.items = list;
                    st.error = None;
                }
            }
        });
        if !st.plan.items.is_empty() {
            let sum_text = trf("Total {} of the contract", &[&format!("{:.2}%", pct_sum.abs())]);
            let off = (pct_sum - 100.0).abs() > 0.01;
            ui.label(RichText::new(sum_text).color(if off { egui::Color32::from_rgb(0xC4, 0x31, 0x4B) } else { theme::text_dim() }));
        }

        // Variation Orders (VO) section
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Variation Orders (VO)")).strong());
            if ui.small_button(tr("+ Add VO")).clicked() {
                let id = st.variations.iter().map(|v| v.id).max().unwrap_or(0) + 1;
                st.variations.push(VariationOrder {
                    id,
                    code: format!("VO-{id:02}"),
                    title: if thai { format!("งานเพิ่ม-ลด #{id}") } else { format!("Variation Order #{id}") },
                    amount: 0.0,
                    days_impact: 0,
                    status: VoStatus::Proposed,
                    date: Some(app.status_instant().date()),
                    note: String::new(),
                });
            }
        });
        if !st.variations.is_empty() {
            let mut vo_del = None;
            egui::ScrollArea::vertical().id_salt("vo_scroll").max_height(130.0).auto_shrink([false, true]).show(ui, |ui| {
                egui::Grid::new("vo_grid").striped(true).num_columns(6).spacing([8.0, 4.0]).show(ui, |ui| {
                    for h in ["Code", "Description", "Amount (+/-)", "EOT (days)", "Status", ""] {
                        ui.label(RichText::new(tr(h)).strong());
                    }
                    ui.end_row();
                    for (k, vo) in st.variations.iter_mut().enumerate() {
                        ui.add_sized([70.0, 22.0], egui::TextEdit::singleline(&mut vo.code));
                        ui.add_sized([240.0, 22.0], egui::TextEdit::singleline(&mut vo.title));
                        ui.add(egui::DragValue::new(&mut vo.amount).range(-1e12..=1e12).speed(1000.0).prefix(crate::util::currency_symbol()));
                        ui.add(egui::DragValue::new(&mut vo.days_impact).range(-365..=3650).suffix(" d"));
                        egui::ComboBox::from_id_salt(("vo_st", k)).width(105.0).selected_text(tr(vo.status.label())).show_ui(ui, |ui| {
                            for s in [VoStatus::Proposed, VoStatus::Approved, VoStatus::Rejected] {
                                ui.selectable_value(&mut vo.status, s, tr(s.label()));
                            }
                        });
                        if ui.small_button("×").clicked() {
                            vo_del = Some(k);
                        }
                        ui.end_row();
                    }
                });
            });
            if let Some(k) = vo_del {
                st.variations.remove(k);
            }
        }

        // Quick IPC (ใบส่งงวดงาน 3 ฝ่าย) export bar right inside Payment Schedule dialog
        if !st.plan.items.is_empty() {
            ui.add_space(4.0);
            ui.separator();
            ui.horizontal(|ui| {
                let mut ipc_idx = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::unique("pay_dlg_ipc_idx"), || 0usize));
                if ipc_idx >= st.plan.items.len() {
                    ipc_idx = 0;
                }
                ui.label(RichText::new(if thai { "ใบส่งงวดงาน (IPC):" } else { "IPC Certificate:" }).strong());
                egui::ComboBox::from_id_salt("pay_dlg_ipc_sel")
                    .width(240.0)
                    .selected_text(format!("#{} {}", ipc_idx + 1, st.plan.items[ipc_idx].name))
                    .show_ui(ui, |ui| {
                        for (i, item) in st.plan.items.iter().enumerate() {
                            ui.selectable_value(&mut ipc_idx, i, format!("#{} {} ({:.0}%)", i + 1, item.name, item.percent));
                        }
                    });
                ui.data_mut(|d| d.insert_temp(egui::Id::unique("pay_dlg_ipc_idx"), ipc_idx));

                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(if thai { "พิมพ์ใบส่งงวดงาน (IPC .html)" } else { "Export IPC (.html)" })
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(0x1E, 0x5F, 0x30))
                        .corner_radius(5.0),
                    )
                    .clicked()
                {
                    let mut snap = app.doc.clone();
                    snap.payments = st.plan.clone();
                    snap.variations = st.variations.clone();
                    let status = app.status_instant().date();
                    if let Ok(html) = export_ipc_html(&snap, status, ipc_idx, thai) {
                        let fname = format!("IPC-{:02}.html", ipc_idx + 1);
                        #[cfg(target_arch = "wasm32")]
                        {
                            match crate::web_io::download_bytes(&fname, "text/html;charset=utf-8", html.as_bytes()) {
                                Ok(()) => app.status = format!("Exported {fname}"),
                                Err(e) => app.status = format!("Export failed: {e}"),
                            }
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        if let Some(p) = rfd::FileDialog::new().add_filter("HTML", &["html"]).set_file_name(&fname).save_file() {
                            match std::fs::write(&p, html) {
                                Ok(()) => app.status = format!("Exported {}", p.display()),
                                Err(e) => app.status = format!("Export failed: {e}"),
                            }
                        }
                    }
                }
            });
        }

        crate::dialogs::error_line(ui, &st.error);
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
    if done == Some(true) && (app.doc.payments != st.plan || app.doc.variations != st.variations) {
        app.checkpoint();
        app.doc.payments = st.plan.clone();
        app.doc.variations = st.variations.clone();
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Task, VariationOrder, VoStatus};
    use chrono::Duration;

    /// The schedule survives .mpp, .xml and .neramit, still pointing at the same tasks.
    #[test]
    fn saved_in_every_format() {
        let mut p = Project::new();
        p.tasks.clear();
        let d = NaiveDate::from_ymd_opt(2026, 3, 2).unwrap();
        for (k, name) in ["เตรียมงาน", "ส่งมอบงวด 1", "งานหลังคา"].iter().enumerate() {
            let mut t = p.new_task(name);
            t.start = d + Duration::days(k as i64);
            t.fixed_cost = 1000.0 * (k + 1) as f64;
            p.tasks.push(t);
        }
        crate::schedule::schedule(&mut p).unwrap();
        let target = p.tasks[1].uid;
        p.payments = PaymentPlan {
            contract_value: 2_500_000.0,
            advance_pct: 15.0,
            retention_pct: 5.0,
            items: vec![Payment { name: "งวดที่ 1".into(), percent: 40.0, task_uid: Some(target), ..Default::default() }, Payment { name: "งวดที่ 2".into(), amount: 1_500_000.0, paid: true, ..Default::default() }],
            ..Default::default()
        };
        let check = |q: &Project, how: &str| {
            assert_eq!(q.payments.contract_value, 2_500_000.0, "{how}");
            assert_eq!((q.payments.advance_pct, q.payments.retention_pct), (15.0, 5.0), "{how}");
            assert_eq!(q.payments.items.len(), 2, "{how}");
            let u = q.payments.items[0].task_uid.expect(how);
            assert_eq!(q.tasks.iter().find(|t| t.uid == u).map(|t| t.name.as_str()), Some("ส่งมอบงวด 1"), "{how}");
            assert_eq!((q.payments.items[1].amount, q.payments.items[1].paid, q.payments.items[1].task_uid), (1_500_000.0, true, None), "{how}");
        };
        let bytes = crate::mppt::save_new_mpp(&p).unwrap();
        check(&crate::mpp::load_mpp(&bytes).unwrap(), "mpp");
        let dir = std::env::temp_dir().join(format!("neramit-pay-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for ext in ["xml", "neramit"] {
            let f = dir.join(format!("plan.{ext}"));
            crate::fileio::save(&f, &p).unwrap();
            check(&crate::fileio::load(&f).unwrap(), ext);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn installments_from_milestones() {
        let mut p = Project::new();
        p.tasks.clear();
        let d = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
        let mut add = |name: &str, day: i64, cost: f64, ms: bool| {
            let mut t = Task::new(p.next_uid, name, d + Duration::days(day));
            p.next_uid += 1;
            t.finish = t.start;
            t.cost = cost;
            t.milestone = ms;
            t.duration = if ms { 0 } else { 1 };
            p.tasks.push(t);
        };
        add("ฐานราก", 0, 300.0, false);
        add("ส่งมอบฐานราก", 1, 0.0, true);
        add("โครงสร้าง", 2, 500.0, false);
        add("หลังคา", 3, 200.0, false);
        add("ส่งมอบงาน", 4, 0.0, true);
        let list = from_milestones(&p, true);
        assert_eq!(list.len(), 2);
        assert_eq!((list[0].name.as_str(), list[0].percent, list[1].percent), ("งวดที่ 1", 30.0, 70.0));
        assert_eq!(list[1].task_uid, Some(p.tasks[4].uid));
        // terms: 15 % advance and 5 % retention out of every installment
        p.payments = PaymentPlan { contract_value: 1_000_000.0, advance_pct: 15.0, retention_pct: 5.0, items: list, ..Default::default() };
        p.tasks[0].percent_complete = 100;
        p.tasks[1].percent_complete = 100;
        let s = schedule(&p, d + Duration::days(10));
        assert_eq!(s.advance_amount, 150_000.0);
        assert_eq!(s.rows[0].amount, 300_000.0);
        assert_eq!((s.rows[0].advance, s.rows[0].retention, s.rows[0].net), (45_000.0, 15_000.0, 240_000.0));
        assert_eq!(s.rows[0].status, Status::Due);
        assert_eq!(s.rows[1].status, Status::Late);
        assert!((s.pct_sum - 100.0).abs() < 1e-9);
        assert_eq!(s.due_net, 240_000.0);
        // a fixed amount wins over the percentage
        p.payments.items[1].amount = 650_000.0;
        p.payments.items[1].paid = true;
        let s = schedule(&p, d);
        assert!((s.rows[1].pct - 65.0).abs() < 1e-9);
        assert_eq!(s.rows[1].status, Status::Paid);
    }

    #[test]
    fn vat_wht_and_variation_orders_calculate_accurately() {
        let mut p = Project::new();
        let d = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        p.payments = PaymentPlan {
            contract_value: 1_000_000.0,
            advance_pct: 10.0,
            retention_pct: 5.0,
            vat_pct: 7.0,
            wht_pct: 3.0,
            items: vec![Payment { name: "งวดที่ 1".into(), percent: 100.0, ..Default::default() }],
        };
        p.variations.push(VariationOrder { id: 1, code: "VO-01".into(), title: "เพิ่มโรงจอดรถ".into(), amount: 200_000.0, days_impact: 14, status: VoStatus::Approved, date: Some(d), note: String::new() });
        p.variations.push(VariationOrder { id: 2, code: "VO-02".into(), title: "ยังไม่สรุป".into(), amount: 50_000.0, days_impact: 5, status: VoStatus::Proposed, date: Some(d), note: String::new() });
        let s = schedule(&p, d);
        assert_eq!(s.base_contract, 1_000_000.0);
        assert_eq!(s.vo_total, 200_000.0);
        assert_eq!(s.eot_days, 14);
        assert_eq!(s.contract, 1_200_000.0);
        // subtotal = 1,200,000 - 120,000 (adv) - 60,000 (ret) = 1,020,000
        assert!((s.rows[0].subtotal - 1_020_000.0).abs() < 1e-6);
        assert!((s.rows[0].vat - 71_400.0).abs() < 1e-6);
        assert!((s.rows[0].wht - 30_600.0).abs() < 1e-6);
        // net = 1,020,000 + 71,400 - 30,600 = 1,060,800
        assert!((s.rows[0].net - 1_060_800.0).abs() < 1e-6);
        assert!((s.vat_total - 71_400.0).abs() < 1e-6);
        assert!((s.wht_total - 30_600.0).abs() < 1e-6);
    }

    #[test]
    fn ipc_html_includes_tax_vo_and_baht_text() {
        let mut p = Project::new();
        p.title = "อาคารสำนักงาน 4 ชั้น".into();
        let d = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        p.payments = PaymentPlan {
            contract_value: 1_000_000.0,
            advance_pct: 10.0,
            retention_pct: 5.0,
            vat_pct: 7.0,
            wht_pct: 3.0,
            items: vec![
                Payment { name: "งวดที่ 1".into(), percent: 40.0, paid: true, ..Default::default() },
                Payment { name: "งวดที่ 2".into(), percent: 60.0, ..Default::default() },
            ],
        };
        p.variations.push(VariationOrder { id: 1, code: "VO-01".into(), title: "เพิ่มลิฟต์".into(), amount: 200_000.0, days_impact: 10, status: VoStatus::Approved, date: Some(d), note: String::new() });
        let html = export_ipc_html(&p, d, 1, true).unwrap();
        assert!(html.contains("ใบส่งมอบงวดงาน"));
        assert!(html.contains("งวดที่ 2"));
        assert!(html.contains("VO-01") || html.contains("200,000"));
        assert!(html.contains("บาท"));
        assert!(html.contains("window.print()"));
    }
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Generate a print-ready A4 Interim Payment Certificate (IPC — ใบส่งมอบงวดงาน) HTML document
/// for a specific 0-based installment index, including Original + Approved VO, cumulative progress,
/// Advance Recovery, Retention, VAT, WHT, Thai Baht Text, and 3 signature boxes.
pub fn export_ipc_html(doc: &Project, status: NaiveDate, idx: usize, thai: bool) -> Result<String, String> {
    let s = schedule(doc, status);
    let r = s.rows.get(idx).ok_or_else(|| format!("Installment index {idx} out of range"))?;
    let prev_gross: f64 = s.rows[..idx].iter().map(|x| x.amount).sum();
    let prev_adv: f64 = s.rows[..idx].iter().map(|x| x.advance).sum();
    let prev_ret: f64 = s.rows[..idx].iter().map(|x| x.retention).sum();
    let prev_sub: f64 = s.rows[..idx].iter().map(|x| x.subtotal).sum();
    let prev_vat: f64 = s.rows[..idx].iter().map(|x| x.vat).sum();
    let prev_wht: f64 = s.rows[..idx].iter().map(|x| x.wht).sum();
    let prev_net: f64 = s.rows[..idx].iter().map(|x| x.net).sum();

    let fmt = |v: f64| crate::util::fmt_money(v);
    let title = if doc.title.trim().is_empty() { "Neramit Planner Project" } else { doc.title.trim() };
    let company = if doc.company.trim().is_empty() { "-" } else { doc.company.trim() };
    let manager = if doc.manager.trim().is_empty() { "-" } else { doc.manager.trim() };
    let due_str = r.due.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_else(|| "-".into());
    let baht_words = crate::thai::baht_text(r.net.max(0.0));
    let plan = &doc.payments;

    let heading = if thai { "ใบส่งมอบงวดงานและคำขอเบิกเงิน (IPC)" } else { "Interim Payment Certificate (IPC)" };
    let print_btn = if thai { "พิมพ์ / บันทึกเป็น PDF" } else { "Print / Save as PDF" };

    Ok(format!(
        r#"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<title>{heading} - {inst}</title>
<style>
@page{{size:A4;margin:14mm}}
body{{font-family:'Leelawadee UI','Segoe UI',system-ui,sans-serif;color:#111827;margin:0;background:#f3f4f6}}
.sheet{{max-width:800px;margin:16px auto;background:#fff;padding:28px 32px;box-shadow:0 2px 8px rgba(0,0,0,.08);border-radius:6px}}
.toolbar{{max-width:800px;margin:12px auto 0;text-align:right}}
.toolbar button{{background:#217346;color:#fff;border:0;padding:8px 16px;border-radius:6px;font-size:13px;font-weight:600;cursor:pointer}}
h1{{margin:0 0 4px;font-size:20px;color:#1b5e20}}
.meta{{display:grid;grid-template-columns:1fr 1fr;gap:6px 20px;font-size:13px;margin:14px 0;padding:12px;background:#f9fafb;border:1px solid #e5e7eb;border-radius:6px}}
table{{width:100%;border-collapse:collapse;margin-top:12px;font-size:13px}}
th,td{{border:1px solid #d1d5db;padding:8px 10px}}
th{{background:#f3f4f6;text-align:left}}
td.num,th.num{{text-align:right;font-variant-numeric:tabular-nums}}
tr.total td{{font-weight:700;background:#ecfdf5;font-size:14px}}
.baht{{margin-top:10px;padding:10px 12px;background:#f0fdf4;border:1px solid #86efac;border-radius:6px;font-size:13px;font-weight:600;color:#166534}}
.sigs{{display:grid;grid-template-columns:repeat(3,1fr);gap:18px;margin-top:36px;text-align:center;font-size:12px}}
.sig-box{{border-top:1px solid #374151;padding-top:8px;margin-top:44px}}
@media print{{body{{background:#fff}}.toolbar{{display:none}}.sheet{{box-shadow:none;margin:0;padding:0}}}}
</style>
</head>
<body>
<div class="toolbar"><button onclick="window.print()">{print_btn}</button></div>
<div class="sheet">
  <div style="display:flex;align-items:center;margin-bottom:4px;">{logo}<div><h1>{heading}</h1><div style="font-size:13px;color:#4b5563">{proj}</div></div></div>
  <div class="meta">
    <div><strong>{l_comp}:</strong> {company}</div>
    <div><strong>{l_date}:</strong> {status_d}</div>
    <div><strong>{l_mgr}:</strong> {manager}</div>
    <div><strong>{l_inst}:</strong> {inst} ({pct:.2}%)</div>
    <div><strong>{l_cond}:</strong> {cond}</div>
    <div><strong>{l_due}:</strong> {due_str}</div>
  </div>
  <table>
    <thead><tr><th>{l_contract_hdr}</th><th class="num">{l_amt}</th></tr></thead>
    <tbody>
      <tr><td>{l_orig}</td><td class="num">{orig}</td></tr>
      <tr><td>{l_vo} (EOT: {eot:+} d)</td><td class="num">{vo}</td></tr>
      <tr class="total"><td>{l_rev}</td><td class="num">{rev}</td></tr>
    </tbody>
  </table>
  <table>
    <thead>
      <tr>
        <th>{l_item}</th>
        <th class="num">{l_prev}</th>
        <th class="num">{l_curr}</th>
        <th class="num">{l_cum}</th>
      </tr>
    </thead>
    <tbody>
      <tr><td>{l_gross}</td><td class="num">{p_gross}</td><td class="num">{c_gross}</td><td class="num">{t_gross}</td></tr>
      <tr><td>{l_adv} ({adv_p:.2}%)</td><td class="num">-{p_adv}</td><td class="num">-{c_adv}</td><td class="num">-{t_adv}</td></tr>
      <tr><td>{l_ret} ({ret_p:.2}%)</td><td class="num">-{p_ret}</td><td class="num">-{c_ret}</td><td class="num">-{t_ret}</td></tr>
      <tr><td><strong>{l_sub}</strong></td><td class="num">{p_sub}</td><td class="num"><strong>{c_sub}</strong></td><td class="num">{t_sub}</td></tr>
      <tr><td>{l_vat} ({vat_p:.2}%)</td><td class="num">+{p_vat}</td><td class="num">+{c_vat}</td><td class="num">+{t_vat}</td></tr>
      <tr><td>{l_wht} ({wht_p:.2}%)</td><td class="num">-{p_wht}</td><td class="num">-{c_wht}</td><td class="num">-{t_wht}</td></tr>
      <tr class="total"><td>{l_net}</td><td class="num">{p_net}</td><td class="num">{c_net}</td><td class="num">{t_net}</td></tr>
    </tbody>
  </table>
  <div class="baht">{l_words}: ({baht_words})</div>
  <div class="sigs">
    <div><div class="sig-box">{s1}<br>วันที่ ____/____/______</div></div>
    <div><div class="sig-box">{s2}<br>วันที่ ____/____/______</div></div>
    <div><div class="sig-box">{s3}<br>วันที่ ____/____/______</div></div>
  </div>
</div>
</body>
</html>"#,
        lang = if thai { "th" } else { "en" },
        logo = crate::submittals::logo_img_html(doc, 46),
        heading = heading,
        print_btn = print_btn,
        proj = html_esc(title),
        company = html_esc(company),
        manager = html_esc(manager),
        status_d = status.format("%d/%m/%Y"),
        inst = html_esc(&r.name),
        pct = r.pct,
        cond = html_esc(if r.condition.is_empty() { "-" } else { &r.condition }),
        due_str = due_str,
        l_comp = if thai { "บริษัท / องค์กร" } else { "Company" },
        l_date = if thai { "วันที่ออกเอกสาร" } else { "Certificate Date" },
        l_mgr = if thai { "ผู้จัดการโครงการ" } else { "Project Manager" },
        l_inst = if thai { "งวดงาน" } else { "Installment" },
        l_cond = if thai { "เงื่อนไขส่งมอบ" } else { "Milestone / Condition" },
        l_due = if thai { "กำหนดส่งมอบ" } else { "Due Date" },
        l_contract_hdr = if thai { "สรุปมูลค่าสัญญา" } else { "Contract Summary" },
        l_amt = if thai { "จำนวนเงิน" } else { "Amount" },
        l_orig = if thai { "มูลค่าสัญญาเดิม (Original Contract)" } else { "Original Contract Value" },
        l_vo = if thai { "งานเพิ่ม-ลดที่อนุมัติแล้ว (Approved VO)" } else { "Approved Variation Orders (VO)" },
        l_rev = if thai { "มูลค่าสัญญาปรับปรุง (Revised Contract)" } else { "Revised Contract Value" },
        orig = fmt(s.base_contract),
        vo = fmt(s.vo_total),
        eot = s.eot_days,
        rev = fmt(s.contract),
        l_item = if thai { "รายการคำนวณเบิกงวด" } else { "Payment Breakdown" },
        l_prev = if thai { "สะสมงวดก่อน" } else { "Previous" },
        l_curr = if thai { "งวดปัจจุบัน" } else { "This Period" },
        l_cum = if thai { "สะสมถึงงวดนี้" } else { "Cumulative" },
        l_gross = if thai { "มูลค่างานตามงวด (Gross)" } else { "Gross Work Certified" },
        l_adv = if thai { "หัก คืนเงินล่วงหน้า" } else { "Less: Advance Recovery" },
        l_ret = if thai { "หัก เงินประกันผลงาน" } else { "Less: Retention" },
        l_sub = if thai { "ยอดก่อนภาษี (Subtotal)" } else { "Subtotal" },
        l_vat = if thai { "บวก ภาษีมูลค่าเพิ่ม (VAT)" } else { "Add: VAT" },
        l_wht = if thai { "หัก ภาษี ณ ที่จ่าย (WHT)" } else { "Less: Withholding Tax (WHT)" },
        l_net = if thai { "ยอดสุทธิที่ต้องชำระ (Net Payable)" } else { "Net Payable Amount" },
        adv_p = plan.advance_pct,
        ret_p = plan.retention_pct,
        vat_p = plan.vat_pct,
        wht_p = plan.wht_pct,
        p_gross = fmt(prev_gross),
        c_gross = fmt(r.amount),
        t_gross = fmt(prev_gross + r.amount),
        p_adv = fmt(prev_adv),
        c_adv = fmt(r.advance),
        t_adv = fmt(prev_adv + r.advance),
        p_ret = fmt(prev_ret),
        c_ret = fmt(r.retention),
        t_ret = fmt(prev_ret + r.retention),
        p_sub = fmt(prev_sub),
        c_sub = fmt(r.subtotal),
        t_sub = fmt(prev_sub + r.subtotal),
        p_vat = fmt(prev_vat),
        c_vat = fmt(r.vat),
        t_vat = fmt(prev_vat + r.vat),
        p_wht = fmt(prev_wht),
        c_wht = fmt(r.wht),
        t_wht = fmt(prev_wht + r.wht),
        p_net = fmt(prev_net),
        c_net = fmt(r.net),
        t_net = fmt(prev_net + r.net),
        l_words = if thai { "จำนวนเงินสุทธิ (ตัวอักษร)" } else { "Net Payable (Thai Baht Text)" },
        baht_words = baht_words,
        s1 = if thai { "ผู้ส่งมอบงาน / ผู้รับเหมา" } else { "Contractor / Prepared By" },
        s2 = if thai { "ผู้ควบคุมงาน / ผู้ตรวจสอบ" } else { "Site Engineer / Checked By" },
        s3 = if thai { "ผู้อนุมัติจ่ายเงิน / เจ้าของโครงการ" } else { "Owner / Approved By" },
    ))
}

