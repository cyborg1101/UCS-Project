# UCS --- MASTER REMEDIATION TRACKER

> **الغرض:** سجل مركزي لمتابعة جميع مشكلات مراجعة Phase 0، وربط كل مشكلة
> بحالتها ودليل إصلاحها والـ commit والاختبارات المطلوبة.
>
> **تاريخ الإنشاء:** 2026-11-19\
> **المستودع:** `UCS-Project-main`\
> **Snapshot المرفق:** `ba928ad0de6d5e1fa6aa5c4b57fb971afaddde78`\
> **المصدر الأساسي:** تقرير مراجعة مشروع UCS بتاريخ 2026-11-18 (48
> بنداً).\
> **المصدر المقارن:**
> `docs/where_we_are/others/engineering_records/phase-0/phase0-hardening-and-repository-hygiene-report.md`.

------------------------------------------------------------------------

## 1. الغرض والنطاق

هذه الوثيقة هي سجل الحالة الرئيسي لبنود المراجعة الـ48. لا تستبدل تقرير
المراجعة الأصلي ولا تقرير Hardening؛ بل تربطهما وتمنع تكرار العمل أو
إعلان اكتمال بند دون دليل.

تشمل البنود: Database Security، API، Messaging، Audit، Kernel،
Migrations، CI، Repository Hygiene، والاختبارات.

### حدود التقييم

الحالات أدناه هي **حالة تأسيسية** بناءً على مقارنة تقرير المراجعة مع
snapshot المشروع المرفق وتقرير Hardening. لا تعني أن الاختبارات أُعيد
تشغيلها أثناء إنشاء هذا الملف. إذا لم يتوفر دليل تنفيذي واختبار قبول
يثبت الإغلاق، يبقى البند `OPEN`.

### الوثائق المرجعية

  ----------------------------------------------------------------------------------------------------------
  المسار                                                                 الاستخدام
  ---------------------------------------------------------------------- -----------------------------------
  `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`                       الحالة الرئيسية لكل بند

  `docs/where_we_are/others/audits/review-2026-11-18.md`                         تقرير المراجعة الأصلي التفصيلي

  `docs/where_we_are/others/engineering_records/phase-0/phase0-hardening-and-repository-hygiene-report.md`   سجل أعمال Hardening ونتائج التحقق
                                                                         المبلغ عنها

  `docs/where_we_are/others/engineering_records/security/rls-threat-model.md`                                 حدود RLS ونموذج التهديد

  `docs/where_we_are/others/decisions/adr/adr-0001-timer-recurrence-semantics.md`              قرار Timer Recurrence المعتمد (2026-12-18)

  `docs/traceability.json`                                               تتبع متطلبات Phase 0

  `README.md`                                                            ملخص حالة المشروع، وليس مصدر
                                                                         الحقيقة للإصلاحات
  ----------------------------------------------------------------------------------------------------------

إذا لم يكن تقرير المراجعة الأصلي موجوداً في
`docs/where_we_are/others/audits/review-2026-11-18.md`، انسخه إلى هذا المسار دون تغيير
محتواه.

------------------------------------------------------------------------

## 2. حالات البنود وقواعد الإغلاق

  -----------------------------------------------------------------------
  الحالة                              المعنى
  ----------------------------------- -----------------------------------
  `OPEN`                              لم يُصلح بالكامل، أو لا يوجد دليل
                                      كافٍ على الإغلاق

  `FIXED_VERIFIED`                    الإصلاح منفذ واجتاز اختبار القبول،
                                      مع commit ودليل

  `DEFERRED`                          تأجيل بموافقة صريحة من مالك
                                      المشروع، مع توثيق المخاطر وشرط
                                      إعادة الفتح
  -----------------------------------------------------------------------

لا توجد حالة `PARTIAL`: أي إصلاح جزئي يظل `OPEN` مع توضيح ما تم وما بقي.

### لا يُغلق بند إلا إذا:

1.  تم إصلاح السبب الفعلي في الكود/SQL/config.
2.  يوجد اختبار يثبت المشكلة أو يثبت السلوك المطلوب.
3.  اجتاز اختبار القبول المرتبط بالبند.
4.  اجتازت gates ذات الصلة.
5.  سُجل commit hash.
6.  حُدّث هذا الملف و`docs/traceability.json` والوثائق المتأثرة.
7.  لم يتم إضعاف gate أو تعطيل اختبار لتمرير الإصلاح.

### قواعد عامة

-   لا تعدّل migrations مطبّقة؛ استخدم migrations جديدة forward-only.
-   لا تمنح صلاحيات إضافية لمجرد تمرير اختبار.
-   لا تغير allowlists أو استثناءات CI دون سبب موثق واختبار.
-   لا تنفذ قراراً يحتاج موافقة المالك قبل تسجيل الموافقة.
-   استخدم commit مستقل لكل ID أو مجموعة مترابطة بوضوح:
    `fix(<ID>): <description>`.
-   لا تعلن الاكتمال دون ناتج الاختبارات الفعلي.

------------------------------------------------------------------------

## 3. الملخص التنفيذي

  -------------------------------------------------------------------------
  المجموعة         IDs                               العدد الحالة التأسيسية
  ---------------- ----------------- --------------------- ----------------
  Database         SEC-01...SEC-09                       9 معظمها OPEN؛
  Security                                                 SEC-07 وSEC-09
                                                           لديهما إصلاحات
                                                           موثقة
                                                           جزئياً/نطاقياً

  API              API-01...API-09                       9 OPEN؛ API-03
                                                           تحسن جزئياً

  Messaging        MSG-01...MSG-10                      10 OPEN؛ MSG-04
                                                           وMSG-10 تحسنا
                                                           جزئياً، وMSG-02
                                                           يحتاج إثباتاً
                                                           أوسع

  Audit            AUD-01...AUD-03                       3 OPEN

  Kernel           KRN-01...KRN-05                       5 OPEN؛ KRN-02
                                                           يحتاج فصل إصلاح
                                                           DI عن صحة بصمة
                                                           الطلب

  Migrations       MIG-01...MIG-04                       4 OPEN

  CI               CI-01...CI-06                         6 OPEN؛ CI-02 تحسن
                                                           جزئياً

  Repository       REPO-01                               1 التنظيف موثق؛
                                                           يلزم ربط commit
                                                           وإكمال معيار
                                                           القبول

  Tests            TST-01                                1 OPEN

  **الإجمالي**                                      **48** 
  -------------------------------------------------------------------------

### إصلاحات Hardening إضافية لا تغلق تلقائياً IDs المراجعة

تقرير Hardening يوثق أعمالاً مهمة، منها:

-   Worker DB Role Enforcement والتحقق من الدور الفعلي قبل تشغيل loops.
-   تقوية `PUBLIC_ID_SECRET` إلى 32 bytes ورفض placeholders.
-   Background Tenant Authority باستخدام capability صريحة بدلاً من string
    label.
-   Migration `0009_public_schema_hardening.sql`: تثبيت `pg_temp` أخيراً
    في search_path لـ42 دالة SECURITY DEFINER، وسحب CREATE على public.
-   تحسين Consumer shutdown وfatal health باستخدام `InterruptibleDelay`
    و`ConsumerHealth`.
-   اختبارات Timer recurrence وstartup ordering، مع إبقاء سياسة
    recurrence بانتظار قرار المالك.
-   إصلاح Dependency Injection في HTTP IdempotencyInterceptor وإضافة
    اختبارات HTTP تجريبية.
-   تنظيف ملفات المستودع المكررة والمؤقتة.
-   رفع الاختبارات المبلغ عنها إلى 379 عبر 31 ملفاً.

**هذه الأعمال لا تعني إغلاق SEC-01/02 أو API-01/02 أو MSG-03 أو بقية
البنود تلقائياً.** كما يذكر تقرير Hardening أن K-11 ما زال جزئياً وأن
GitHub CI run لم تتم مشاهدته في بيئة إعداد التقرير.

------------------------------------------------------------------------

# 4. سجل البنود التفصيلي

## A. Database Security & Tenant Isolation

### SEC-01 --- صلاحيات Messaging العابرة للـ tenants

-   **Severity:** High \| **Status:** `OPEN`
-   **المشكلة:** دور API `app_sample` مُنح صلاحيات `messaging.subscribe`
    و`messaging.read_subscribed`، بينما قراءة event log عبر الدوال قد
    تكشف أحداث tenants أخرى.
-   **الأثر:** تسريب payloads بين الجامعات عند وجود SQL injection أو كود
    module معيوب.
-   **المراجع:** `0006_messaging.sql`، دوال messaging،
    `check-grants.ts`، `k15-security-definer.int.spec.ts`.
-   **المنجز:** Hardening حسّن search_path وامتيازات public، لكنه لا يثبت
    سحب صلاحيات messaging العابرة للـ tenants.
-   **المتبقي:** فصل صلاحيات API عن worker/relay أو تقييد الدوال والتحقق
    من tenant داخلها.
-   **القبول:** `app_sample` لا يستطيع استدعاء الدوال غير المخصصة له؛
    tenant A لا يقرأ أحداث B؛ اختبار integration بأدوار DB الحقيقية؛
    gates تعكس الصلاحيات الجديدة.
-   **الاعتماد:** SEC-02 وSEC-03؛ تصميم فصل الأدوار يحتاج موافقة المالك.
-   **Commit/Test:** TBD.

### SEC-02 --- صلاحيات DLQ وConsumer التشغيلية لدور API

-   **Severity:** High \| **Status:** `OPEN`
-   **المشكلة:** دوال مثل `dlq_skip`, `dlq_replay_aggregate`,
    `consumer_rewind`, `consumer_advance`, `consumer_dead_letters`,
    `parked_for_consumer` تمنح صلاحيات تشغيلية واسعة.
-   **الأثر:** تعديل أو قراءة DLQ/offsets تخص tenants أخرى.
-   **المراجع:** `0004_sample_schema.sql`، module generator،
    `check-grants.ts`، k15، worker config.
-   **المنجز:** Worker Role Enforcement موثق في Hardening، لكنه لا يثبت
    سحب الصلاحيات من `app_sample`.
-   **المتبقي:** اعتماد فصل الأدوار أو بديل آمن؛ حصر دوال DLQ الإدارية
    بدور تشغيل؛ تحديث generator وgates والاختبارات وworker URLs.
-   **القبول:** API لا يستدعي الدوال الإدارية؛ worker يمتلك الحد الأدنى
    فقط؛ لا قراءة DLQ لtenant آخر؛ اختبارات رفض فعلية.
-   **القرار:** موافقة المالك على إضافة أدوار مثل `app_sample_worker`
    و`app_ops` أو اعتماد بديل متوافق مع SAD §10.4.
-   **Commit/Test:** TBD.

### SEC-03 --- DML واسع على جداول Messaging

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** صلاحيات DML على `outbox`, `inbox`, `offset`,
    `dead_letter`, `parked_event` أوسع من مبدأ least privilege.
-   **الأثر:** العبث بالأحداث أو offsets أو DLQ.
-   **المتبقي:** إبقاء الحد الأدنى اللازم لـ API، وسحب UPDATE/DELETE غير
    الضرورية، وجعل العمليات عبر دوال مضبوطة.
-   **القبول:** اختبارات INSERT/UPDATE/DELETE/SELECT لكل دور؛ generator
    ينتج نفس سياسة الصلاحيات.
-   **الاعتماد:** SEC-02.
-   **Commit/Test:** TBD.

### SEC-04 --- ضعف قيود `audit.append`

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** قيود غير كافية على action وactor_role وحجم details
    وسياق tenant.
-   **الأثر:** تزوير أو إغراق سجل التدقيق.
-   **المراجع:** `0005_audit.sql`, `audit-service.ts`.
-   **المتبقي:** التحقق من صيغة action وطولها، actor_role، حجم JSON،
    واشتراط tenant إلا لدور تشغيل مخول.
-   **القبول:** اختبارات رفض action فارغ/ضخم، actor_role ضخم، details
    أكبر من الحد، واستدعاء بلا tenant من دور غير مخول؛ استمرار اختبارات
    audit.
-   **Commit/Test:** TBD.

### SEC-05 --- GUC قابل للتغيير وحدود RLS

-   **Severity:** Medium / Architectural Risk \| **Status:** `OPEN`
-   **المشكلة:** `app.tenant_id` قابل للتعديل من دور التطبيق، وExecutor
    يتيح SQL خاماً للـ modules.
-   **الأثر:** RLS لا يحمي من SQL injection أو كود module مخترق يعمل تحت
    دور التطبيق نفسه.
-   **المنجز:** `rls-threat-model.md` يوثق الحدود، وتقرير Hardening يذكر
    اختباراً أثبت إمكانية تغيير GUC بواسطة `app_sample`. كما أضيفت
    Background Authority capability.
-   **المتبقي:** Static guard يمنع `set_config('app.` و`SET app.`
    و`RESET app` خارج kernel والاختبارات؛ منع/تقليل SQL الخام داخل
    modules؛ توثيق حدود الضمان.
-   **القبول:** RuleTester يفشل على مثال مخالف؛ لا كتابة GUC خارج
    المسموح؛ SQL parameterized.
-   **مهم:** توثيق الخطر لا يزيله.
-   **Commit/Test:** TBD.

### SEC-06 --- حماية Audit partitions من TRUNCATE وسباق الإنشاء

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** trigger قد لا يغطي partitions التي تنشأ لاحقاً، وإنشاء
    partition lazy قد يتسبب في race أو lock واسع.
-   **الأثر:** TRUNCATE لقسم جديد أو فشل append المتزامن.
-   **المتبقي:** trigger لكل partition جديد؛ advisory transaction lock؛
    إنشاء مسبق للأشهر القادمة عبر worker maintenance.
-   **القبول:** 20 append متزامنة لشهر بلا partition تنجح؛ TRUNCATE على
    partition حديث يُرفض؛ catalog check يثبت trigger لكل partition.
-   **Commit/Test:** TBD.

### SEC-07 --- SECURITY DEFINER search_path وpublic privileges

-   **Severity:** Low \| **Status:** `OPEN` لحين التحقق النهائي؛
    **الإصلاح الأساسي موثق**
-   **المنجز:** تقرير Hardening يوثق `0009_public_schema_hardening.sql`:
    `pg_temp` أخيراً في search_path لـ42 دالة، سحب CREATE من PUBLIC
    وأدوار التشغيل، توسيع `check:grants`، وإضافة k15 tests.
-   **المتبقي للتحقق:** مراجعة بقية عناصر التقرير الأصلي، ومنها امتيازات
    `migrator` العامة وpgcrypto إن كانت لا تزال ذات صلة؛ إعادة تشغيل
    gate والاختبارات وتسجيل commit.
-   **القبول:** كل SECURITY DEFINER يحقق search_path policy؛ لا CREATE
    غير مصرح به على public؛ لا EXECUTE واسع غير مبرر.
-   **Commit/Test:** أضف hash ونتائج إعادة التشغيل.

### SEC-08 --- بيانات AA/BB التجريبية وقيد Tenant Code

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** tenants تجريبية في migration إنتاجية، وعدم فرض نمط
    tenant code.
-   **المتبقي:** CHECK constraint forward-only؛ نقل AA/BB إلى test
    seeds؛ توثيق تنظيف قواعد قائمة.
-   **القبول:** قاعدة production جديدة لا تحتوي بيانات الاختبار؛ test DB
    تحتويها؛ الأكواد غير المطابقة مرفوضة.
-   **القرار:** موافقة المالك مطلوبة.
-   **Commit/Test:** TBD.

### SEC-09 --- Allowlist/validation لـ schema في `outbox_unpublished_age`

-   **Severity:** Low \| **Status:** `OPEN` لحين اختبار القيد المطلوب
-   **المنجز:** Hardening report يذكر regex `^[a-z][a-z0-9_]*$` وإعادة
    تثبيت search_path للدالة.
-   **المتبقي:** تأكيد هل المطلوب regex فقط أم allowlist schemas مسجلة؛
    regex وحده لا يثبت أن schema مسموح وظيفياً.
-   **القبول:** استدعاء schema غير مسموح أو غير مسجل يُرفض؛ schemas
    المعتمدة فقط تنجح.
-   **Commit/Test:** TBD.

------------------------------------------------------------------------

## B. Authentication & API

### API-01 --- Prototype keys في StaticAuthnProvider

-   **Severity:** High \| **Status:** `OPEN`
-   **المشكلة:** استخدام object عادي للوصول إلى principals قد يعيد خصائص
    موروثة مثل `constructor` و`__proto__`.
-   **المتبقي:** Map أو own-property lookup محكم؛ مقارنة آمنة للتوكنات؛
    حد أقصى لطول token.
-   **القبول:** prototype keys المذكورة تعطي 401 مع bypass مفعّل ومعطل؛
    التوكن الصحيح يمر.
-   **المراجع:** `libs/kernel/src/context/authn.ts`.
-   **Commit/Test:** TBD.

### API-02 --- AuthnGuard ليس Global Guard

-   **Severity:** High \| **Status:** `OPEN`
-   **المشكلة:** الحماية يدوية على controllers؛ route جديد قد يضاف دون
    حماية.
-   **المتبقي:** تسجيل `AuthnGuard` كـ `APP_GUARD`؛ `@Public()` للـ
    routes العامة فقط؛ إزالة decorators اليدوية؛ اختبار DiscoveryService
    لكل routes.
-   **القبول:** controller تجريبي بلا decorator يعطي 401؛ الاختبار يكتشف
    أي route غير محمي وغير Public.
-   **Commit/Test:** TBD.

### API-03 --- Defaults وقوة أسرار API والدور المتوقع

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المنجز:** Hardening report يثبت حد `PUBLIC_ID_SECRET` الأدنى 32
    bytes ورفض placeholders واختبارات config.
-   **المتبقي:** مراجعة default `NODE_ENV`، قوة `DEV_AUTH_TOKEN`،
    واستبدال `app_sample` الحرفي بمتغير role متوقع عند الحاجة.
-   **القبول:** التشغيل دون NODE_ENV آمن؛ bypass مرفوض في production؛
    الأسرار بطول مناسب؛ role configurable ومختبر.
-   **Commit/Test:** TBD.

### API-04 --- HTTP hardening وHealth endpoints

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** ضوابط Helmet/CORS/Rate Limiting/body
    limit/validation/health endpoints ناقصة وفق المراجعة.
-   **المتبقي:** تطبيقها وفق إعدادات deployment.
-   **القبول:** Supertest يغطي CORS allowlist، rate limits، body limit،
    params validation، live/ready endpoints.
-   **Commit/Test:** TBD.

### API-05 --- Error Response وi18n

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** mapping status codes ومفاتيح i18n وبنية payload غير
    متسقة، مع احتمال كشف details.
-   **المتبقي:** توحيد `{ code, message_key, details, correlation_id }`؛
    إضافة المفاتيح ar/en؛ mapping صحيح؛ whitelist للتفاصيل.
-   **القبول:** كل messageKey مستخدم موجود؛ 401/403/413/429/5xx لها
    مفاتيح صحيحة؛ 403 لا تكشف targetTenant.
-   **Commit/Test:** TBD.

### API-06 --- تضخم Audit من Cross-Tenant attempts

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** تخزين attempted_public_id خاماً دون حد طول أو rate
    limit.
-   **المتبقي:** اقتطاعه أو تخزين hash، وتجميع/تحديد تكرار المحاولات.
-   **القبول:** 1000 محاولة متطابقة لا تنتج 1000 سجل؛ لا قيمة خام غير
    محدودة.
-   **Commit/Test:** TBD.

### API-07 --- معاملات واستعلامات زائدة وclient ثابت

-   **Severity:** Low \| **Status:** `OPEN`
-   **المشكلة:** معاملات متعددة لكل request وإعادة استعلام tenant code
    وقيمة client ثابتة.
-   **المتبقي:** تمرير tenant_code من context ودمج المعاملات حيث يمكن؛
    client من allowlist/مصدر موثوق.
-   **القبول:** tests تثبت عدم وجود استعلام/transaction غير لازم وأن
    client محصور.
-   **Commit/Test:** TBD.

### API-08 --- Public ID key rotation وdead code

-   **Severity:** Low \| **Status:** `OPEN`
-   **المنجز:** تقوية secret في config إلى 32 bytes.
-   **المتبقي:** مراجعة codec نفسه؛ حذف `tryDecodeAnyTenant` إن كان dead
    code؛ قرار موثق بشأن kid/key rotation.
-   **القبول:** اختبارات codec للأسرار الضعيفة وtenant binding
    وmalformed IDs ودوران المفتاح إن اعتمد.
-   **Commit/Test:** TBD.

### API-09 --- Connection Pool topology

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** pool defaults واتصالات worker قد تتجاوز topology وحدود
    الدور.
-   **المتبقي:** توحيد defaults مع topology وحساب كل
    API/worker/consumer/audit connections؛ جعل gate يقرأ defaults
    الفعلية.
-   **القبول:** رفع pool max بما يتجاوز الحد يجعل gate يفشل.
-   **Commit/Test:** TBD.

------------------------------------------------------------------------

## C. Messaging

### MSG-01 --- undefined يلغي Consumer defaults

-   **Severity:** High \| **Status:** `OPEN`
-   **المشكلة:** spread لإعدادات تحتوي undefined قد يلغي
    batchSize/pollIntervalMs/maxAttempts الافتراضية.
-   **المتبقي:** حذف المفاتيح undefined أو استخدام `??`؛ تفعيل
    `exactOptionalPropertyTypes` ومعالجة أخطاء التفعيل.
-   **القبول:** التسجيل دون إعدادات يعطي فعلياً 50 / 500ms / 10.
-   **Commit/Test:** TBD.

### MSG-02 --- Pool/Client error handling وإعادة الاتصال

-   **Severity:** High \| **Status:** `OPEN`
-   **المنجز:** Hardening أضاف interruptible backoff وfatal consumer
    state وdegraded health واختبارات lifecycle. التقرير يذكر أن
    reconnect path لم يتغير.
-   **المتبقي:** error listeners لكل Pool/Client؛ idle socket failure؛
    reconnect حقيقي للـ Consumer؛ shutdown منظم.
-   **القبول:** `pg_terminate_backend` لاتصال idle لا يسقط العملية؛
    consumer يعيد الاتصال ويعالج الدفعة التالية؛ اختبارات pool errors.
-   **مهم:** ConsumerHealth لا يغلق pool reconnect.
-   **Commit/Test:** TBD.

### MSG-03 --- dlq_skip يترك Aggregate عالقاً

-   **Severity:** High \| **Status:** `OPEN`
-   **المشكلة:** skip يسجل السبب ولا يثبت sequence المتخطاة في
    inbox/applied sequence؛ قد تبقى الأحداث اللاحقة parked.
-   **المتبقي:** حسم معنى skip ثم تسجيل sequence المتخطاة وتحرير
    followers ضمن transaction واحدة.
-   **القبول:** بعد skip يُعالج الحدث التالي لنفس aggregate ولا يبقى
    parked.
-   **القرار:** موافقة المالك مطلوبة.
-   **Commit/Test:** TBD.

### MSG-04 --- Backoff غير مستخدم/غير مكتمل

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المنجز:** Hardening report يذكر استخدام `backoffDelayMs` وإضافة
    اختبارات lifecycle/retry.
-   **المتبقي:** التحقق من backoff لمحاولات الحدث، وعدم استهلاك
    المحاولات بسرعة أثناء outage، واستمرارية الجدولة عبر restart إن كانت
    مطلوبة.
-   **القبول:** ساعة قابلة للحقن تثبت عدم استهلاك المحاولات قبل موعدها؛
    اختبار restart.
-   **Commit/Test:** TBD.

### MSG-05 --- max_log_seq وevent_log performance

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** max(log_seq) المتكرر وترتيب القراءة دون index مناسب قد
    يؤديان إلى scans متزايدة.
-   **المتبقي:** استخدام `log_counter.last_seq` إن كان المصدر الصحيح
    وإضافة/التحقق من الفهارس.
-   **القبول:** EXPLAIN على dataset كبير يثبت خطة فعالة؛ benchmark يثبت
    عدم وجود scan غير ضروري.
-   **Commit/Test:** TBD.

### MSG-06 --- Outbox fetch starvation

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** ترتيب fetch حسب aggregate_id قد يجوع aggregates أخرى
    تحت حمل دائم.
-   **المتبقي:** ترتيب عادل مع حفظ aggregate_seq داخل كل aggregate.
-   **القبول:** اختبار حمل بمعدلات غير متساوية يثبت عدم التجويع وصحة
    الترتيب.
-   **Commit/Test:** TBD.

### MSG-07 --- Relay Lease identity/release/backoff

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** owner قد يتكرر بين containers؛ release lease عند
    الإيقاف غير مضمون؛ backoff ومسارات dead code تحتاج معالجة.
-   **المتبقي:** owner فريد، release في close، حذف dead code،
    exponential backoff.
-   **القبول:** relay ثانٍ يحصل على lease فور إغلاق الأول؛ اختبار
    replicas.
-   **Commit/Test:** TBD.

### MSG-08 --- Platform Messaging مرتبط بـ Sample

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** SQL داخل platform يشير إلى `sample.*` ويعتمد على
    context global.
-   **المتبقي:** تمرير schema/context dependencies صراحة وإزالة sample
    literals.
-   **القبول:** boundary rule يمنع `sample.` داخل `libs/platform/**`؛
    اختبار module آخر.
-   **Commit/Test:** TBD.

### MSG-09 --- غياب Retention Policy

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** نمو غير محدود محتمل لجداول
    outbox/event_dedup/event_log/inbox/dead_letter/idempotency.
-   **المتبقي:** مدد احتفاظ معتمدة، cleanup/partition archival آمن،
    audit لعمليات الحذف.
-   **القبول:** سياسة مكتوبة وموافق عليها؛ لا حذف لبيانات يحتاجها
    consumer متأخر؛ لا حذف لـ audit.\* ضمن هذه السياسة.
-   **القرار:** موافقة المالك على المدد مطلوبة.
-   **Commit/Test:** TBD.

### MSG-10 --- Schema validation وبيانات DLQ الحساسة

-   **Severity:** Low \| **Status:** `OPEN`
-   **المنجز:** Hardening report يذكر Schema Identifier Validator في
    Consumer.
-   **المتبقي:** التحقق من Relay أيضاً؛ حد نص الخطأ؛ تنقية payload حسب
    contract.
-   **القبول:** schema غير صالح يرفض في Relay وConsumer؛ error text
    محدود؛ payload redaction موثق ومختبر.
-   **Commit/Test:** TBD.

------------------------------------------------------------------------

## D. Audit

### AUD-01 --- سلسلة Audit الخاصة بـ NULL tenant

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** لا يثبت أن AuditChainService يختم سلسلة OWNER ذات
    tenant_id NULL.
-   **المتبقي:** استدعاء `audit.chain_pending(NULL)` ومعالجة الأخطاء.
-   **القبول:** append بلا tenant ثم tick ينتج chain_pos
    و`verify_chain(NULL) = OK`.
-   **Commit/Test:** TBD.

### AUD-02 --- الفرق بين seq وchain_pos

-   **Severity:** Low \| **Status:** `OPEN`
-   **المشكلة:** ترتيب الختم قد يختلف عن seq بسبب توقيت commit.
-   **المتبقي:** توثيق أن chain_pos هو ترتيب السلسلة وإضافة اختبار
    concurrent commits.
-   **القبول:** التحقق يعتمد chain_pos فقط والتوثيق واضح.
-   **Commit/Test:** TBD.

### AUD-03 --- Audit Break-Glass

-   **Severity:** Low \| **Status:** `OPEN`
-   **المشكلة:** حماية DROP قد تعيق صيانة schema ولا يوجد مسار موثق
    للتغيير الآمن.
-   **المتبقي:** runbook لتعطيل الحماية بسوبر يوزر وفق إجراء مضبوط ثم
    إعادة تفعيلها، مع سياسة أرشفة.
-   **القبول:** مراجعة runbook أمنياً وتوثيق التسجيل والموافقة وإعادة
    التفعيل.
-   **Commit/Test:** TBD.

------------------------------------------------------------------------

## E. Kernel & Shared Libraries

### KRN-01 --- إرجاع اتصال مكسور إلى Pool بعد فشل Rollback

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** فشل ROLLBACK قد يعيد client تالفاً إلى pool عبر release
    عادي.
-   **المتبقي:** تتبع rollback failure واستخدام `client.release(err)`
    عند تلف الاتصال.
-   **القبول:** اختبار client وهمي يثبت تدمير الاتصال وعدم إعادته إلى
    pool.
-   **الملفات:** `tenant-database.ts`, `relay.ts`,
    `audit-chain.service.ts`.
-   **Commit/Test:** TBD.

### KRN-02 --- Idempotency hash لا يميز method/route

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المنجز:** Hardening أصلح DI في IdempotencyInterceptor وأبلغ عن 9
    اختبارات HTTP و2 DI tests. كما يذكر عدم وجود production write route
    حالياً.
-   **المتبقي:** إثبات أن hash يشمل method وroute template وcanonical
    body؛ نمط/طول Idempotency-Key؛ error key الصحيح.
-   **القبول:** نفس المفتاح والجسم على route آخر ينتج conflict؛ المفتاح
    الضخم/غير الصالح يرفض؛ replay لنفس العملية صحيح.
-   **مهم:** إصلاح DI وحده لا يغلق KRN-02.
-   **Commit/Test:** TBD.

### KRN-03 --- Logger service name وRedaction

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** service option قد لا يظهر؛ أسماء UMS/UCS غير متسقة؛
    redaction لا يغطي كل الأسرار.
-   **المتبقي:** إصلاح service label، توحيد naming بعد قرار المالك،
    وتوسيع redaction لـ
    authorization/secret/connectionString/databaseUrl/x-api-key.
-   **القبول:** اختبار logger لا يجد القيم الحساسة ويثبت service name
    الصحيح.
-   **Commit/Test:** TBD.

### KRN-04 --- ULID وUUIDv7

-   **Severity:** Low \| **Status:** `OPEN`
-   **المشكلة:** helper باسم ULID قد لا يكون معيارياً، وUUID helpers لا
    تتحقق من جميع قواعد الصيغة/الترتيب.
-   **المتبقي:** استخدام ULID library فعلياً أو تغيير الاسم؛ تصحيح
    uuidv7Time وUUID validation؛ حسم monotonicity.
-   **القبول:** اختبارات مطابقة للمواصفات ورفض malformed UUID.
-   **Commit/Test:** TBD.

### KRN-05 --- Money precision

-   **Severity:** Low \| **Status:** `OPEN`
-   **المشكلة:** ادعاء exact لا يتطابق بالضرورة مع Decimal
    precision/rounding الافتراضي.
-   **المتبقي:** Decimal.clone بإعداد واضح أو توثيق القيود بدقة.
-   **القبول:** اختبارات أرقام طويلة وrounding؛ التوثيق يطابق السلوك.
-   **Commit/Test:** TBD.

------------------------------------------------------------------------

## F. Migrations & Tooling

### MIG-01 --- اسم قاعدة البيانات حرفي

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** migration تفترض اسم `ucs` رغم أن config يسمح باسم آخر.
-   **المتبقي:** grants ديناميكية آمنة حسب DB_NAME أو فرض الاسم صراحة في
    config.
-   **القبول:** قاعدة باسم آخر تنجح أو يرفضها config برسالة واضحة قبل
    migrations.
-   **Commit/Test:** TBD.

### MIG-02 --- Checksum لا يقارن ولا Advisory Lock

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** checksum مخزن دون مقارنة لاحقة، ولا قفل يمنع migration
    runners متزامنين.
-   **المتبقي:** مقارنة checksum، advisory lock يغطي كل المراحل، توثيق
    ترتيب superuser.
-   **القبول:** تعديل migration مطبقة يفشل runner؛ تشغيلان متزامنان لا
    يتداخلان.
-   **Commit/Test:** TBD.

### MIG-03 --- Test DB helper يعيد تنفيذ Tenant transaction logic

-   **Severity:** Low \| **Status:** `OPEN`
-   **المشكلة:** test helper يكرر منطق withTenantTx بدل استخدام
    TenantDatabase الحقيقي/primitive مشترك.
-   **المتبقي:** إزالة duplication وجعل الاختبارات تستخدم المسار
    الحقيقي.
-   **القبول:** integration tests تستخدم implementation kernel الحقيقي.
-   **Commit/Test:** TBD.

### MIG-04 --- Non-Transactional migrations

-   **Severity:** Low \| **Status:** `OPEN`
-   **المشكلة:** كل migrations داخل transaction؛ لا مسار لأوامر مثل
    CREATE INDEX CONCURRENTLY.
-   **المتبقي:** دعم nontx migrations مع lock/checksum/failure recovery.
-   **القبول:** migration تجريبية non-tx تنفذ بأمان؛ runbook يشرح
    الاستعادة.
-   **Commit/Test:** TBD.

------------------------------------------------------------------------

## G. CI, Quality Gates & Agent Configuration

### CI-01 --- RLS gate لا يغطي كل الجداول والسياسات

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** partitioned parents/schemas والسياسات قد لا تُفحص
    بالكامل، وقد تمر policy مثل USING(true).
-   **المتبقي:** فحص ordinary/partitioned tables وFORCE RLS ومحتوى
    policy والاستثناءات الموثقة.
-   **القبول:** fixtures بلا RLS أو FORCE أو policy صحيحة أو partitioned
    parent بلا حماية تُكتشف.
-   **Commit/Test:** TBD.

### CI-02 --- EXECUTE allowlist مكررة وSearch Path

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المنجز:** Hardening شدد `hasSafeSearchPath()` لفرض pg_temp أخيراً،
    وأضاف فحص CREATE على public واختبارات k15.
-   **المتبقي:** مصدر واحد لـ EXPECTED_EXECUTE مشترك بين gate والاختبار؛
    مراجعة أن allowlist لا تقنن SEC-01/02؛ unit tests للـ gate.
-   **القبول:** تعديل allowlist بمكان واحد يؤثر على gate والاختبار؛ لا
    grants غير مبررة.
-   **Commit/Test:** TBD.

### CI-03 --- ESLint وقواعد Promise/Money

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** ESLint 8 وقواعد async ناقصة وقاعدة money معرضة لأخطاء
    false positives/negatives.
-   **المتبقي:** قرار الترقية، تفعيل
    no-floating-promises/no-misused-promises، تحسين RuleTester.
-   **القبول:** rule لا تبلغ على feedback/elevation وتبلغ على amount +=
    x؛ lint يكتشف floating promises.
-   **Commit/Test:** TBD.

### CI-04 --- GitHub Actions security وغياب CI evidence

-   **Severity:** Medium \| **Status:** `OPEN`
-   **ما يذكره Hardening:** workflow تمت مراجعته،
    و`permissions: contents: read` موجودة، ولا secrets مستخدمة، لكن
    GitHub CI execution لم تتم مشاهدته.
-   **المتبقي:** التحقق من SHA pinning وtimeouts/concurrency وsecurity
    scanning/Dependabot وفق السياسة؛ الحصول على GitHub Actions run ناجح
    فعلياً.
-   **القبول:** رابط run ناجح على commit الإصلاح، مع إثبات الضوابط
    المطلوبة.
-   **Commit/Evidence:** TBD.

### CI-05 --- Build/workspaces/production start

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** package metadata/workspaces/paths وطريقة تشغيل الإنتاج
    قد لا تمثل build/deploy workflow مكتمل.
-   **المتبقي:** حسم workspaces، build إلى artifacts، start API/worker
    من JS المبني، مراجعة dependencies والمسارات.
-   **القبول:** clean install ثم build ثم تشغيل دون tsx runtime؛ لا
    paths مكسورة.
-   **Commit/Test:** TBD.

### CI-06 --- صلاحيات OpenCode واسعة

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** bash/edit/webfetch permissions قد تسمح بأوامر واسعة أو
    destructive دون موافقة.
-   **المتبقي:** سياسة allowlist/ask/deny، حماية migrations وCI files،
    وتحديث config gate ليفحص الأثر.
-   **القبول:** الأوامر destructive/network-to-shell تتطلب موافقة؛
    المسارات الحساسة محمية؛ tests تثبت ذلك.
-   **القرار:** موافقة المالك مطلوبة لأنها تغير استقلالية الوكيل.
-   **Commit/Test:** TBD.

------------------------------------------------------------------------

## H. Repository Hygiene

### REPO-01 --- ملفات مكررة ومؤقتة وتوثيق متضارب

-   **Severity:** Low \| **Status:** `OPEN` حتى ربط التنفيذ بcommit
    والتحقق من كامل معيار القبول
-   **المنجز:** تقرير Hardening يوثق إزالة `Ai/UCS-Project-main/`
    و`session-ses_e149.md` و`env-fix.md` و`apps/.gitkeep` بعد التحقق من
    عدم فقد محتوى فريد؛ وتحديث README وcontext maps.
-   **المتبقي:** التأكد من وجود تقرير المراجعة الأصلي في `docs/where_we_are/others/audits/`؛
    معالجة مرجع `docs/kernel-guide.md` المفقود (إنشاء أو إزالة المرجع)؛
    مراجعة Known Issues وREADME؛ تسجيل commit.
-   **القبول:** لا نسخ مكررة/ملفات جلسات غير مقصودة؛ التوثيق يطابق الكود
    والاختبارات؛ Known Issues واضحة؛ كل المسارات المشار إليها موجودة أو
    أزيلت الإشارة إليها.
-   **Commit/Test:** TBD.

------------------------------------------------------------------------

## I. Test Coverage

### TST-01 --- فجوات الاختبارات الحرجة

-   **Severity:** Medium \| **Status:** `OPEN`
-   **المشكلة:** فجوات في prototype keys، exception filter، audit chain،
    relay/periodic loop، undefined consumer config، pool disconnect،
    rollback failure، DLQ skip followers، partition race/guard، وCI gate
    unit tests.
-   **المنجز:** Hardening report يذكر 379 tests عبر 31 files، مع
    اختبارات role enforcement وsecret strength وbackground authority
    وSECURITY DEFINER وConsumer lifecycle وTimer semantics وHTTP
    idempotency DI.
-   **المتبقي:** ربط كل ID باختبار قبول مباشر وإضافة اختبارات الفجوات
    المتبقية. عدد الاختبارات وحده لا يثبت التغطية.
-   **القبول:** لكل ID اختبار واحد على الأقل؛ اختبارات DB تستخدم الأدوار
    الحقيقية حيث يلزم؛ لا يُعتمد سلوك غير آمن كمعيار نجاح؛ نتائج التغطية
    موثقة.
-   **Commit/Test:** مصفوفة ID → test file/test name مطلوبة.

------------------------------------------------------------------------

## 5. قرارات المالك المطلوبة

لا ينفذ الوكيل البنود التالية قبل تسجيل قرار صريح:

  -----------------------------------------------------------------------
  القرار                  IDs                     المطلوب
  ----------------------- ----------------------- -----------------------
  فصل أدوار DB            SEC-01/02/03            قبول التصميم المقترح أو
                                                  اعتماد بديل متوافق مع
                                                  SAD §10.4

  نقل AA/BB إلى seeds     SEC-08                  الموافقة على نقل بيانات
                                                  الاختبار وخطة قواعد
                                                  البيانات القائمة

  دلالة DLQ Skip          MSG-03                  تحديد السلوك بعد تخطي
                                                  الحدث وكيفية تحرير
                                                  followers

  Retention               MSG-09                  اعتماد مدد الاحتفاظ لكل
                                                  جدول

  صلاحيات OpenCode        CI-06                   اعتماد سياسة
                                                  ask/allow/deny

  Timer recurrence        K-12 / ADR              حسم replay-all أو سياسة
                                                  أخرى؛ ADR الحالي
                                                  proposed

  تسمية UMS/UCS           KRN-03 / CI-05          تأكيد الاسم الرسمي قبل
                                                  توحيد metadata
  -----------------------------------------------------------------------

سجل كل قرار في ADR/وثيقة مناسبة، مع التاريخ وصاحب القرار والمخاطر
المقبولة.

------------------------------------------------------------------------

## 6. ترتيب التنفيذ المقترح

### Wave 0 --- Baseline

1.  تثبيت branch/commit والـ working tree.
2.  وضع تقرير المراجعة الأصلي في `docs/where_we_are/others/audits/review-2026-11-18.md`.
3.  مراجعة هذا Tracker وتأكيد الحالات.
4.  تشغيل كل gates والاختبارات وتسجيل baseline.
5.  إعادة إنتاج نتائج Hardening المهمة قبل أي تعديل.

### Wave 1 --- Security

1.  API-01 ثم API-02.
2.  SEC-01 + SEC-02 + SEC-03 بعد قرار المالك.
3.  SEC-04.
4.  SEC-05 static guard.
5.  اختبارات صلاحيات فعلية بأدوار PostgreSQL.

### Wave 2 --- Messaging & Reliability

1.  MSG-01.
2.  MSG-02.
3.  KRN-01.
4.  MSG-03 بعد القرار.
5.  MSG-04 إلى MSG-07.
6.  AUD-01.
7.  KRN-02.

### Wave 3 --- API/Kernel/DB Hardening

API-03...API-09، KRN-03...KRN-05، SEC-06/08/09، MSG-08/09/10، MIG-01/02.

### Wave 4 --- Gates, Tests & Documentation

CI-01...CI-06، MIG-03/04، AUD-02/03، TST-01، REPO-01، ثم تحديث
traceability وREADME.

### شرط الانتقال إلى Phase 1

-   إغلاق كل البنود عالية الخطورة أو تأجيلها بقرار مالك موثق ومقبول
    المخاطر.
-   إغلاق البنود المتوسطة اللازمة لسلامة Kernel أو توثيق تأجيلها.
-   نجاح `npm run check` و`npm run test:integration`
    و`npm run demo:phase0`.
-   GitHub Actions run ناجح على commit نهائي.
-   حسم فجوات Phase 0 المستقلة، ومنها K-11 client/OpenAPI generation
    وقرار Timer recurrence.
-   اتساق README وtraceability وهذا Tracker.

------------------------------------------------------------------------

## 7. مصفوفة Gates

لا تكتب PASS دون ناتج فعلي وتاريخ وcommit. استخدم أسماء scripts الموجودة
فعلياً في package.json.

  -----------------------------------------------------------------------------------------
  الأمر                          الاستخدام              آخر نتيجة         التاريخ/Commit
  ------------------------------ ---------------------- ----------------- -----------------
  `npm run typecheck`            تغييرات TypeScript     NOT RECORDED      TBD

  `npm run lint`                 تغييرات                NOT RECORDED      TBD
                                 TypeScript/config                        

  `npm run check:boundaries`     تغييرات المعمارية      NOT RECORDED      TBD

  `npm run check:grants`         DB                     NOT RECORDED      TBD
                                 privileges/functions                     

  `npm run check:rls`            RLS/schema             NOT RECORDED      TBD

  `npm run check:pools`          pool/config/topology   NOT RECORDED      TBD

  `npm run check:traceability`   K-xx status            NOT RECORDED      TBD

  `npm run check:agent-config`   OpenCode config        NOT RECORDED      TBD

  `npm test` / unit tests        كل مجموعة إصلاح        NOT RECORDED      TBD

  `npm run db:template`          SQL/migrations         NOT RECORDED      TBD

  `npm run test:integration`     DB/API/worker          NOT RECORDED      TBD

  `npm run demo:phase0`          جاهزية Phase 0         NOT RECORDED      TBD

  GitHub Actions CI              الإغلاق النهائي        NOT OBSERVED IN   TBD
                                                        HARDENING REPORT  
  -----------------------------------------------------------------------------------------

------------------------------------------------------------------------

## 8. سجل commits والأدلة

أضف hash واسم الاختبار والـ gate لكل بند. القيم أدناه تعكس التقييم
التأسيسي وليست بديلاً عن التحقق الجديد.

  ---------------------------------------------------------------------------
  ID                Status            Commit            Test/Evidence
  ----------------- ----------------- ----------------- ---------------------
  SEC-01            OPEN              TBD               صلاحيات cross-tenant
                                                        غير مغلقة

  SEC-02            OPEN              TBD               فصل الأدوار/دوال DLQ
                                                        غير مثبت

  SEC-03            OPEN              TBD               DML least privilege
                                                        غير مثبت

  SEC-04            OPEN              TBD               قيود audit.append غير
                                                        مثبتة

  SEC-05            OPEN              TBD               threat model موجود؛
                                                        static guard مطلوب

  SEC-06            OPEN              TBD               partition guard/race
                                                        غير مثبت

  SEC-07            OPEN (scoped fix  TBD               0009 + k15 +
                    reported)                           check:grants؛ أعد
                                                        التشغيل

  SEC-08            OPEN              TBD               قرار المالك مطلوب

  SEC-09            OPEN (validation  TBD               تحقق من regex مقابل
                    reported)                           allowlist واختبر

  API-01            OPEN              TBD               prototype-key tests
                                                        مطلوبة

  API-02            OPEN              TBD               global
                                                        guard/discovery test
                                                        مطلوب

  API-03            OPEN (partial)    TBD               secret strength موثق؛
                                                        بقية config مطلوبة

  API-04            OPEN              TBD               Supertest مطلوب

  API-05            OPEN              TBD               exception/i18n tests
                                                        مطلوبة

  API-06            OPEN              TBD               audit flood test
                                                        مطلوب

  API-07            OPEN              TBD               transaction/query
                                                        tests مطلوبة

  API-08            OPEN              TBD               codec tests/key
                                                        rotation decision

  API-09            OPEN              TBD               pool topology gate
                                                        مطلوب

  MSG-01            OPEN              TBD               undefined defaults
                                                        test مطلوب

  MSG-02            OPEN (partial)    TBD               lifecycle tests
                                                        موجودة؛ pool
                                                        reconnect غير مثبت

  MSG-03            OPEN              TBD               قرار المالك +
                                                        follower test

  MSG-04            OPEN (partial)    TBD               backoff tests؛
                                                        persistence/restart
                                                        review

  MSG-05            OPEN              TBD               EXPLAIN/performance
                                                        test

  MSG-06            OPEN              TBD               starvation/load test

  MSG-07            OPEN              TBD               lease/failover test

  MSG-08            OPEN              TBD               boundary test

  MSG-09            OPEN              TBD               retention decision +
                                                        tests

  MSG-10            OPEN (partial)    TBD               Consumer validator؛
                                                        Relay/redaction مطلوب

  AUD-01            OPEN              TBD               owner chain test

  AUD-02            OPEN              TBD               concurrent
                                                        seq/chain_pos test

  AUD-03            OPEN              TBD               break-glass runbook

  KRN-01            OPEN              TBD               rollback failure test

  KRN-02            OPEN (partial)    TBD               DI fixed;
                                                        fingerprint/key tests
                                                        required

  KRN-03            OPEN              TBD               logger/redaction test

  KRN-04            OPEN              TBD               ULID/UUID spec tests

  KRN-05            OPEN              TBD               precision/rounding
                                                        tests

  MIG-01            OPEN              TBD               alternate DB name
                                                        test

  MIG-02            OPEN              TBD               checksum/parallel
                                                        runner tests

  MIG-03            OPEN              TBD               real TenantDatabase
                                                        test

  MIG-04            OPEN              TBD               non-tx migration test

  CI-01             OPEN              TBD               bad RLS fixture tests

  CI-02             OPEN (partial)    TBD               search_path improved;
                                                        allowlist dedupe
                                                        pending

  CI-03             OPEN              TBD               RuleTester + promise
                                                        lint

  CI-04             OPEN              TBD               workflow reviewed;
                                                        GitHub run absent

  CI-05             OPEN              TBD               build/start tests

  CI-06             OPEN              TBD               owner decision +
                                                        config tests

  REPO-01           OPEN (cleanup     TBD               git evidence and docs
                    reported)                           review

  TST-01            OPEN              TBD               ID-to-test matrix
                                                        required
  ---------------------------------------------------------------------------

------------------------------------------------------------------------

## 9. سجل قرارات وتأجيلات

لا يتحول أي بند إلى `DEFERRED` لمجرد صعوبة تنفيذه. يجب تسجيل القرار
بالنص، وصاحب القرار، والتاريخ، والسبب، والمخاطر المقبولة، وأثره على
Phase 1/Production، وشرط إعادة الفتح.

  -----------------------------------------------------------------------
  ID          القرار      صاحب القرار التاريخ     المخاطر     شرط إعادة
                                                  المقبولة    الفتح
  ----------- ----------- ----------- ----------- ----------- -----------
  ---         لا توجد     ---         ---         ---         ---
              قرارات                                          
              مسجلة بعد                                       

  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 10. تعليمات الوكيل

قبل أي remediation:

1.  اقرأ هذا الملف كاملاً والقسم المقابل من تقرير المراجعة الأصلي.
2.  اقرأ تقرير Hardening لتجنب تكرار إصلاح منفذ.
3.  افحص الكود والـ migrations والاختبارات الحالية؛ لا تعتمد على الحالة
    المكتوبة وحدها.
4.  اختر ID واحداً أو مجموعة مترابطة.
5.  إذا كان قرار المالك مطلوباً فتوقف واسأل.
6.  اكتب اختباراً يثبت المشكلة قبل الإصلاح حيثما أمكن.
7.  نفذ أقل تغيير آمن يحقق معيار القبول.
8.  شغّل الاختبارات والـ gates المناسبة.
9.  أنشئ commit واضحاً.
10. حدّث الحالة والـ commit والاختبار والدليل في هذا الملف.
11. حدّث `docs/traceability.json` وREADME عند تغير K-xx أو جاهزية Phase
    0.
12. لا تعلن اكتمال مجموعة مع بقاء معيار قبول غير مثبت.

### قالب تحديث بند

``` md
- Status: FIXED_VERIFIED
- Commit: `<hash>`
- Tests:
  - `<test file>` — `<test name>`
- Gates:
  - `<command>` — PASS
- Evidence: <what was observed>
- Remaining: None
- Verified on: YYYY-MM-DD
```

إذا بقي أي جزء، احتفظ بالحالة `OPEN`.

------------------------------------------------------------------------

## 11. تعريف اكتمال Remediation

لا تعتبر مراجعة Phase 0 مغلقة إلا عندما:

1.  لكل ID من الـ48 حالة واضحة.
2.  كل `FIXED_VERIFIED` مرتبط بـ commit واختبار ودليل.
3.  كل `DEFERRED` مرتبط بقرار مالك ومخاطر مقبولة.
4.  لا توجد مشكلة عالية الخطورة مفتوحة بلا قرار صريح.
5.  لا توجد migrations قديمة معدلة.
6.  لا يوجد gate ضعيف أو اختبار معطل لتمرير إصلاح.
7.  كل gates والاختبارات المطلوبة ناجحة على commit واحد.
8.  GitHub Actions run ناجح على نفس commit.
9.  README وtraceability وهذا Tracker متسقة.
10. فجوات Phase 0 المستقلة، ومنها K-11، موضحة ولا يُدعى إغلاقها دون
    تنفيذ.

**الحكم عند إنشاء هذا السجل: Remediation غير مكتمل، ولا ينبغي إعلان
الجاهزية للانتقال إلى Phase 1 اعتماداً على تقرير Hardening وحده.**

------------------------------------------------------------------------

## 12. سجل التحديثات

  -----------------------------------------------------------------------
  التاريخ                 التغيير                 المسؤول
  ----------------------- ----------------------- -----------------------
  2026-11-19              إنشاء السجل المركزي     Initial tracker
                          الأولي وربط بنود        
                          المراجعة بتقرير         
                          Hardening               

  -----------------------------------------------------------------------
