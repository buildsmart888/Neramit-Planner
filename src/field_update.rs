//! Field Progress Round-Trip (Phase 4 Upgraded):
//! Export a mobile-ready single-file offline HTML form for site foremen to update % Complete,
//! 4-Point Make-Ready status (แบบ/วัสดุ/พื้นที่/HSE), Daily Site & Weather Log, and copy a ready-to-send
//! LINE daily report — then import the resulting JSON back with a Preview Diff.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::model::{MakeReadyCheck, Project, SiteLogEntry, WeatherKind};
use crate::theme;
use chrono::NaiveDate;
use eframe::egui::{self, Color32, RichText};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldSiteLog {
    #[serde(default)]
    pub weather: String,
    #[serde(default)]
    pub rain_delay_hours: f64,
    #[serde(default)]
    pub workers_count: u32,
    #[serde(default)]
    pub work_done: String,
    #[serde(default)]
    pub issues: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldUpdateItem {
    pub uid: u32,
    pub percent_complete: u8,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub make_ready: Option<MakeReadyCheck>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldUpdatePayload {
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub site_log: Option<FieldSiteLog>,
    #[serde(default)]
    pub updates: Vec<FieldUpdateItem>,
}

#[derive(Clone, Debug)]
pub struct DiffRow {
    pub uid: u32,
    pub task_idx: usize,
    pub name: String,
    pub old_pct: u8,
    pub new_pct: u8,
    pub note: String,
    pub make_ready: Option<MakeReadyCheck>,
    pub apply: bool,
}

#[derive(Clone, Debug)]
pub struct FieldImportState {
    pub source_name: String,
    pub rows: Vec<DiffRow>,
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Generate a standalone mobile-friendly HTML form (with Make-Ready 4-point checks, Daily Site Log,
/// LINE copy button, and `.json` round-trip export) for site foremen.
pub fn export_field_form_html(doc: &Project, status: NaiveDate, thai: bool) -> String {
    let title = if doc.title.trim().is_empty() {
        if thai { "อัปเดตความคืบหน้าหน้างาน" } else { "Site Progress Update" }
    } else {
        doc.title.trim()
    };
    let mut rows_html = String::new();
    for t in doc.tasks.iter().filter(|t| t.active && !t.is_summary) {
        let name = html_esc(t.name.trim());
        let dates = format!("{} - {}", t.start.format("%d/%m/%Y"), t.finish.format("%d/%m/%Y"));
        let note_ph = if thai { "หมายเหตุหน้างาน..." } else { "Site note..." };
        let mr = doc.make_ready.get(&t.uid).cloned().unwrap_or_default();
        rows_html.push_str(&format!(
            r#"<tr data-uid="{uid}" data-old="{pct}" data-d="{d}" data-m="{m}" data-a="{a}" data-h="{h}">
<td>
  <strong>{name}</strong>
  <div class="sub">{dates}</div>
  <div class="mr-row">
    <button type="button" class="mr-btn s{d}" data-k="d" onclick="cycleMr(this)">{l_d}</button>
    <button type="button" class="mr-btn s{m}" data-k="m" onclick="cycleMr(this)">{l_m}</button>
    <button type="button" class="mr-btn s{a}" data-k="a" onclick="cycleMr(this)">{l_a}</button>
    <button type="button" class="mr-btn s{h}" data-k="h" onclick="cycleMr(this)">{l_h}</button>
  </div>
</td>
<td style="white-space:nowrap;"><input type="number" class="pct" min="0" max="100" value="{pct}"> %</td>
<td><input type="text" class="note" placeholder="{note_ph}"></td>
</tr>
"#,
            uid = t.uid,
            pct = t.percent_complete.min(100),
            d = mr.drawing,
            m = mr.material,
            a = mr.area,
            h = mr.hse,
            name = name,
            dates = dates,
            note_ph = note_ph,
            l_d = if thai { "แบบ" } else { "Dwg" },
            l_m = if thai { "วัสดุ" } else { "Mat" },
            l_a = if thai { "พื้นที่" } else { "Area" },
            l_h = "HSE",
        ));
    }
    let h_title = html_esc(title);
    let lbl_btn = if thai { "ดาวน์โหลดไฟล์อัปเดต (.json)" } else { "Download Update (.json)" };
    let lbl_line = if thai { "คัดลอกสรุปส่ง LINE" } else { "Copy LINE Summary" };
    let lbl_hint = if thai {
        "กรอกสภาพอากาศ/คนงานประจำวัน, อัปเดต % งาน, และแตะปุ่ม Make-Ready (เขียว=พร้อม, เหลือง=รอ, แดง=ติดขัด) แล้วส่งไฟล์ .json กลับให้ PM"
    } else {
        "Log daily weather/manpower, update task %, tap Make-Ready badges (Green=Ready, Yellow=Wait, Red=Blocked), then export .json."
    };

    format!(
        r#"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{h_title} - Field Update</title>
<style>
body{{font-family:'Sarabun','Leelawadee UI','Segoe UI',system-ui,sans-serif;margin:0;background:#f4f7f5;color:#1b2a1e}}
header{{background:#1E5F30;color:#fff;padding:16px 18px}}
header h1{{margin:0;font-size:18px}}
header p{{margin:4px 0 0;font-size:12.5px;opacity:.9}}
main{{max-width:920px;margin:14px auto;padding:0 12px 84px}}
.hint{{background:#EEF6F0;border-left:4px solid #1E5F30;padding:10px 12px;border-radius:6px;font-size:13px;margin-bottom:12px}}
.card{{background:#fff;border-radius:8px;padding:14px;box-shadow:0 1px 4px rgba(0,0,0,.07);margin-bottom:14px;border:1px solid #d7e4db}}
.card h2{{margin:0 0 10px;font-size:15px;color:#1E5F30}}
.grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:10px;margin-bottom:8px}}
.field label{{display:block;font-size:11.5px;color:#526658;margin-bottom:3px;font-weight:600}}
.field input,.field select{{width:100%;box-sizing:border-box;padding:8px;font-size:14px;border:1px solid #cbd5e1;border-radius:6px}}
table{{width:100%;border-collapse:collapse;background:#fff;border-radius:8px;overflow:hidden;box-shadow:0 1px 4px rgba(0,0,0,.07)}}
th,td{{padding:10px 8px;border-bottom:1px solid #e5ece7;text-align:left;font-size:13.5px;vertical-align:top}}
th{{background:#EEF6F0;color:#1E5F30;font-weight:700}}
.sub{{font-size:11px;color:#64748b;margin-top:2px}}
.mr-row{{display:flex;gap:5px;flex-wrap:wrap;margin-top:6px}}
.mr-btn{{border:1px solid transparent;border-radius:12px;padding:3px 9px;font-size:11px;font-weight:700;cursor:pointer}}
.mr-btn.s0{{background:#E6F4EA;color:#1E5F30;border-color:#a7d7b5}}
.mr-btn.s1{{background:#FEF3C7;color:#92400E;border-color:#f5d061}}
.mr-btn.s2{{background:#FDECEC;color:#C62828;border-color:#f1a7a7}}
input.pct{{width:62px;padding:7px;font-size:15px;font-weight:700;border:1px solid #cbd5e1;border-radius:6px;text-align:center}}
input.note{{width:100%;box-sizing:border-box;padding:7px;font-size:13.5px;border:1px solid #cbd5e1;border-radius:6px}}
.bar{{position:fixed;left:0;right:0;bottom:0;background:#fff;border-top:1px solid #d7e4db;padding:10px 12px;display:flex;gap:10px;justify-content:center;flex-wrap:wrap;box-shadow:0 -2px 8px rgba(0,0,0,.06)}}
button.primary{{background:#1E5F30;color:#fff;border:0;padding:11px 20px;font-size:14.5px;font-weight:700;border-radius:8px;cursor:pointer}}
button.line{{background:#06C755;color:#fff;border:0;padding:11px 18px;font-size:14.5px;font-weight:700;border-radius:8px;cursor:pointer}}
</style>
</head>
<body>
<header>
  <h1>📋 {h_title}</h1>
  <p>{lbl_status}: {status}</p>
</header>
<main>
  <div class="hint">{lbl_hint}</div>
  <div class="card">
    <h2>{lbl_log_hdr}</h2>
    <div class="grid">
      <div class="field"><label>{lbl_weather}</label>
        <select id="sl_weather">
          <option value="Clear">{w_clear}</option>
          <option value="Cloudy">{w_cloudy}</option>
          <option value="LightRain">{w_lrain}</option>
          <option value="HeavyRain">{w_hrain}</option>
          <option value="Storm">{w_storm}</option>
        </select>
      </div>
      <div class="field"><label>{lbl_rain}</label><input id="sl_rain" type="number" min="0" max="24" step="0.5" value="0"></div>
      <div class="field"><label>{lbl_workers}</label><input id="sl_workers" type="number" min="0" max="5000" value="12"></div>
    </div>
    <div class="grid">
      <div class="field"><label>{lbl_work_done}</label><input id="sl_work" type="text" placeholder="{ph_work}"></div>
      <div class="field"><label>{lbl_issues}</label><input id="sl_issues" type="text" placeholder="{ph_issues}"></div>
    </div>
  </div>
  <table>
    <thead><tr><th>{col_task}</th><th>{col_pct}</th><th>{col_note}</th></tr></thead>
    <tbody>{rows_html}</tbody>
  </table>
</main>
<div class="bar">
  <button class="primary" onclick="downloadJson()">{lbl_btn}</button>
  <button class="line" onclick="copyLine()">{lbl_line}</button>
</div>
<script>
function cycleMr(btn){{
  const tr=btn.closest('tr');
  const k=btn.dataset.k;
  const cur=Number(tr.dataset[k]||0);
  const nxt=(cur+1)%3;
  tr.dataset[k]=String(nxt);
  btn.className='mr-btn s'+nxt;
}}
function collectPayload(){{
  const updates=[];
  document.querySelectorAll('tbody tr').forEach(tr=>{{
    const uid=Number(tr.dataset.uid);
    const oldPct=Number(tr.dataset.old);
    const pct=Math.max(0,Math.min(100,Math.round(Number(tr.querySelector('.pct').value)||0)));
    const note=tr.querySelector('.note').value.trim();
    const mr={{drawing:Number(tr.dataset.d||0),material:Number(tr.dataset.m||0),area:Number(tr.dataset.a||0),hse:Number(tr.dataset.h||0)}};
    const mrChanged=(mr.drawing+mr.material+mr.area+mr.hse)>0;
    if(pct!==oldPct || note.length>0 || mrChanged){{
      updates.push({{uid,percent_complete:pct,note,make_ready:mr}});
    }}
  }});
  const work=document.getElementById('sl_work').value.trim();
  const issues=document.getElementById('sl_issues').value.trim();
  const rain=Number(document.getElementById('sl_rain').value)||0;
  const workers=Math.round(Number(document.getElementById('sl_workers').value)||0);
  const site_log=(work||issues||rain>0)?{{
    weather:document.getElementById('sl_weather').value,
    rain_delay_hours:rain,
    workers_count:workers,
    work_done:work,
    issues:issues
  }}:null;
  return {{project:{proj_json},updated_at:new Date().toISOString().slice(0,10),site_log,updates}};
}}
function downloadJson(){{
  const payload=collectPayload();
  const blob=new Blob([JSON.stringify(payload,null,2)],{{type:'application/json'}});
  const a=document.createElement('a');
  a.href=URL.createObjectURL(blob);
  a.download='field-update-'+payload.updated_at+'.json';
  a.click();
}}
function copyLine(){{
  const p=collectPayload();
  let txt=`📋 รายงานหน้างาน: ${{p.project}} (${{p.updated_at}})\n`;
  if(p.site_log){{
    txt+=`🌤 อากาศ: ${{p.site_log.weather}} | ฝนตก: ${{p.site_log.rain_delay_hours}} ชม. | คนงาน: ${{p.site_log.workers_count}} คน\n`;
    if(p.site_log.work_done) txt+=`✅ งานวันนี้: ${{p.site_log.work_done}}\n`;
    if(p.site_log.issues) txt+=`⚠️ อุปสรรค: ${{p.site_log.issues}}\n`;
  }}
  if(p.updates.length){{
    txt+=`📌 อัปเดตความคืบหน้า (${{p.updates.length}} รายการ):\n`;
    document.querySelectorAll('tbody tr').forEach(tr=>{{
      const uid=Number(tr.dataset.uid);
      const u=p.updates.find(x=>x.uid===uid);
      if(u){{
        const name=tr.querySelector('strong').textContent;
        txt+=`• ${{name}}: ${{u.percent_complete}}%${{u.note?' ('+u.note+')':''}}\n`;
      }}
    }});
  }}
  navigator.clipboard.writeText(txt).then(()=>alert('คัดลอกสรุปรายงานส่ง LINE เรียบร้อยแล้ว!')).catch(()=>prompt('คัดลอกข้อความ:',txt));
}}
</script>
</body>
</html>"#,
        lang = if thai { "th" } else { "en" },
        h_title = h_title,
        lbl_status = if thai { "วันที่ตัดยอด" } else { "Status Date" },
        status = status.format("%d/%m/%Y"),
        lbl_hint = lbl_hint,
        lbl_log_hdr = if thai { "บันทึกประจำวันและสภาพอากาศ (Daily Site Log)" } else { "Daily Site & Weather Log" },
        lbl_weather = if thai { "สภาพอากาศ" } else { "Weather" },
        w_clear = if thai { "แจ่มใส" } else { "Clear" },
        w_cloudy = if thai { "มีเมฆมาก" } else { "Cloudy" },
        w_lrain = if thai { "ฝนตกปรอย" } else { "Light Rain" },
        w_hrain = if thai { "ฝนตกหนัก" } else { "Heavy Rain" },
        w_storm = if thai { "พายุฝนฟ้าคะนอง" } else { "Storm" },
        lbl_rain = if thai { "ฝนตกหยุดงาน (ชม.)" } else { "Rain Delay (h)" },
        lbl_workers = if thai { "จำนวนคนงาน (คน)" } else { "Workers Count" },
        lbl_work_done = if thai { "งานที่ดำเนินการวันนี้" } else { "Work Performed Today" },
        lbl_issues = if thai { "อุปสรรค / หมายเหตุ" } else { "Issues / Delays" },
        ph_work = if thai { "เช่น เทคอนกรีตเสาชั้น 2..." } else { "e.g. Poured 2F columns..." },
        ph_issues = if thai { "เช่น ฝนตกช่วงบ่าย รอรถปูน..." } else { "e.g. Afternoon rain delay..." },
        col_task = if thai { "รายการงาน + Make-Ready 4 ด้าน" } else { "Task + Make-Ready (4-Point)" },
        col_pct = if thai { "% เสร็จ" } else { "% Complete" },
        col_note = if thai { "หมายเหตุหน้างาน" } else { "Site Note" },
        rows_html = rows_html,
        lbl_btn = lbl_btn,
        lbl_line = lbl_line,
        proj_json = serde_json::to_string(title).unwrap_or_else(|_| "\"Project\"".into()),
    )
}

/// Parse a field update JSON string and compute the diff against the current project.
pub fn parse_and_diff(doc: &Project, json_text: &str) -> Result<Vec<DiffRow>, String> {
    let payload: FieldUpdatePayload = serde_json::from_str(json_text).map_err(|e| format!("Invalid field update JSON: {e}"))?;
    let mut rows = Vec::new();
    for u in payload.updates {
        if let Some((idx, t)) = doc.tasks.iter().enumerate().find(|(_, t)| t.uid == u.uid && !t.is_summary) {
            let new_pct = u.percent_complete.min(100);
            let note = u.note.trim().to_string();
            let mr_changed = u.make_ready.as_ref().is_some_and(|mr| {
                doc.make_ready.get(&u.uid).map(|cur| (cur.drawing, cur.material, cur.area, cur.hse))
                    != Some((mr.drawing, mr.material, mr.area, mr.hse))
            });
            if new_pct != t.percent_complete || !note.is_empty() || mr_changed {
                rows.push(DiffRow {
                    uid: u.uid,
                    task_idx: idx,
                    name: t.name.clone(),
                    old_pct: t.percent_complete,
                    new_pct,
                    note,
                    make_ready: u.make_ready,
                    apply: true,
                });
            }
        }
    }
    Ok(rows)
}

/// Optionally import the Daily Site Log entry included in a field update JSON payload.
#[allow(dead_code)]
pub fn import_site_log_from_json(doc: &mut Project, json_text: &str) -> bool {
    let Ok(payload) = serde_json::from_str::<FieldUpdatePayload>(json_text) else { return false };
    let Some(sl) = payload.site_log else { return false };
    let date = NaiveDate::parse_from_str(&payload.updated_at, "%Y-%m-%d").unwrap_or_else(|_| chrono::Local::now().date_naive());
    let weather = match sl.weather.as_str() {
        "Cloudy" => WeatherKind::Cloudy,
        "LightRain" => WeatherKind::LightRain,
        "HeavyRain" => WeatherKind::HeavyRain,
        "Storm" => WeatherKind::Storm,
        _ => WeatherKind::Clear,
    };
    let id = doc.site_logs.iter().map(|l| l.id).max().unwrap_or(0) + 1;
    doc.site_logs.push(SiteLogEntry {
        id,
        date,
        weather,
        rain_delay_hours: sl.rain_delay_hours,
        workers_count: sl.workers_count,
        equipment_count: 0,
        work_done: sl.work_done,
        issues: sl.issues,
    });
    true
}

/// Apply approved diff rows (including % Complete, Notes, and Make-Ready 4-point checks) to the project.
pub fn apply_diff(doc: &mut Project, rows: &[DiffRow]) -> usize {
    let mut changed = 0;
    for r in rows.iter().filter(|r| r.apply) {
        if let Some(t) = doc.tasks.iter_mut().find(|t| t.uid == r.uid) {
            t.percent_complete = r.new_pct.min(100);
            if !r.note.is_empty() {
                if t.notes.is_empty() {
                    t.notes = r.note.clone();
                } else {
                    t.notes.push('\n');
                    t.notes.push_str(&r.note);
                }
            }
            if let Some(ref mr) = r.make_ready {
                doc.make_ready.insert(r.uid, mr.clone());
            }
            changed += 1;
        }
    }
    changed
}

pub fn dialog(app: &mut App, ctx: &egui::Context, st: &mut FieldImportState) -> Option<bool> {
    let mut done = None;
    crate::theme::modal(egui::Id::unique("field_import_dlg")).show(ctx, |ui| {
        crate::theme::dialog_spacing(ui);
        let dlg_w = (ctx.content_rect().width() - 32.0).clamp(300.0, 780.0);
        ui.set_width(dlg_w);
        ui.label(RichText::new(tr("Import Field Progress Update (Preview Diff)")).strong().size(15.0));
        ui.label(RichText::new(&st.source_name).color(theme::text_dim()));
        ui.add_space(6.0);
        if st.rows.is_empty() {
            ui.label(RichText::new(tr("No matching task changes found in this file.")).color(theme::text_dim()));
        } else {
            let sel_cnt = st.rows.iter().filter(|r| r.apply).count();
            ui.label(RichText::new(trf("Selected {} of {} task updates", &[&sel_cnt.to_string(), &st.rows.len().to_string()])).color(theme::accent()).strong());
            ui.add_space(4.0);
            egui::ScrollArea::both().id_salt("fi_scroll").max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
                egui::Grid::new("fi_grid").striped(true).num_columns(5).spacing([10.0, 4.0]).show(ui, |ui| {
                    for h in ["Apply", "Task", "Old %", "New %", "Site Note"] {
                        ui.label(RichText::new(tr(h)).strong());
                    }
                    ui.end_row();
                    for r in &mut st.rows {
                        ui.checkbox(&mut r.apply, "");
                        ui.label(crate::thai::shape(&r.name).to_string());
                        ui.label(format!("{}%", r.old_pct));
                        let col = if r.new_pct > r.old_pct { theme::accent() } else { Color32::from_rgb(0xC9, 0x7A, 0x00) };
                        ui.label(RichText::new(format!("{}% ({:+})", r.new_pct, r.new_pct as i32 - r.old_pct as i32)).strong().color(col));
                        ui.label(crate::thai::shape(&r.note).to_string());
                        ui.end_row();
                    }
                });
            });
        }
        ui.add_space(8.0);
        let (ok, cancel) = crate::dialogs::buttons(ui, "Apply");
        if ok {
            done = Some(true);
        } else if cancel {
            done = Some(false);
        }
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        done = Some(false);
    }
    if done == Some(true) {
        let count = st.rows.iter().filter(|r| r.apply).count();
        if count > 0 {
            app.checkpoint();
            let applied = apply_diff(&mut app.doc, &st.rows);
            app.recalc();
            app.status = trf("Applied {} field progress updates", &[&applied.to_string()]);
        }
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_update_export_and_import_roundtrip() {
        let start = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        let mut doc = crate::templates::build_template(10, start, true).unwrap();
        let html = export_field_form_html(&doc, start, true);
        assert!(html.contains("downloadJson()"));
        assert!(html.contains("copyLine()"));
        let leaf_uid = doc.tasks.iter().find(|t| !t.is_summary).unwrap().uid;
        let payload = serde_json::json!({
            "project": doc.title,
            "updated_at": "2026-06-15",
            "updates": [{ "uid": leaf_uid, "percent_complete": 75, "note": "เทปูนแล้วเสร็จ 75%", "make_ready": { "drawing": 0, "material": 1, "area": 0, "hse": 0 } }]
        })
        .to_string();
        let diff = parse_and_diff(&doc, &payload).unwrap();
        assert_eq!(diff.len(), 1);
        assert_eq!(diff[0].new_pct, 75);
        let applied = apply_diff(&mut doc, &diff);
        assert_eq!(applied, 1);
        let t = doc.tasks.iter().find(|t| t.uid == leaf_uid).unwrap();
        assert_eq!(t.percent_complete, 75);
        assert!(t.notes.contains("เทปูนแล้วเสร็จ 75%"));
        assert_eq!(doc.make_ready.get(&leaf_uid).unwrap().material, 1);
    }
}
