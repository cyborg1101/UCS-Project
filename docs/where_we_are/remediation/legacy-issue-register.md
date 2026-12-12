# سجل مشكلات Phase 0 القديمة (ISSUE-001..028) — BAS-05

- **المصدر:** `docs/where_we_are/remediation/phase0/issues.md` (وثيقة تشخيصية، لا دليل على بقاء المشكلة).
- **المنهج:** كل مشكلة فُحصت مقابل الشيفرة والترحيلات والاختبارات الحالية. الحكم يستند إلى سطر أو ملف مذكور. ما لم يُشغَّل الاختبار المحدد في هذه الجلسة يُسجَّل «غير متحقَّق».
- **التاريخ:** 2026-12-04.
- **الحالات:** `مُصلحة (دليل كود)` — الشيفرة تتضمن الإصلاح، ولم يُعَد تشغيل اختباره في هذه الجلسة. `جزئية` — إصلاح جزئي موثّق. `مفتوحة` — لا أثر لإصلاح. `غير متحقَّق` — لا دليل كافٍ.

> تنبيه: الوثيقة الأصلية تصف حالة سابقة. عدة ادعاءات فيها لم تعد صحيحة (مثلاً `apps/worker` و`tools/generators` و`.github/workflows/ci.yml` موجودة الآن). لذلك لا يُعتمد النص القديم دون فحص.

| ID | الأولوية | الحالة | الدليل في المستودع | ملاحظة |
|---|---|---|---|---|
| ISSUE-001 | P0 | مُصلحة (دليل كود) | `db/migrations/superuser/0002_revoke_public_execute.sql`، `0007_security_hardening.sql`؛ `tools/ci/check-grants.ts` | `check:grants` لم يُعَد تشغيله هنا |
| ISSUE-002 | P0 | مُصلحة (دليل كود) | `0003_tenants.sql:31-32`: `reporting_reader` بـ`SELECT` فقط؛ لا منحة `INSERT` | اختبار k15 موجود |
| ISSUE-003 | P1 | جزئية | `libs/kernel/src/db/tenant-database.ts:205-222`: للسياق التفاعلي يُرفض `tenantId` إن اختلف عن سياق الطلب | الشق الخاص بـ`userId` غير متحقَّق. يلزم اختبار سلبي |
| ISSUE-004 | P1 | مفتوحة | `0003_tenants.sql:25`: `CREATE POLICY tenant_read ON platform.tenant FOR SELECT USING (true)` | لا توجد وثيقة نموذج تهديد RLS (README: مفتوحة) |
| ISSUE-005 | P1 | جزئية | `db/migrations/superuser/0001_audit_guards.sql` (حارس TRUNCATE وحدث DROP) | لا External Anchoring (README: جزئية) |
| ISSUE-006 | P1 | مُصلحة (حسب README) | `0005_audit.sql:190-221` ما زال يحوي منطق `BROKEN:`؛ README يذكر «Fixed (0007 + k16)» | `k16` لم يُعَد تشغيله هنا؛ غير متحقَّق بالتشغيل |
| ISSUE-007 | P1 | مُصلحة (دليل كود) | `libs/platform/messaging/src/outbox.ts`: لا مرجع إلى `sample` | الادعاء القديم عن `outbox.ts` لم يعد صحيحاً |
| ISSUE-008 | P2 | غير متحقَّق | عداد في `0006_messaging.sql` و`0008_kernel_timers.sql` | تصميم الصف الواحد ما زال موجوداً؛ الأثر على الأداء لم يُقَس |
| ISSUE-009 | P2 | مُصلحة (دليل كود) | `libs/platform/messaging/src/consumer.ts:146` تعريف `backoffDelayMs`، و`:376` استخدامه | الادعاء القديم «غير مستخدم» لم يعد صحيحاً |
| ISSUE-010 | P1 | مُصلحة (دليل كود) | `consumer.ts:318, 337, 451`: إعادة الاتصال وإعادة تسجيل الاشتراكات | اختبارات الاتصال لم تُعَد هنا |
| ISSUE-011 | P2 | مُصلحة (دليل كود) | `libs/platform/messaging/src/schema-identifier.ts` (validator) | — |
| ISSUE-012 | P1 | جزئية | `libs/modules/sample/src/sample.public.ts` موجود؛ لا فحص آلي يمنع `index.ts` عبر الوحدات في هذه الجلسة | يلزم التحقق من قاعدة dependency-cruiser |
| ISSUE-013 | P2 | غير متحقَّق | `libs/shared/src/public-id.ts`، `ids.ts` | طول HMAC (48 بت، DEC-08) لم يُفحص في هذه الجلسة |
| ISSUE-014 | P2 | جزئية | `libs/shared/src/public-id.ts` وشمول الاختبار في `shared.spec.ts` | التحقق من padding غير مُشغَّل هنا |
| ISSUE-015 | P2 | مُصلحة (دليل كود) | `libs/shared/src/money.ts:35, 54, 99`: رفض غير المنتهي ورفض القسمة على صفر قبل `decimal.js` | — |
| ISSUE-016 | P1 | مُصلحة (دليل كود) | `apps/api/src/app.module.ts:73`: `APP_INTERCEPTOR` يربط `IdempotencyInterceptor` | اختبار HTTP `k10-idempotency-http` موجود (9 اختبارات حسب README) |
| ISSUE-017 | P1 | مُصلحة (دليل كود) | `apps/api` و`apps/worker` موجودان | لم يُشغَّلا كخادم في هذه الجلسة |
| ISSUE-018 | P1 | مُصلحة (دليل كود) | `apps/worker/src/main.ts`، `config.ts`، `config.spec.ts` | — |
| ISSUE-019 | P2 | مُصلحة (دليل كود) | `tools/generators/module/` موجود | اختبار المولّد موجود (حسب README) |
| ISSUE-020 | P2 | مُصلحة (دليل كود) | فحص سكربتات `package.json` (24 سكربت) لم يجد مسارات مفقودة | الفحص لمسارات صريحة فقط |
| ISSUE-021 | P2 | مُصلحة (دليل كود) | `vitest.workspace.ts` يعرّف مشروعي `unit` و`integration` | — |
| ISSUE-022 | P1 | جزئية | `.github/workflows/ci.yml` موجود (job `verify`) | **لا يوجد تشغيل CI مرصود** (BAS-02 مؤجل بسبب الدفع) |
| ISSUE-023 | P2 | مفتوحة (بانتظار DEC-02) | `SAD_v3.md` و`SSD.md` غير موجودين؛ SAD v3.2 هو المرجع العامل | يُغلق بقرار DEC-02 المعلّق |
| ISSUE-024 | P1 | مفتوحة | تعارض BRD §14.3 مع الخطة؛ OI-07 | DEC-16 مُرحَّل ومفتوح |
| ISSUE-025 | P2 | غير متحقَّق | حالة اعتماد BRD لم تُفحص في هذه الجلسة | — |
| ISSUE-026 | P1 | مفتوحة | تنفيذ الترحيلات بصيغة مسطحة (`db/migrations/000N_*.sql`)، لا تخطيط DB-02 | يُغلق بـ DB-02 (M4) |
| ISSUE-027 | P2 | مفتوحة | لا توجد اختبارات أداء (بحث في `tests/` و`tools/`) | — |
| ISSUE-028 | P0 | جزئية | `tests/integration/k15-security-definer.int.spec.ts`، `tools/ci/check-grants.ts`؛ `docs/where_we_are/others/evidence/phase-0/baseline/secdef.txt` يحصر 40 دالة | لم يُتحقَّق أن كل الـ40 دالة مغطاة باختبار سلبي |

## ملخص

- مُصلحة (دليل كود): 001، 002، 007، 009، 010، 011، 015، 016، 017، 018، 019، 020، 021 (13 مشكلة)، وكذلك 006 حسب README بانتظار التشغيل.
- جزئية: 003، 005، 012، 014، 022، 028.
- مفتوحة: 004، 023 (بانتظار DEC-02)، 024، 026، 027.
- غير متحقَّق: 008، 013، 025.

**لا تُعد أي مشكلة «مُغلقة» في هذا السجل دون تشغيل اختبارها.** ويلزم تشغيل `check:grants` و`k15` و`k16` و`npm run check` قبل الإعلان عن إغلاق P0.

## الخطوات التالية

1. تشغيل `npm run check` كاملاً (لم يُنفَّذ في هذه الجلسة) لتحويل «دليل كود» إلى «دليل تشغيل».
2. كتابة اختبار سلبي لـ `userId` في ISSUE-003، وتحديد ما إذا كان ISSUE-013 قائماً.
3. ربط ISSUE-023 وISSUE-024 بقرار DEC-02 وDEC-16 عند رد المالك.
