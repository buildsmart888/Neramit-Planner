//! Daily Site & Weather Log (บันทึกประจำวันหน้างาน: สภาพอากาศ, ชั่วโมงฝนตก/หยุดงาน, กำลังคน, เครื่องจักร).

use crate::app::App;
use crate::i18n::tr;
use crate::model::{SiteLogEntry, WeatherKind};
use crate::theme;
use eframe::egui::{self, Color32, RichText};

#[derive(Clone, Debug)]
pub struct SiteLogState {
    pub logs: Vec<SiteLogEntry>,
    pub new_work: String,
    pub new_issues: String,
    pub new_weather: WeatherKind,
    pub new_rain_hrs: f64,
    pub new_workers: u32,
    pub new_equipment: u32,
}

pub fn open(app: &mut App) {
    app.dialog = Some(crate::dialogs::Dialog::SiteLog(SiteLogState {
        logs: app.doc.site_logs.clone(),
        new_work: String::new(),
        new_issues: String::new(),
        new_weather: WeatherKind::Clear,
        new_rain_hrs: 0.0,
        new_workers: 10,
        new_equipment: 1,
    }));
}

pub fn dialog(app: &mut App, ctx: &egui::Context, st: &mut SiteLogState) -> Option<bool> {
    let mut done = None;
    let today = app.status_instant().date();
    crate::theme::modal(egui::Id::unique("site_log_dlg")).show(ctx, |ui| {
        crate::theme::dialog_spacing(ui);
        let dlg_w = (ctx.content_rect().width() - 32.0).clamp(300.0, 860.0);
        ui.set_width(dlg_w);
        ui.label(RichText::new(tr("Daily Site & Weather Log")).strong().size(15.0));
        ui.add_space(4.0);

        let total_rain: f64 = st.logs.iter().map(|l| l.rain_delay_hours).sum();
        let peak_workers: u32 = st.logs.iter().map(|l| l.workers_count).max().unwrap_or(0);
        let avg_workers: f64 = if st.logs.is_empty() {
            0.0
        } else {
            st.logs.iter().map(|l| l.workers_count as f64).sum::<f64>() / st.logs.len() as f64
        };
        ui.label(
            RichText::new(format!(
                "{}: {}   |   {}: {:.1} h   |   {}: {} (avg {:.1})",
                tr("Logged Days"),
                st.logs.len(),
                tr("Rain Delay"),
                total_rain,
                tr("Peak Manpower"),
                peak_workers,
                avg_workers
            ))
            .strong()
            .color(theme::accent()),
        );
        ui.add_space(6.0);

        // Quick-add row
        ui.horizontal(|ui| {
            ui.label(tr("Weather"));
            egui::ComboBox::from_id_salt("sl_new_w").width(110.0).selected_text(tr(st.new_weather.label())).show_ui(ui, |ui| {
                for w in [WeatherKind::Clear, WeatherKind::Cloudy, WeatherKind::LightRain, WeatherKind::HeavyRain, WeatherKind::Storm] {
                    ui.selectable_value(&mut st.new_weather, w, tr(w.label()));
                }
            });
            ui.label(tr("Rain (h)"));
            ui.add(egui::DragValue::new(&mut st.new_rain_hrs).range(0.0..=24.0).speed(0.5));
            ui.label(tr("Workers"));
            ui.add(egui::DragValue::new(&mut st.new_workers).range(0..=5000));
            ui.label(tr("Equip."));
            ui.add(egui::DragValue::new(&mut st.new_equipment).range(0..=500));
        });
        ui.horizontal(|ui| {
            ui.add_sized([340.0, 22.0], egui::TextEdit::singleline(&mut st.new_work).hint_text(tr("Work performed today...")));
            ui.add_sized([280.0, 22.0], egui::TextEdit::singleline(&mut st.new_issues).hint_text(tr("Issues / delays / remarks...")));
            if ui.button(tr("+ Add Log")).clicked() {
                let id = st.logs.iter().map(|l| l.id).max().unwrap_or(0) + 1;
                st.logs.push(SiteLogEntry {
                    id,
                    date: today,
                    weather: st.new_weather,
                    rain_delay_hours: st.new_rain_hrs,
                    workers_count: st.new_workers,
                    equipment_count: st.new_equipment,
                    work_done: st.new_work.trim().to_string(),
                    issues: st.new_issues.trim().to_string(),
                });
                st.logs.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
                st.new_work.clear();
                st.new_issues.clear();
                st.new_rain_hrs = 0.0;
            }
        });
        ui.separator();

        let mut remove = None;
        egui::ScrollArea::both().id_salt("sl_scroll").max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
            if st.logs.is_empty() {
                ui.label(RichText::new(tr("No site logs yet. Add a daily log above.")).color(theme::text_dim()));
                return;
            }
            egui::Grid::new("sl_grid").striped(true).num_columns(7).spacing([8.0, 4.0]).show(ui, |ui| {
                for h in ["Date", "Weather", "Rain (h)", "Workers", "Work Performed", "Issues / Remarks", ""] {
                    ui.label(RichText::new(tr(h)).strong());
                }
                ui.end_row();
                for (k, entry) in st.logs.iter_mut().enumerate() {
                    ui.label(entry.date.format("%d/%m/%Y").to_string());
                    egui::ComboBox::from_id_salt(("sl_w", k)).width(105.0).selected_text(tr(entry.weather.label())).show_ui(ui, |ui| {
                        for w in [WeatherKind::Clear, WeatherKind::Cloudy, WeatherKind::LightRain, WeatherKind::HeavyRain, WeatherKind::Storm] {
                            ui.selectable_value(&mut entry.weather, w, tr(w.label()));
                        }
                    });
                    let rain_col = if entry.rain_delay_hours > 0.0 { Color32::from_rgb(0xC4, 0x31, 0x4B) } else { theme::text_color() };
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut entry.rain_delay_hours).range(0.0..=24.0).speed(0.5));
                        if entry.rain_delay_hours > 0.0 {
                            ui.label(RichText::new("!").strong().color(rain_col));
                        }
                    });
                    ui.add(egui::DragValue::new(&mut entry.workers_count).range(0..=5000));
                    ui.add_sized([220.0, 22.0], egui::TextEdit::singleline(&mut entry.work_done));
                    ui.add_sized([190.0, 22.0], egui::TextEdit::singleline(&mut entry.issues));
                    if ui.small_button("×").clicked() {
                        remove = Some(k);
                    }
                    ui.end_row();
                }
            });
        });
        if let Some(k) = remove {
            st.logs.remove(k);
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let thai = crate::i18n::is_thai();
            let eot_days = (total_rain / 8.0).ceil() as i64;
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(if thai {
                            format!("ส่งออกรายงานขอขยายเวลาฝนตก EOT ({eot_days} วัน) (.html)")
                        } else {
                            format!("Export Weather EOT Claim ({eot_days}d) (.html)")
                        })
                        .strong()
                        .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(0x1E, 0x5F, 0x30))
                    .corner_radius(5.0),
                )
                .clicked()
            {
                let html = export_eot_claim_html(&app.doc, &st.logs, today, thai);
                let fname = format!("EOT-Weather-Claim-{}.html", today.format("%Y%m%d"));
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
    if done == Some(true) && app.doc.site_logs != st.logs {
        app.checkpoint();
        app.doc.site_logs = st.logs.clone();
    }
    done
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Generate a print-ready A4 Weather Delay & Extension of Time (EOT) Claim HTML report
/// from Daily Site & Weather Logs with 3-party signature block.
pub fn export_eot_claim_html(doc: &crate::model::Project, logs: &[SiteLogEntry], status: chrono::NaiveDate, thai: bool) -> String {
    let title = if doc.title.trim().is_empty() {
        if thai { "โครงการก่อสร้าง" } else { "Construction Project" }
    } else {
        doc.title.trim()
    };
    let owner = if doc.owner.trim().is_empty() { "-" } else { doc.owner.trim() };
    let contractor = if doc.contractor.trim().is_empty() { "-" } else { doc.contractor.trim() };
    let consultant = if doc.consultant.trim().is_empty() { "-" } else { doc.consultant.trim() };
    let location = if doc.location.trim().is_empty() { "-" } else { doc.location.trim() };

    let mut sorted = logs.to_vec();
    sorted.sort_by(|a, b| a.date.cmp(&b.date).then(a.id.cmp(&b.id)));

    let total_rain: f64 = sorted.iter().map(|l| l.rain_delay_hours).sum();
    let rainy_days = sorted.iter().filter(|l| l.rain_delay_hours > 0.0).count();
    let eot_days = (total_rain / 8.0).ceil() as i64;
    let orig_finish = doc.finish_date();
    let proposed_finish = orig_finish + chrono::Duration::days(eot_days);

    let mut rows_html = String::new();
    for (i, l) in sorted.iter().enumerate() {
        let cls = if l.rain_delay_hours > 0.0 { " class=\"rain\"" } else { "" };
        rows_html.push_str(&format!(
            "<tr{cls}><td>{}</td><td>{}</td><td>{}</td><td class=\"num\">{:.1}</td><td class=\"num\">{}</td><td>{}</td><td>{}</td></tr>\n",
            i + 1,
            l.date.format("%d/%m/%Y"),
            html_esc(if thai {
                match l.weather {
                    WeatherKind::Clear => "แจ่มใส",
                    WeatherKind::Cloudy => "มีเมฆมาก",
                    WeatherKind::LightRain => "ฝนตกปรอย",
                    WeatherKind::HeavyRain => "ฝนตกหนัก",
                    WeatherKind::Storm => "พายุฝนฟ้าคะนอง",
                }
            } else {
                l.weather.label()
            }),
            l.rain_delay_hours,
            l.workers_count,
            html_esc(if l.work_done.is_empty() { "-" } else { &l.work_done }),
            html_esc(if l.issues.is_empty() { "-" } else { &l.issues }),
        ));
    }
    if rows_html.is_empty() {
        rows_html.push_str(&format!(
            "<tr><td colspan=\"7\" style=\"text-align:center;color:#64748b;\">{}</td></tr>",
            if thai { "ยังไม่มีบันทึกประจำวันหน้างาน" } else { "No daily site logs recorded" }
        ));
    }

    format!(
        r#"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<title>{heading} — {proj}</title>
<style>
  @page {{ size: A4 portrait; margin: 14mm; }}
  body {{ font-family: "Sarabun", "Noto Sans Thai", "Segoe UI", sans-serif; color: #1b2a1e; margin: 0; background: #f4f7f5; }}
  .sheet {{ max-width: 820px; margin: 16px auto; background: #fff; padding: 26px 30px; box-shadow: 0 2px 10px rgba(0,0,0,.08); border-top: 6px solid #1E5F30; }}
  .top {{ display: flex; justify-content: space-between; align-items: flex-start; border-bottom: 2px solid #1E5F30; padding-bottom: 10px; margin-bottom: 14px; }}
  h1 {{ margin: 0; font-size: 19px; color: #1E5F30; }}
  .sub {{ font-size: 12px; color: #526658; margin-top: 3px; }}
  .print-btn {{ background: #1E5F30; color: #fff; border: none; padding: 7px 14px; border-radius: 6px; cursor: pointer; font-weight: 600; }}
  .meta {{ display: grid; grid-template-columns: 1fr 1fr; gap: 6px 18px; font-size: 12.5px; margin-bottom: 14px; background: #EEF6F0; padding: 10px 14px; border-radius: 6px; }}
  .kpis {{ display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin-bottom: 16px; }}
  .kpi {{ border: 1px solid #cde0d2; border-radius: 6px; padding: 10px; background: #fafdfb; }}
  .kpi .lbl {{ font-size: 11px; color: #526658; }}
  .kpi .val {{ font-size: 18px; font-weight: 700; color: #1E5F30; margin-top: 2px; }}
  .kpi.warn .val {{ color: #B45309; }}
  table {{ width: 100%; border-collapse: collapse; font-size: 12px; margin-bottom: 16px; }}
  th {{ background: #1E5F30; color: #fff; text-align: left; padding: 7px 8px; }}
  td {{ border-bottom: 1px solid #dce6df; padding: 6px 8px; vertical-align: top; }}
  tr.rain td {{ background: #FFF8EB; }}
  .num {{ text-align: right; font-variant-numeric: tabular-nums; }}
  .summary-box {{ background: #EEF6F0; border-left: 4px solid #D99B1E; padding: 10px 14px; font-size: 12.5px; margin-bottom: 22px; }}
  .sigs {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: 18px; text-align: center; font-size: 12px; margin-top: 26px; }}
  .sig-box {{ border-top: 1px solid #475569; padding-top: 8px; margin-top: 44px; }}
  @media print {{ body {{ background: #fff; }} .sheet {{ box-shadow: none; margin: 0; padding: 0; }} .print-btn {{ display: none; }} }}
</style>
</head>
<body>
<div class="sheet">
  <div class="top">
    <div style="display:flex;align-items:center;">{logo}<div>
      <h1>{heading}</h1>
      <div class="sub">{proj}</div>
    </div></div>
    <button class="print-btn" onclick="window.print()">{print_btn}</button>
  </div>
  <div class="meta">
    <div><strong>{l_owner}:</strong> {owner}</div>
    <div><strong>{l_date}:</strong> {status_d}</div>
    <div><strong>{l_contractor}:</strong> {contractor}</div>
    <div><strong>{l_loc}:</strong> {location}</div>
    <div><strong>{l_consultant}:</strong> {consultant}</div>
    <div><strong>{l_orig_fin}:</strong> {orig_fin} → <strong>{prop_fin}</strong></div>
  </div>
  <div class="kpis">
    <div class="kpi"><div class="lbl">{k_days}</div><div class="val">{rainy_days}</div></div>
    <div class="kpi warn"><div class="lbl">{k_hrs}</div><div class="val">{total_rain:.1} h</div></div>
    <div class="kpi warn"><div class="lbl">{k_eot}</div><div class="val">+{eot_days} {u_day}</div></div>
    <div class="kpi"><div class="lbl">{k_newfin}</div><div class="val" style="font-size:15px;">{prop_fin}</div></div>
  </div>
  <table>
    <thead>
      <tr>
        <th style="width:32px;">#</th>
        <th style="width:82px;">{c_date}</th>
        <th style="width:105px;">{c_weather}</th>
        <th class="num" style="width:68px;">{c_rain}</th>
        <th class="num" style="width:60px;">{c_work_n}</th>
        <th>{c_done}</th>
        <th>{c_issue}</th>
      </tr>
    </thead>
    <tbody>
      {rows_html}
    </tbody>
  </table>
  <div class="summary-box">{summary_text}</div>
  <div class="sigs">
    <div><div class="sig-box">{s1}<br>{l_sig_date}</div></div>
    <div><div class="sig-box">{s2}<br>{l_sig_date}</div></div>
    <div><div class="sig-box">{s3}<br>{l_sig_date}</div></div>
  </div>
</div>
</body>
</html>"#,
        lang = if thai { "th" } else { "en" },
        logo = crate::submittals::logo_img_html(doc, 46),
        heading = if thai { "รายงานสรุปผลกระทบจากฝนตกและขอขยายอายุสัญญา (EOT Claim)" } else { "Weather Delay & Extension of Time (EOT) Claim Report" },
        proj = html_esc(title),
        print_btn = if thai { "พิมพ์ / Save PDF" } else { "Print / Save PDF" },
        l_owner = if thai { "เจ้าของโครงการ" } else { "Owner" },
        l_date = if thai { "วันที่จัดทำรายงาน" } else { "Report Date" },
        l_contractor = if thai { "ผู้รับเหมา" } else { "Contractor" },
        l_loc = if thai { "สถานที่ก่อสร้าง" } else { "Location" },
        l_consultant = if thai { "ผู้ควบคุมงาน / คอนซัลต์" } else { "Consultant" },
        l_orig_fin = if thai { "กำหนดแล้วเสร็จ" } else { "Completion Date" },
        owner = html_esc(owner),
        contractor = html_esc(contractor),
        consultant = html_esc(consultant),
        location = html_esc(location),
        status_d = status.format("%d/%m/%Y"),
        orig_fin = orig_finish.format("%d/%m/%Y"),
        prop_fin = proposed_finish.format("%d/%m/%Y"),
        k_days = if thai { "จำนวนวันที่มีฝนกระทบ" } else { "Rain-Impacted Days" },
        k_hrs = if thai { "ชั่วโมงฝนตกรวม" } else { "Total Rain Delay" },
        k_eot = if thai { "ขอขยายเวลา (8 ชม./วัน)" } else { "Claimed EOT (8h/day)" },
        k_newfin = if thai { "วันแล้วเสร็จใหม่ที่เสนอ" } else { "Proposed New Finish" },
        rainy_days = rainy_days,
        total_rain = total_rain,
        eot_days = eot_days,
        u_day = if thai { "วัน" } else { "days" },
        c_date = if thai { "วันที่" } else { "Date" },
        c_weather = if thai { "สภาพอากาศ" } else { "Weather" },
        c_rain = if thai { "ฝนตก (ชม.)" } else { "Rain (h)" },
        c_work_n = if thai { "คนงาน" } else { "Crew" },
        c_done = if thai { "รายละเอียดงานที่ดำเนินการ" } else { "Work Performed" },
        c_issue = if thai { "อุปสรรค / ผลกระทบหน้างาน" } else { "Delay Impact / Remarks" },
        rows_html = rows_html,
        summary_text = if thai {
            format!(
                "<strong>สรุปคำขอขยายอายุสัญญา:</strong> จากบันทึกประจำวันหน้างาน (Daily Site Log) พบว่ามีฝนตกกระทบการทำงานรวม <strong>{rainy_days} วัน</strong> คิดเป็นชั่วโมงหยุดงานสะสม <strong>{total_rain:.1} ชั่วโมง</strong> (เทียบเท่า <strong>{eot_days} วันทำงาน</strong> ที่ 8 ชม./วัน) จึงขอเสนอขยายกำหนดแล้วเสร็จจากเดิมวันที่ <strong>{}</strong> เป็นวันที่ <strong>{}</strong>",
                orig_finish.format("%d/%m/%Y"),
                proposed_finish.format("%d/%m/%Y")
            )
        } else {
            format!(
                "<strong>EOT Claim Summary:</strong> Based on Daily Site Logs, inclement weather impacted <strong>{rainy_days} working day(s)</strong> totaling <strong>{total_rain:.1} delay hours</strong> (equivalent to <strong>{eot_days} day(s)</strong> at 8h/day). Contractor requests revising completion date from <strong>{}</strong> to <strong>{}</strong>.",
                orig_finish.format("%d/%m/%Y"),
                proposed_finish.format("%d/%m/%Y")
            )
        },
        s1 = if thai { "ผู้จัดทำ / ผู้รับเหมา" } else { "Contractor / Prepared By" },
        s2 = if thai { "ผู้ตรวจสอบ / ผู้ควบคุมงาน" } else { "Consultant / Verified By" },
        s3 = if thai { "ผู้อนุมัติ / เจ้าของโครงการ" } else { "Owner / Approved By" },
        l_sig_date = if thai { "วันที่ ____/____/______" } else { "Date ____/____/______" },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Project;
    use chrono::NaiveDate;

    #[test]
    fn site_log_rain_delay_sums_accurately() {
        let mut p = Project::new();
        let d = NaiveDate::from_ymd_opt(2026, 7, 10).unwrap();
        p.site_logs.push(SiteLogEntry {
            id: 1,
            date: d,
            weather: WeatherKind::HeavyRain,
            rain_delay_hours: 3.5,
            workers_count: 24,
            equipment_count: 2,
            work_done: "เทคอนกรีตเสาชั้น 2".into(),
            issues: "ฝนตกหนักบ่าย 2".into(),
        });
        p.site_logs.push(SiteLogEntry {
            id: 2,
            date: d + chrono::Duration::days(1),
            weather: WeatherKind::Clear,
            rain_delay_hours: 0.0,
            workers_count: 28,
            equipment_count: 3,
            work_done: "แกะแบบและบ่มคอนกรีต".into(),
            issues: String::new(),
        });
        assert!((p.total_rain_delay_hours() - 3.5).abs() < 1e-6);
    }
}
