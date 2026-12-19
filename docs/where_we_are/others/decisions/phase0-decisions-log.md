# سجل القرارات — Phase 0 (DEC-01..DEC-17)

- **المصدر:** `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` §9.2 و§0.
- **التاريخ:** 2026-12-04.
- **المالك المُعلن:** Product Owner (تفويض كتابي عام في الرسالة الأخيرة: «كل محجبات التنفيذ حلت بالفعل»).
- **قاعدة القيم العاملة (§0):** لكل قرار تُسجَّل القيمة المقترحة في الخطة كقيمة عاملة بحالة `PENDING-CONFIRM`. هذه القيم **ليست توقيعاً** ولا تُعدّ اعتماداً نهائياً. تُستبدل عند تأكيد المالك.
- **G0-ENTRY:** انظر القسم أدناه.

## جدول القرارات

| ID | القرار | القيمة العاملة (المقترح في الخطة) | الحالة | التاريخ | المالك | يحجب |
|---|---|---|---|---|---|---|
| DEC-01 | تعريف Phase 0 ونطاقه ونقطة توقفه (§4.3) | اعتماد التعريف المقترح في §4.3 | `APPROVED` | 2026-12-04 | Product Owner | M2 |
| DEC-02 | SAD v3.2 المرجع الملزم الوحيد وحالته | اعتماد SAD v3.2 كما هو (حالة Proposed) كمرجع عامل | `APPROVED` | 2026-12-04 | Product Owner | BAS-03، DOC-04 |
| DEC-03 | معاملة وثائق v2.1 | أرشفة بلافتة تحمل تنبيه السلطة، دون حذف | `APPROVED` (مطبَّق جزئياً في BAS-03) | 2026-12-04 | Product Owner | DOC-05 |
| DEC-04 | مصير كود TS | حجر في `legacy/ts-kernel/` (MP-08) | `APPROVED` | 2026-12-04 | Product Owner | REP-01 |
| DEC-05 | موضع جدول المستأجر `platform.tenant` أم `tenancy.tenant` | نقل إلى `tenancy` (SAD §6.1) | `APPROVED` | — | الفريق المعماري | DB-03، DB-05 |
| DEC-06 | بيئة تطوير مدعومة بدل Termux | windos 11 pro | `APPROVED` | — | Product Owner والفريق | ENV-02 |
| DEC-07 | إصدارات الأدوات المثبّتة | تثبيت أرقام محددة عند RST-01 (Rust، pnpm/Node، Flutter/Dart، PostgreSQL ≥16، PgBouncer ≥1.23) | `APPROVED` | 2026-12-16 | الفريق | RST-01، ENV-02 |
| DEC-08 | عرض MAC في المعرّف العام | `hmac8` (8 بايت) وفق SAD AC-039 | `APPROVED` | 2026-12-16 | الفريق المعماري | CON-03 |
| DEC-09 | حقول Envelope | وفق SAD §17.3 | `APPROVED` | 2026-12-16 | الفريق المعماري | CON-02 |
| DEC-10 | الأدوار الإضافية (`app_sample`) | نقل إلى الأدوار المحددة في SAD §12.2 أو إزالتها مع `sample` | `APPROVED` | 2026-12-16 | الفريق المعماري | DB-01، DB-03 |
| DEC-11 | TTL للـIdempotency | 24 ساعة (SAD §11.1) | `APPROVED` (مُرحَّل سابقاً إلى Phase 1، ثم أُقرّ في جلسة قرارات PF) | 2026-12-18 | Product Owner | `PF-T10` |
| DEC-12 | آلية «custom Clippy» (DR-A7) | xtask source gate (RST-11); البديل dylint مرفوض للثقل. القيمة العاملة: `cargo xtask check-runtime` يفحص `PgPool` في crates الوحدات (DR-A6) و`tokio::spawn` داخل دالة فيها معاملة (DR-A7) | `APPROVED` | 2026-12-16 | الفريق | RST-11 |
| DEC-13 | `search_path` في SECURITY DEFINER (SD-01) | `{schema}, public, pg_temp` (المستخدم في 22 دالة مطبَّقة، مع استثناء مسجَّل لـ`messaging.outbox_unpublished_age` = `public, pg_temp`)؛ قيمة عاملة مسجَّلة في `server/xtask/sql-policy.toml` | `APPROVED` | 2026-12-16 | الفريق المعماري والأمن | RST-07/DB-04 (اعتُمدت القيمة العاملة؛ `check-sql` أخضر) |
| DEC-14 | ترخيص المشروع | Proprietary (all rights reserved) — ملكية حصرية | `APPROVED` | 2026-12-14 | Product Owner | لا شيء (ملف LICENSE متابعة REP-02) |
| DEC-15 | اتساق SAD الداخلي (SD-02) | تم اعتماد الوثيقة | `APPROVED` | 2026-12-09 | Product Owner (تفويض صريح في هذه الجلسة) | لا شيء — أُزيل حجب DOC-03 |
| DEC-16 | نطاق MVP مقابل SAD §1.4 | كامل نطاق ال SAD | `APPROVED` | — | Product Owner | لا |
| DEC-17 | بيئة التحقق (cargo/pnpm/flutter/docker) | UBunutu linux | `APPROVED` | 2026-12-04 | Product Owner والفريق | G0-ENTRY |

> ملاحظة (محدَّثة 2026-12-18): اعتُمدت DEC-11 بتاريخ 2026-12-18 (`APPROVED`) بقيمة 24 ساعة (SAD §11.1)، بعد أن كانت مُرحَّلة إلى Phase 1؛ انظر `pf-decisions-log.md`. اعتُمدت DEC-12 وDEC-13 نهائياً بتاريخ 2026-12-16 (`APPROVED`) بعد أن كانتا قيمتين عاملتين (`PENDING-CONFIRM`) في `server/xtask/sql-policy.toml` و`cargo xtask check-runtime`؛ البوابتان الإيجابية المقابلة تعملان ضمن `just rust-check`. كذلك اعتُمدت DEC-07 وDEC-08 وDEC-09 وDEC-10 بتاريخ 2026-12-16. **لا توجد قرارات `PENDING-CONFIRM` متبقية**.

### Approval

| Role | Name | Signature | Date |
| --- | --- | --- | --- |
| Product Owner | Ramez | cyborg1101 | 2026-12-16 |
| The Architect | Ramez | cyborg1101 | 2026-12-16 |
| Product Owner | Ramez | cyborg1101 | 2026-12-18 |

**GAT-01:** وقّع Product Owner (وأيّد The Architect) على فتح `G0-EXIT` بتاريخ 2026-12-16؛ سجل
الفتح الرسمي (GAT-02) في `../engineering_records/phase-0/g0-exit-report.md`. اعتُمدت DEC-10
أيضاً بتاريخ 2026-12-16. في 2026-12-18 اعتُمدت DEC-11 (24 ساعة) ضمن جلسة قرارات PF؛ انظر
`pf-decisions-log.md`. لا يتبقى أي قرار `PENDING-CONFIRM`.