//! Built-in Thai construction project templates (WBS, durations, links, costs, and payment schedules).

use crate::model::{Link, LinkType, Payment, PaymentPlan, Project};
use chrono::NaiveDate;

pub struct TemplateSpec {
    pub id: u8,
    pub name: &'static str,
}

pub const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec { id: 10, name: "2-Story House" },
    TemplateSpec { id: 11, name: "Office Building (4F)" },
    TemplateSpec { id: 12, name: "Interior Fit-Out" },
    TemplateSpec { id: 13, name: "Road & Infrastructure" },
];

struct RowDef {
    level: u8,
    th: &'static str,
    en: &'static str,
    days: f64,
    cost: f64,
    /// 1-based row index of predecessor in this template (0 = none)
    pred: usize,
    milestone: bool,
}

fn build_from_rows(title_th: &str, title_en: &str, start: NaiveDate, thai: bool, rows: &[RowDef], payments: &[(&str, &str, f64, usize)]) -> Project {
    let mut p = Project::new();
    p.tasks.clear();
    p.start = start;
    p.title = if thai { title_th } else { title_en }.into();
    // Construction site default: Mon-Sat
    p.calendar.working_days = [true, true, true, true, true, true, false];
    if thai {
        p.options.currency_symbol = "฿".into();
        p.options.currency_position = 0;
    }

    let mpd = p.calendar.minutes_per_day().max(1);
    let mut uids = Vec::with_capacity(rows.len());
    for r in rows {
        let mut t = p.new_task(if thai { r.th } else { r.en });
        t.outline_level = r.level;
        t.set_duration_minutes((r.days * mpd as f64).round() as i64, crate::model::DurUnit::Days, false, mpd);
        t.milestone = r.milestone;
        t.fixed_cost = r.cost;
        if r.pred > 0 && r.pred <= uids.len() {
            t.predecessors.push(Link::new(uids[r.pred - 1], LinkType::FS));
        }
        uids.push(t.uid);
        p.tasks.push(t);
    }
    let _ = crate::schedule::schedule(&mut p);

    let total_cost: f64 = rows.iter().map(|r| r.cost).sum();
    p.payments = PaymentPlan {
        contract_value: total_cost,
        advance_pct: 15.0,
        retention_pct: 5.0,
        items: payments
            .iter()
            .map(|(th, en, pct, row1)| Payment {
                name: if thai { *th } else { *en }.into(),
                percent: *pct,
                task_uid: (*row1 > 0 && *row1 <= uids.len()).then(|| uids[*row1 - 1]),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    p
}

pub fn build_template(id: u8, start: NaiveDate, thai: bool) -> Option<Project> {
    match id {
        10 => {
            let rows = [
                RowDef { level: 1, th: "1. งานเตรียมพื้นที่และฐานราก", en: "1. Site Prep & Foundation", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "เตรียมพื้นที่และวางผัง", en: "Site clearing & layout", days: 4.0, cost: 60_000.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "งานเสาเข็มและฐานราก", en: "Piling & footings", days: 12.0, cost: 420_000.0, pred: 2, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จงานฐานราก (งวด 1)", en: "Foundation complete (M1)", days: 0.0, cost: 0.0, pred: 3, milestone: true },
                RowDef { level: 1, th: "2. งานโครงสร้างและหลังคา", en: "2. Structure & Roof", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "โครงสร้างคาน-เสา-พื้น ชั้น 1", en: "1st floor structure", days: 18.0, cost: 580_000.0, pred: 4, milestone: false },
                RowDef { level: 2, th: "โครงสร้างคาน-เสา-พื้น ชั้น 2", en: "2nd floor structure", days: 18.0, cost: 560_000.0, pred: 6, milestone: false },
                RowDef { level: 2, th: "โครงหลังคาและมุงหลังคา", en: "Roof framing & tiling", days: 12.0, cost: 380_000.0, pred: 7, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จโครงสร้างและหลังคา (งวด 2)", en: "Structure & roof complete (M2)", days: 0.0, cost: 0.0, pred: 8, milestone: true },
                RowDef { level: 1, th: "3. งานสถาปัตยกรรมและงานระบบ", en: "3. Architecture & MEP", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ก่ออิฐ-ฉาบปูน ผนังภายในและภายนอก", en: "Masonry & plastering", days: 22.0, cost: 450_000.0, pred: 9, milestone: false },
                RowDef { level: 2, th: "เดินท่อไฟฟ้าและสุขาภิบาล", en: "Electrical & plumbing rough-in", days: 15.0, cost: 360_000.0, pred: 9, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จก่อฉาบและงานระบบ (งวด 3)", en: "Masonry & MEP rough-in complete (M3)", days: 0.0, cost: 0.0, pred: 11, milestone: true },
                RowDef { level: 1, th: "4. งานตกแต่งและส่งมอบ", en: "4. Finishing & Handover", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ฝ้าเพดาน กระเบื้อง ประตู-หน้าต่าง", en: "Ceiling, tiling, doors & windows", days: 20.0, cost: 540_000.0, pred: 13, milestone: false },
                RowDef { level: 2, th: "ทาสีและติดตั้งสุขภัณฑ์/ดวงโคม", en: "Painting & fixtures", days: 14.0, cost: 350_000.0, pred: 15, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จงานตกแต่ง (งวด 4)", en: "Finishing complete (M4)", days: 0.0, cost: 0.0, pred: 16, milestone: true },
                RowDef { level: 2, th: "ตรวจรับงาน เก็บ Defect และส่งมอบ", en: "Defect rectification & handover", days: 7.0, cost: 100_000.0, pred: 17, milestone: false },
                RowDef { level: 2, th: "ส่งมอบบ้านแล้วเสร็จ 100% (งวด 5)", en: "Final Handover (M5)", days: 0.0, cost: 0.0, pred: 18, milestone: true },
            ];
            let pays = [
                ("งวดที่ 1: ฐานราก", "Installment 1: Foundation", 15.0, 4),
                ("งวดที่ 2: โครงสร้างและหลังคา", "Installment 2: Structure & Roof", 30.0, 9),
                ("งวดที่ 3: ก่อฉาบและงานระบบ", "Installment 3: Masonry & MEP", 20.0, 13),
                ("งวดที่ 4: งานตกแต่ง", "Installment 4: Finishing", 25.0, 17),
                ("งวดที่ 5: ส่งมอบงาน 100%", "Installment 5: Handover", 10.0, 19),
            ];
            let mut p = build_from_rows("โครงการก่อสร้างบ้านพักอาศัย 2 ชั้น", "2-Story Residential House Project", start, thai, &rows, &pays);
            enrich_house_showcase(&mut p, start, thai);
            Some(p)
        }
        11 => {
            let rows = [
                RowDef { level: 1, th: "1. งานเตรียมการและเสาเข็ม", en: "1. Mobilization & Piling", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ล้อมรั้ว สำนักงานสนาม และวางผัง", en: "Hoarding, site office & survey", days: 6.0, cost: 250_000.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ตอก/เจาะเสาเข็มและฐานราก", en: "Bored piling & pile caps", days: 24.0, cost: 2_800_000.0, pred: 2, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จงานฐานราก (งวด 1)", en: "Foundation Complete (M1)", days: 0.0, cost: 0.0, pred: 3, milestone: true },
                RowDef { level: 1, th: "2. งานโครงสร้าง 4 ชั้น", en: "2. 4-Story Structure", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "โครงสร้างชั้น 1-2", en: "Floors 1-2 structure", days: 28.0, cost: 3_200_000.0, pred: 4, milestone: false },
                RowDef { level: 2, th: "โครงสร้างชั้น 3-4 และดาดฟ้า", en: "Floors 3-4 & roof slab", days: 30.0, cost: 3_400_000.0, pred: 6, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จโครงสร้างอาคาร (งวด 2)", en: "Structure Top-Out (M2)", days: 0.0, cost: 0.0, pred: 7, milestone: true },
                RowDef { level: 1, th: "3. งานสถาปัตย์และฟาซาด", en: "3. Architecture & Facade", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ผนังก่อฉาบและกระจกอลูมิเนียม", en: "Walls & curtain wall glazing", days: 32.0, cost: 2_900_000.0, pred: 8, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จผนังและฟาซาด (งวด 3)", en: "Envelope Closed (M3)", days: 0.0, cost: 0.0, pred: 10, milestone: true },
                RowDef { level: 1, th: "4. งานระบบ MEP และลิฟต์", en: "4. MEP & Elevator", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ระบบไฟฟ้า ปรับอากาศ และดับเพลิง", en: "Electrical, HVAC & fire protection", days: 30.0, cost: 3_100_000.0, pred: 8, milestone: false },
                RowDef { level: 2, th: "ติดตั้งลิฟต์โดยสาร", en: "Elevator installation", days: 24.0, cost: 1_500_000.0, pred: 11, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จงานระบบหลัก (งวด 4)", en: "MEP Installation Complete (M4)", days: 0.0, cost: 0.0, pred: 13, milestone: true },
                RowDef { level: 1, th: "5. ตกแต่ง ทดสอบระบบ และส่งมอบ", en: "5. Finishing, T&C & Handover", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "งานพื้น ฝ้า ทาสี และสุขภัณฑ์", en: "Flooring, ceiling, paint & sanitary", days: 24.0, cost: 2_200_000.0, pred: 15, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จตกแต่งภายใน (งวด 5)", en: "Interior Finishing Complete (M5)", days: 0.0, cost: 0.0, pred: 17, milestone: true },
                RowDef { level: 2, th: "Testing & Commissioning และส่งมอบ", en: "Testing, Commissioning & Handover", days: 10.0, cost: 650_000.0, pred: 18, milestone: false },
                RowDef { level: 2, th: "ส่งมอบอาคาร 100% (งวด 6)", en: "Final Handover (M6)", days: 0.0, cost: 0.0, pred: 19, milestone: true },
            ];
            let pays = [
                ("งวดที่ 1: ฐานราก", "Installment 1: Foundation", 15.0, 4),
                ("งวดที่ 2: โครงสร้าง 4 ชั้น", "Installment 2: Structure", 25.0, 8),
                ("งวดที่ 3: ผนังและฟาซาด", "Installment 3: Facade", 15.0, 11),
                ("งวดที่ 4: งานระบบ MEP", "Installment 4: MEP", 20.0, 15),
                ("งวดที่ 5: ตกแต่งภายใน", "Installment 5: Finishing", 15.0, 18),
                ("งวดที่ 6: ส่งมอบงาน 100%", "Installment 6: Handover", 10.0, 20),
            ];
            Some(build_from_rows("โครงการก่อสร้างอาคารสำนักงาน 4 ชั้น", "4-Story Office Building Project", start, thai, &rows, &pays))
        }
        12 => {
            let rows = [
                RowDef { level: 1, th: "1. เตรียมพื้นที่และรื้อถอน", en: "1. Prep & Demolition", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ป้องกันพื้นที่ รื้อถอน และขนทิ้ง", en: "Protection & demolition", days: 5.0, cost: 120_000.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จเตรียมพื้นที่ (งวด 1)", en: "Site Ready (M1)", days: 0.0, cost: 0.0, pred: 2, milestone: true },
                RowDef { level: 1, th: "2. ผนัง ฝ้าเพดาน และงานระบบ", en: "2. Partition, Ceiling & MEP", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "กั้นผนังเบาและโครงฝ้าเพดาน", en: "Drywall partitions & ceiling framing", days: 10.0, cost: 340_000.0, pred: 3, milestone: false },
                RowDef { level: 2, th: "เดินระบบไฟฟ้า แสงสว่าง แอร์ และ LAN", en: "Electrical, lighting, AC & data", days: 10.0, cost: 480_000.0, pred: 3, milestone: false },
                RowDef { level: 2, th: "ปิดแผ่นฝ้าและผนังเรียบร้อย (งวด 2)", en: "MEP & Ceiling Closed (M2)", days: 0.0, cost: 0.0, pred: 5, milestone: true },
                RowDef { level: 1, th: "3. งานพื้นและเฟอร์นิเจอร์บิวท์อิน", en: "3. Flooring & Built-In", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ปูพื้นกระเบื้องยาง/ไม้ลามิเนต", en: "Vinyl / laminate flooring", days: 7.0, cost: 280_000.0, pred: 7, milestone: false },
                RowDef { level: 2, th: "ติดตั้งเฟอร์นิเจอร์บิวท์อินและกระจก", en: "Built-in furniture & glass", days: 12.0, cost: 650_000.0, pred: 9, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จเฟอร์นิเจอร์ (งวด 3)", en: "Built-In Complete (M3)", days: 0.0, cost: 0.0, pred: 10, milestone: true },
                RowDef { level: 1, th: "4. ทาสี ทำความสะอาด และส่งมอบ", en: "4. Paint, Cleaning & Handover", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ทาสีเก็บงาน Big Cleaning และส่งมอบ", en: "Touch-up, deep clean & handover", days: 5.0, cost: 130_000.0, pred: 11, milestone: false },
                RowDef { level: 2, th: "ส่งมอบพื้นที่ 100% (งวด 4)", en: "Final Handover (M4)", days: 0.0, cost: 0.0, pred: 13, milestone: true },
            ];
            let pays = [
                ("งวดที่ 1: เตรียมพื้นที่", "Installment 1: Site Prep", 15.0, 3),
                ("งวดที่ 2: ผนัง ฝ้า และงานระบบ", "Installment 2: Ceiling & MEP", 35.0, 7),
                ("งวดที่ 3: งานพื้นและบิวท์อิน", "Installment 3: Flooring & Built-In", 35.0, 11),
                ("งวดที่ 4: ส่งมอบงาน 100%", "Installment 4: Handover", 15.0, 14),
            ];
            Some(build_from_rows("โครงการตกแต่งภายในสำนักงาน", "Interior Fit-Out Project", start, thai, &rows, &pays))
        }
        13 => {
            let rows = [
                RowDef { level: 1, th: "1. สำรวจและเคลียร์พื้นที่", en: "1. Survey & Clearing", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "สำรวจแนวเส้นทางและถางป่าขุดตอ", en: "Survey, clearing & grubbing", days: 8.0, cost: 350_000.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จงานเตรียมพื้นที่ (งวด 1)", en: "Clearing Complete (M1)", days: 0.0, cost: 0.0, pred: 2, milestone: true },
                RowDef { level: 1, th: "2. งานดินและระบบระบายน้ำ", en: "2. Earthwork & Drainage", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "งานดินตัด-ดินถมและบดอัดชั้นคันทาง", en: "Cut/fill & subgrade compaction", days: 18.0, cost: 1_200_000.0, pred: 3, milestone: false },
                RowDef { level: 2, th: "วางท่อระบายน้ำ คสล. และบ่อพัก", en: "RC drainage pipes & manholes", days: 16.0, cost: 1_450_000.0, pred: 5, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จงานดินและระบายน้ำ (งวด 2)", en: "Earthwork & Drainage Complete (M2)", days: 0.0, cost: 0.0, pred: 6, milestone: true },
                RowDef { level: 1, th: "3. งานชั้นรองพื้นทางและพื้นทาง", en: "3. Subbase & Base Course", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ปูและบดอัดหินคลุก/ลูกรัง ทดสอบ CBR", en: "Subbase & crushed rock base + CBR", days: 15.0, cost: 1_600_000.0, pred: 7, milestone: false },
                RowDef { level: 2, th: "ผ่านการทดสอบชั้นพื้นทาง (งวด 3)", en: "Base Course Approved (M3)", days: 0.0, cost: 0.0, pred: 9, milestone: true },
                RowDef { level: 1, th: "4. งานผิวจราจรและอำนวยความปลอดภัย", en: "4. Paving & Road Furniture", days: 1.0, cost: 0.0, pred: 0, milestone: false },
                RowDef { level: 2, th: "ปูผิวทางแอสฟัลต์คอนกรีต / คสล.", en: "Asphalt / concrete paving", days: 14.0, cost: 2_600_000.0, pred: 10, milestone: false },
                RowDef { level: 2, th: "แล้วเสร็จผิวจราจร (งวด 4)", en: "Paving Complete (M4)", days: 0.0, cost: 0.0, pred: 12, milestone: true },
                RowDef { level: 2, th: "ตีเส้นจราจร ป้าย และเสาไฟส่องสว่าง", en: "Road markings, signage & lighting", days: 8.0, cost: 800_000.0, pred: 13, milestone: false },
                RowDef { level: 2, th: "ตรวจรับและส่งมอบถนน 100% (งวด 5)", en: "Final Handover (M5)", days: 0.0, cost: 0.0, pred: 14, milestone: true },
            ];
            let pays = [
                ("งวดที่ 1: เคลียร์พื้นที่", "Installment 1: Clearing", 10.0, 3),
                ("งวดที่ 2: งานดินและระบายน้ำ", "Installment 2: Earthwork & Drainage", 25.0, 7),
                ("งวดที่ 3: ชั้นพื้นทาง", "Installment 3: Base Course", 20.0, 10),
                ("งวดที่ 4: งานผิวจราจร", "Installment 4: Paving", 30.0, 13),
                ("งวดที่ 5: ส่งมอบงาน 100%", "Installment 5: Handover", 15.0, 15),
            ];
            Some(build_from_rows("โครงการก่อสร้างถนนและระบบระบายน้ำ", "Road & Infrastructure Project", start, thai, &rows, &pays))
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

/// Enriches Template 10 (2-Story Residential House) with a complete, ready-to-explore showcase:
/// Project Metadata, Resources & Assignments (Manpower), BOQ qty/unit/price, Baseline 0 + schedule
/// variance, Cut-Off & Target dates, mixed progress statuses (Finished/Delay/Ahead/Not Start),
/// Physical %, Payment Schedule (VAT/WHT/Advance/Retention + Paid Installment 1), Variation Orders,
/// Risk Register, Daily Site Logs, and Forecast Worksheet (Prelim/OP/VAT/Synced Cash Flow).
fn enrich_house_showcase(p: &mut Project, start: NaiveDate, thai: bool) {
    use crate::model::{Assignment, Baseline, Resource, RiskItem, RiskStatus, SiteLogEntry, VariationOrder, VoStatus, WeatherKind};
    use chrono::Duration;

    // 1. Construction project header metadata
    p.owner = if thai { "คุณสมชาย ใจดี (เจ้าของโครงการ)" } else { "Mr. Somchai Jaidee (Owner)" }.into();
    p.contractor = if thai { "บจก. บิลด์สมาร์ท คอนสตรัคชั่น" } else { "BuildSmart Construction Co., Ltd." }.into();
    p.consultant = if thai { "บจก. สยาม เอ็นจิเนียริ่ง คอนซัลแตนท์" } else { "Siam Engineering Consultant" }.into();
    p.location = if thai { "นนทบุรี, ประเทศไทย" } else { "Nonthaburi, Thailand" }.into();
    p.manager = if thai { "วิศวกร วิชัย" } else { "Eng. Wichai" }.into();

    // 2. Work resources (teams) for Manpower Histogram, Resource Sheet & Resource Usage
    let res_defs = [
        ("ทีมฐานรากและเสาเข็ม", "Foundation Crew", "Civil", 400.0, 2.0),
        ("ทีมโครงสร้าง คสล.", "RC Structure Crew", "Structure", 600.0, 4.0),
        ("ทีมสถาปัตย์และก่อฉาบ", "Architecture Crew", "Arch", 500.0, 3.0),
        ("ทีมงานระบบ MEP", "MEP Systems Crew", "MEP", 650.0, 2.0),
    ];
    let mut r_uids = Vec::new();
    for (th, en, grp, rate, max_u) in res_defs {
        let uid = p.next_res_uid;
        p.next_res_uid += 1;
        let mut r = Resource::new(uid, if thai { th } else { en });
        r.group = grp.into();
        r.std_rate = rate;
        r.max_units = max_u;
        p.resources.push(r);
        r_uids.push(uid);
    }

    // 3. Assign resources + BOQ quantities/units/unit_price to leaf tasks
    let boq_specs: &[(usize, f64, &str, &str, usize, f64)] = &[
        (1, 1.0, "งาน", "LS", 0, 2.0),
        (2, 24.0, "ต้น", "Piles", 0, 3.0),
        (5, 140.0, "ตร.ม.", "m2", 1, 4.0),
        (6, 135.0, "ตร.ม.", "m2", 1, 4.0),
        (7, 160.0, "ตร.ม.", "m2", 1, 3.0),
        (10, 320.0, "ตร.ม.", "m2", 2, 4.0),
        (11, 1.0, "ระบบ", "Sys", 3, 3.0),
        (14, 275.0, "ตร.ม.", "m2", 2, 4.0),
        (15, 320.0, "ตร.ม.", "m2", 2, 3.0),
        (17, 1.0, "งาน", "LS", 2, 2.0),
    ];
    for &(idx, qty, u_th, u_en, ridx, units) in boq_specs {
        if let Some(t) = p.tasks.get_mut(idx) {
            t.boq_qty = qty;
            t.boq_unit = if thai { u_th } else { u_en }.into();
            if qty > 0.0 {
                t.boq_unit_price = t.fixed_cost / qty;
            }
            if let Some(&ruid) = r_uids.get(ridx) {
                t.assignments.push(Assignment { res_uid: ruid, units, work_min: -1, cost: 0.0 });
            }
        }
    }
    let _ = crate::schedule::schedule(p);

    // 4. Save Baseline 0 across all tasks (before introducing realistic mid-project schedule variance)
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

    // 5. Introduce realistic mid-project variance (+4 days on 1st floor structure) + progress + Cut-Off & Target dates
    if let Some(t) = p.tasks.get_mut(5) {
        t.dur_min += 4 * 480;
        t.duration += 4;
    }
    let _ = crate::schedule::schedule(p);

    let cut_off = start + Duration::days(32);
    p.status_date = Some(cut_off);
    p.target_date = Some(cut_off + Duration::days(14));
    // Finished: Site Prep & Foundation (rows 1, 2, 3)
    for idx in [1usize, 2, 3] {
        if let Some(t) = p.tasks.get_mut(idx) {
            t.percent_complete = 100;
            t.physical_percent = 100;
        }
    }
    // In-progress (Delay): 1st floor structure (row 5)
    if let Some(t) = p.tasks.get_mut(5) {
        t.percent_complete = 55;
        t.physical_percent = 50;
    }
    // Early start (Ahead): 2nd floor structure prep (row 6)
    if let Some(t) = p.tasks.get_mut(6) {
        t.percent_complete = 15;
        t.physical_percent = 15;
    }
    let _ = crate::schedule::schedule(p);

    // 6. Payment Schedule: VAT 7%, WHT 3%, Advance 10%, Retention 5%, Installment 1 Paid
    p.payments.vat_pct = 7.0;
    p.payments.wht_pct = 3.0;
    p.payments.advance_pct = 10.0;
    p.payments.retention_pct = 5.0;
    if let Some(first_pay) = p.payments.items.first_mut() {
        first_pay.paid = true;
    }

    // 7. Variation Orders (1 Approved + 1 Pending)
    p.variations.push(VariationOrder {
        id: 1,
        code: "VO-001".into(),
        title: if thai { "ขยายระเบียงชั้น 2 และเพิ่มกันสาด" } else { "2nd Floor Balcony Extension & Canopy" }.into(),
        amount: 180_000.0,
        days_impact: 4,
        status: VoStatus::Approved,
        date: Some(start + Duration::days(24)),
        note: if thai { "เจ้าของโครงการอนุมัติแบบปรับปรุง Rev.02" } else { "Owner approved Rev.02 drawing" }.into(),
    });
    p.variations.push(VariationOrder {
        id: 2,
        code: "VO-002".into(),
        title: if thai { "อัปเกรดกระเบื้องแกรนิตโต้ห้องรับแขก" } else { "Living Room Granito Tile Upgrade" }.into(),
        amount: 65_000.0,
        days_impact: 0,
        status: VoStatus::Proposed,
        date: Some(cut_off),
        note: if thai { "รอเสนอราคาและอนุมัติ" } else { "Pending quotation approval" }.into(),
    });

    // 8. Risk Register (High / Medium / Low)
    let t5_uid = p.tasks.get(5).map(|t| t.uid);
    let t11_uid = p.tasks.get(11).map(|t| t.uid);
    p.risks.push(RiskItem {
        id: 1,
        title: if thai { "ฝนตกหนักช่วงเทคอนกรีตโครงสร้างชั้น 1" } else { "Heavy rain during 1st floor concrete pour" }.into(),
        category: "Weather".into(),
        probability: 4,
        impact: 4,
        owner: if thai { "โฟร์แมนโครงสร้าง" } else { "Structure Foreman" }.into(),
        mitigation: if thai { "เตรียมผ้าใบคลุมและนัดรถปูนช่วงเช้า" } else { "Prepare tarps and schedule morning concrete delivery" }.into(),
        status: RiskStatus::Open,
        task_uid: t5_uid,
    });
    p.risks.push(RiskItem {
        id: 2,
        title: if thai { "ราคาเหล็กเส้นและปูนซีเมนต์ปรับตัวสูงขึ้น" } else { "Rebar & cement price escalation" }.into(),
        category: "Cost".into(),
        probability: 3,
        impact: 4,
        owner: if thai { "ฝ่ายจัดซื้อ" } else { "Procurement" }.into(),
        mitigation: if thai { "ล็อกราคาสั่งซื้อล่วงหน้ากับซัพพลายเออร์" } else { "Lock bulk supply contract early" }.into(),
        status: RiskStatus::Mitigated,
        task_uid: t5_uid,
    });
    p.risks.push(RiskItem {
        id: 3,
        title: if thai { "รอการไฟฟ้านครหลวงอนุมัติมิเตอร์ถาวร" } else { "Utility permanent meter approval lead time" }.into(),
        category: "Permit".into(),
        probability: 2,
        impact: 3,
        owner: if thai { "วิศวกรระบบ MEP" } else { "MEP Engineer" }.into(),
        mitigation: if thai { "ยื่นเอกสารล่วงหน้า 45 วันก่อนส่งมอบ" } else { "Submit application 45 days before handover" }.into(),
        status: RiskStatus::Open,
        task_uid: t11_uid,
    });

    // 9. Daily Site Logs (Weather, Rain Delay, Manpower)
    p.site_logs.push(SiteLogEntry {
        id: 1,
        date: cut_off - Duration::days(2),
        weather: WeatherKind::Clear,
        rain_delay_hours: 0.0,
        workers_count: 14,
        equipment_count: 2,
        work_done: if thai { "ผูกเหล็กเสาชั้น 1 และตั้งแบบหล่อคานครบ 80%" } else { "1st floor column rebar & 80% beam formwork" }.into(),
        issues: String::new(),
    });
    p.site_logs.push(SiteLogEntry {
        id: 2,
        date: cut_off - Duration::days(1),
        weather: WeatherKind::HeavyRain,
        rain_delay_hours: 3.5,
        workers_count: 12,
        equipment_count: 2,
        work_done: if thai { "ตรวจแนวตั้งเสาและสูบน้ำออกจากหลุมฐานราก" } else { "Column plumb check & dewatering" }.into(),
        issues: if thai { "ฝนตกหนักช่วงบ่าย เลื่อนเทปูนเป็นวันพรุ่งนี้" } else { "Afternoon heavy rain delayed concrete pour" }.into(),
    });
    p.site_logs.push(SiteLogEntry {
        id: 3,
        date: cut_off,
        weather: WeatherKind::Cloudy,
        rain_delay_hours: 0.0,
        workers_count: 16,
        equipment_count: 3,
        work_done: if thai { "เทคอนกรีตเสาชั้น 1 และเก็บตัวอย่างลูกปูนทดสอบแรงอัด" } else { "Poured 1st floor columns & took cylinder test samples" }.into(),
        issues: String::new(),
    });

    // 10. Forecast Worksheet defaults (Prelim + OP% + VAT% + Sync Paid Installment 1)
    p.forecast.prelim_budget = 200_000.0;
    p.forecast.op_pct = 10.0;
    p.forecast.vat_pct = 7.0;
    p.forecast.show_scurve = true;
    crate::forecast::sync_from_payments(p);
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

