//! Interactive In-App Step-by-Step User Manual with real app screenshots.
//! Styled in Light / Minimal Engineering CAD (Obsidian #0f172a, #f8fafc/#ffffff, 1px #e2e8f0).
//! Decodes embedded JPEG screenshots lazily and caches them as egui textures.

use crate::app::App;
use crate::i18n::is_thai;
use crate::theme;
use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke, TextureHandle, Ui, Vec2};

struct ManualChapter {
    num: &'static str,
    title_th: &'static str,
    title_en: &'static str,
    summary_th: &'static str,
    summary_en: &'static str,
    images: &'static [(&'static str, &'static [u8], &'static str)],
    steps_th: &'static [&'static str],
    steps_en: &'static [&'static str],
    tip_th: &'static str,
    tip_en: &'static str,
}

const IMG_01: &[u8] = include_bytes!("../assets/manual/01_start_screen_desktop.jpg");
const IMG_02: &[u8] = include_bytes!("../assets/manual/02_workspace_kpi_gantt.jpg");
const IMG_03: &[u8] = include_bytes!("../assets/manual/03_quick_mode_inspector.jpg");
const IMG_04: &[u8] = include_bytes!("../assets/manual/04_submittals_modal.jpg");
const IMG_05: &[u8] = include_bytes!("../assets/manual/05_baseline_scurve_modal.jpg");
const IMG_06: &[u8] = include_bytes!("../assets/manual/06_payments_ipc_modal.jpg");
const IMG_07: &[u8] = include_bytes!("../assets/manual/07_sitelog_eot_modal.jpg");
const IMG_08: &[u8] = include_bytes!("../assets/manual/08_field_update_modal.jpg");
const IMG_09: &[u8] = include_bytes!("../assets/manual/09_mobile_split_quick.jpg");
const IMG_10: &[u8] = include_bytes!("../assets/manual/10_mobile_table_only.jpg");
const IMG_11: &[u8] = include_bytes!("../assets/manual/11_mobile_gantt_only.jpg");

const CHAPTERS: &[ManualChapter] = &[
    ManualChapter {
        num: "01",
        title_th: "เริ่มต้นใช้งาน & เลือกเทมเพลตงานก่อสร้างไทย",
        title_en: "Getting Started & Thai Construction Templates",
        summary_th: "สร้างแผนงานใหม่จากเทมเพลตมาตรฐานงานก่อสร้างไทย 8 รูปแบบ เปิดไฟล์เดิม (.npp / .mpp / .xml) หรือจัดการหลายโครงการในเบราว์เซอร์ (IndexedDB)",
        summary_en: "Start from 8 detailed Thai construction templates, import .npp/.mpp/.xml/BOQ files, or manage multiple browser projects via IndexedDB.",
        images: &[("m01", IMG_01, "หน้าแรก (Start Screen) — การ์ดสร้างโปรเจกต์, เทมเพลตก่อสร้างไทย 8 รูปแบบ และ IndexedDB")],
        steps_th: &[
            "เลือกการ์ด 'Blank Project' เพื่อเริ่มแผนเปล่า หรือคลิกเทมเพลตก่อสร้างไทย 8 รูปแบบ เช่น บ้าน 2 ชั้น, อาคารสำนักงาน 4 ชั้น, คอนโด 8 ชั้น, โรงงานเหล็ก, ถนน, ตกแต่งภายใน, รีโนเวท หรือ Solar Rooftop EPC",
            "ลากและวางไฟล์ .npp, .mpp, MS Project XML หรือไฟล์ BOQ (.xlsx) ลงในพื้นที่ Drag & Drop เพื่อเปิดใช้งานทันที",
            "ทุกโปรเจกต์ที่บันทึกบนเว็บจะเก็บลงฐานข้อมูล IndexedDB ในเบราว์เซอร์ สามารถเปิด สลับ ลบ หรือบันทึกเป็นเทมเพลตส่วนตัวได้แบบ Offline 100%",
        ],
        steps_en: &[
            "Click 'Blank Project' or choose one of 8 detailed Thai construction templates (2-Story House, 4F Office, 8F Condo, Steel Factory, Road, Fit-Out, Shophouse Renovation, Solar EPC).",
            "Drag and drop .npp, .mpp, MS Project XML, or BOQ Excel (.xlsx) files directly onto the canvas.",
            "Saved web projects are stored offline in browser IndexedDB for instant multi-project switching and custom template reuse.",
        ],
        tip_th: "แนะนำให้ลองเปิดเทมเพลต 'Solar Rooftop EPC' หรือ 'คอนโด 8 ชั้น' ก่อน เพราะมีครบทั้ง WBS, BOQ, งวดงาน, Submittals และ Baseline 1 ให้ศึกษาได้ทันที",
        tip_en: "Try opening 'Solar Rooftop EPC' or 'Low-Rise Condo (8F)' first — they come pre-loaded with WBS, BOQ, payments, submittals, and Baseline 1.",
    },
    ManualChapter {
        num: "02",
        title_th: "ทำความรู้จักหน้าทำงานหลัก & แถบ KPI Strip",
        title_en: "Workspace Overview & Sticky KPI Strip",
        summary_th: "โครงสร้าง App Shell แบบ Minimal Engineering CAD พร้อมแถบ KPI รายงานสถานะ Plan %, Actual %, Variance, SPI, มูลค่าสัญญา และวันคงเหลือแบบ Real-time",
        summary_en: "Minimal Engineering CAD App Shell with a live KPI strip tracking Plan %, Actual %, Variance, SPI, Contract Value, and Days Left.",
        images: &[("m02", IMG_02, "หน้าทำงานหลัก — แถบ Header 48px, แถบ KPI Strip, ตารางงาน และแผนภูมิแท่ง Gantt")],
        steps_th: &[
            "ด้านบนสุดคือ Header สูง 48px แสดงชื่อโปรเจกต์ ปุ่มบันทึก/Undo/Redo, ปุ่มยุบ/ขยายและสลับฝั่งแถบเครื่องมือ (◧ ⇄ ◨), ปุ่มคู่มือ, สลับธีม Light/Dark (☀/☾) และเปลี่ยนภาษา TH/EN",
            "แถบ KPI Strip แสดงตัวเลขแบบ Monospace (tabular-nums) อ่านง่าย: แผนสะสม (Plan), ผลงานจริง (Actual), ผลต่าง (Var), ดัชนีความเร็วงาน (SPI), มูลค่าสัญญา และจำนวนวันคงเหลือ",
            "ใช้แถบ Quick Filter ใต้ Timeline เพื่อกรองดูเฉพาะงานวิกฤต (Critical), งานล่าช้า (Late), งานที่ยังไม่เสร็จ หรือจุด Milestone ได้ในคลิกเดียว",
        ],
        steps_en: &[
            "The 48px CAD Header holds Save/Undo/Redo, sidebar collapse & left-right swap buttons (◧ ⇄ ◨), Guide (F1), Light/Dark toggle, and TH/EN switch.",
            "The Sticky KPI Strip displays tabular-nums metrics for Plan %, Actual %, Variance, SPI, Contract Value, and Remaining Days.",
            "Use the Quick Filter bar to isolate Critical Path, Late tasks, Incomplete work, or Milestones in one click.",
        ],
        tip_th: "หากค่า SPI ต่ำกว่า 0.98 แถบ KPI จะเปลี่ยนเป็นสีเหลือง/แดงทันที เพื่อเตือนผู้ควบคุมงานให้วางแผนเร่งงาน (Catch-up Plan)",
        tip_en: "When SPI drops below 0.98, the KPI badge automatically shifts to amber/red to alert the PM to prepare a catch-up plan.",
    },
    ManualChapter {
        num: "03",
        title_th: "โหมดด่วน (Quick Mode), แถบเครื่องมือซ้าย-ขวา & Inspector",
        title_en: "Quick Mode, Swappable Sidebars & Live Inspector",
        summary_th: "ย่อ Ribbon เป็นแถบเครื่องมือก่อสร้าง 1 แถว ใช้แถบเครื่องมือด้านข้างที่ยุบ/ขยายและสลับฝั่งได้ พร้อมแผง Live Inspector แก้ไขงานและเช็ก Make-Ready 4 จุด",
        summary_en: "Collapse the ribbon into a 1-row Quick Mode bar, dock/swap the Left Tools and Live Inspector sidebars, and edit tasks + 4-Point Make-Ready live.",
        images: &[("m03", IMG_03, "โหมดด่วน (Quick Mode) และแผง Live Side Inspector สำหรับแก้ไขงานและ Make-Ready 4 จุด")],
        steps_th: &[
            "กดปุ่ม 'Quick Mode' บนแถบ KPI เพื่อซ่อน Ribbon เต็มและเพิ่มพื้นที่แนวตั้งให้ตารางและ Gantt มากขึ้น",
            "คลิกที่แถวงานใดก็ได้ แล้วกดปุ่ม 'Inspector' (หรือไอคอน ◨ บน Header) เพื่อเปิดแผงแก้ไขด้านข้างโดยไม่บัง Gantt",
            "ในแผง Inspector สามารถแก้ชื่องาน, วันเริ่ม-วันเสร็จ, ระยะเวลา, % Complete, ผูกต้นทุน BOQ, ติ๊กความพร้อม Make-Ready 4 จุด (แบบ/วัสดุ/ทีมช่าง/พื้นที่) และจัดสรรทีมช่างได้ทันที",
            "กดปุ่ม ⇄ บน Header หรือ Floating Toolbar เพื่อสลับฝั่งแถบเครื่องมือซ้าย ↔ ขวาตามความถนัด",
        ],
        steps_en: &[
            "Click 'Quick Mode' on the KPI strip to replace the full ribbon with a single-row construction toolbar.",
            "Select any task row and toggle 'Inspector' (or ◨ in the header) to edit properties live without covering the Gantt chart.",
            "Update Task Name, Dates, Duration, % Complete, BOQ cost, 4-Point Make-Ready checks, and Crew assignments directly in the drawer.",
            "Click ⇄ in the header or floating toolbar to swap the Left Tools and Inspector panels between left and right sides.",
        ],
        tip_th: "การใช้ Make-Ready 4 จุดคู่กับ Lookahead 3 สัปดาห์ ช่วยตรวจจับงานที่ 'ยังไม่มีแบบอนุมัติหรือวัสดุยังไม่เข้าหน้างาน' ก่อนถึงวันลงมือจริง",
        tip_en: "Combine 4-Point Make-Ready checks with a 3-Week Lookahead to catch missing approvals or materials before crew mobilization.",
    },
    ManualChapter {
        num: "04",
        title_th: "ติดตามอนุมัติวัสดุ & Shop Drawing (Submittals)",
        title_en: "Submittal & Shop Drawing Approval Tracker",
        summary_th: "คุมรายการขออนุมัติวัสดุและแบบขยายหน้างาน (SUB-001...) ผูกกับงานในแผน และซิงก์สถานะเข้า Make-Ready อัตโนมัติ",
        summary_en: "Track material & shop drawing submittals (SUB-001...), link them to schedule tasks, and auto-sync approval status into Make-Ready.",
        images: &[("m04", IMG_04, "หน้าต่าง Submittal & Approval Tracker พร้อมปุ่ม Sync Make-Ready และ Export Register")],
        steps_th: &[
            "เปิดหน้าต่าง 'อนุมัติวัสดุ (Submittals)' จากแถบเครื่องมือด้านข้าง (TOOLS) หรือแถบ Quick Mode",
            "เพิ่มรายการเอกสารใหม่ เช่น แบบ Shop Drawing โครงสร้าง, วัสดุเหล็ก/คอนกรีต/MEP แล้วระบุรหัส (SUB-001), งานที่ผูกในแผน และวันกำหนดส่งอนุมัติ",
            "เปลี่ยนสถานะเอกสารตามขั้นตอนจริง (Draft → Submitted → Approved / Revise & Resubmit)",
            "กดปุ่ม 'Sync Status -> Make-Ready' เพื่ออัปเดตสถานะความพร้อมด้านแบบและวัสดุเข้าสู่ตารางงานอัตโนมัติ และกด 'Export Register (.html)' เพื่อพิมพ์ทะเบียนส่งที่ปรึกษา",
        ],
        steps_en: &[
            "Open 'Submittals' from the Tools sidebar or Quick Mode toolbar.",
            "Add shop drawing or material approval items (SUB-001...), link each to its schedule task, and set target dates.",
            "Update statuses as approvals progress (Draft → Submitted → Approved / Revise).",
            "Click 'Sync Status -> Make-Ready' to update task readiness automatically, or 'Export Register (.html)' for printable consultant transmittals.",
        ],
        tip_th: "ตั้งวันกำหนดขออนุมัติ (Need-by Date) ล่วงหน้าอย่างน้อย 14–21 วันก่อนวันเริ่มงานจริง เพื่อเผื่อเวลาที่ปรึกษาตรวจแก้และสั่งผลิต",
        tip_en: "Set submittal target dates at least 14–21 days ahead of task start to absorb review cycles and procurement lead time.",
    },
    ManualChapter {
        num: "05",
        title_th: "เปรียบเทียบหลาย Baseline, แผนเร่งงาน & กราฟ S-Curve",
        title_en: "Multi-Baseline, Catch-up Plan & S-Curve Compare",
        summary_th: "บันทึกแผนสัญญา (Baseline 0), แผนปรับปรุง (Rev.1) และแผนเร่งงาน (Catch-up) พร้อมกราฟ S-Curve เปรียบเทียบและรายงาน A4 แนวนอน",
        summary_en: "Save Baseline 0 (Original), Baseline 1 (Rev.1), and Baseline 2 (Catch-up) with an interactive S-Curve and A4 Landscape comparison report.",
        images: &[("m05", IMG_05, "หน้าต่าง Multi-Baseline & Catch-up Compare พร้อมกราฟ S-Curve และตารางเทียบความล่าช้า")],
        steps_th: &[
            "เปิดหน้าต่าง 'เทียบ Baseline / S-Curve' จากแถบเครื่องมือด้านข้างหรือ Quick Mode",
            "กดบันทึก 'Baseline 0 (Original)' เมื่อได้รับอนุมัติแผนสัญญาเริ่มต้น และบันทึก 'Baseline 1 (Rev.1)' หรือ 'Baseline 2 (Catch-up)' เมื่อมีการปรับแผนเร่งงาน",
            "เลือก Baseline ที่ต้องการเปรียบเทียบ เพื่อดูกราฟ S-Curve 3 เส้น (Baseline เดิม / แผนปัจจุบัน / ผลงานจริง) และตารางสรุปจำนวนวันล่าช้ารายกิจกรรม",
            "กดปุ่ม 'Export Baseline Compare Report (.html)' เพื่อส่งออกรายงานเปรียบเทียบแผนพร้อมกราฟ SVG คมชัดสำหรับเข้าประชุมประจำสัปดาห์",
        ],
        steps_en: &[
            "Open 'Baseline & S-Curve' from the Tools sidebar or Quick Mode bar.",
            "Snapshot 'Baseline 0 (Original)' upon contract approval, and use Baseline 1/2 for revised or catch-up plans.",
            "Compare any baseline against Current Plan and Actual Progress via the interactive S-Curve and per-task variance table.",
            "Click 'Export Baseline Compare Report (.html)' to print an A4 Landscape report with vector SVG S-Curve.",
        ],
        tip_th: "ห้ามเขียนทับ Baseline 0 หลังจากเริ่มก่อสร้างแล้ว ให้ใช้ Baseline 1 หรือ 2 สำหรับแผนเร่งงาน เพื่อให้เก็บหลักฐานแผนเดิมตามสัญญาไว้ครบถ้วน",
        tip_en: "Never overwrite Baseline 0 after construction starts; save revised recovery schedules to Baseline 1 or 2 to preserve the original contract baseline.",
    },
    ManualChapter {
        num: "06",
        title_th: "ตารางงวดงาน, งานเพิ่ม-ลด (VO) & ออกใบเบิกงวด 3 ฝ่าย (IPC)",
        title_en: "Payment Schedule, Variation Orders & 3-Party IPC",
        summary_th: "ตั้งค่ามูลค่าสัญญา, เงินล่วงหน้า (Advance), เงินประกันผลงาน (Retention), ภาษี VAT 7% / หัก ณ ที่จ่าย 3% และออกใบเบิกงวด IPC ในคลิกเดียว",
        summary_en: "Configure contract value, advance payment, retention, Thai VAT 7% / WHT 3%, Variation Orders (VO), and export 3-party IPC certificates.",
        images: &[("m06", IMG_06, "หน้าต่าง Payment Schedule & IPC — ตั้งค่าสัญญา, งวดงาน Milestone, VO และปุ่ม Export IPC")],
        steps_th: &[
            "เปิดหน้าต่าง 'งวดงาน & ใบเบิก IPC' จากแถบเครื่องมือด้านข้างหรือ Quick Mode",
            "กรอกมูลค่าสัญญา, % เงินล่วงหน้า (Advance), % หักประกันผลงาน (Retention) และเลือกโหมดภาษีมาตรฐานไทย (VAT 7% / WHT 3%)",
            "ผูกแต่ละงวดงานเข้ากับแถว Milestone ในแผนงาน เพื่อให้โปรแกรมคำนวณวันคาดการณ์รับเงินอัตโนมัติตามความคืบหน้าจริง",
            "เพิ่มรายการงานเพิ่ม-ลด (VO-001...) หากมีการแก้ไขแบบ และกด 'Export IPC (.html)' เพื่อพิมพ์ใบเบิกงวด 3 ฝ่าย (ผู้รับเหมา / ผู้ควบคุมงาน / ผู้ว่าจ้าง)",
        ],
        steps_en: &[
            "Open 'Payments & IPC' from the Tools sidebar or Quick Mode toolbar.",
            "Set Contract Value, Advance %, Retention %, and Thai tax preset (7% VAT / 3% WHT).",
            "Link each installment to a Milestone task so projected billing dates automatically shift with schedule progress.",
            "Record Variation Orders (VO) and click 'Export IPC (.html)' to generate a printable 3-party Payment Certificate.",
        ],
        tip_th: "หาก Milestone งวดงานขยับล่าช้าใน Gantt ตารางกระแสเงินสด (Cash Flow) และวันคาดการณ์ส่งเบิกงวดจะอัปเดตตามทันทีโดยไม่ต้องแก้ซ้ำ",
        tip_en: "When a linked payment milestone slips in the Gantt chart, cash-flow forecasts and projected billing dates update automatically.",
    },
    ManualChapter {
        num: "07",
        title_th: "บันทึกหน้างานรายวัน (Site Log) & ขอขยายเวลาฝนตก (EOT)",
        title_en: "Daily Site Log & Weather EOT Claim Export",
        summary_th: "บันทึกสภาพอากาศ จำนวนคนงาน เครื่องจักร ปัญหาหน้างานประจำวัน และสร้างเอกสารขอขยายเวลาก่อสร้าง (Weather EOT Claim) อัตโนมัติ",
        summary_en: "Log daily weather, manpower, equipment, and site issues, then export a formal Weather EOT Claim HTML report.",
        images: &[("m07", IMG_07, "หน้าต่าง Daily Site & Weather Log พร้อมระบบสรุปวันฝนตกและส่งออก EOT Claim")],
        steps_th: &[
            "เปิดหน้าต่าง 'บันทึกหน้างาน / EOT' จากแถบเครื่องมือด้านข้างหรือ Quick Mode",
            "เลือกวันที่ สภาพอากาศ (แดดออก / ฝนตก / พายุ), ระบุจำนวนชั่วโมงที่หยุดงานเพราะฝน, จำนวนคนงาน และบันทึกเหตุการณ์สำคัญประจำวัน",
            "ระบบจะรวบรวมจำนวนวันฝนตกสะสมและผลกระทบต่อเส้นทางวิกฤตให้โดยอัตโนมัติ",
            "กดปุ่ม 'Export Weather EOT Claim (.html)' เพื่อพิมพ์เอกสารแนบขอขยายระยะเวลาก่อสร้างส่งผู้ว่าจ้าง/ที่ปรึกษา",
        ],
        steps_en: &[
            "Open 'Site Log & EOT' from the Tools sidebar or Quick Mode bar.",
            "Record the date, weather condition, rain-delay hours, manpower count, and daily site notes.",
            "The app aggregates rain-impacted days and schedule impact automatically.",
            "Click 'Export Weather EOT Claim (.html)' to produce a formal time-extension claim document.",
        ],
        tip_th: "ควรบันทึก Site Log ทุกเย็นวันทำงาน เพื่อให้มีหลักฐานวันฝนตกต่อเนื่องครบถ้วนเมื่อต้องยื่นขอขยายสัญญา (EOT)",
        tip_en: "Log daily entries every workday evening so you have an unbroken audit trail for formal EOT submissions.",
    },
    ManualChapter {
        num: "08",
        title_th: "อัปเดตความก้าวหน้างาน & ฟอร์มหน้างานมือถือ + LINE",
        title_en: "Updating Progress, Field Form & LINE Summary",
        summary_th: "อัปเดต % Complete และระยะเวลาจริง/คงเหลือในโปรแกรม หรือส่งออก Field Form (.html) ให้โฟร์แมนกรอกหน้างานพร้อมคัดลอกสรุปส่ง LINE",
        summary_en: "Update % Complete and actual/remaining durations in-app, or export an offline Field Form (.html) with 1-click Copy LINE Summary.",
        images: &[("m08", IMG_08, "หน้าต่าง Update Tasks สำหรับอัปเดต % Complete, ระยะเวลาจริง และวันเริ่ม-เสร็จจริง")],
        steps_th: &[
            "เลือกงานที่ต้องการอัปเดตแล้วกด 'อัปเดต % งาน' (Update Progress) เพื่อกรอก % Complete, ระยะเวลาจริง (Actual Duration) และวันเริ่ม-เสร็จจริง",
            "สำหรับการรายงานจากหน้างานผ่านมือถือ ให้กด 'ฟอร์มหน้างาน (.html)' เพื่อดาวน์โหลดไฟล์ฟอร์มแบบ Offline ส่งให้โฟร์แมน",
            "โฟร์แมนสามารถติ๊ก % งาน, Make-Ready 4 จุด, บันทึกอากาศ แล้วกดปุ่ม 'คัดลอกสรุปส่ง LINE' เพื่อวางในกลุ่ม LINE โครงการได้ทันที",
        ],
        steps_en: &[
            "Select a task and click 'Update Progress' to enter % Complete, Actual Duration, Remaining Duration, and Actual Start/Finish.",
            "For on-site foremen, click 'Field Form (.html)' to export a standalone mobile-friendly update sheet.",
            "Foremen can update progress, check 4-point Make-Ready, and tap 'Copy LINE Summary' to post directly into the project LINE group.",
        ],
        tip_th: "อัปเดต 'วันสถานะโครงการ (Status Date)' ทุกสัปดาห์ก่อนกรอก % งานจริง เพื่อให้ค่า Plan % และ SPI คำนวณได้แม่นยำตรงงวดรายงาน",
        tip_en: "Update the Project Status Date each week before entering actual % complete so Plan % and SPI remain accurate.",
    },
    ManualChapter {
        num: "09",
        title_th: "ชุดรายงาน 4-Sheet, แชร์ลิงก์โปรเจกต์ & โลโก้บริษัท",
        title_en: "4-Sheet Control Pack, Share URL & Company Branding",
        summary_th: "ส่งออกชุดควบคุมงาน 4-Sheet, PDF, Excel, Mobile Executive Snapshot, ใส่โลโก้บริษัทบนหัวกระดาษ และแชร์โปรเจกต์ผ่านลิงก์ URL โดยไม่ต้องใช้เซิร์ฟเวอร์",
        summary_en: "Export 4-Sheet Control Pack, PDF, Excel, Mobile Snapshot with your company logo, or share the entire project via a zero-backend URL link.",
        images: &[("m02", IMG_02, "ส่งออกรายงานชุดควบคุมงาน, PDF/XLSX และแชร์ลิงก์โปรเจกต์จากแถบเครื่องมือ")],
        steps_th: &[
            "เลือก 'ชุดรายงาน 4-Sheet' ในแถบ TOOLS เพื่อดูสรุปครบ 4 หน้า (Master Schedule, S-Curve, Cash Flow, Lookahead) และสั่งพิมพ์ได้ทันที",
            "ตั้งค่าโลโก้บริษัทใน File → Project Info เพื่อให้โลโก้ปรากฏบนหัวรายงาน HTML ทุกฉบับ (4-Sheet, IPC, EOT, Submittals, Baseline Compare, Mobile Snapshot)",
            "กดปุ่ม 'แชร์ลิงก์โปรเจกต์' (Share URL Link) โปรแกรมจะบีบอัดข้อมูลแผนงานลงในลิงก์ #share=... และคัดลอกเข้าคลิปบอร์ด ส่งให้ทีมงานเปิดดูบนเบราว์เซอร์ได้ทันที",
            "กดปุ่ม 'วันหยุดไทย 2568–73' เพื่อเพิ่มวันหยุดราชการไทยเข้าสู่ปฏิทินโครงการอัตโนมัติในคลิกเดียว",
        ],
        steps_en: &[
            "Open '4-Sheet Pack' in the Tools sidebar to review and print the 4-sheet construction control package.",
            "Upload your company logo in Project Info to brand every exported HTML report (4-Sheet, IPC, EOT, Submittals, Baseline, Executive Snapshot).",
            "Click 'Share URL Link' to compress the project into a zero-backend #share=... link and copy it to your clipboard.",
            "Click 'Thai Holidays' to automatically populate official 2025–2030 Thai public holidays into the project calendar.",
        ],
        tip_th: "ส่งออก 'สรุปผู้บริหาร (.html)' (Mobile Executive Snapshot) ส่งให้เจ้าของโครงการเปิดอ่านบนมือถือได้ทันทีโดยไม่ต้องติดตั้งโปรแกรม",
        tip_en: "Export the 'Exec Snapshot' (.html) to give project owners a clean, read-only mobile briefing without needing to open the full app.",
    },
    ManualChapter {
        num: "10",
        title_th: "การใช้งานบนมือถือ & แท็บเล็ต (Responsive & Touch Mode)",
        title_en: "Mobile, Tablet & Responsive Split/Table/Gantt Views",
        summary_th: "รองรับหน้าจอทุกขนาด ปรับเข้า Quick Mode อัตโนมัติบนจอแคบ พร้อมปุ่มสลับมุมมอง ตาราง | แบ่งครึ่ง | Gantt เต็มหน้าจอในแตะเดียว",
        summary_en: "Auto-adapts to mobile & tablet viewports with Quick Mode, scrollable KPI strip, Touch Mode (1.22x), and 1-tap Table / Split / Gantt switching.",
        images: &[
            ("m09", IMG_09, "มือถือ (430×932) — โหมดแบ่งครึ่ง + แถบ KPI เลื่อนแนวนอน"),
            ("m10", IMG_10, "มือถือ (430×932) — แตะปุ่ม 'ตาราง' (Table) เพื่อดูและแก้ตารางเต็มจอ"),
            ("m11", IMG_11, "มือถือ (430×932) — แตะปุ่ม 'Gantt' เพื่อดูแผนภูมิแท่งเต็มจอ"),
        ],
        steps_th: &[
            "เมื่อเปิดบนมือถือหรือแท็บเล็ตแนวตั้ง (< 920px) โปรแกรมจะสลับเข้า Quick Mode และยุบแถบเครื่องมือด้านข้างให้อัตโนมัติ",
            "ใช้นิ้วเลื่อนแถบ KPI Strip ด้านบนในแนวนอนเพื่อดูตัวเลขสถานะโครงการทั้งหมดโดยไม่ซ้อนทับ",
            "แตะปุ่ม 'ตาราง | แบ่งครึ่ง | Gantt' บนแถบ KPI หรือ Floating Toolbar ด้านล่างเพื่อสลับดูตารางเต็มจอหรือ Gantt เต็มจอได้ทันที",
            "เปิดปุ่ม 'Touch' เพื่อขยายขนาดปุ่มและตัวอักษรขึ้น 1.22 เท่า ให้แตะใช้งานหน้างานได้ถนัดมือยิ่งขึ้น",
        ],
        steps_en: &[
            "On mobile or portrait tablets (< 920px), the app automatically enables Quick Mode and collapses sidebars to maximize workspace.",
            "Swipe the top KPI Strip horizontally to view all live metrics without overlapping.",
            "Tap 'Table | Split | Gantt' on the KPI strip or bottom Floating Toolbar to switch between full-screen Table and full-screen Gantt.",
            "Enable 'Touch' mode to scale UI controls to 1.22x for comfortable on-site touch operation.",
        ],
        tip_th: "สามารถติดตั้งเว็บแอปลงหน้าจอมือถือ (Add to Home Screen) เพื่อใช้งานแบบเต็มจอและทำงาน Offline (PWA) ได้แม้ไม่มีอินเทอร์เน็ตที่ไซท์งาน",
        tip_en: "Use 'Add to Home Screen' on iOS/Android to install Neramit Planner as an offline-capable PWA for remote job sites.",
    },
];

fn get_manual_texture(ctx: &egui::Context, key: &'static str, jpeg_bytes: &'static [u8]) -> Option<TextureHandle> {
    let id = egui::Id::unique(("manual_img", key));
    if let Some(tex) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(tex);
    }
    let dyn_img = image::load_from_memory_with_format(jpeg_bytes, image::ImageFormat::Jpeg).ok()?;
    let rgb = dyn_img.to_rgb8();
    let size = [rgb.width() as usize, rgb.height() as usize];
    let color_img = egui::ColorImage::from_rgb(size, rgb.as_raw());
    let tex = ctx.load_texture(format!("manual_{key}"), color_img, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

/// Render the Interactive In-App Step-by-Step User Manual modal.
/// Uses a strictly bounded fixed-size centered window so it NEVER overflows horizontally
/// and always displays the 2-pane TOC + illustrated reading pane cleanly.
pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.show_manual {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.show_manual = false;
        return;
    }

    let thai = is_thai();
    let dark = theme::is_dark();
    let screen = ctx.content_rect();
    let dlg_w = (screen.width() - 36.0).clamp(320.0, 1060.0);
    let dlg_h = (screen.height() - 44.0).clamp(380.0, 740.0);
    let compact = dlg_w < 720.0;

    // Subtle dimmed backdrop (click outside to close)
    let mut close = false;
    egui::Area::new(egui::Id::unique("manual_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_response(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(
                screen,
                0.0,
                Color32::from_black_alpha(if dark { 150 } else { 90 }),
            );
            if resp.clicked() {
                close = true;
            }
        });

    let frame = egui::Frame::NONE
        .fill(theme::bg())
        .stroke(Stroke::new(1.0, theme::border_strong()))
        .corner_radius(10.0)
        .shadow(egui::epaint::Shadow {
            offset: [0, 12],
            blur: 36,
            spread: 0,
            color: Color32::from_black_alpha(if dark { 160 } else { 55 }),
        });

    egui::Window::new("neramit_user_manual_win")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::CENTER_CENTER)
        .fixed_pos(screen.center())
        .fixed_size(Vec2::new(dlg_w, dlg_h))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_min_size(Vec2::new(dlg_w, dlg_h));
            ui.set_max_size(Vec2::new(dlg_w, dlg_h));

            // 1. TOP HEADER BAR (48px)
            let hdr_h = 48.0;
            let (hdr_rect, _) = ui.allocate_exact_size(Vec2::new(dlg_w, hdr_h), egui::Sense::hover());
            ui.painter().rect_filled(hdr_rect, egui::CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 }, theme::surface());
            ui.painter().line_segment(
                [egui::pos2(hdr_rect.left(), hdr_rect.bottom() - 0.5), egui::pos2(hdr_rect.right(), hdr_rect.bottom() - 0.5)],
                Stroke::new(1.0, theme::border()),
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(hdr_rect.shrink2(Vec2::new(16.0, 8.0)))
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    egui::Frame::NONE
                        .fill(theme::obsidian())
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(7, 2))
                        .show(ui, |ui| {
                            ui.label(RichText::new("MANUAL").font(theme::mono(10.0)).strong().color(theme::obsidian_ink()));
                        });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(if thai {
                            "คู่มือการใช้งาน Neramit Planner (Step-by-Step)"
                        } else {
                            "Neramit Planner — Step-by-Step User Manual"
                        })
                        .font(theme::bold(14.5))
                        .color(theme::text_color()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new(if thai { "✕ ปิด" } else { "✕ Close" }).size(11.5).color(theme::text_color()))
                                    .fill(theme::card_bg())
                                    .stroke(Stroke::new(1.0, theme::border()))
                                    .corner_radius(5.0),
                            )
                            .clicked()
                        {
                            close = true;
                        }
                        if !compact {
                            ui.add_space(6.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(if thai { "ส่งออกคู่มือฉบับเต็ม (.html)" } else { "Export Full Manual (.html)" })
                                            .size(11.5)
                                            .strong()
                                            .color(theme::obsidian_ink()),
                                    )
                                    .fill(theme::obsidian())
                                    .stroke(Stroke::new(1.0, theme::obsidian()))
                                    .corner_radius(5.0),
                                )
                                .clicked()
                            {
                                export_manual_html(app);
                            }
                        }
                    });
                },
            );

            // Filter chapters by search query
            let q = app.manual_search.trim().to_lowercase();
            let filtered: Vec<usize> = CHAPTERS
                .iter()
                .enumerate()
                .filter(|(_, ch)| {
                    if q.is_empty() {
                        return true;
                    }
                    ch.title_th.to_lowercase().contains(&q)
                        || ch.title_en.to_lowercase().contains(&q)
                        || ch.summary_th.to_lowercase().contains(&q)
                        || ch.summary_en.to_lowercase().contains(&q)
                        || ch.steps_th.iter().any(|s| s.to_lowercase().contains(&q))
                        || ch.steps_en.iter().any(|s| s.to_lowercase().contains(&q))
                })
                .map(|(i, _)| i)
                .collect();

            if app.manual_chapter >= CHAPTERS.len() {
                app.manual_chapter = 0;
            }
            if !filtered.is_empty() && !filtered.contains(&app.manual_chapter) {
                app.manual_chapter = filtered[0];
            }

            // 2. MIDDLE BODY (Fixed height: dlg_h - hdr_h - footer_h)
            let footer_h = 46.0;
            let body_h = (dlg_h - hdr_h - footer_h).max(200.0);
            let (body_rect, _) = ui.allocate_exact_size(Vec2::new(dlg_w, body_h), egui::Sense::hover());

            if compact {
                // Mobile / Narrow layout: Search + ComboBox chapter picker + Vertical Reading Pane
                ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect.shrink2(Vec2::new(12.0, 10.0))), |ui| {
                    let cur = &CHAPTERS[app.manual_chapter];
                    let sel_txt = format!("{} — {}", cur.num, if thai { cur.title_th } else { cur.title_en });
                    egui::ComboBox::from_id_salt("manual_chapter_combo")
                        .width(dlg_w - 28.0)
                        .selected_text(sel_txt)
                        .show_ui(ui, |ui| {
                            for (idx, ch) in CHAPTERS.iter().enumerate() {
                                let lbl = format!("{} — {}", ch.num, if thai { ch.title_th } else { ch.title_en });
                                ui.selectable_value(&mut app.manual_chapter, idx, lbl);
                            }
                        });
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("manual_content_scroll_m")
                        .auto_shrink([false, false])
                        .max_height((body_h - 54.0).max(160.0))
                        .show(ui, |ui| {
                            render_chapter(ui, ctx, &CHAPTERS[app.manual_chapter], dlg_w - 36.0, thai);
                        });
                });
            } else {
                // Desktop / Tablet 2-Pane Split using exact sub-rects
                let toc_w = 264.0;
                let left_rect = egui::Rect::from_min_size(body_rect.min, Vec2::new(toc_w, body_h));
                let right_rect = egui::Rect::from_min_size(
                    egui::pos2(body_rect.left() + toc_w, body_rect.top()),
                    Vec2::new(dlg_w - toc_w, body_h),
                );

                // Left TOC Sidebar background + crisp 1px right border
                ui.painter().rect_filled(left_rect, 0.0, theme::surface());
                ui.painter().line_segment(
                    [egui::pos2(left_rect.right() - 0.5, left_rect.top()), egui::pos2(left_rect.right() - 0.5, left_rect.bottom())],
                    Stroke::new(1.0, theme::border()),
                );

                ui.scope_builder(egui::UiBuilder::new().max_rect(left_rect.shrink2(Vec2::new(10.0, 10.0))), |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.manual_search)
                            .hint_text(if thai { "ค้นหา (เช่น IPC, S-Curve)..." } else { "Search (IPC, S-Curve)..." })
                            .desired_width(toc_w - 24.0),
                    );
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("manual_toc_v")
                        .auto_shrink([false, false])
                        .max_height((body_h - 54.0).max(140.0))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            let btn_w = toc_w - 28.0;
                            for &idx in &filtered {
                                let ch = &CHAPTERS[idx];
                                let active = app.manual_chapter == idx;
                                let title = if thai { ch.title_th } else { ch.title_en };
                                let short: String = if title.chars().count() > 26 {
                                    format!("{}…", title.chars().take(25).collect::<String>())
                                } else {
                                    title.to_string()
                                };
                                let lbl = format!("{}  {}", ch.num, short);
                                let resp = ui.add_sized(
                                    Vec2::new(btn_w, 30.0),
                                    egui::Button::new(
                                        RichText::new(lbl)
                                            .size(11.5)
                                            .strong()
                                            .color(if active { theme::obsidian_ink() } else { theme::text_color() }),
                                    )
                                    .fill(if active { theme::obsidian() } else { Color32::TRANSPARENT })
                                    .stroke(Stroke::new(1.0, if active { theme::obsidian() } else { Color32::TRANSPARENT }))
                                    .corner_radius(5.0),
                                );
                                if resp.on_hover_text(title).clicked() {
                                    app.manual_chapter = idx;
                                }
                            }
                            if filtered.is_empty() {
                                ui.label(RichText::new(if thai { "ไม่พบหัวข้อที่ค้นหา" } else { "No matching chapters" }).size(11.5).color(theme::text_dim()));
                            }
                        });
                });

                // Right Reading Pane (pure white / dark slate surface)
                ui.painter().rect_filled(right_rect, 0.0, theme::bg());
                ui.scope_builder(egui::UiBuilder::new().max_rect(right_rect.shrink2(Vec2::new(18.0, 14.0))), |ui| {
                    let content_w = (right_rect.width() - 48.0).max(280.0);
                    egui::ScrollArea::vertical()
                        .id_salt(("manual_content_scroll", app.manual_chapter))
                        .auto_shrink([false, false])
                        .max_height((body_h - 28.0).max(160.0))
                        .show(ui, |ui| {
                            render_chapter(ui, ctx, &CHAPTERS[app.manual_chapter], content_w, thai);
                        });
                });
            }

            // 3. BOTTOM FOOTER BAR (46px)
            let (ftr_rect, _) = ui.allocate_exact_size(Vec2::new(dlg_w, footer_h), egui::Sense::hover());
            ui.painter().rect_filled(ftr_rect, egui::CornerRadius { nw: 0, ne: 0, sw: 10, se: 10 }, theme::surface());
            ui.painter().line_segment(
                [egui::pos2(ftr_rect.left(), ftr_rect.top() + 0.5), egui::pos2(ftr_rect.right(), ftr_rect.top() + 0.5)],
                Stroke::new(1.0, theme::border()),
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(ftr_rect.shrink2(Vec2::new(16.0, 8.0)))
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    let can_prev = app.manual_chapter > 0;
                    let can_next = app.manual_chapter + 1 < CHAPTERS.len();
                    if ui
                        .add_enabled(
                            can_prev,
                            egui::Button::new(RichText::new(if thai { "← บทก่อนหน้า" } else { "← Previous" }).size(11.5).color(if can_prev { theme::text_color() } else { theme::DISABLED }))
                                .fill(theme::card_bg())
                                .stroke(Stroke::new(1.0, theme::border()))
                                .corner_radius(5.0),
                        )
                        .clicked()
                    {
                        app.manual_chapter -= 1;
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                can_next,
                                egui::Button::new(
                                    RichText::new(if thai { "บทถัดไป →" } else { "Next Chapter →" })
                                        .size(11.5)
                                        .strong()
                                        .color(if can_next { theme::obsidian_ink() } else { theme::DISABLED }),
                                )
                                .fill(if can_next { theme::obsidian() } else { theme::card_bg() })
                                .stroke(Stroke::new(1.0, if can_next { theme::obsidian() } else { theme::border() }))
                                .corner_radius(5.0),
                            )
                            .clicked()
                        {
                            app.manual_chapter += 1;
                        }
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(format!(
                                "{} {} / {}",
                                if thai { "บทที่" } else { "Chapter" },
                                app.manual_chapter + 1,
                                CHAPTERS.len()
                            ))
                            .font(theme::mono(11.0))
                            .color(theme::text_dim()),
                        );
                    });
                },
            );
        });

    if close {
        app.show_manual = false;
    }
}

fn render_chapter(ui: &mut Ui, ctx: &egui::Context, ch: &ManualChapter, max_w: f32, thai: bool) {
    ui.set_min_width(max_w);
    ui.set_max_width(max_w);

    // Chapter Badge + Title
    ui.horizontal_wrapped(|ui| {
        egui::Frame::NONE
            .fill(theme::obsidian())
            .corner_radius(4.0)
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(format!("CH {}", ch.num)).font(theme::mono(10.5)).strong().color(theme::obsidian_ink()));
            });
        ui.add_space(4.0);
        ui.label(
            RichText::new(if thai { ch.title_th } else { ch.title_en })
                .font(theme::bold(16.0))
                .color(theme::text_color()),
        );
    });
    ui.add_space(4.0);
    ui.label(RichText::new(if thai { ch.summary_th } else { ch.summary_en }).size(12.5).color(theme::text_dim()));
    ui.add_space(12.0);

    // Real App Screenshots with crisp 1px CAD border frame
    if ch.images.len() == 3 && max_w > 520.0 {
        let each_w = ((max_w - 24.0) / 3.0).clamp(140.0, 230.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for &(key, bytes, caption) in ch.images {
                ui.vertical(|ui| {
                    ui.set_width(each_w);
                    draw_screenshot_card(ui, ctx, key, bytes, caption, each_w - 14.0);
                });
            }
        });
    } else {
        let img_w = (max_w - 16.0).clamp(240.0, 700.0);
        for &(key, bytes, caption) in ch.images {
            draw_screenshot_card(ui, ctx, key, bytes, caption, img_w);
            ui.add_space(8.0);
        }
    }

    ui.add_space(12.0);
    ui.label(
        RichText::new(if thai { "ขั้นตอนการใช้งาน (Step-by-Step)" } else { "Step-by-Step Instructions" })
            .font(theme::bold(13.0))
            .color(theme::text_color()),
    );
    ui.add_space(6.0);

    let steps = if thai { ch.steps_th } else { ch.steps_en };
    for (i, step) in steps.iter().enumerate() {
        egui::Frame::NONE
            .fill(theme::surface())
            .stroke(Stroke::new(1.0, theme::border()))
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width((max_w - 24.0).max(180.0));
                ui.horizontal_top(|ui| {
                    egui::Frame::NONE
                        .fill(theme::obsidian())
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(6, 1))
                        .show(ui, |ui| {
                            ui.label(RichText::new(format!("{}", i + 1)).font(theme::mono(10.5)).strong().color(theme::obsidian_ink()));
                        });
                    ui.add_space(6.0);
                    ui.label(RichText::new(*step).size(12.2).color(theme::text_color()));
                });
            });
        ui.add_space(5.0);
    }

    // Pro Tip Callout
    ui.add_space(8.0);
    egui::Frame::NONE
        .fill(theme::surface())
        .stroke(Stroke::new(1.0, theme::border_strong()))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width((max_w - 26.0).max(180.0));
            ui.label(
                RichText::new(if thai { "เคล็ดลับหน้างาน (Pro Tip)" } else { "Engineering Pro Tip" })
                    .font(theme::bold(11.5))
                    .color(theme::text_color()),
            );
            ui.add_space(2.0);
            ui.label(RichText::new(if thai { ch.tip_th } else { ch.tip_en }).size(12.0).color(theme::text_dim()));
        });
    ui.add_space(12.0);
}

fn draw_screenshot_card(ui: &mut Ui, ctx: &egui::Context, key: &'static str, bytes: &'static [u8], caption: &str, max_img_w: f32) {
    egui::Frame::NONE
        .fill(theme::surface())
        .stroke(Stroke::new(1.0, theme::border()))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            if let Some(tex) = get_manual_texture(ctx, key, bytes) {
                let sz = tex.size_vec2();
                let scale = (max_img_w / sz.x.max(1.0)).min(1.0);
                let disp = Vec2::new(sz.x * scale, sz.y * scale);
                ui.add(egui::Image::new((tex.id(), disp)).corner_radius(4.0));
            } else {
                ui.label(RichText::new("[Screenshot unavailable]").size(11.0).color(theme::text_dim()));
            }
            ui.add_space(5.0);
            ui.label(RichText::new(caption).size(11.0).color(theme::text_dim()));
        });
}

/// Export the complete illustrated user manual as a standalone offline HTML file
/// styled with Minimal Engineering CAD CSS Variables (:root, html.light, html.dark) and zero !important.
fn export_manual_html(app: &mut App) {
    let thai = is_thai();
    let html = build_manual_html(thai);
    let fname = "Neramit_Planner_User_Manual.html";

    #[cfg(target_arch = "wasm32")]
    {
        let _ = crate::web_io::download_bytes(fname, "text/html;charset=utf-8", html.as_bytes());
        app.message = Some((
            if thai { "คู่มือการใช้งาน" } else { "User Manual" }.to_string(),
            if thai {
                "ดาวน์โหลดคู่มือการใช้งานฉบับเต็ม (.html) เรียบร้อยแล้ว"
            } else {
                "Downloaded full illustrated User Manual (.html)"
            }
            .to_string(),
        ));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(path) = rfd::FileDialog::new().set_file_name(fname).add_filter("HTML", &["html"]).save_file() {
            if std::fs::write(&path, html.as_bytes()).is_ok() {
                app.message = Some((
                    if thai { "คู่มือการใช้งาน" } else { "User Manual" }.to_string(),
                    if thai {
                        "บันทึกคู่มือการใช้งานฉบับเต็ม (.html) เรียบร้อยแล้ว"
                    } else {
                        "Saved full illustrated User Manual (.html)"
                    }
                    .to_string(),
                ));
            }
        }
    }
}

fn b64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn build_manual_html(thai: bool) -> String {
    let mut toc = String::new();
    let mut sections = String::new();

    for ch in CHAPTERS {
        let title = if thai { ch.title_th } else { ch.title_en };
        let summary = if thai { ch.summary_th } else { ch.summary_en };
        let tip = if thai { ch.tip_th } else { ch.tip_en };
        let steps = if thai { ch.steps_th } else { ch.steps_en };

        toc.push_str(&format!(
            "<li><a href='#ch-{num}'><span class='mono-badge'>{num}</span><span>{title}</span></a></li>",
            num = ch.num,
            title = title
        ));

        let mut imgs_html = String::new();
        let grid_cls = if ch.images.len() == 3 { "img-grid-3" } else { "img-grid-1" };
        imgs_html.push_str(&format!("<div class='{grid_cls}'>"));
        for &(_, bytes, caption) in ch.images {
            let b64 = b64_encode(bytes);
            imgs_html.push_str(&format!(
                "<figure class='shot-card'><img src='data:image/jpeg;base64,{b64}' alt='{caption}' /><figcaption>{caption}</figcaption></figure>"
            ));
        }
        imgs_html.push_str("</div>");

        let mut steps_html = String::new();
        for (i, st) in steps.iter().enumerate() {
            steps_html.push_str(&format!(
                "<li class='step-item'><span class='step-num'>{}</span><span>{}</span></li>",
                i + 1,
                st
            ));
        }

        sections.push_str(&format!(
            r##"<section class="chapter" id="ch-{num}">
  <div class="ch-head"><span class="ch-badge">CH {num}</span><h2>{title}</h2></div>
  <p class="ch-summary">{summary}</p>
  {imgs_html}
  <ol class="step-list">{steps_html}</ol>
  <div class="tip-box"><strong>{tip_lbl}</strong><p>{tip}</p></div>
</section>"##,
            num = ch.num,
            title = title,
            summary = summary,
            imgs_html = imgs_html,
            steps_html = steps_html,
            tip_lbl = if thai { "เคล็ดลับหน้างาน (Pro Tip)" } else { "Engineering Pro Tip" },
            tip = tip,
        ));
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="th" class="light">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Neramit Planner — คู่มือการใช้งาน (Step-by-Step User Manual)</title>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500;600&family=Sarabun:wght@400;500;600;700&display=swap" rel="stylesheet" />
<style>
:root, html.light {{
  --bg-canvas: #f8fafc;
  --bg-surface: #ffffff;
  --bg-subtle: #f1f5f9;
  --border: #e2e8f0;
  --ink: #0f172a;
  --ink-muted: #64748b;
  --obsidian: #0f172a;
  --obsidian-ink: #ffffff;
}}
html.dark {{
  --bg-canvas: #0b0f19;
  --bg-surface: #0f172a;
  --bg-subtle: #1e293b;
  --border: #1e293b;
  --ink: #f8fafc;
  --ink-muted: #94a3b8;
  --obsidian: #f8fafc;
  --obsidian-ink: #0f172a;
}}
* {{ box-sizing: border-box; }}
body {{
  margin: 0;
  background: var(--bg-canvas);
  color: var(--ink);
  font-family: "Inter", "Sarabun", system-ui, sans-serif;
  line-height: 1.6;
}}
.topbar {{
  position: sticky; top: 0; z-index: 50;
  height: 48px; padding: 0 20px;
  display: flex; align-items: center; justify-content: space-between;
  background: var(--bg-surface);
  border-bottom: 1px solid var(--border);
}}
.topbar h1 {{ font-size: 15px; margin: 0; letter-spacing: -0.01em; }}
.topbar-actions {{ display: flex; gap: 8px; }}
.btn {{
  border: 1px solid var(--border); background: var(--bg-surface); color: var(--ink);
  padding: 5px 12px; border-radius: 6px; font-size: 12px; font-weight: 600; cursor: pointer;
}}
.btn-primary {{ background: var(--obsidian); color: var(--obsidian-ink); border-color: var(--obsidian); }}
.layout {{
  max-width: 1180px; margin: 0 auto; padding: 24px 20px;
  display: grid; grid-template-columns: 260px 1fr; gap: 24px;
}}
.toc {{
  position: sticky; top: 68px; align-self: start;
  background: var(--bg-surface); border: 1px solid var(--border); border-radius: 8px; padding: 14px;
}}
.toc ul {{ list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 4px; }}
.toc a {{
  display: flex; align-items: center; gap: 8px; text-decoration: none; color: var(--ink);
  padding: 6px 8px; border-radius: 5px; font-size: 12.5px;
}}
.toc a:hover {{ background: var(--bg-subtle); }}
.mono-badge, .ch-badge, .step-num {{
  font-family: "JetBrains Mono", monospace; font-variant-numeric: tabular-nums;
  font-size: 11px; font-weight: 600;
}}
.mono-badge {{ color: var(--ink-muted); }}
.chapter {{
  background: var(--bg-surface); border: 1px solid var(--border);
  border-radius: 10px; padding: 24px; margin-bottom: 20px;
}}
.ch-head {{ display: flex; align-items: center; gap: 10px; }}
.ch-head h2 {{ margin: 0; font-size: 18px; }}
.ch-badge {{
  background: var(--obsidian); color: var(--obsidian-ink);
  padding: 2px 8px; border-radius: 4px;
}}
.ch-summary {{ color: var(--ink-muted); margin: 8px 0 16px; font-size: 13.5px; }}
.img-grid-1 {{ display: grid; grid-template-columns: 1fr; gap: 12px; }}
.img-grid-3 {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; }}
.shot-card {{
  margin: 0; padding: 8px; background: var(--bg-canvas);
  border: 1px solid var(--border); border-radius: 8px;
}}
.shot-card img {{ width: 100%; height: auto; border-radius: 4px; display: block; }}
.shot-card figcaption {{ font-size: 11.5px; color: var(--ink-muted); margin-top: 6px; }}
.step-list {{ list-style: none; padding: 0; margin: 16px 0; display: flex; flex-direction: column; gap: 8px; }}
.step-item {{
  display: flex; align-items: flex-start; gap: 10px;
  padding: 10px 12px; background: var(--bg-canvas); border: 1px solid var(--border); border-radius: 6px; font-size: 13.5px;
}}
.step-num {{
  background: var(--obsidian); color: var(--obsidian-ink);
  min-width: 22px; height: 22px; border-radius: 4px;
  display: inline-flex; align-items: center; justify-content: center;
}}
.tip-box {{
  background: var(--bg-subtle); border: 1px solid var(--border);
  border-radius: 6px; padding: 12px 14px; font-size: 13px;
}}
.tip-box p {{ margin: 4px 0 0; color: var(--ink-muted); }}
@media (max-width: 820px) {{
  .layout {{ grid-template-columns: 1fr; }}
  .toc {{ position: static; }}
  .img-grid-3 {{ grid-template-columns: 1fr; }}
}}
@media print {{
  .topbar, .toc {{ display: none; }}
  .layout {{ display: block; padding: 0; }}
  .chapter {{ break-inside: avoid; border: 1px solid #cbd5e1; }}
}}
</style>
</head>
<body>
<header class="topbar">
  <h1>Neramit Planner — {doc_title}</h1>
  <div class="topbar-actions">
    <button class="btn" onclick="document.documentElement.classList.toggle('dark');document.documentElement.classList.toggle('light');">Light / Dark</button>
    <button class="btn btn-primary" onclick="window.print()">{print_lbl}</button>
  </div>
</header>
<div class="layout">
  <aside class="toc"><ul>{toc}</ul></aside>
  <main>{sections}</main>
</div>
</body>
</html>"##,
        doc_title = if thai { "คู่มือการใช้งานฉบับสมบูรณ์" } else { "Complete User Manual" },
        print_lbl = if thai { "พิมพ์ / บันทึก PDF" } else { "Print / Save PDF" },
        toc = toc,
        sections = sections,
    )
}
