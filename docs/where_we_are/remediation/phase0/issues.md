# UCS / UMS

# Comprehensive Technical Remediation Specification

## 1. تعليمات عامة للوكيل البرمجي

أنت تعمل على مشروع UMS (Integrated University Management System)، وهو
نظام SaaS لإدارة الجامعات، مبني باستخدام TypeScript وNestJS وPostgreSQL
وKysely وVitest، ويتبع Modular Monolith Architecture ويستخدم PostgreSQL
RLS وTransactional Outbox وEvent-Driven Architecture.

المطلوب إجراء إصلاح شامل للمشكلات التقنية والأمنية والمعمارية.

### قواعد إلزامية

1.  اقرأ المشروع كاملاً قبل أي تعديل، بما في ذلك BRD وSAD وSSD وخطط
    التنفيذ؛ لا تعتمد على README وحده.
2.  افحص الكود وSQL والاختبارات وإعدادات المشروع.
3.  حافظ على Modular Monolith وPostgreSQL وRLS وTransactional Outbox.
4.  لا تحذف وظائف، ولا تقلّص نطاق MVP، ولا تستبدل تقنيات دون مبرر هندسي.
5.  لا تستخدم Mock Database لاختبار سلوك PostgreSQL الأمني.
6.  لا تعتبر الاختبارات دليلاً على السلامة قبل مراجعة ما تختبره.
7.  لا تعدّل التوثيق لإخفاء مشكلة في الكود، ولا تدّعِ إصلاحاً دون اختبار.
8.  حافظ على التوافق مع البيانات والترحيلات السابقة.
9.  لا تنفذ تغييرات مدمرة دون خطة ترحيل وتراجع.
10. تحقق من كل مشكلة قبل تعديلها، وسجّل ما إذا كانت مؤكدة أو غير منطبقة.

الأولويات: P0 مشكلات أمنية حرجة؛ P1 مشكلات معمارية ووظيفية؛ P2 جودة
التنفيذ والموثوقية؛ P3 التوثيق وأدوات التطوير.

------------------------------------------------------------------------

## 1.1 سجل مراجعة التشخيصات (Verification Log)

**تاريخ المراجعة:** 2026-11-14
**النطاق:** جميع المشكلات ISSUE-001 حتى ISSUE-028.
**الطريقة:** قراءة الكود وSQL والـMigrations والاختبارات وإعدادات المشروع،
مع تشغيل Dependency Cruiser وتجارب معزولة خارج المستودع للتحقق من السلوك
الفعال (Base32، Money، حدود الوحدات). لم تُعدّل أي مشكلة أو معيار قبول
أثناء المراجعة؛ أُضيفت نتائج التحقق فقط.

**ملاحظة مسارات:** نُقلت وثائق المشروع إلى `docs/`، لذا صارت المسارات
المرجعية: `docs/BRD Document/BRD.md`،
`docs/SAD Document/HLD/SAD_v2-1.md`،
`docs/Implementation Plan/MVP_Implementation_Plan.md`.

**الخلاصة:** لا توجد مشكلة "غير منطبقة" بالكامل. 26 مشكلة **مؤكدة**،
ومشكلتان **مؤكدتان جزئياً** (ISSUE-023 وISSUE-026) بسبب أسماء وثائق غير
موجودة أو ادعاءات غير قابلة للإثبات. توجد تصحيحات مهمة على نصوص بعض
المشكلات موثقة في التفاصيل أدناه (القسم 14)، وأهمها أن ISSUE-005 أخطر مما
وُصف (المالك غير الـSuperuser يستطيع تعطيل Trigger)، وأن ISSUE-006 فشل
حتمي وليس احتمالياً، وأن ISSUE-008 ليست نقطة تنافس مستقلة بسبب قفل
`writer_lease`.

| الرقم | الأولوية | حالة التحقق | أهم نتيجة/تصحيح |
|---|---|---|---|
| ISSUE-001 | P0 | مؤكد | سحب EXECUTE غير شامل. لكن `audit.ensure_month_partition` مسحوبة فعلاً، وقائمة الدوال ناقصة، والخطر يتحقق عبر الأدوار ذات USAGE وليس PUBLIC مباشرة. |
| ISSUE-002 | P0 | مؤكد | السطر 207 مطابق حرفياً. لا توجد منح كتابة مباشرة أخرى لـ`reporting_reader`. |
| ISSUE-003 | P1 | مؤكد | تجاوز `tenantId` مؤكد، وكذلك `userId`. التداخل ممنوع أصلاً، والقيمة تأتي من `TxOptions` داخلية لا من مدخل HTTP مباشر. |
| ISSUE-004 | P1 | مؤكد | RLS تعتمد GUC فعلاً، لكن `0003_tenants.sql` لا يستخدمها (`USING (true)`). الـ`Executor` يسمح بتغيير GUC داخل المعاملة، ونموذج التهديد غير موثق. |
| ISSUE-005 | P1 | مؤكد | الأخطر أن `migrator` غير الـSuperuser يعطّل Trigger فعلاً. لا يوجد External Anchoring. اختبار "superuser" مسمّى خطأً. |
| ISSUE-006 | P1 | مؤكد | الفشل حتمي لأي مقطع `p_from > 1` (`BROKEN:p_from`)، وليس احتمالياً. فحص `chain_pos` لأول سجل غير فعّال. |
| ISSUE-007 | P1 | مؤكد | `outbox.ts` يثبّت `sample` في تسلسل وكتابة. `relay.ts` عام بالفعل؛ الاقتران في مسار append فقط. |
| ISSUE-008 | P2 | مؤكد | التصميم مؤكد (صف عداد واحد)، لكن `writer_lease` يسلسل الكتابة أصلاً؛ العداد نقطة تسلسل إضافية لا مصدر تنافس مستقل. لا قياسات أداء. |
| ISSUE-009 | P2 | مؤكد | `backoffDelayMs` غير مستخدم إنتاجياً؛ النوم ثابت 500ms. `maxAttempts` وDLQ موجودان؛ الناقص الجدولة وتصنيف الأخطاء. |
| ISSUE-010 | P1 | مؤكد | `#connected` لا يصبح `false` ولا يوجد reconnect أو error listener. القفل batch-scoped لا lifetime. منع التكرار سليم DB-side. |
| ISSUE-011 | P2 | مؤكد | تركيب أسماء Schema مباشرة في relay/consumer بلا validator/allowlist. استعمال `#lockKey` آمن لأنه Parameter. |
| ISSUE-012 | P1 | مؤكد | `index.ts` مسموح لأي وحدة، ولا يوجد أي `*.public.ts` حالياً. |
| ISSUE-013 | P2 | مؤكد | 48 بت بالضبط. خطر birthday نحو 2^24. تغيير الطول يؤثر على regex/decoder/المعرفات المخزنة. |
| ISSUE-014 | P2 | مؤكد | قبول الترميز غير الـCanonical مؤكد تجريبياً (R/S/T). يجب أيضاً فحص الطول والبتات المتبقية. |
| ISSUE-015 | P2 | مؤكد | `div/mul` ينتجان Infinity/NaN؛ decimal.js لا يرمي عند القسمة على صفر. اختبارات mul/div غائبة وfixtures الـlint معطّلة عبر overrides. |
| ISSUE-016 | P1 | مؤكد | لا Interceptor ولا HTTP. تعليق يدّعي وجود adapter في `apps/api` غير الموجود. منطق Kernel مكتمل ومختبر. |
| ISSUE-017 | P1 | مؤكد | `apps/` يحتوي `.gitkeep` فقط. |
| ISSUE-018 | P1 | مؤكد | `apps/worker` غير موجود. |
| ISSUE-019 | P2 | مؤكد | `tools/generators` غير موجود. |
| ISSUE-020 | P2 | مؤكد | الأهداف الثمانية مفقودة فعلاً؛ RLS/indexes/contracts موجودة. |
| ISSUE-021 | P2 | مؤكد | لا `projects`؛ تشغيل `--project unit/integration` يفشل. |
| ISSUE-022 | P1 | مؤكد | `check` لا يشمل الفحوصات، والأهم أنه لا يوجد CI config إطلاقاً. `check:contracts` موجود لكنه غير مربوط. |
| ISSUE-023 | P2 | مؤكد جزئياً | `SAD_v3.md` و`SSD.md` غير موجودين ولا أثر لـDrizzle. التعارض الحقيقي بين SAD وHandoff (Valkey/Redis، 16/15 وحدة، منع BullMQ/ذكره). يوجد ADR وسجل قرارات داخل SAD. |
| ISSUE-024 | P1 | مؤكد | تعارض BRD §14.3 مع الخطة مؤكد حرفياً، وOI-07 مفتوح. |
| ISSUE-025 | P2 | مؤكد | "Draft for Approval" مقابل Approved في النهاية، وجدول توقيع ناقص. |
| ISSUE-026 | P1 | مؤكد جزئياً | لا `SSD.md` بل ملف مراجعة. فجوة التصميم/الـMigrations مؤكدة؛ `kernel` بلا جداول و`platform.tenant` فقط. |
| ISSUE-027 | P2 | مؤكد | لا اختبارات أداء؛ توجد اختبارات تزامن للصحة فقط. |
| ISSUE-028 | P0 | مؤكد | 34 دالة `SECURITY DEFINER`. الاختبارات تستخدم أدواراً حقيقية أصلاً؛ الناقص تغطية عدائية لكل دالة. superuser يُستخدم في setup. |

------------------------------------------------------------------------

# 2. مشكلات أمن قاعدة البيانات

## ISSUE-001: صلاحيات EXECUTE الافتراضية على PostgreSQL Functions

**الأولوية: P0 -- Critical**

**المواقع:** `db/migrations/0004_sample_schema.sql`، `0005_audit.sql`،
`0006_messaging.sql`، `0002_platform_schemas.sql`.

**الوصف:** يمنح PostgreSQL صلاحية EXECUTE على الدوال الجديدة إلى PUBLIC
افتراضياً. المشروع يمنح صلاحيات لبعض الأدوار، لكنه لا يسحب EXECUTE من
PUBLIC بصورة شاملة. لذلك قد تتمكن أدوار تملك USAGE على Schema من استدعاء
دوال غير مخصصة لها، خصوصاً دوال SECURITY DEFINER.

**الدوال التي يجب تدقيقها:** - Sample: `outbox_fetch`, `outbox_ack`,
`dlq_replay_aggregate`, `dlq_skip`, `consumer_rewind`,
`consumer_dead_letter`, `consumer_record`, `consumer_park`,
`consumer_advance`. - Audit: `audit.append`, `audit.chain_pending`,
`audit.verify_chain`, `audit.canonical`,
`audit.ensure_month_partition`. - Messaging: `messaging.relay_batch`,
`messaging.acquire_lease`, `messaging.renew_lease`,
`messaging.release_lease`, `messaging.read_subscribed`,
`messaging.subscribe`, `messaging.max_log_seq`,
`messaging.outbox_unpublished_age`, `messaging.ensure_month_partition`.

**الحل:** 1. مراجعة كل الدوال في جميع Schemas. 2. سحب EXECUTE من PUBLIC.
3. ضبط Default Privileges لمنع تكرار المشكلة. 4. منح الصلاحيات صراحة لكل
Role حسب الحاجة. 5. مراجعة مالك كل SECURITY DEFINER Function. 6. ضبط
`search_path` آمن لكل SECURITY DEFINER Function. 7. تدقيق Dynamic SQL
ومعاملاته ومعرّفات الجداول والـSchemas.

مثال:

``` sql
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA sample FROM PUBLIC;
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA messaging FROM PUBLIC;
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA audit FROM PUBLIC;

ALTER DEFAULT PRIVILEGES FOR ROLE migrator IN SCHEMA sample
REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
```

طبّق Default Privileges على كل Schema ينشئ فيه migrator دوالاً.

**الاختبارات:** اختبر الأدوار `app_sample`, `app_relay`,
`app_audit_chainer`, `reporting_reader`, `consumer_reader`,
`relay_reader` كلٌّ على حدة، وتحقق من أن كل Role يستطيع استدعاء الدوال
المخصصة له فقط.

**القبول:** لا توجد دالة حساسة متاحة لـPUBLIC دون مبرر موثق، ولا توجد
صلاحيات زائدة.

## ISSUE-002: منح INSERT إلى reporting_reader

**الأولوية: P0**

**الموقع:** `db/migrations/0004_sample_schema.sql`، السطر 207.

**المشكلة:**

``` sql
GRANT SELECT, INSERT ON sample.item TO reporting_reader;
```

دور التقارير يفترض أن يكون للقراءة فقط.

**الحل:**

``` sql
GRANT SELECT ON sample.item TO reporting_reader;
```

راجع كل الجداول والدوال للتأكد من أن Reporting لا يمتلك صلاحيات تعديل.

**الاختبارات:** حاول تنفيذ INSERT وUPDATE وDELETE باستخدام
`reporting_reader`، ويجب أن تفشل جميعها.

## ISSUE-003: تجاوز Tenant Context

**الأولوية: P1 -- High**

**الموقع:** `libs/kernel/src/db/tenant-database.ts` داخل `withTenantTx`.

**الموضع:**

``` typescript
const tenantId = options.tenantId ?? ctx?.tenant_id ?? null;
```

**المشكلة:** يستطيع `options.tenantId` استبدال Tenant الموجود في سياق
الطلب. قد يكون الطلب تابعاً للجامعة A، ثم يمرر كود داخلي Tenant B ويفتح
Transaction له دون التحقق من تطابق السياق.

**الحل:** - فصل HTTP Request Transactions عن Background Worker
Transactions وعن Administrative Cross-Tenant Transactions. - في HTTP،
يؤخذ Tenant من السياق المصادق عليه، ويرفض أي Tenant مختلف، ولا يسمح
لـTxOptions بتجاوز السياق. - في Workers، يسمح بتحديد Tenant صراحة مع
تسجيل هوية المهمة ومصدرها والتحقق من التفويض. - أي وصول إداري عابر
للـTenants يجب أن يكون مساراً صريحاً ومحمياً.

**الاختبارات:** طلب من Tenant A مع Tenant B يجب أن يفشل؛ Worker مخول لـB
ينجح؛ Worker غير مخول يفشل؛ وتظل Nested Transactions ممنوعة.

## ISSUE-004: نموذج الثقة في RLS وapp.tenant_id

**الأولوية: P1 -- High**

**المواقع:** `db/migrations/0003_tenants.sql`، `0004_sample_schema.sql`،
`libs/kernel/src/db/tenant-database.ts`، `SAD_v2-1.md`.

**المشكلة:** تعتمد RLS على `current_setting('app.tenant_id', true)`،
وتُضبط القيمة باستخدام `set_config('app.tenant_id', ..., true)`. هذا يحمي
من أخطاء الاستعلامات، لكنه لا يمنع من يستطيع تنفيذ SQL مباشرة بدور
التطبيق من تغيير قيمة Tenant Context. لذلك لا يجوز اعتبار GUC وحده حدّاً
أمنياً نهائياً ضد اختراق التطبيق.

**الحل:** 1. توثيق نموذج التهديد. 2. توضيح أن RLS تحمي من أخطاء التطبيق
والاستعلامات غير المقصودة، ولا تمنع وحدها SQL الاعتباطي بدور التطبيق. 3.
منع المستخدمين النهائيين من الوصول المباشر لأدوار قاعدة البيانات. 4. منع
تنفيذ SQL اعتباطي عبر واجهات التطبيق. 5. تقليل صلاحيات أدوار التطبيقات.
6. دراسة سياق موثوق أو وسيط تفويض إضافي إذا تطلب نموذج التهديد ذلك. 7.
اختبار محاولات تغيير Tenant Context.

لا تدّعِ أن RLS تمنع كل أنواع اختراق عزل الجامعات دون إثبات.

## ISSUE-005: Audit Hash Chain لا توفر حماية مطلقة ضد Superuser

**الأولوية: P1**

**المواقع:** `db/migrations/0005_audit.sql`،
`db/migrations/superuser/0001_audit_guards.sql`.

**المشكلة:** يستطيع مسؤول قاعدة البيانات الذي يمتلك Superuser تعطيل
Triggers وإعادة بناء السلسلة. لذلك لا يصح وصف الحماية بأنها غير قابلة
للتجاوز حتى بواسطة Superuser.

**الحل:** الحفاظ على Hash Chain، وإضافة External Hash Anchoring، وتخزين
Hash دوري خارج قاعدة البيانات، واستخدام WORM Storage عند الحاجة، وتوثيق
حدود الحماية وصلاحيات Superuser، والتحقق الدوري من الـAnchors.

**القبول:** اكتشاف التعديل حتى إذا أعيد بناء السلسلة داخل قاعدة
البيانات، بمقارنتها بمرساة خارجية موثوقة.

------------------------------------------------------------------------

# 3. مشكلات Audit

## ISSUE-006: خطأ في Audit Chain Segment Verification

**الأولوية: P1**

**الموقع:** `db/migrations/0005_audit.sql`، الدالة
`audit.verify_chain()`.

**المشكلة:** عند التحقق من مقطع يبدأ من `chain_pos` أكبر من 1، يتم تعيين
`v_prev := ''::bytea` بدلاً من استخدام Hash السجل السابق للمقطع. قد يؤدي
ذلك إلى فشل التحقق من مقطع سليم أو نتيجة غير صحيحة.

**الحل:** 1. تحديد أول `chain_pos` مطلوب. 2. جلب Hash السجل السابق
للنطاق. 3. استخدامه للتحقق من `prev_hash` لأول سجل. 4. التحقق من تسلسل
`chain_pos`. 5. التحقق من `prev_hash` لكل سجل. 6. إعادة حساب
`entry_hash`. 7. التحقق من آخر سجل. 8. تحديد سلوك واضح عند غياب السجل
السابق.

**الاختبارات:** السلسلة كاملة؛ أول سجل؛ مقطع من المنتصف؛ مقطع ينتهي قبل
آخر سجل؛ سجل معدل؛ فجوة في `chain_pos`؛ وعدم وجود السجل السابق.

------------------------------------------------------------------------

# 4. مشكلات Messaging Architecture

## ISSUE-007: Outbox مرتبط مباشرة بـSample Schema

**الأولوية: P1**

**الموقع:** `libs/platform/messaging/src/outbox.ts`.

**المشكلة:** `appendEvent()` تستخدم `sample.next_aggregate_seq(...)`
وتكتب إلى `sample.outbox`. هذا يربط Messaging Platform بوحدة Sample
التجريبية، رغم أن كل وحدة تجارية يفترض أن تملك Outbox الخاص بها.

**الحل:** فصل منطق Messaging العام عن تخزين Outbox عبر واجهة مثل
`OutboxPersistenceAdapter` وتنفيذ خاص بكل وحدة. تتولى الوحدة تخزين الحدث
وتوليد Aggregate Sequence وإدارة Outbox وتحديد Schema. وتتولى Messaging
Platform Event Envelope وContract Validation وEvent Relay وEvent Log
وConsumer Infrastructure.

**القبول:** إضافة وحدة جديدة لا تتطلب تعديل Messaging Platform لإضافة
اسم Schema داخل منطقها العام.

## ISSUE-008: Global Event Log Counter قد يصبح Bottleneck

**الأولوية: P2**

**الموقع:** `db/migrations/0006_messaging.sql`.

**المشكلة:** يعتمد الترقيم العالمي للأحداث على Counter Row واحدة. يحقق
ذلك Gap-free Global Sequence، لكنه قد يسبب تنافساً على صف واحد عند ارتفاع
معدل الأحداث.

**الحل:** لا تغيّر التصميم دون قياس. أنشئ Benchmark للكتابة المتزامنة،
وقِس Lock Wait Time وThroughput وتأثير عدد الجامعات والأحداث. إذا ثبت
الاختناق، ادرس Partitioned Event Logs أو Sequences إذا لم تعد ضمانة
Gap-free ضرورية أو تقسيم الترتيب حسب نطاق. لا تضحِّ بضمانات الترتيب دون
ADR موثق.

## ISSUE-009: Exponential Backoff غير مطبق

**الأولوية: P2**

**الموقع:** `libs/platform/messaging/src/consumer.ts`.

**المشكلة:** توجد `backoffDelayMs()` لكنها غير مستخدمة في دورة إعادة
المحاولة الفعلية.

**الحل:** دمج Exponential Backoff في Retry Scheduling مع Exponential
Growth وMaximum Delay وJitter وMaximum Attempts وDLQ وRetry
Classification. ميّز بين Temporary Failure وPermanent Failure وContract
Violation وDatabase Connection Failure.

**الاختبارات:** التأكد من زيادة التأخير تدريجياً، وعدم تجاوزه الحد
الأقصى، وعمل Jitter بصورة صحيحة.

## ISSUE-010: Consumer Connection Recovery غير مكتمل

**الأولوية: P1**

**الموقع:** `libs/platform/messaging/src/consumer.ts`.

**المشكلة:** يستخدم Consumer اتصال PostgreSQL طويل العمر للحفاظ على
Session Advisory Lock. لا توجد آلية مكتملة لإعادة الاتصال وإعادة تهيئة
الحالة عند انقطاع غير متوقع، وقد يظل `#connected` يشير إلى الاتصال رغم
فقدانه فعلياً.

**الحل:** إنشاء Connection Lifecycle يدعم اكتشاف الانقطاع، وإعادة
الاتصال، وإعادة تهيئة الاشتراكات، واستعادة الحالة، وإعادة اكتساب
Advisory Lock، والتعامل مع فقدان Lease، ومنع Batch قديم بعد فقدان
الاتصال، ومنع معالجة الحدث مرتين.

**الاختبارات:** قتل اتصال PostgreSQL أثناء Poll؛ قطع الشبكة أثناء معالجة
الحدث؛ إعادة تشغيل PostgreSQL؛ انتهاء Advisory Lock؛ استعادة الاتصال؛
والتأكد من عدم فقدان الأحداث.

## ISSUE-011: Dynamic Schema Validation

**الأولوية: P2**

**المواقع:** `libs/platform/messaging/src/relay.ts`،
`libs/platform/messaging/src/consumer.ts`.

**المشكلة:** تُستخدم أسماء Schemas داخل SQL بصورة ديناميكية. لا يمكن
تمرير أسماء الجداول والـSchemas كـSQL Parameters مثل القيم، لذلك يجب
التأكد من أنها موثوقة ومتحقق منها.

**الحل:** إنشاء Schema Identifier Validator، واستخدام Allowlist، ورفض
الأسماء غير المسموح بها، وعدم قبولها من مدخلات المستخدم، ومراجعة كل
Dynamic SQL، والسماح بأسماء الوحدات المعتمدة فقط.

**الاختبارات:** أسماء غير صالحة ومحاولات SQL Injection عبر Schema
Configuration.

------------------------------------------------------------------------

# 5. مشكلات Dependency Boundaries

## ISSUE-012: السماح باستيراد index.ts بين الوحدات

**الأولوية: P1**

**الموقع:** `.dependency-cruiser.cjs`.

**المشكلة:** قاعدة `no-module-to-module-except-public` تسمح باستيراد
`libs/modules/*/src/index.ts` إلى جانب `public.ts`، ما يسمح بتجاوز
الواجهة الرسمية للوحدة.

**الحل:** السماح بالاستيراد بين الوحدات عبر `*.public.ts` فقط، ومنع
استيراد `index.ts` الخاص بوحدة أخرى والملفات الداخلية، ومنع Circular
Dependencies، والحفاظ على حدود Kernel وPlatform وShared.

**الاختبارات:** إنشاء ملفات تجريبية ذات Imports مخالفة والتأكد من فشل
Dependency Cruiser.

------------------------------------------------------------------------

# 6. مشكلات Shared Library

## ISSUE-013: ضعف طول HMAC في Public IDs

**الأولوية: P2**

**الموقع:** `libs/shared/src/public-id.ts`.

**المشكلة:** يُقتطع HMAC إلى 8 أحرف Base64URL، أي نحو 48 بتاً من مساحة
التوقيع، وهي أقل مما يفضّل لمعرفات نظام مؤسسي طويل العمر.

**الحل:** زيادة طول التوقيع إلى 96 أو 128 بتاً على الأقل، وتعديل Public
ID Format وRegex وEncoder وDecoder وTiming-safe Verification والاختبارات
والتوثيق. راعِ التوافق مع المعرفات الحالية وخطة الانتقال.

## ISSUE-014: Base32 Decoder لا يتحقق من Canonical Padding Bits

**الأولوية: P2**

**الموقع:** `libs/shared/src/public-id.ts`.

**المشكلة:** لا يتحقق `base32Decode()` من بتات الحشو الأخيرة، ما قد يؤدي
إلى قبول تمثيلات مختلفة لنفس UUID.

**الحل:** التحقق من طول الإدخال وPadding Bits، ورفض الترميزات غير
Canonical، وضمان تمثيل وحيد عند Encode ثم Decode، وإضافة اختبارات حدية.

**الاختبارات:** Base32 صحيح؛ طول خاطئ؛ أحرف غير صالحة؛ Padding Bits غير
صفرية؛ تغيير الحرف الأخير؛ وRound-trip لقيم UUID.

## ISSUE-015: Money Value Object يحتاج حماية إضافية

**الأولوية: P2**

**الموقع:** `libs/shared/src/money.ts`.

**المشكلة:** تنشئ `div()` قيمة Decimal من divisor دون التحقق من أنه غير
صفر، كما تحتاج `mul()` وعمليات إنشاء Decimal إلى تحقق واضح من المدخلات.

**الحل:** رفض القسمة على صفر وNaN وInfinity، والتحقق من عوامل الضرب
والقسمة وScale، وتوثيق سياسة التقريب، واختبار القيم السالبة والحدية،
والحفاظ على منع استخدام JavaScript Number في Money.

**القبول:** لا يمكن إنشاء Money غير صالح أو تخزين Infinity أو NaN في أي
عملية حسابية.

------------------------------------------------------------------------

# 7. مشكلات Idempotency

## ISSUE-016: عدم اكتمال ربط Idempotency بطبقة HTTP

**الأولوية: P1**

**الموقع:** `libs/kernel/src/idempotency/`.

**المشكلة:** توجد Idempotency Service وDecorator و`runIdempotent()`
وRequest Hashing، لكن لا توجد تطبيقات API فعلية تربطها بطلبات HTTP.
`runIdempotent()` منطق قابل لإعادة الاستخدام وليس NestJS Interceptor
مكتمل الربط.

**الحل عند إنشاء API:** 1. إنشاء NestJS Interceptor أو Adapter. 2. قراءة
`Idempotency-Key`. 3. قراءة Metadata الخاصة بالـHandler. 4. ربط التنفيذ
بالـTransaction الصحيحة. 5. إعادة الاستجابة المخزنة عند Duplicate. 6.
رفض إعادة استخدام المفتاح مع Payload مختلف. 7. إضافة HTTP Error Mapping.
8. ضمان عدم تنفيذ العملية مرتين.

**تحسينات:** تحديد Max Key Length، والتحقق من TTL، وتنظيف السجلات
المنتهية، ومنع القيم غير الصالحة، وتوثيق سياسات الاحتفاظ.

**القبول:** تلتزم Endpoints المصنفة كعمليات كتابة Idempotent بالضمانات
دون تكرار المطور لمنطق Idempotency يدوياً.

------------------------------------------------------------------------

# 8. مشكلات هيكل التطبيق وأدوات التطوير

## ISSUE-017: غياب تطبيق API

**الأولوية: P1**

**الموقع المتوقع:** `apps/api/`.

**المشكلة:** يحتوي `package.json` على Script يشغّل
`tsx apps/api/src/main.ts`، لكن `apps/api` غير موجود في النسخة الحالية.

**الحل:** إنشاء API Application وفق المعمارية المعتمدة، وتشمل NestJS
Bootstrap وGlobal Exception Handling وRequest Context وAuthentication
Integration وTenant Resolution وValidation وOpenAPI وHealth/Readiness
Checks وDatabase Integration وIdempotency Integration. لا تنشئ وحدات
أعمال وهمية لإكمال الهيكل.

## ISSUE-018: غياب Worker Application

**الأولوية: P1**

**الموقع المتوقع:** `apps/worker/`.

**المشكلة:** يوجد Worker Script في `package.json` لكن التطبيق غير موجود.

**الحل:** إنشاء Worker Application مسؤولة عن Event Relay وEvent
Consumers وScheduled Jobs وRetry Processing وOutbox Processing وHealth
Checks وGraceful Shutdown وConnection Recovery، مع فصل مسؤوليات API
وWorker.

## ISSUE-019: Module Generator غير موجود

**الأولوية: P2**

**الموقع المتوقع:** `tools/generators/module/generate.ts`.

**المشكلة:** يوجد Script باسم `g:module` لكنه يشير إلى ملف غير موجود.

**الحل:** إنشاء Module Generator يولّد `src/` و`public.ts` و`index.ts`
وModule Manifest وDatabase Schema وMigrations وTests وEvent Contracts
وModule Documentation. يجب أن يفرض Schema Ownership وPublic Facade
وDependency Boundaries وRLS وTenant Isolation وMigration Naming.

**القبول:** يمكن توليد وحدة جديدة دون تعديل Kernel أو Platform.

## ISSUE-020: Scripts تشير إلى ملفات غير موجودة

**الأولوية: P2**

**الموقع:** `package.json`.

**Scripts المتأثرة:** `check:grants`, `check:pools`,
`check:traceability`, `check:dev-auth`, `g:module`, `demo:phase0`,
`api`, `worker`.

**الحل:** إنشاء الأدوات المطلوبة أو إزالة Scripts غير المعتمدة بعد
مراجعة سبب وجودها؛ عدم ترك أوامر معلنة لكنها معطلة؛ إنشاء Script Audit
يتحقق من وجود الملفات المشار إليها؛ وتحديث README.

**القبول:** كل Scripts تعمل أو موثقة صراحة كأوامر تتطلب إعدادات خارجية.

## ISSUE-021: Vitest Projects غير معرفة

**الأولوية: P2**

**المواقع:** `vitest.config.ts` و`package.json`.

**المشكلة:** تستخدم أوامر `test:unit` و`test:integration` الخيار
`--project unit` و`--project integration`، لكن إعداد Vitest الحالي لا
يعرّف هذه المشاريع.

**الحل:** تعريف Vitest Projects أو إنشاء إعدادات منفصلة أو تعديل Scripts
لتعمل مع Configuration الحالية. افصل Unit Tests وIntegration Tests
وSmoke Tests، مع الحفاظ على تشغيل الجميع بواسطة `npm test`.

**القبول:** تعمل الأوامر بصورة مستقلة وصحيحة.

## ISSUE-022: CI لا يشغل جميع Quality Gates

**الأولوية: P1**

**الموقع:** `package.json`.

**المشكلة:** `npm run check` يشغّل typecheck وlint وcheck:boundaries
وtest، لكنه لا يشغّل جميع الفحوصات.

**الفحوصات غير المدمجة:** `check:rls`, `check:indexes`,
`check:contracts`, `check:grants`, `check:pools`, `check:money`,
`check:traceability`, `check:dev-auth`. بعض الأدوات غير موجودة أصلاً ويجب
استكمالها أولاً.

**الحل:** إنشاء CI Pipeline تشمل TypeScript وESLint وDependency Cruiser
وUnit/Integration Tests وRLS Verification وDatabase Grants Verification
وIndex Verification وContract Verification وMoney Rules وMigration
Verification وSecurity Checks. يجب ألا تنجح CI إذا فشل أي فحص إلزامي.

------------------------------------------------------------------------

# 9. مشكلات التوثيق والمعمارية

## ISSUE-023: تعدد مصادر الحقيقة المعمارية

**الأولوية: P2**

**الوثائق:** `SAD_v2-1.md`, `SAD_v3.md`, `SSD.md`,
`MVP_Implementation_Plan.md`, `UCS_Project_Handoff_Brief.md`.

**المشكلة:** توجد قرارات مختلفة في الوثائق، وبعضها يعود إلى معمارية
أقدم. مثلاً SAD_v3 يتضمن Java وSpring Modulith، بينما SAD_v2-1 يعتمد
NestJS وTypeScript؛ كما توجد اختلافات بين Kysely وDrizzle، وخيارات
مختلفة لـRedis ومقترحات Storage.

**الحل:** تحديد الوثيقة المعمارية المرجعية، ووضع الوثائق القديمة في
Archived دون حذفها، ومراجعة ADRs، وإعداد Decision Register يحدد القرارات
المعتمدة والمرفوضة والمؤجلة، وتوحيد أسماء التقنيات والطبقات وربط
القرارات بالتنفيذ الفعلي.

## ISSUE-024: تعارض نطاق MVP بين BRD وخطة التنفيذ

**الأولوية: P1**

**المواقع:** BRD §14.3 و`MVP_Implementation_Plan.md`.

**المشكلة:** يعرّف BRD الـMVP بأنه المرحلتان الأولى والثانية دون المالية،
بينما تضيف خطة التنفيذ Payment وReporting وNotifications، وتشير إلى
ضرورة تحديث BRD وإغلاق OI-07.

**الحل:** لا تتخذ قراراً جديداً بتقليص أو زيادة النطاق. راجع قرار مالك
المنتج المسجل في Implementation Plan، واعتمد النطاق النهائي، وحدّث BRD
§14.3، وعالج OI-07، وأكمل Document Control، ووحّد الجداول والمخططات،
وراجع Requirements Traceability Matrix. يجب أن تعكس الوثائق القرار
المعتمد فعلياً.

## ISSUE-025: عدم اتساق حالة اعتماد BRD

**الأولوية: P2**

**الموقع:** `BRD.md`.

**المشكلة:** تظهر حالة `Draft for Approval` في بداية الوثيقة، بينما توجد
إشارة إلى `Approved` وتاريخ اعتماد في نهايتها، كما أن جدول التوقيع في
القسم 0.4 غير مكتمل.

**الحل:** مراجعة بيانات الاعتماد، وتحديث Document Control، ونقل بيانات
التوقيع إلى الجدول الرسمي، وتحديد Version وApproval Date وDocument
Status، وتوحيد الإشارات في بقية الوثائق. لا تخترع موافقة جديدة؛ استخدم
معلومات الاعتماد والقرار الفعلي لمالك المنتج.

## ISSUE-026: فجوة بين تصميم قاعدة البيانات والتنفيذ

**الأولوية: P1**

**المواقع:** `SSD.md` و`db/migrations/`.

**المشكلة:** يتضمن SSD تصميم وحدات أعمال كثيرة، لكن Migrations الحالية
تنشئ أساساً `platform`, `audit`, `messaging`, `kernel`, `sample`، ولا
توجد حالياً Migrations للوحدات التجارية الرئيسية.

**الحل:** إنشاء Implementation Readiness Matrix لكل وحدة توضح: هل صُممت؟
هل اعتمد تصميمها؟ هل أنشئ Schema وTables وConstraints وIndexes؟ هل طبقت
RLS؟ هل أنشئ Public Facade وTests؟ وهل ربطت بالأحداث؟ لا تعتبر التصميم
النظري تنفيذاً فعلياً، ولا تنشئ كل الوحدات عشوائياً ضمن إصلاح Kernel.

------------------------------------------------------------------------

# 10. مشكلات إضافية في موثوقية النظام

## ISSUE-027: عدم وجود اختبارات أداء واقعية

**الأولوية: P2**

**المشكلة:** تركز الاختبارات الحالية على صحة السلوك، لكنها لا تثبت تحقيق
أهداف الأداء المعلنة.

**الحل:** إنشاء Performance Test Suite تشمل Concurrent Tenant
Transactions وRLS Query Performance وOutbox Write Throughput وEvent
Relay Throughput وConsumer Throughput وAudit Append Performance
وDatabase Connection Pool Saturation وGlobal Event Log Contention. اختبر
أحجاماً متعددة وسجّل النتائج. لا تدّعِ تحقيق Performance Targets قبل القياس.

## ISSUE-028: عدم اكتمال اختبارات أمن SECURITY DEFINER

**الأولوية: P0**

**المشكلة:** وجود Integration Tests لـRLS لا يعني أن جميع SECURITY
DEFINER Functions آمنة.

**الحل:** إنشاء اختبار أمني لكل دالة حساسة يثبت من يستطيع استدعاءها،
وصلاحيات مالكها، والبيانات التي تستطيع قراءتها، وإمكانية تجاوز Tenant
Isolation، واستخدام Dynamic SQL، وقابلية استغلال Parameters، والجداول
التي تستطيع الكتابة فيها. اختبر باستخدام أدوار PostgreSQL الحقيقية وليس
Superuser.

------------------------------------------------------------------------

# 11. خطة التنفيذ المطلوبة

## المرحلة A: Security Hardening

1.  ISSUE-001
2.  ISSUE-002
3.  ISSUE-003
4.  ISSUE-004
5.  ISSUE-028

لا تستخدم بيانات حقيقية قبل إغلاق هذه المرحلة.

## المرحلة B: Audit & Messaging Reliability

1.  ISSUE-005
2.  ISSUE-006
3.  ISSUE-007
4.  ISSUE-008
5.  ISSUE-009
6.  ISSUE-010
7.  ISSUE-011

## المرحلة C: Kernel & Shared Libraries

1.  ISSUE-012
2.  ISSUE-013
3.  ISSUE-014
4.  ISSUE-015
5.  ISSUE-016

## المرحلة D: Application Infrastructure

1.  ISSUE-017
2.  ISSUE-018
3.  ISSUE-019
4.  ISSUE-020
5.  ISSUE-021
6.  ISSUE-022

## المرحلة E: Documentation & Readiness

1.  ISSUE-023
2.  ISSUE-024
3.  ISSUE-025
4.  ISSUE-026
5.  ISSUE-027

------------------------------------------------------------------------

# 12. متطلبات التسليم النهائي

بعد الانتهاء، يجب تقديم:

## A. Remediation Report

جدول يحتوي على: - Issue ID. - Original Problem. - Root Cause. - Changes
Made. - Files Modified. - Tests Added. - Verification Result. -
Remaining Risks.

## B. Code Changes

جميع الإصلاحات الفعلية داخل المشروع.

## C. Database Changes

-   Migrations جديدة عند الحاجة.
-   Grant/Revocation Changes.
-   RLS Changes.
-   Rollback Strategy.

لا تعدّل Migrations سبق تطبيقها على بيئات فعلية بطريقة تكسر سجل
الترحيلات؛ استخدم Migrations تصحيحية عند الحاجة.

## D. Tests

شغّل:

``` bash
npm run typecheck
npm run lint
npm test
npm run check:boundaries
```

وشغّل جميع فحوصات CI الأخرى بعد استكمالها، واختبارات PostgreSQL
Integration على قاعدة بيانات فعلية.

## E. Documentation

حدّث README وSAD وSSD وImplementation Plan وADRs وSecurity Documentation
بحيث تعكس التنفيذ الفعلي.

## F. Final Assessment

قدّم تقريراً يوضح: 1. المشكلات التي أُصلحت. 2. المشكلات التي لم تُصلح. 3.
أسباب عدم الإصلاح. 4. الاختبارات التي نجحت. 5. الاختبارات التي فشلت. 6.
المخاطر المتبقية. 7. مدى جاهزية Kernel لإضافة الوحدات التجارية.

------------------------------------------------------------------------

# 13. قيود نهائية

لا تقم بالتالي: - إعادة كتابة المشروع من الصفر. - التحويل إلى
Microservices. - استبدال PostgreSQL. - إزالة RLS. - إزالة Transactional
Outbox. - حذف Audit Log. - إضعاف حدود الوحدات. - تقليص نطاق MVP. - حذف
متطلبات BRD. - اختراع وظائف غير مطلوبة. - اعتبار Sample Module بديلاً عن
الوحدات التجارية. - إخفاء الاختبارات الفاشلة. - تعديل معايير القبول
لتتوافق مع تنفيذ ناقص.

**الهدف النهائي:**

تحويل النواة الحالية إلى أساس آمن وموثوق وقابل للتوسع، مع الحفاظ على
المعمارية المعتمدة، بحيث نستطيع بناء وحدات Identity وTenancy وAcademic
وCohorts وFacilities وAttendance وPayment وReporting وNotifications
فوقها دون الحاجة إلى إعادة تصميم Kernel لاحقاً.

------------------------------------------------------------------------

# 14. تفاصيل مراجعة التشخيصات (Evidence Per Issue)

هذا القسم يوثّق نتيجة التحقق من كل مشكلة مقابل الكود الفعلي. لم تُحذف أو
تُعدّل نصوص المشكلات الأصلية؛ التصحيحات هنا هي الملاحظات التي ظهرت أثناء
المراجعة. كل الأسطر المشار إليها تخص النسخة الحالية للمستودع.

## ISSUE-001: EXECUTE الافتراضية على الدوال

**الحالة:** مؤكد.

**الأدلة:**
- `db/migrations/0004_sample_schema.sql:10`، `0005_audit.sql:9`،
  `0006_messaging.sql:8` تمنح `USAGE ON SCHEMA` لأدوار التطبيق، ومن ثم
  ترث صلاحية EXECUTE الافتراضية لـPUBLIC على كل الدوال الجديدة.
- السحب الوحيد الموجود هو `db/migrations/0005_audit.sql:290`
  (`audit.ensure_month_partition`)، أي أن هذه الدالة **ليست** ضمن الثغرة.
- `0002_platform_schemas.sql:40-43` يضبط Default Privileges للجداول فقط،
  ولا يوجد أي `ALTER DEFAULT PRIVILEGES ... ON FUNCTIONS` ولا
  `REVOKE EXECUTE ... FROM PUBLIC` لـ`sample` أو `audit` أو `messaging`.
- المنح الصريحة لا تلغي منح PUBLIC: `0004:644-649`، `0005:272-276`،
  `0006:305-312`.
- مثال تصعيد فعلي: `reporting_reader` يملك USAGE على `audit` ويمكنه تنفيذ
  `audit.append` عبر PUBLIC. و`sample.outbox_fetch` (`0004:632`) دالة
  `SECURITY DEFINER` يملكها `relay_reader`؛ تنفيذها من دور التقارير يفتح
  مسار قراءة Outbox.
- جميع دوال `SECURITY DEFINER` (34 دالة) تضبط `search_path`، ومالكوها
  `NOSUPERUSER NOBYPASSRLS` حسب `db/migrations/cluster/0001_roles.sql:34-41`،
  لذا تشديد المالك/المسار المطلوب موجود أصلاً ولا يعالج منح PUBLIC.

**تصحيحات على النص:** `0002_platform_schemas.sql` لا يعرّف دوال مشروع؛
وقائمة الدوال ناقصة (مثل `next_aggregate_seq`، `consumer_*`،
`messaging.ensure_month_partition`)؛ والوصف الأدق أن الخطر يتحقق عبر أي
دور يملك USAGE على الـSchema لا عبر PUBLIC ككيان.

**فجوات الاختبار:** لا اختبار `has_function_privilege`، و`check:grants`
يشير إلى ملف غير موجود.

## ISSUE-002: INSERT إلى reporting_reader

**الحالة:** مؤكد.

**الأدلة:**
- `db/migrations/0004_sample_schema.sql:207`:
  `GRANT SELECT, INSERT ON sample.item TO reporting_reader;` وهو مطابق
  للمشكلة تماماً.
- لا منح INSERT/UPDATE/DELETE مباشرة أخرى لهذا الدور؛ `0003:32` و
  `0005:269` تمنحان SELECT فقط.
- الدور `LOGIN` حسب `cluster/0001_roles.sql:17`، والخطر فعلي لأنه يستطيع
  ضبط `app.tenant_id` بنفسه.

**تصحيحات على النص:** لا تصحيحات جوهرية. تبقى مسارات كتابة غير مباشرة
عبر ISSUE-001.

**فجوات الاختبار:** لا اختبار سلبي يحاول INSERT/UPDATE/DELETE بهذا الدور.

## ISSUE-003: تجاوز Tenant Context

**الحالة:** مؤكد.

**الأدلة:**
- `libs/kernel/src/db/tenant-database.ts:165`:
  `const tenantId = options.tenantId ?? ctx?.tenant_id ?? null;`
- كما يُتجاوز `userId` في السطر 166 و`correlationId` في 167، ما يسمح أيضاً
  بانتحال الفاعل في سجلات التدقيق.
- لا مقارنة بين `options.tenantId` و`ctx.tenant_id`.
- `tenant-database.ts:162` يمنع التداخل أصلاً، و`:152-160` ينشئ سياق
  Worker اصطناعياً (`client: 'worker'`) بلا هوية مهمة أو تفويض.
- `TxProfile` (`:46`) يغيّر Timeouts فقط (`:54-65`, `:168`) ولا يفصل
  HTTP/Worker/Admin.

**تصحيحات على النص:** القيمة تأتي من `TxOptions` داخلية لا من مدخل HTTP
مباشر؛ والتداخل ممنوع بالفعل (`k04-transactions.int.spec.ts:155-162`).
تصحيح إضافي: تمرير `null` لا يمسح Tenant السياق بسبب `??`.

**فجوات الاختبار:** لا اختبار لطلب A يمرر B، ولا لـWorker مخوّل/غير مخوّل.

## ISSUE-004: نموذج الثقة في RLS وapp.tenant_id

**الحالة:** مؤكد.

**الأدلة:**
- السياسات تعتمد GUC: `0004:34-36` وغيرها، و`0005:286-287`.
- الضبط عبر `tenant-database.ts:176` و`consumer.ts:471`، والقراءة في
  `0005:105`.
- `tenant-database.ts:78-93` يمرر `Executor` خاماً، ما يسمح بتغيير
  `app.tenant_id` بعد ضبطه داخل نفس المعاملة.
- `docs/SAD Document/HLD/SAD_v2-1.md:447-462` يصف RLS كعزل Tenant دون
  توثيق حدودها أمام دور تطبيق مخترق؛ لا يوجد Threat Model.

**تصحيحات على النص:** `0003_tenants.sql` لا يستخدم GUC؛ سياسته
`USING (true)` (`:24-25`). كما أن `platform.tenant` مكشوف عمداً لكل
الأدوار، وهذا قرار منفصل عن RLS الخاصة بجداول الأعمال.

**فجوات الاختبار:** لا اختبار يضبط Tenant B داخل سياق A، ولا اختبار
توثيقي لنموذج التهديد.

## ISSUE-005: حدود حماية Audit Hash Chain

**الحالة:** مؤكد، والأثر أوسع من الوصف.

**الأدلة:**
- الحماية عبر Triggers: `0005_audit.sql:241-263`،
  `db/migrations/superuser/0001_audit_guards.sql:12-24` و`:53-71`.
- `tests/integration/k07-audit.int.spec.ts:219-227` يعطّل Trigger فعلياً
  ويعيد كتابة الصف بنجاح بصفة `migrator`، وهو `NOSUPERUSER` حسب
  `cluster/0001_roles.sql:34`. لذلك لا حاجة إلى Superuser لتعطيل الحماية.
- تعليق `0005:281-283` الذي يدّعي أن Triggers تعمل للمالك والـSuperuser
  مضلل؛ المالك يستطيع `ALTER TABLE ... DISABLE TRIGGER`.
- لا يوجد External Hash Anchoring في الكود؛ SAD يذكره كخطة
  (`SAD_v2-1.md:955`) وقراره `ADR-11` ما زال مقترحاً (`:1330`).

**تصحيحات على النص:** الخطر لا يتطلب Superuser؛ واختبار "TRUNCATE even as
the superuser" (`k07:104-114`) يتصل فعلياً كـ`migrator` وليس Superuser.
كذلك الجدول `ENABLE` لا `FORCE` RLS ومالكه `migrator`.

**فجوات الاختبار:** لا اختبار لإعادة بناء السلسلة ومقارنتها بمرساة خارجية،
ولا لـ`session_replication_role = replica`.

## ISSUE-006: خطأ Verification للمقطع

**الحالة:** مؤكد.

**الأدلة:**
- `db/migrations/0005_audit.sql:199` يهيّئ `v_prev := NULL`، ثم `:211-214`
  يضع `v_prev := ''::bytea` و`v_pos := r.chain_pos` لأول صف بلا جلب
  السابق.
- المقارنة `:220` تفشل حتماً لأي صف أول بـ`chain_pos > 1` لأن
  `audit.chain_pending` (`:149-158`) يخزّن Hash السابق غير الفارغ.
- فحص التسلسل `:216` يصبح غير فعّال للصف الأول بسبب `v_pos := r.chain_pos`.

**تصحيحات على النص:** الفشل **حتمي** لأي `p_from > 1` وليس احتمالياً؛
وفحص "آخر سجل" ليس خللاً مستقلاً لأن الحلقة تتحقق من كل صف؛ والنطاق الفارغ
يعيد `OK` رغم عدم التحقق من أي شيء.

**فجوات الاختبار:** لا اختبار يمرر `p_from/p_to`؛ الحالات المطلوبة في
المشكلة كلها غير مغطاة. المسار الكامل يعمل "بالصدفة" لأن أول سجل فعلاً
`chain_pos = 1` و`prev_hash = ''`.

## ISSUE-007: اقتران Outbox بـSample

**الحالة:** مؤكد.

**الأدلة:**
- `libs/platform/messaging/src/outbox.ts:51-53` يستدعي
  `sample.next_aggregate_seq`، و`:82-86` يكتب إلى `sample.outbox`،
  والتعليق `:17` يصرّح بالاقتران.
- `libs/platform/messaging/src/index.ts:1-4` يعيد تصدير الدالة المقترنة.
- لا وجود لـ`OutboxPersistenceAdapter` أو أي تجريد مماثل (البحث لا يجده
  إلا في هذا الملف).

**تصحيحات على النص:** `relay.ts` عام بالفعل عبر
`RelayConfig.producers[].schema` (`:20`)؛ الاقتران محصور في مسار append
وتوليد التسلسل. و`sample` هي الوحدة الوحيدة حالياً، لذا المشكلة معمارية
P1 وليست عطلاً وظيفياً نشطاً.

**فجوات الاختبار:** كل اختبارات `k08` تستخدم `sample` فقط؛ لا اختبار
لوحدة ثانية ولا لشرط القبول "إضافة وحدة دون تعديل Platform".

## ISSUE-008: Global Event Log Counter

**الحالة:** مؤكد (التصميم)، مع تصحيح في تحليل عنق الزجاجة.

**الأدلة:**
- `db/migrations/0006_messaging.sql:16-20` ينشئ صف عداد واحداً
  (`CHECK (id = 1)`)، و`:141-142` يزيده لكل حدث.
- الضمان Gap-free مؤكد عبر `k08-relay.int.spec.ts:536-583`.
- لا Benchmark أو قياس Lock Wait/Throughput.

**تصحيحات على النص:** `messaging.relay_batch` يأخذ قفل صف واحد على
`messaging.writer_lease` للدفعة كلها (`0006:117-118`)؛ الكتابة مُسلسلة
بالتصميم، والعداد نقطة تسلسل إضافية داخل مسار مُسلسل أصلاً، لا مصدر
تنافس مستقل. والأثر العملي الأهم هو N تحديثات متتالية للعداد في الدفعة.

**فجوات الاختبار:** لا اختبار حمل أو قياس زمن انتظار قفل.

## ISSUE-009: Exponential Backoff

**الحالة:** مؤكد.

**الأدلة:**
- `consumer.ts:137-141` يعرّف `backoffDelayMs` (نمو، Jitter ±30%، سقف
  300s)، لكن لا مستدعي إنتاجي؛ الاستخدام الوحيد في
  `k09-consumer.int.spec.ts:428-441`.
- حلقة `consumer.ts:332-342` تنام `pollIntervalMs` ثابتاً (افتراضي 500ms
  في `:172`)، ومسار الفشل `:535-573` يعيد المحاولة بعد نفس المدة.
- `MAX_ATTEMPTS = 10` (`:143`)، و`maxAttempts` قابل للضبط (`:54`, `:173`)،
  وDLQ موجود (`:545-559`).

**تصحيحات على النص:** Max Attempts وDLQ **موجودان**؛ الناقص هو جدولة
التأخير وJitter وتصنيف الأخطاء (Temporary/Permanent/Contract/Connection).

**فجوات الاختبار:** اختبار الدالة رياضياً فقط؛ لا اختبار أن التأخير الفعلي
ينمو أو يحترم السقف.

## ISSUE-010: Connection Recovery

**الحالة:** مؤكد.

**الأدلة:**
- `consumer.ts:161` يهيّئ `#connected = false`، و`:370-375` يضبطه `true`
  فقط؛ لا إسناد `false` في أي مكان، ولا `client.on('error')`، ولا إعادة
  اتصال أو إعادة اشتراك.
- بعد فقد الاتصال، `#ensureConnected` يعود فوراً، فتفشل كل الدورات حتى
  إعادة تشغيل العملية.
- القفل يُؤخذ لكل دفعة (`:381-392`) ويُحرّر في `finally` (`:324-329`,
  `:394-400`)، و`#lockHeld` يُصفّر قبل الاستعلام.
- منع التكرار سليم DB-side: `consumer_seen` (`:478-488`) و
  `consumer_record` (`:504-514`).

**تصحيحات على النص:** القفل **batch-scoped** وليس محتفظاً به طول عمر
الكائن؛ عبارة "long-lived connection for session advisory locks" مضللة
جزئياً. وقد يظهر خطأ Emitter غير معالج لغياب listener على `pg.Client`.

**فجوات الاختبار:** لا اختبار قتل الاتصال/إعادة تشغيل PostgreSQL/إعادة
اكتساب القفل، ولا اختبار أن `#connected` يعود `false`.

## ISSUE-011: Dynamic Schema Validation

**الحالة:** مؤكد.

**الأدلة:**
- `relay.ts:18-23` يقبل `schema: string` بلا تحقق، ويُركّبه في SQL عند
  `:119` و`:152`.
- `consumer.ts:44-59` يقبل `schema` ويُركّبه في مواضع كثيرة (`:215`,
  `:240`, `:246`, `:317`, `:359`, `:403`, `:424`, `:436`, `:444`, `:452`,
  `:479`, `:505`, `:519`, `:525`, `:548`).
- لا Validator/Allowlist في `libs/` أو `tests/` أو `tools/`.

**تصحيحات على النص:** `#lockKey` (`:377-379`) يمرر الاسم كـParameter إلى
`hashtextextended($1, 0)` (`:387`, `:398`)، فهو آمن من الحقن. وتجدر الإشارة
إلى أن `outbox.ts` يستخدم Schema ثابتة (ISSUE-007) لا ديناميكية.

**فجوات الاختبار:** لا اختبار لأسماء غير صالحة أو محاولة حقن عبر الإعداد.

## ISSUE-012: استيراد index.ts بين الوحدات

**الحالة:** مؤكد.

**الأدلة:**
- `.dependency-cruiser.cjs:8-12`: `pathNot` يتضمن
  `^libs/modules/[^/]+/src/index\\.ts$`، أي يسمح بـ`index.ts` لأي وحدة.
- لا يوجد أي `*.public.ts` في المستودع؛ الواجهة الوحيدة هي
  `libs/modules/sample/src/index.ts`.
- تشغيل `depcruise` على المستودع ينجح (40 وحدة) لأن لا استيراد بين وحدات
  حالياً.
- إعادة إنتاج في شجرة مؤقتة: استيراد `modules/a/src/index.ts` من
  `modules/b` مسموح، واستيراد `internal.ts` مرفوض، و`thing.public.ts`
  مسموح.

**تصحيحات على النص:** القاعدة تسمح حالياً بـ`index.ts` لكل الوحدات وليس
للوحدة نفسها فقط، كما أن `\.public\.ts$` غير مقيد بالوحدة. الحل يتطلب حذف
النمط الثالث من `pathNot`.

**فجوات الاختبار:** لا Fixtures سلبية لاختبار الحدود.

## ISSUE-013: طول HMAC في Public IDs

**الحالة:** مؤكد.

**الأدلة:**
- `libs/shared/src/public-id.ts:57-62`: `.digest('base64url').slice(0, 8)`؛
  أي 8 أحرف × 6 بت = **48 بت بالضبط**.
- `public-id.ts:17`: regex يثبت 8 أحرف توقيع.
- `decode()` (`:83-88`) يفرض الطول 36 ويقتطع MAC من `[28,36)`.
- المقارنة الزمنية الآمنة موجودة (`:101-106`)، ولا يوجد Version Byte أو
  مسار ترحيل/توافق.

**تصحيحات على النص:** "نحو 48 بتاً" دقيق لكن الأدق "48 بتاً بالضبط"؛
والخطر العملي الأهم لنظام طويل العمر هو تصادم Birthday حول 2^24 توقيعاً.
رفع الطول إلى 96/128 بت يغيّر طول المعرف الكلي (38/41 حرفاً) ويستلزم
تحديث regex/length/decoder والمعرفات المخزنة.

**فجوات الاختبار:** لا اختبار لطول التوقيع أو توافق الصيغ.

## ISSUE-014: Base32 Padding Bits

**الحالة:** مؤكد.

**الأدلة:**
- `public-id.ts:35-49`: `base32Decode()` يرفض الأحرف غير الصالحة فقط، ولا
  يفحص الطول أو البتات المتبقية/الحشو.
- `public-id.ts:83-98` يفرض الطول 36 وطول الجسم 26 لكنه لا يتحقق من آخر
  بتين.
- تجربة فعلية: تغيير الحرف الأخير بين `Q/R/S/T` (تختلف فقط في بتات الحشو)
  قُبل كله وأعاد نفس UUID، لأن MAC يُحسب على UUID بعد فك الترميز
  (`:100-101`).

**تصحيحات على النص:** القبول "ممكن" لكنه **مؤكد عملياً**. يجب أيضاً رفض
الأطوال غير الصحيحة والبتات المتبقية، لا بتات الحشو فقط. للحرف الأخير في
جسم 26 حرفاً (130 بت لـ128 بت) يجب أن يكون `idx & 0b11 == 0`.

**فجوات الاختبار:** لا اختبار للحرف الأخير أو بتات الحشو أو الطول.

## ISSUE-015: Money Value Object

**الحالة:** مؤكد.

**الأدلة:**
- `libs/shared/src/money.ts:60-61` (`mul`) و`:65-66` (`div`) ينشئان
  `new Decimal(...)` مباشرة بلا تحقق.
- بسلوك decimal.js الحالي: `div('0')` → `Infinity`، `div('NaN')` → `NaN`،
  `mul('Infinity')` → `Infinity`، و`1e2` مقبول؛ ولا يرمي decimal.js عند
  القسمة على صفر.
- `Money.of()` يتحقق فعلاً (`:26-36`)، لكن `mul/div` يتجاوزانه.
- `toJSON` ينتج `"Infinity"`/`"NaN"`، ما ينتهك معيار القبول.

**تصحيحات على النص:** المشكلة في `mul` أيضاً وليس `div` فقط؛ ويجب رفض
القيم غير المنتهية (`!isFinite()`) وتحديد سياسة للأس العلمي والتحقق من
نوع المدخل وقت التشغيل. كما أن fixtures الـlint غير فعّالة:
`.eslintrc.cjs:23-26` يعطّل `no-number-money` لكل `tests/**`، فلا تنتج
أخطاء.

**فجوات الاختبار:** لا اختبارات لـmul/div أو القسمة على صفر أو NaN/Infinity.

## ISSUE-016: Idempotency في HTTP

**الحالة:** مؤكد.

**الأدلة:**
- الخدمة موجودة: `idempotency-service.ts:51`، التجزئة في
  `hash.ts:15` و`:38`، والـDecorator في `idempotent.ts:22` و`:29`، والمنطق
  القابل لإعادة الاستخدام في `idempotent.ts:80`.
- التعليق `idempotent.ts:72` يصرّح بأنه دالة عادية وليس `NestInterceptor`.
- لا `NestInterceptor` أو `Controller` أو `NestFactory` أو
  `APP_INTERCEPTOR` في المستودع.

**تصحيحات على النص:** تعليق `idempotent.ts:74-76` يدّعي وجود Nest provider
في `apps/api`، وهذا غير صحيح لأن التطبيق غير موجود.

**فجوات الاختبار:** `k10-idempotency.int.spec.ts:95` يختبر `runIdempotent`
مباشرة؛ لا اختبار HTTP/Interceptor.

## ISSUE-017: غياب تطبيق API

**الحالة:** مؤكد.

**الأدلة:** `package.json:38` يشير إلى `apps/api/src/main.ts`، و`apps/`
يحتوي `.gitkeep` فقط.

**تصحيحات على النص:** `apps/` موجود كدليل، لكن `apps/api` غير موجود.

**فجوات الاختبار:** لا اختبارات أو ملفات Bootstrap.

## ISSUE-018: غياب Worker

**الحالة:** مؤكد.

**الأدلة:** `package.json:39` يشير إلى `apps/worker/src/main.ts`، والملف
والدليل غير موجودين. مكتبات messaging موجودة، لكن لا عملية Worker تغلّفها.

**فجوات الاختبار:** لا اختبارات Worker.

## ISSUE-019: Module Generator

**الحالة:** مؤكد.

**الأدلة:** `package.json:36` يشير إلى
`tools/generators/module/generate.ts`، و`tools/generators` غير موجود.

**فجوات الاختبار:** لا Generator ولا Templates ولا اختبارات.

## ISSUE-020: Scripts إلى ملفات غير موجودة

**الحالة:** مؤكد.

**الأدلة (كلها من `package.json`):** المفقود فعلاً:
`tools/ci/check-grants.ts` (`:27`)، `tools/ci/check-pools.ts` (`:30`)،
`tools/ci/check-traceability.ts` (`:32`)، `tools/ci/check-dev-auth.ts`
(`:33`)، `tools/generators/module/generate.ts` (`:36`)،
`tools/demo/phase0.ts` (`:37`)، `apps/api/src/main.ts` (`:38`)،
`apps/worker/src/main.ts` (`:39`).
الموجود: `check-rls.ts`، `check-indexes.ts`، `check-contracts.ts`.

**تصحيحات على النص:** لا تصحيحات؛ القائمة دقيقة. يُضاف أن
`check:contracts` يعمل لكنه غير مدمج في `check`.

**فجوات الاختبار/الأدوات:** لا Script Audit يتحقق من وجود الأهداف.

## ISSUE-021: Vitest Projects

**الحالة:** مؤكد.

**الأدلة:** `package.json:20-21` يستخدم `--project unit/integration`،
و`vitest.config.ts:13-18` لا يعرّف `projects`. تشغيل الأوامر ينتج
`No test files found` مع الخروج بالرمز 1. اختبارات unit/integration موجودة
ويمكن جمعها بـ`vitest run` العادي.

**تصحيحات على النص:** لا تصحيحات جوهرية. في Vitest 2.1 يظهر الخطأ كـ
"No test files found" لا كخطأ "project not found".

**فجوات الاختبار:** لا فصل مشاريع.

## ISSUE-022: CI Quality Gates

**الحالة:** مؤكد، والأثر أوسع.

**الأدلة:** `package.json:35` يشغّل typecheck/lint/check:boundaries/test
فقط. لا يُشغّل `check:rls` و`check:indexes` و`check:contracts`
و`check:grants` و`check:pools` و`check:money` و`check:traceability`
و`check:dev-auth`. لا يوجد أي CI config (لا `.github/`).

**تصحيحات على النص:** لا يوجد CI إطلاقاً، لذا المشكلة ليست فقط أن
`npm run check` ناقص. بوابات rls/indexes/contracts موجودة لكنها يدوية؛
وgrants/pools/traceability/dev-auth غير موجودة.

**فجوات الاختبار:** لا CI Pipeline.

## ISSUE-023: تعدد مصادر الحقيقة

**الحالة:** مؤكد **جزئياً**.

**الأدلة:**
- `SAD_v2-1.md:27` يذكر "SAD v3" كتصنيف تاريخي، و`:31` ينص على أنه
  مرجع ملزم ومكتفٍ بذاته.
- `MVP_Implementation_Plan.md:21-22` يشير إلى `SAD_v3.md` و`SSD.md`
  بوصفهما قديمين/غير مستخدمين، لكنهما **غير موجودين**.
- التعارض الحقيقي بين `SAD_v2-1.md` و`UCS_Project_Handoff_Brief.md`:
  Handoff `:20` يقول 15 وحدة مقابل SAD `:248` يقول 16؛ Handoff `:34`
  يذكر Redis و`:36` BullMQ، بينما SAD `:1292` يذكر Valkey و`:674` يمنع
  أي طابور أعمال و`ADR-06` (`:1325`) ينص "لا Broker".
- سجل القرارات وADR-01..ADR-24 موجودان **داخل** SAD (`:57`, `:1316`)
  وليسا ملفات مستقلة.

**تصحيحات على النص:** `SAD_v3.md` و`SSD.md` غير موجودين، ولا وجود
لـDrizzle في الوثائق (Kysely فقط)، والتخزين متسق (MinIO). تعارض
Java/Spring تاريخي لا وثيقة نشطة.

**فجوات التغطية:** لا Decision Register مستقل، لكن يوجد ما يعادله داخل SAD.

## ISSUE-024: تعارض نطاق MVP

**الحالة:** مؤكد.

**الأدلة:**
- `docs/BRD Document/BRD.md:1084`: الـMVP هو المرحلتان الأولى والثانية
  "دون امتحانات رقمية ودون مالية"، و`:1086` يذكر OI-07، و`:1151` يؤكد أنه
  ما زال مفتوحاً.
- `docs/Implementation Plan/MVP_Implementation_Plan.md:3` يدّعي
  الاعتماد، و`:36` يطلب تحديث BRD §14.3 وإغلاق OI-07، و`:176`/`:205`/`:215`
  تضيف Notifications/Payment/Reporting، و`:41` يصرّح بالتعارض.

**تصحيحات على النص:** لا تصحيحات؛ التعارض حقيقي وهو فجوة حوكمة/مزامنة
وثائق لا غموض متطلبات.

## ISSUE-025: حالة اعتماد BRD

**الحالة:** مؤكد.

**الأدلة:**
- `BRD.md:15`: "مسودة للاعتماد (Draft for Approval)".
- `BRD.md:39-43` جدول التوقيع، والسطر 42 فارغ التوقيع والتاريخ.
- `BRD.md:1834` يحتوي توقيعاً ختامياً وتاريخاً و`Approved`.
- `SAD_v2-1.md:38` و`MVP_Implementation_Plan.md:50` يؤكدان الملاحظة.

**تصحيحات على النص:** لا تصحيحات جوهرية؛ اختلاف صيغة التاريخ
(`28\9\2026` مقابل `28/9/2026`) تفصيل شكلي يعزز عدم الاتساق.

## ISSUE-026: فجوة تصميم قاعدة البيانات

**الحالة:** مؤكد **جزئياً**.

**الأدلة:**
- الـMigrations تنشئ فقط `platform`, `audit`, `messaging`, `kernel`
  (`0002:13-22`)، و`platform.tenant` (`0003:7`)، و`sample` كوحدة عامة
  (`0004:8-15`)، ثم audit/messaging.
- لا Migrations لـidentity/tenancy/academic/cohort/facilities/attendance/
  payment/reporting/notification.
- `kernel` Schema موجود بلا جداول، و`platform` يحوي `tenant` فقط.
- SAD يصمم 16 وحدة (`SAD_v2-1.md:248-267`)، وملف مراجعة SSD يذكر وحدات
  أقدم (`docs/SAD Document/Resource/مراجعة SSD.txt:64-80`).

**تصحيحات على النص:** `SSD.md` غير موجود؛ الموجود ملف "مراجعة SSD" فقط،
لذا لا يمكن التحقق من ادعاء "SSD يصمم وحدات كثيرة" من SSD نفسه. الفجوة
الحقيقية بين التصميم والتنفيذ مؤكدة.

**فجوات التغطية:** لا Implementation Readiness Matrix.

## ISSUE-027: اختبارات الأداء

**الحالة:** مؤكد.

**الأدلة:** `tests/` تضم اختبارات صحة/integration فقط
(`k02`, `k04`, `k05`, `k05-ac039`, `k07`, `k08`, `k09`, `k10`). أقرب شيء
للأداء هو زمن استنساخ قاعدة البيانات في `k02:139-145`. اختبارات التزامن
تثبت الصحة لا الإنتاجية. SAD يعرّف LT-01..LT-09 (`:1238-1246`) بلا
تنفيذ.

**تصحيحات على النص:** توجد تغطية تزامن للصحة، لكن لا قياس مقابل أهداف
الأداء المعلنة.

**فجوات التغطية:** لا Perf Suite ولا Script قياس.

## ISSUE-028: اختبارات أمن SECURITY DEFINER

**الحالة:** مؤكد.

**الأدلة:**
- 34 دالة `SECURITY DEFINER`: 20 في `0004`، 4 في `0005`، 10 في `0006`.
- الاختبارات تستخدم أدواراً حقيقية عبر `connectAs`
  (`tools/db/test-db.ts:94`): `app_sample`, `app_relay`,
  `app_audit_chainer`، والأدوار `NOSUPERUSER NOBYPASSRLS`
  (`cluster/0001_roles.sql:34-41`).
- لكن إعداد الاختبار يستخدم اتصالاً إدارياً Superuser
  (`tools/db/test-db.ts:15-16`) للـDDL/الكاتالوج.
- لا اختبار `has_function_privilege` أو `prosecdef`/`proowner`، ولا اختبار
  عدائي لكل دالة: من يستدعيها، مالكها، البيانات المقروءة، تجاوز العزل،
  Dynamic SQL (`0005:27-30`, `0006:58-62`, `0006:286-289`)، واستغلال
  المعاملات، والجداول القابلة للكتابة.
- `app_sample` يملك EXECUTE على دوال Operator/Consumer عابرة للـTenants
  (`0004:609-629`, `:649`) بلا اختبار عزل مقابلها.

**تصحيحات على النص:** توصية "اختبار بأدوار حقيقية لا Superuser" منفذة
جزئياً بالفعل؛ الفجوة الحقيقية هي التغطية العدائية لكل دالة وتحقق ACL،
مع بقاء Superuser في إعداد الاختبار.

------------------------------------------------------------------------

# 15. ملاحظات ختامية للمراجعة

1. لا توجد مشكلة "غير منطبقة"؛ التصحيحات أعلاه تخص دقة الوصف لا وجود
   العيب.
2. الأولوية القصوى تبقى ISSUE-001 وISSUE-002 وISSUE-028، مع تصحيح مهم:
   ISSUE-005 يستلزم معالجة المالك غير الـSuperuser أيضاً.
3. ISSUE-006 وISSUE-014 ثبتا تجريبياً، ولا حاجة لإعادة تشخيصهما.
4. ISSUE-023 وISSUE-026 يحتاجان تصحيح أسماء الوثائق في نصوصهما عند
   التنفيذ (`SAD_v3.md`/`SSD.md` غير موجودين).
5. أي إصلاح يجب أن يضيف اختباراً فاشلاً أولاً يثبت العيب، ثم يوثّق
   النتيجة، التزاماً بالقواعد 6 و7 و10 في القسم 1.

------------------------------------------------------------------------

# 16. ملحق الحالة — 2026-11-18 (تحديث مُلحَق، لا يُعاد كتابة التاريخ)

هذا القسم **ملحق** وليس تصحيحاً للنص الأصلي أعلاه. أرقام المشكلات ونصوصها
التشخيصية الأصلية تُرِكت كما هي حرفياً. الغرض هنا تسجيل الحالة الموثّقة
بالدليل فقط.

## ISSUE-017 (غياب تطبيق API) — أُغلقت

- **الحالة الأصلية:** مؤكد — `apps/` يحتوي `.gitkeep` فقط.
- **الحالة الآن:** مُعالَجة.
- **الدليل:** `apps/api/src/main.ts` و`apps/worker/src/main.ts` موجودان
  ومُتعقَّبان في git، و`apps/.gitkeep` (0 بايت) حُذف لأن وجود التطبيقين
  جعله بلا وظيفة. حُذف فقط بعد التحقق من: أنه مُتعقَّب، ولا إشارة حيّة
  إليه، وأنه فارغ فلا محتوى فريد يضيع.
- **الاختبارات:** `apps/api/src/dependency-injection.spec.ts` (2) و
  `tests/integration/k10-idempotency-http.int.spec.ts` (9) تشغّل تطبيق
  Nest حقيقياً عبر HTTP.
- **ملاحظة نطاق:** لا يوجد مسار كتابة إنتاجي في API حتى الآن — المسار
  الوحيد هو `GET /api/v1/sample/items/:publicId`. اختبار idempotency عبر
  HTTP يستخدم وحدة اختبارية فقط تحت `tests/`، ولم يُضَف أي endpoint منتج.

## ISSUE-016 (لا Interceptor ولا HTTP لـidempotency) — أُغلقت، مع عيب حقيقي كان مخفياً

- **الحالة الآن:** مُعالَجة على مستوى المكوّنات. الـ`IdempotencyInterceptor`
  والـadapter يعملان فعلياً، ومُثبَّتان باختبار HTTP من الطرف للطرف.
- **العيب المكتشف أثناء العمل:** الـinterceptor كان يستخدم حقن تبعية ضمنياً
  (`constructor(private readonly adapter: IdempotencyAdapter)`). تشغيل
  الـAPI عبر `tsx` لا يُصدر `design:paramtypes`، فكان Nest يبني المزوّد
  بـ`adapter === undefined`. لم يظهر ذلك في الإنتاج لأن **لا** مسار
  `@Idempotent()` موجود، وكان سيظهر كخطأ 500 غير مفسَّر عند أول مسار كتابة.
  أُصلح بإضافة `@Inject(IdempotencyAdapter)` صريحة.
- **حاجز المنع:** `apps/api/src/dependency-injection.spec.ts` يفحص
  `self:paramtypes` لكل مزوّد في الـAPI، فلا يمكن تكرار هذا الصنف من الخطأ
  بصمت.
- **ما لم يُدَّعَ:** لم يُدَّعَ أن أي مسار أعمال إنتاجي محمي بـidempotency،
  لأنه لا يوجد مسار كهذا.

## ISSUE-009 / ISSUE-010 (backoff غير مستخدم، ولا reconnect) — عولج ISSUE-009، وبقي ISSUE-010

- **ISSUE-009:** أُغلقت. `InterruptibleDelay` صار يستخدم فعلياً في مسار
  الانتظار، و`stop()` يقطعه في أقل من ثانية، وقيمة السقف 300000ms لم تتغير.
- **ISSUE-010:** **لم تُعالَج** في هذه الحزمة. سلوك `#connected` وإعادة
  الاتصال خارج النطاق المُقرَّر لهذه المهمة، وتبقى مفتوحة.

## ISSUE-027 (لا اختبارات أداء) — تبقى مفتوحة

لم يُضَف أي اختبار أداء. الحزمة لم تتضمن متطلب أداء، وأي رقم أداء كان
سيُختلق لو كُتب هنا.

## K-12 (مؤقتات الكيرنل) — كانت موصوفة في README كـ"لم تبدأ" وهذا كان خطأً

`db/migrations/0008_kernel_timers.sql` و`apps/worker/src/runtime/timer-loop.ts`
و`tests/integration/k12-timers.int.spec.ts` كانت موجودة بالفعل. الجدول في
`README.md` صُحِّح إلى الحالة المُتحقَّقة. دلالات التكرار الحالية هي
**إعادة تشغيل كل ما فات** (replay-all)، وهي الآن مثبَّتة باختبارات، لكن
القرار النهائي ما زال مطلوباً من المالك في
`docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md`.

## K-11 (عقود/توليد عملاء) — تبقى **جزئية** كما هي

- مُنفَّذ ومُتحقَّق: `K11-T01` (كل حدث مُسجَّل له schema)، `K11-T02`
  (تغيير كاسر بلا رفع `event_version` يفشل البوابة)، `K11-T06`
  (تتبُّع التسجيل إلى المنتج/المستهلك).
- **غير مُنفَّذ:** `K11-T03` (توليد أنواع TypeScript/Dart)، `K11-T04`
  (مستند OpenAPI وفحص الانحراف)، `K11-T05` (ربط التوليد بـ`check`).
  لا توجد تبعية `json-schema-to-typescript` ولا أي تبعية openapi في
  المشروع — أي ادعاء بغير ذلك سيكون غير صحيح.
- تحذيري `check:traceability` لـ`K-11`/`E-06`/`G2` باقيان **مقصوداً**.
  إسكاتهما بتعديل نص الحالة أو حذف المُعرِّف كان سيخالف قاعدة عدم إعلان
  النجاح دون دليل.
