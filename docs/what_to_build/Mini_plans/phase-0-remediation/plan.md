# خطة الإصلاح والترحيل المعماري — UCS/UMS → SAD v3.2 (حتى نهاية Phase 0)

| البند | القيمة |
|---|---|
| تاريخ الخطة | 2026-12-04 |
| المستودع | `cyborg1101/UCS-Project` — فرع `main` |
| الحالة المفحوصة | commit `ba928ad` (شجرة العمل نظيفة) |
| المرجع الملزم (الهدف) | `SAD_v3.2.md` |
| مصدر الحالة الفعلية | المستودع المرفق فقط |
| طبيعة الوثيقة | **خطة تنفيذ معتمدة (v1.1).** الحالة الأصلية كانت "خطة فقط"؛ هذا التعديل يفعّل التنفيذ بعد تفويض المالك بتاريخ 2026-12-04 (انظر §0) |
| خارج النطاق ولم يُستعمل | `SAD_v2-2.md` و`opencode-phase0-hardening-and-repo-cleanup.md` (مرفقان لكن لم يُقرآ) |

## 0. بروتوكول التنفيذ للوكلاء (يُقرأ أولاً، ويُلزم كل وكيل)

**التفويض.** أعلن المالك بتاريخ 2026-12-04 أن كل محجبات بدء التنفيذ قد حُلّت، وأمر بتنفيذ Phase 0 فوراً. يُعامَل هذا التفويض كإقرار للبنود DEC-01 وDEC-02 وDEC-04 وDEC-17 وG0-ENTRY، **لكن بلا قيم محددة لكل قرار**. لذلك:

1. **القيمة العاملة (working value)** لكل DEC هي الخيار المسمّى "المقترح" في §9.2 أو الخيار الذي يحفظ المعرفة (مثلاً DEC-04 = الحجر في `legacy/`، لا الحذف). تُسجَّل في `docs/where_we_are/others/decisions/phase0-decisions-log.md` بعلامة `PENDING-CONFIRM` حتى يؤكدها المالك كتابةً.
2. **لا يتوقف الوكيل عند قرار غير محسوم.** إن وُجد DEC بلا قيمة، يُسجَّل بقيمته العاملة ويُكمَل العمل. التوقف مسموح **فقط** عند: (أ) حاجة إلى صلاحية خارج المستودع (مثل دفع GitHub إن رفض المصادقة)، أو (ب) تعارض مباشر مع نص SAD v3.2 لا يمكن حله بقرار عامل، أو (ج) الوصول إلى G0-EXIT.
3. **أدوات مفقودة ليست عائقاً.** إن كانت أداة مفقودة (cargo، pnpm، flutter، docker) يُحاول الوكيل تثبيتها أولاً من مصدرها الرسمي. إن تعذر التثبيت، يُسجَّل المعيار "غير متحقَّق" بسببه ويُكمَل ما لا يعتمد عليه.
4. **لا تُخفَّض البوابات** لتسريع الإنجاز (R-07)، ولا يُحتسب هيكل فارغ دليلاً (MP-03).
5. **الدفع.** يُدفع كل commit بعد اجتياز المعايير المرتبطة به. إن فشل الدفع بسبب الصلاحيات، يُسجَّل في `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` ويُكمَل العمل محلياً؛ لا force-push أبداً.
   - **رفض «المالك فقط» (owner-only):** إن ردّ `setup_github_environment` بأن عمليات GitHub للمالك فقط، فهذا **إذن خارجي** (التوقف المسموح (أ))، لا يُعاد المحاولة ولا يُستخدم أي بديل. يُسجَّل في `docs/where_we_are/in_building/phase-0-remediation/execution_log.md` (البند P-1) مع قائمة الالتزامات غير المدفوعة، ويُكمَل العمل محلياً حتى حدود الإمكان. وعند رفع الإذن يُدفع `origin main` دون force-push.

**الحالة المسجّلة في التعديل الحالي (v1.1):**

| المهمة | الحالة | الدليل |
|---|---|---|
| BAS-01 (K09-T04 / E-08) | **منجزة** | السبب الجذري موثّق في §0.1؛ 20/20 تشغيلاً ناجحاً لمجموعة K09 |
| بقية M0..M8 | لم تُنفَّذ بعد | تُحدَّث في `g0-exit-report.md` مع كل مرحلة |

### 0.1 تشخيص E-08 (BAS-01)

- **الأعراض:** فشل `K09-T04` في 3 من 20 تشغيلاً متتالياً للمجموعة الفرعية `-t K09` (التشغيلات 12 و16 و17)، عند التوكيد `lost-lock` المتوقع 1 والمستلم 0.
- **الدليل:** أُضيف تسجيل مؤقت لنتيجتي المستهلكين. في 25 تشغيلاً ناجحاً كانت النتيجة `[processed, lost-lock]`. في 5 تشغيلات فاشلة من 30 كانت `[processed, idle]`.
- **السبب الجذري:** خطأ في الاختبار، لا في المستهلك. يتسابق الاستدعاءان `pollOnce()` على الاشتراك نفسه. إن أنهى المستهلك الأول الدفعة وأُودع (commit) وحرّر القفل قبل أن يطلب الثاني القفل، يرى الثاني المؤشر متقدماً فيُرجع `idle`. هذا سلوك E-08 الصحيح: معالجة واحدة فقط، لكن التوكيد كان يفترض `lost-lock` حصراً.
- **الإصلاح:** التوكيد يقبل `lost-lock` أو `idle` للمستهلك الخاسر مع بقاء الثابت (تأثير واحد). أُضيف اختبار حتمي `a replica that finds the batch lock held reports lost-lock` يمسك القفل يدوياً عبر `pg_advisory_lock` ويتحقق من `lost-lock` دون أي أثر.
- **ممنوع:** زيادة مهلة أو إعادة محاولة (retry) لإخفاء الفشل (R-01).

### 0.2 قواعد إضافية للتحقق

- أي معيار يشترط N تشغيلاً متتالياً يُنفَّذ بالعدد كاملاً ويُسجَّل الفشل إن وقع، لا يُكتفى بتشغيل واحد.
- تعديل ملفات الاختبار لأغراض التشخيص يُعاد فوراً قبل الـcommit، ويُتحقق منه بـ`git diff`.

> **قاعدة قراءة الوثيقة.** كل رقم أو ادعاء في §2 مصدره فحص مباشر للمستودع أو تشغيل فعلي لأمر ويُسمّى مصدره. ما لم يمكن التحقق منه مسجّل صراحةً في §9.6 ولم يُخمَّن. ولا تَعتبر هذه الوثيقة أن أي بند "متوافق مع SAD" إلا بعد تحقق قابل للتكرار (§8). وجود ملف هيكلي أو فارغ **ليس** دليل إنجاز.

---

## 1. Executive Summary

**الخلاصة.** المستودع الحالي نواة (kernel) مكتوبة بـ TypeScript/NestJS 11/Express/pg/Zod فوق PostgreSQL 17. هي جيدة الاختبار وفيها أمن قاعدة بيانات حقيقي (FORCE RLS، outbox/inbox/relay، سلسلة تدقيق بالتجزئة، مؤقّتات kernel). لكنها **تكنولوجيا ألغاها القرار D-02** (Node.js وNestJS وKysely وnapi-rs وgRPC) ولا تحتوي أي ملف Rust أو Dart أو Kotlin أو TSX أو pnpm أو Docker أو justfile أو Cargo. أي أن **الفجوة إلى SAD v3.2 في التقنية والبنية كاملة، وليست في الجودة**.

**القرار المعماري من الفحص: لا إعادة كتابة شاملة غير موجّهة.** الخطة تقسم الأصول إلى ثلاثة أنواع:

1. **تُحفظ كمرجع سلوكي (oracle) معزول** — كود TS في `legacy/ts-kernel/` بكامل اختباراته، ولا يُحذف قبل تكافؤ Rust (يحدث في Phase 1).
2. **تُنقل بمحتواها** — سياسات SQL (الأدوار، RLS، توابع SECURITY DEFINER، التدقيق، messaging) تُعاد تعبئتها في تخطيط `db/migrations/{_platform,<schema>}` بعد تصحيحها ومع فرق تكافؤ (equivalence diff) مقابل لقطة الأساس.
3. **تُستبدل** — NestJS/Express/Kysely/Vitest-TS/dependency-cruiser تُستبدل بما يقابلها في SAD (Rust workspace، `xtask`، nextest، ESLint boundaries).

**نطاق Phase 0 (مقترح، يتطلب موافقة — DEC-01):** إصلاح الحالة الراهنة، ثم بناء *الهيكل المُلزَم* (repository layout + Rust workspace بـ 49 عضواً + `web/` + `mobile/` + `contracts/` + `db/`) **مع بوابات الإنفاذ العاملة** (المراحل 1–8 من §23.1) وبرهان سلبي لكل بوابة (مخالفة مزروعة تفشل). **لا وظيفة نظام**، لا endpoint، لا جدول أعمال، لا شاشة.

| المقياس | القيمة |
|---|---|
| المراحل | 9 (M0–M8) |
| المهام | 63 (61 إلزامية + 2 اختيارية `OPT-01..02`) |
| معايير الخروج | 26 (EC-01..EC-26) |
| القرارات المفتوحة | 17 (DEC-01..DEC-17) |
| الفجوات | 34 (GAP-01..GAP-34) عبر 12 مجالاً |
| بنود "غير منفَّذ عمداً" | 15 (NI-01..NI-15) |

**البوابتان.** `G0-ENTRY`: يلزم قبل بدء M2 إقرار DEC-01 وDEC-02 وDEC-04 وDEC-17. M0 وM1 لا تعتمدان عليها. `G0-EXIT`: تُفتح عند اكتمال EC-01..EC-26 (§10–§11).

**أهم سبع نتائج (مع مصدرها في §2):**

1. **F-01** — اختبار `K09-T04` (E-08) غير حتمي: فشل في 2 من 4 تشغيلات. السبب الجذري **غير مشخَّص**؛ تفسير التوقيت فرضية فقط. يجب تثبيته قبل أي نقل لأن أساس المقارنة نفسه غير مستقر.
2. **F-02/F-03** — `README.md` و`AGENTS.md` يعتبران SAD v2.1 مرجعاً ملزماً (24 ملفاً، 40 إشارة "SAD §" بترقيم v2.1). تعارض سلطة مباشر مع هدف هذه الخطة.
3. **F-04** — لم يُرصد أي تشغيل CI. واجهة GitHub العامة أرجعت 404 (المستودع على الأرجح خاص). لا دليل أن `ci.yml` يعمل.
4. **F-05..F-07** — انحرافات SQL/seed/المُرحِّل عن SAD: المُرحِّل يخزّن checksum (`md5`) ولا يقارنه، ولا `lock_timeout`، وبذرة المستأجرَين AA/BB داخل `0003_tenants.sql`.
5. **SD-01** — SAD §12.2 يحدد `search_path = pg_catalog, {schema}` بلا `pg_temp`. تطبيقه حرفياً يعيد فتح ثغرة تظليل الجداول المؤقتة التي أُغلقت في المستودع (40 دالة SECURITY DEFINER بـ `search_path = {schema}, public, pg_temp`). يتطلب قراراً (DEC-13) لا تخميناً.
6. **SD-02** — SAD نفسه غير متسق: SP-01 وSP-02 وSP-07 وSP-08 وعدد من أرقام ADR (15، 21، 23، 24، 35 …) مذكورة في §22/§26/§28 وغائبة عن جدول §0.6. فحص check-doc الخاص بالـSAD (§30.6) سيفشل على وثيقته. يتطلب DEC-15.
7. **تعارض نطاق "بدء التنفيذ"** — SAD-OI-13 (توقيع BRD) يحجب "كل الأجزاء" عن بدء التنفيذ و§0.6 يضع SAD-OI-19 كذلك، والـBRD الحالي جدول توقيعه فارغ. الخطة تتعامل مع Phase 0 كعمل إصلاح/أساسات لا كتنفيذ وظيفي (DEC-01)، وإن رفض المالك هذا التفسير فلا يبدأ M2 فصاعداً (R-02).

---

## 2. Current Repository Assessment

### 2.1 الأدلة المباشرة

| الدليل | النتيجة | الطريقة |
|---|---|---|
| ملفات Rust/Dart/Kotlin/TSX/pnpm/Docker/justfile/Cargo المتتبَّعة | **صفر** | فحص شجرة git |
| ملفات yml المتتبَّعة | واحد: `.github/workflows/ci.yml` | فحص الشجرة |
| `tsc --noEmit` | exit 0 | تشغيل |
| `eslint . --rulesdir tools/eslint-rules` | exit 0 | تشغيل |
| dependency-cruiser | لا مخالفات (84 وحدة، 178 اعتماداً) | تشغيل |
| `vitest --project unit` | **159/159 ناجح** (18 ملفاً) | تشغيل |
| `vitest --project integration` | **219 ناجح، 1 فاشل** (220 في 13 ملفاً) | تشغيل |
| الفاشل | `k09-consumer.int.spec.ts` › `[K09-T04] E-08` › `serialises replicas so the batch is handled exactly once`، التوكيد عند السطر 342 (`lost-lock` المتوقع 1، المستلم 0) | تشغيل |
| إعادة تشغيل ملف K09 ثلاث مرات | فشل، نجاح، نجاح → **فشل في 2 من 4 إجمالاً** | تشغيل |
| `check:grants/rls/indexes/pools/contracts/dev-auth/agent-config/money` | كلها OK (rls: sample وkernel وaudit؛ contracts: 3؛ agents: 10) | تشغيل |
| `check:traceability` | OK مع 3 تحذيرات مقصودة (K-11، E-06، G2 جزئي) | تشغيل |
| قاعدة `ucs` الحية | 10 أدوار غير نظامية؛ مخططات platform وaudit وmessaging وkernel وsample | استعلام |
| جداول بـ FORCE RLS | 11 (sample ×8، kernel ×3) | استعلام |
| دوال SECURITY DEFINER | 40، كلها `search_path = {schema}, public, pg_temp` | استعلام |
| `audit.audit_entry` | RLS **بلا FORCE** (حماية بمشغّلات append-only) | استعلام |
| جداول `messaging.*` | بلا RLS (استثناءات موثقة) | استعلام |
| `npm ls --workspaces` | "No workspaces found" | تشغيل |
| `kysely`، `nestjs-cls` | **صفر** استيراد في الشيفرة | بحث |
| `@ucs/platform-files` | اسم مستعار في `tsconfig.json` وvitest يشير لمسار غير موجود | قراءة |
| مراجع Termux | 13 ملفاً (`opencode.json`، README ×2، `agent-environment.md`، 10 ملفات وكلاء) | بحث |
| مراجع "SAD §" بترقيم v2.1 | 40 إشارة في 24 ملفاً | بحث |

**لم يُشغَّل** (صراحةً): `demo:phase0`، `npm run api`/`worker`، أي CI، وأي شيء يحتاج cargo/pnpm/flutter/docker (غير مثبتة في بيئة الفحص).

### 2.2 جرد المكونات (على نسق SAD §0.8)

حالات §0.8: *غير موجود* / *هيكل أولي* / *منفَّذ جزئياً* / *منفَّذ ومختبَر*.

| المكوّن (SAD §0.8) | الحالة الفعلية | المسار |
|---|---|---|
| Rust workspace والوحدات الست عشرة | غير موجود | `server/` |
| Platform crates (14) | غير موجود | `server/crates/platform/` |
| تطبيقا الويب | غير موجود | `web/apps/` |
| تطبيق Flutter و`ums_native` | غير موجود | `mobile/` |
| Migrations | **منفَّذ جزئياً بتخطيط مخالف**: سلسلة مسطحة `0002..0009` + `cluster/` + `superuser/`، ومختبَرة بتكامل TS؛ لا `V{timestamp}` ولا مجلد لكل schema | `db/migrations/` |
| Contracts وvectors | **منفَّذ جزئياً بمصدر مخالف**: 3 عقود أحداث JSON مشتقة من Zod (`db/schemas-contract/`)، لا `contracts/`، لا vectors | `db/schemas-contract/` |
| Deployment | غير موجود | `deploy/` |
| CI | **هيكل أولي لم يُرصد تشغيله**: وظيفة `verify` واحدة | `.github/workflows/ci.yml` |
| Kernel TS (سياق الطلب، `withTenantTx`، outbox/inbox/relay، تدقيق، idempotency، مؤقّتات) | **منفَّذ ومختبَر** (بتقنية ملغاة) | `libs/`, `apps/`, `tools/`, `tests/` |

### 2.3 النتائج F-01..F-14

| المعرّف | النتيجة | الدليل | الفئة |
|---|---|---|---|
| F-01 | `K09-T04` (E-08) غير حتمي؛ السبب الجذري غير مشخَّص | §2.1 | إصلاح ضروري (M1) |
| F-02 | README يعلن SAD v2.1 مرجعاً؛ حالة بتاريخ 2026-11-18؛ السطر 253 ISSUE-003 "Open"، والسطر 36 "No CI run observed" | قراءة | إصلاح ضروري |
| F-03 | `AGENTS.md` §2/§3 يسمّي SAD v2.1 ملزماً؛ `.opencode/context/source-map.md` سطر 17 يقول CI "currently absent" (قديم) | قراءة | إصلاح ضروري |
| F-04 | لم يُرصد أي تشغيل CI؛ واجهة GitHub العامة 404 | طلب HTTP | إصلاح ضروري (يلزم وصول المالك) |
| F-05 | `tools/db/migrate.ts`: `md5` يُخزَّن ولا يُقارن؛ كل ملف في معاملة؛ لا `lock_timeout`؛ لا ترتيب بطابع زمني | قراءة | مخالف لـ SAD §12.9 |
| F-06 | بذرة المستأجرَين AA/BB داخل سلسلة الترحيل `0003_tenants.sql` | قراءة | مخالف لـ §12.9 (Seeds) |
| F-07 | `0003` تستعمل `USING (true)` في RLS للمستأجر (ISSUE-004)؛ و`audit.audit_entry` بلا FORCE | قراءة/استعلام | مراجعة في M4 |
| F-08 | `kysely` و`nestjs-cls` بلا استيراد؛ `workspaces` لا يحلّ؛ اسم مستعار ميت | بحث | **اختياري** (OPT-01) |
| F-09 | قواعد اختبار متبقية (~15، مثل `dbg2_6bd83271`، `ucs_k0X_*`)؛ بعضها من تشغيلي وبعضها قد يسبقه (IG-08) | استعلام | **اختياري** (OPT-02) |
| F-10 | ISSUE-024: تعارض BRD §14.3 مع خطة MVP؛ OI-07 مفتوح | issues.md | قرار (DEC-16) |
| F-11 | ISSUE-025: BRD "Draft for Approval" مقابل "Approved" (28\9\2026) وجدول توقيع §0.4 فارغ | BRD | قرار (SAD-OI-13) |
| F-12 | ISSUE-005: مالك غير superuser يعطّل trigger التدقيق؛ لا ختم خارجي | issues.md | يُرحَّل (BAS-05، DB-06) |
| F-13 | ISSUE-013/014: عرض MAC للمعرّف العام وقبول الترميز غير القانوني | issues.md + `public-id.ts` | قرار (DEC-08) |
| F-14 | تعارض SAD v2.1 مع Handoff (Valkey/Redis، 16/15 وحدة، BullMQ) — ISSUE-023 | issues.md | يُحسم بإحلال v3.2 (DEC-02) |

> **تعارض مسجَّل في المصادر (IG-09):** `public-id.ts` يستعمل MAC بطول 16 بايت بحسب قراءتي، بينما ISSUE-013 في `issues.md` يذكر 48 بت. لم يُحسم؛ يُعاد التحقق منه في DB-01/CON-03 قبل DEC-08. SAD يحدد `hmac8` = أول 8 بايت (AC-039).

### 2.4 تصنيف الأصول

| الأصل | التصنيف | القرار |
|---|---|---|
| سلوك kernel (RLS، outbox، تدقيق، idempotency، مؤقّتات) | Oracle | يُحجر في `legacy/ts-kernel/` ويُعاد تنفيذه بـ Rust في Phase 1 |
| سياسات SQL (أدوار، RLS، SECURITY DEFINER، تدقيق، messaging) | قابل للنقل | يُنقل إلى `db/migrations/_platform` بعد تصحيح وتكافؤ |
| أدوات check-* (TS) | قابلة للاستبدال | تُعاد كتابتها في `xtask` بالقيم الجديدة؛ القديمة تبقى في legacy |
| Vitest/NestJS/Express/Kysely/nestjs-cls/dependency-cruiser | يُستبدل/يُحجر | لا يدخل الشجرة الجديدة |
| `.opencode` (55 ملفاً)، AGENTS، opencode.json | يبقى في الجذر بعد تحديث | إزالة مسارات Termux وتحديث المرجع (BAS-03، DOC-04) |
| BRD وخطط التنفيذ وSAD v2.1 | وثائق | لا تُعدَّل محتوىً؛ تُنقل/تُؤرشَف مع وسم السلطة (DOC-05، DEC-03) |

### 2.5 الحكم: لا إعادة كتابة شاملة

- لا يوجد في المستودع أي مكوّن Rust/Flutter/React يمكن "ترحيله"، فالبناء الجديد من الصفر بالضرورة. لكن **المعرفة** (سياسات الأمن، حالات الاختبار، أرقام الأحجام) محفوظة وتُستعمل كـ oracle.
- لا يُحذف أي كود TS في Phase 0 (DEC-04): حذفه يفقد أساس المقارنة الوحيد قبل أن يوجد بديل Rust.
- يُصحَّح ما هو معيب (§2.3) قبل النقل حتى لا تُنسخ العيوب.

---

## 3. Architecture Gap Analysis

### 3.1 الفجوات (GAP-01..GAP-34)

| ID | المجال | الحالي (دليل) | الهدف | SAD § | مسار المستودع | المهام |
|---|---|---|---|---|---|---|
| GAP-01 | بنية المستودع | لا `server/ web/ mobile/ contracts/ deploy/ tests/load/ tools/dev tools/codegen db/seeds docs/{architecture,adr,runbooks}` | الشجرة النهائية | 10.2 | `/` | REP-03، RST-01، WEB-01، MOB-01، CON-02 |
| GAP-02 | بنية المستودع | غياب `CONTRIBUTING SECURITY LICENSE justfile .editorconfig .gitattributes .github/CODEOWNERS pull_request_template.md nightly.yml release.yml` | وجودها بمحتوى حقيقي | 10.2 | `/`, `.github/` | REP-02، ENV-01، CI-02، CI-03 |
| GAP-03 | بنية المستودع | كود TS في الجذر (`apps/ libs/ tools/ tests/ db/schemas-contract`) يتعارض مع مواقع SAD لـ `tools/ tests/ db/` | حجر legacy وتحرير المواقع | 10.2 | `apps/ libs/ tools/ tests/` | REP-01، ENF-02 |
| GAP-04 | Backend | NestJS 11/Express/pg/Zod/tsx على Node 22.23.4 | Rust (axum/sqlx/tokio) | 3.4، 7 | `apps/api`, `apps/worker` | RST-01..04 (هيكل فقط) |
| GAP-05 | Backend | تطبيقان `api` و`worker` | ثنائي واحد بـ `UMS_ROLE` (api، jobs، scheduler، relay، realtime، migrate) | 7، ADR-20 | `apps/` | RST-04 |
| GAP-06 | Backend | شكل الخطأ `{code,message,correlation_id}`؛ وحدة `sample` وحيدة وcontroller وحيد (`GET /api/v1/sample/items/:publicId`) | `problem+json` وأكواد `{MODULE}-{nnn}`؛ 16 وحدة | 10.6، 11 | `apps/api/src/errors/` | CON-02 (errors)، RST-03 |
| GAP-07 | Rust workspace | لا `Cargo.toml` | workspace بـ 49 عضواً (14 + 32 + 1 + 1 + 1) | 10.2، 10.3 | `server/` | RST-01 |
| GAP-08 | Rust workspace | 0/14 platform crate و0/32 module crate | هيكل صحيح الحدود يُترجم | 10.3 | `server/crates/` | RST-02، RST-03 |
| GAP-09 | Rust workspace | لا `bin/ums-server` ولا `xtask` ولا `tests` | جذر التركيب والأدوات | 10.2 | `server/bin`, `xtask`, `tests` | RST-04..11 |
| GAP-10 | Frontend | لا React/Vite/pnpm | `web/` بتطبيقَي `admin` و`proctor` وحزم `@ums/*` | 10.2، 10.4 | `web/` | WEB-01 |
| GAP-11 | Frontend | `no-number-money` فقط (ESLint-TS)؛ DR-W1..W3 غائبة | ESLint boundaries | 10.5 | `.eslintrc.cjs` | WEB-02 |
| GAP-12 | Mobile | لا Flutter/Dart/Kotlin | Dart pub workspace و3 حزم | 9، 10.2 | `mobile/` | MOB-01 |
| GAP-13 | Mobile | DR-M1..M3 غائبة | مسار + lint مخصص | 10.5 | — | MOB-02، MOB-03 |
| GAP-14 | قاعدة البيانات | سلسلة مسطحة `NNNN_*.sql` + `cluster/` + `superuser/` | `db/migrations/{_platform,<schema>}/V{yyyymmddHHMM}_{expand\|contract}…sql` | 12.9، 10.6 | `db/migrations/` | DB-02، DB-03 |
| GAP-15 | قاعدة البيانات | 10 أدوار بأسماء kernel خاصة؛ بلا `owner_*`/`app_*` لكل schema | الأدوار في §12.2 | 12.2 | `db/migrations/cluster/` | DB-01، DB-03 (DEC-10) |
| GAP-16 | قاعدة البيانات | المُرحِّل: checksum غير مقارَن، لا `lock_timeout`، لا رفض تكرار/إدراج بين مطبَّقين | `cargo xtask migrate` | 12.9 | `tools/db/migrate.ts` | RST-08 |
| GAP-17 | قاعدة البيانات | `search_path = {schema}, public, pg_temp` مقابل نص SAD (SD-01) | بحسب DEC-13 | 12.2 | `db/migrations/*.sql` | DB-04 |
| GAP-18 | قاعدة البيانات | بذرة AA/BB داخل السلسلة؛ `platform.tenant` مقابل `tenancy.tenant` | لا seed إنتاجي في السلسلة؛ المستأجر في `tenancy` | 12.9، 6.1 | `0003_tenants.sql` | DB-08 (DEC-05) |
| GAP-19 | قاعدة البيانات | لا expand/contract ولا اختبار توافق مع لقطة الإصدار السابق | مرحلة 6 من CI | 12.9، 23.1 | — | DB-07 |
| GAP-20 | العقود | عقود الأحداث مشتقة من Zod (3 ملفات)؛ لا `contracts/` | JSON Schema مصدر الحقيقة ثم Rust types | 11.6 | `db/schemas-contract/` | CON-02، CON-04 |
| GAP-21 | العقود | لا OpenAPI (utoipa) ولا عملاء مولَّدون | Snapshots + SP-08 | 11.6 | — | CON-01، CON-04 |
| GAP-22 | العقود | لا vectors؛ Envelope بحقول `event_version` و`aggregate_*` | `envelope.schema.json` بحقول §17.3 + vectors | 17.3 | `libs/platform/messaging/src/envelope.ts` | CON-02، CON-03 (DEC-09) |
| GAP-23 | الاختبار | Vitest-TS فقط | nextest + Testcontainers + vectors عبر اللغات | 23.1 (3–5) | `vitest.*` | RST-09، CON-03 |
| GAP-24 | الاختبار | E-08 غير حتمي | حتمية قابلة للقياس | 22.2 (G-EVT) | `tests/integration/k09-consumer.int.spec.ts` | BAS-01 |
| GAP-25 | CI/CD | وظيفة `verify` واحدة، Node/Postgres 17 | مراحل 1–8 بترشيح مسارات | 23.1، 23.2 | `.github/workflows/ci.yml` | CI-01 |
| GAP-26 | CI/CD | لا `nightly.yml`؛ لا مرحلة supply chain | مرحلة 7 | 23.1 (7) | — | CI-02 |
| GAP-27 | CI/CD | لم يُرصد أي تشغيل | تشغيل مرصود | 23.3 | — | BAS-02، VER-01 |
| GAP-28 | الأمن والإنفاذ | check-rls/indexes/pools/contracts بـ TS؛ `pool-topology.ts` بقيم v2.1 | check-arch/pools/sql في `xtask` بقيم §13.4 | 10.5، 13.4 | `tools/ci/` | RST-05..07 |
| GAP-29 | الأمن والإنفاذ | DR-A6/A7 بلا آلية | آلية بحسب DEC-12 | 10.5 | — | RST-11، ENF-01 |
| GAP-30 | بيئة التطوير | لا justfile/compose/bootstrap | `just check/test/gen/dev-up` وCompose | 10.2، 25 | — | ENV-01 |
| GAP-31 | بيئة التطوير | مسارات Termux في 13 ملفاً؛ لا pin لأدوات Rust/pnpm/Flutter | بيئة قابلة للتكرار على Linux | 3.4 | `opencode.json` وغيره | ENV-02 (DEC-06) |
| GAP-32 | التوثيق | README/AGENTS تسمّيان v2.1 ملزماً؛ حالة قديمة | v3.2 فقط | 0.8 | `README.md`, `AGENTS.md` | BAS-03، DOC-04 |
| GAP-33 | التوثيق | لا `docs/what_to_build/SAD/SAD_v3.2.md` ولا `adr/` ولا `runbooks/` ولا `requirements/`؛ جدول §0.8 فارغ | الشجرة والجدول بدليل | 0.8، 10.2، 26 | `docs/` | DOC-01، DOC-02، DOC-05 |
| GAP-34 | التوثيق | لا check-doc؛ والـSAD نفسه غير متسق (SD-02) | فحص §30.6 يعمل وينجح | 0.6، 30.6 | — | DOC-03 (DEC-15) |

### 3.2 مصير الأصول الموروثة K-01..K-15

| الأصل | المعنى | المصير في Phase 0 | الاستبدال |
|---|---|---|---|
| K-01 | هيكل وأدوات | يُستبدل | RST-01، ENV-01 |
| K-02 | أدوار وترحيل وفحص صلاحيات | يُنقل بتكافؤ | DB-01..05 |
| K-03 | سياق الطلب وعقد authn | oracle؛ يُنفَّذ Phase 1 | `ums-db`/`ums-authn` |
| K-04 | `withTenantTx` وحارس P-05 | oracle؛ Phase 1 | `tenant_tx()` |
| K-05 | RLS وتغطية AC-039 | اختبارات ثوابت على fixture | DB-06 |
| K-06 | مفاهيم مشتركة (ids، public ids، money، time، errors، i18n) | vectors الآن، التنفيذ Phase 1 | CON-03 |
| K-07 | تدقيق append-only بسلسلة تجزئة | SQL يُنقل؛ الكود Phase 1 | DB-03، DB-06 |
| K-08 | Outbox وrelay واحد | SQL يُنقل؛ الكود Phase 1 | DB-03، DB-06 |
| K-09 | مستهلكون (inbox، offset، backoff، DLQ) | oracle؛ Phase 1 | `ums-messaging` |
| K-10 | Idempotency داخل المعاملة | oracle؛ Phase 1 (DEC-11) | `ums-idempotency` |
| K-11 | سجل عقود الأحداث (توليد العملاء جزئي) | يُستبدل | CON-02، CON-04 |
| K-12 | مؤقّتات kernel تنشر jobs due | oracle؛ Phase 1/2 | وحدة `kernel` |
| K-13 | ملفات (`platform-files` غير موجود) | مؤجَّل (NI) | — |
| K-14 | مولّد وحدات بثوابت المشروع | يُستبدل | RST-10 |
| K-15 | بوابات تنفيذية للمعمارية والأمن | تُنقل لـ `xtask` | RST-05..07 |

---

## 4. Migration Principles and Constraints

### 4.1 المبادئ (MP-01..MP-10)

| ID | المبدأ | يعني عملياً |
|---|---|---|
| MP-01 | SAD v3.2 هو الهدف الملزم الوحيد | لا استبدال لقرار SAD بتفضيل شخصي، ولا رجوع لتقنية ألغاها D-02 |
| MP-02 | الدليل قبل الادعاء | لا يُسجَّل بند "متوافق" بلا أمر قابل للتكرار وناتجه (§8) |
| MP-03 | الهيكل ليس إنجازاً | ملف فارغ أو crate بلا اختبار أو حارس **لا** يُحتسب. لكل بوابة إنفاذ برهان سلبي (مخالفة مزروعة تفشل) |
| MP-04 | الإصلاح قبل النقل | تُثبَّت الاختبارات غير الحتمية وتُصحَّح السلطة الوثائقية قبل نقل أي شيء |
| MP-05 | لا إعادة كتابة شاملة | تُحفظ المعرفة (سياسات، اختبارات، أرقام) كـ oracle؛ التقنية تُستبدل |
| MP-06 | لا خلط بين الضروري والاختياري | الاختياري موسوم `OPT-*` ولا يحجب `G0-EXIT` |
| MP-07 | لا قرار مُخترَع | ما لم يحسمه SAD أو المالك يظهر كـ DEC/IG لا كافتراض |
| MP-08 | الحذف بعد التكافؤ | لا يُحذف كود legacy قبل تكافؤ Rust مثبت (Phase 1) |
| MP-09 | تغيير واحد قابل للعزل لكل commit | كل مهمة قابلة للتراجع بمفردها |
| MP-10 | التصنيف الثلاثي للحاجبات | بدء التنفيذ / الإطلاق / مؤجَّل، بحسب SAD §0.6 (§9.1) |

### 4.2 القيود (C-01..C-06)

| ID | القيد |
|---|---|
| C-01 | هذه الخطة نفسها بلا تنفيذ؛ الملف الوحيد المضاف في المستودع هو هذه الوثيقة (يخفف قيد "لا ملفات" الأصلي؛ هذا تفسير الوكيل لطلب المستخدم "Continue and push changes" لأن الدفع يتطلب ملفاً، ويحتاج تأكيداً صريحاً من المالك) |
| C-02 | Phase 0 لا ينتج وظيفة نظام: لا endpoint عمل، لا جدول أعمال، لا شاشة، لا منطق نطاق |
| C-03 | Phase 0 لا يتجاوز المراحل 1–8 من SAD §23.1 |
| C-04 | الدفع إلى `cyborg1101/UCS-Project` فرع `main` فقط، بلا force-push |
| C-05 | لا تغيير في SAD ولا في BRD ولا في أي ملف خارج نطاق المهمة المسمّاة |
| C-06 | بيئة التحقق (cargo/pnpm/flutter/docker) غير متاحة حالياً؛ أي معيار يحتاجها يبقى **غير متحقَّق** حتى DEC-17 |

### 4.3 تعريف اكتمال Phase 0 (مقترح — DEC-01)

يكتمل Phase 0 حين: (أ) الحالة الراهنة مُصلَحة ومجمَّدة كأساس مقارنة؛ (ب) الشجرة النهائية لـ SAD §10.2 موجودة **بمحتوى فعلي لا بهيكل فارغ** في الأجزاء التي يغطيها Phase 0؛ (ج) بوابات المراحل 1–8 من §23.1 تعمل وتنجح على الشجرة وتفشل على المخالفات المزروعة؛ (د) تحقق نظيف من نسخة جديدة للمستودع؛ (هـ) لا شيء من NI-01..NI-15 موجود. وعند هذه النقطة **يتوقف المشروع** (§11).

### 4.4 معايير الخروج (EC-01..EC-26)

| ID | المعيار | المرحلة |
|---|---|---|
| EC-01 | قرارات DEC-01 وDEC-02 وDEC-04 وDEC-17 مسجَّلة بتوقيع المالك | M0 |
| EC-02 | SAD v3.2 المرجع الملزم الوحيد؛ لا وثيقة نشطة تسمّي v2.1 ملزماً | M1 |
| EC-03 | E-08 حتمي: N تشغيلاً متتالياً ناجحاً (N مقترحة = 20، تحتاج إقرار المالك) وتشخيص السبب موثَّق | M1 |
| EC-04 | تشغيل CI حقيقي مرصود بمعرّف تشغيل وحالته | M1 |
| EC-05 | لقطة أساس قاعدة البيانات مجمَّدة بتجزئة | M1 |
| EC-06 | كود TS محجور في `legacy/ts-kernel/` وبواباته القديمة تنجح هناك | M2 |
| EC-07 | ملفات الجذر الإلزامية موجودة بمحتوى حقيقي | M2 |
| EC-08 | `cargo metadata` يُظهر 49 عضواً وبناء workspace ينجح | M3 |
| EC-09 | `check-arch` يفرض DR-A1..A5 مع برهان سلبي لكل قاعدة | M3 |
| EC-10 | `check-pools` بقيم §13.4 (69/101/100 والسقوف) مع برهان سلبي | M3 |
| EC-11 | `check-sql` يفرض قواعد SET/LISTEN وSECURITY DEFINER وFORCE RLS مع برهان سلبي | M3 |
| EC-12 | `xtask migrate` يرفض: تكرار الطابع، إدراجاً بين مطبَّقين، تغيير ملف مطبَّق؛ ويضبط `lock_timeout` | M3 |
| EC-13 | آلية DR-A6/A7 تعمل بحسب DEC-12 مع برهان سلبي | M3 |
| EC-14 | نتيجة SP-01 مسجَّلة (ناجح/فاشل + بديل) | M3 |
| EC-15 | بيئة التطوير قابلة للتكرار (`just dev-up`) والإصدارات مثبّتة | M3 |
| EC-16 | فرق تكافؤ الترحيل: صفر اختلاف غير مفسَّر مقابل لقطة الأساس | M4 |
| EC-17 | اختبارات الثوابت (RLS، append-only، REVOKE، search_path) تنجح على التخطيط الجديد | M4 |
| EC-18 | شجرة `contracts/` بمحتوى فعلي والـEnvelope بحسب DEC-09 | M5 |
| EC-19 | vectors موجودة وتُشغَّل في Rust بتطابق تام؛ وتُسجَّل حالة اللغتين الأخريين | M5 |
| EC-20 | نتيجة SP-08 مسجَّلة ولقطات OpenAPI/Schema تُفحَص بالمقارنة | M5 |
| EC-21 | `web/` يُبنى وESLint يفرض DR-W1..W3 مع برهان سلبي | M6 |
| EC-22 | `mobile/` يحلَّل وتُفرض DR-M1..M3 مع برهان سلبي | M6 |
| EC-23 | `ci.yml` (المراحل 1–8) و`nightly.yml` يعملان بتشغيل مرصود وأخضر | M7 |
| EC-24 | check-doc ينجح (بعد DEC-15) | M7 |
| EC-25 | جدول §0.8 مملوء بدليل لكل صف، وفهرس ADR وrunbooks | M7 |
| EC-26 | تحقق نظيف من نسخة جديدة ونُسخ تقرير `G0-EXIT`، ولا شيء من NI موجود | M8 |

### 4.5 ما لا يُنفَّذ عمداً (NI-01..NI-15)

| ID | غير منفَّذ | يُنفَّذ في |
|---|---|---|
| NI-01 | أي منطق نطاق في وحدات الـ16 (الـcrates هيكل فقط) | Phase 1+ |
| NI-02 | أي endpoint عمل أو BFF أو sync | Phase 1+ |
| NI-03 | أي جدول أعمال (غير جداول kernel/platform المنقولة) | Phase 1+ |
| NI-04 | تنفيذ Rust لـ authn وDPoP وجلسات | Phase 1+ |
| NI-05 | تنفيذ Rust لـ `tenant_tx()` وoutbox وrelay وaudit وidempotency (المنقول SQL فقط) | Phase 1 |
| NI-06 | حذف كود legacy TS | بعد تكافؤ Rust |
| NI-07 | بناء الصور وSBOM والتوقيع (مرحلة 9) | بعد Phase 0 |
| NI-08 | النشر إلى staging (10) وE2E (11) والاعتماد (12) والإنتاج (13) | بعد Phase 0 |
| NI-09 | اختبارات الحمل LT-01..10 والبوابات G-POOL/G-EVT/G-SEC/G-OFF/G-DR/G-BLE/G-MOB | الإطلاق |
| NI-10 | نشر Patroni وValkey وOpenBao وPgBouncer فعلياً (القوالب فقط في `deploy/config`) | بعد Phase 0 |
| NI-11 | ميزات Flutter (BLE، offline، exam) وPigeon الفعلي | Phase 1+ |
| NI-12 | شاشات الويب (features/*) | Phase 1+ |
| NI-13 | تخزين الكائنات (SAD-OI-23 مفتوح) | الإطلاق |
| NI-14 | الذكاء الاصطناعي (SAD-OI-06/21) | الإطلاق |
| NI-15 | `release.yml` و`mobile-release.yml` و`load-tests.yml` كتنفيذ (تُعلَن غير منفَّذة ولا تُحتسب دليلاً) | بعد Phase 0 |

---

## 5. Dependency Map

```mermaid
graph TD
  GOV[M0 GOV: حوكمة وقرارات] --> BAS[M1 BAS: إصلاح الحالة]
  BAS --> REP[M2 REP: حجر legacy وتخطيط الجذر]
  GOV -. G0-ENTRY .-> REP
  REP --> RST[M3 RST/SPK/ENV: workspace وبوابات]
  RST --> DB[M4 DB: إعادة تأسيس الترحيل]
  RST --> CON[M5 CON: عقود وvectors]
  DB --> CON
  REP --> WEB[M6 WEB]
  REP --> MOB[M6 MOB]
  CON --> WEB
  CON --> MOB
  DB --> CI[M7 CI/DOC/ENF]
  RST --> CI
  WEB --> CI
  MOB --> CI
  CON --> CI
  CI --> VER[M8 VER]
  VER --> GAT[G0-EXIT]
```

**المسار الحرج:** `GOV-01 ← BAS-01 ← REP-01 ← RST-01 ← RST-08 ← DB-02 ← DB-05 ← CI-01 ← VER-01 ← GAT-01`.

**اعتماديات خارجية (خارج سيطرة الفريق):** إقرار DEC-01/02/04/17 (المالك)؛ توفر cargo/pnpm/flutter/docker (DEC-17)؛ وصول المالك لمعاينة تشغيل CI (F-04)؛ توقيع الوثيقة أو CR-02 (وُقِّع 2026-12-19) يؤثر على حالة "Proposed" لا على Phase 0.

**ما يمكن توازيه:** M5 (CON) مع M4 (DB) بعد RST-01؛ M6 (WEB وMOB) مع M4/M5 بعد REP.

---

## 6. Phased Remediation & Migration Plan

| المرحلة | الاسم | المهام | يبدأ بعد | بوابة/معيار |
|---|---|---|---|---|
| M0 | الحوكمة وسجل القرارات | GOV-01..05 | — | EC-01، `G0-ENTRY` |
| M1 | إصلاح الحالة الراهنة | BAS-01..05، OPT-01..02 | GOV-01 | EC-02..05 |
| M2 | حجر legacy وتخطيط الجذر | REP-01..04 | M1 + `G0-ENTRY` | EC-06، EC-07 |
| M3 | Rust workspace وبوابات الإنفاذ والبيئة | RST-01..11، SPK-01، ENV-01..02 | M2 | EC-08..15 |
| M4 | إعادة تأسيس قاعدة البيانات | DB-01..08 | M3 (RST-01، RST-07، RST-08) | EC-16، EC-17 |
| M5 | العقود وvectors | CON-01..04 | RST-01 + DB-03 (للأحداث) | EC-18..20 |
| M6 | الويب والموبايل | WEB-01..03، MOB-01..03 | M2 + CON-02 | EC-21، EC-22 |
| M7 | CI والتوثيق والإنفاذ | CI-01..03، DOC-01..05، ENF-01..02 | M3..M6 | EC-23..25 |
| M8 | التحقق والبوابة النهائية | VER-01..03، GAT-01..02 | M7 | EC-26، `G0-EXIT` |

> **المفاتيح المشتركة.** كل مرحلة تنتهي بـ commit/PR مستقل قابل للتراجع (MP-09). لا تبدأ مرحلة قبل DoD السابقة إلا حيث ينص §5 على التوازي. "الاختبارات" تعني أمراً قابلاً للتكرار وناتجه، وليست عملية مراجعة بصرية.

### M0 — الحوكمة وسجل القرارات

- **الهدف:** تثبيت ما يلزم من قرارات قبل أي تعديل بنيوي، وتحديد ما هو حاجز وما هو مؤجَّل.
- **العمل:**
  - GOV-01: اعتماد تعريف Phase 0 (DEC-01) ونطاقه ومعيار توقفه، وتسجيل DEC-16 (تعارض نطاق MVP مع SAD §1.4).
  - GOV-02: إقرار سلطة SAD v3.2 كمرجع ملزم وحيد (DEC-02) وطريقة معاملة وثائق v2.1 (DEC-03).
  - GOV-03: إقرار مصير legacy (DEC-04) وفتح سجل DEC-05..DEC-15 مع "مطلوب قبل" لكل قرار (§9.2).
  - GOV-04: إقرار بيئة التحقق (DEC-17): أين تُشغَّل cargo/pnpm/flutter/docker بصورة موثوقة.
  - GOV-05: مراجعة `G0-ENTRY` وتسجيل نتيجتها (مفتوحة / مغلقة بسبب).
- **ملفات:** تُنشأ: `docs/where_we_are/others/decisions/phase0-decisions-log.md` (يُنشأ في هذه المهمة لا قبلها). تُعدَّل: لا شيء. تُنقل/تُحذف: لا شيء.
- **اعتماديات:** قرارات المالك (خارجية).
- **مخاطر:** R-02 (تفسير "بدء التنفيذ")، R-16 (SAD غير موقَّع).
- **قبول:** DEC-01/02/04/17 لكل منها قيمة مسجَّلة وتاريخ ومالك.
- **اختبارات:** لا اختبار آلي؛ التحقق مراجعة مستند ببنود محددة (قائمة في §10).
- **DoD:** `G0-ENTRY` مفتوحة، أو معلنة مغلقة بسبب مكتوب (عندها يتوقف الانتقال إلى M2 فقط، وتعمل M1).

### M1 — إصلاح الحالة الراهنة

- **الهدف:** جعل نقطة الانطلاق موثوقة: اختبار حتمي، سلطة وثائقية واحدة، CI مرصود، أساس DB مجمَّد.
- **العمل:**
  - BAS-01: تشخيص جذر فشل `K09-T04` (E-08) بأدلة (سجلات/توقيتات) ثم تثبيته. التفسير بالتوقيت **فرضية** حتى يثبت تشخيص. ممنوع "حل" بزيادة مهلة أو `retry` دون تفسير الجذر.
  - BAS-02: رصد تشغيل CI حقيقي (بدفع إلى `main`، أو `workflow_dispatch` عند الاقتضاء) وتسجيل معرّف التشغيل وحالة كل خطوة. يلزم وصول المالك إن بقي المستودع خاصاً.
  - BAS-03: تصحيح الوثائق القديمة: إضافة لافتة سلطة (v3.2) إلى `README.md` و`AGENTS.md`، وتصحيح `.opencode/context/source-map.md` (سطر CI) والسطر 36/253 في README.
  - BAS-04: تجميد لقطة أساس قاعدة البيانات: `pg_dump --schema-only` + كتالوج (أدوار، grants، سياسات RLS، دوال، `search_path`) + تجزئة SHA-256 مسجَّلة، من قاعدة أُنشئت بتطبيق الترحيلات الحالية على قاعدة فارغة (لا من قاعدة `ucs` الحية لأن تاريخها غير موثق).
  - BAS-05: سجل ترحيل المشكلات الموروثة ISSUE-001..028: لكل واحدة تحقق من حالتها الحالية بالشيفرة/الاختبار (لا اعتماد على نص issues.md)، ثم تصنيفها: يُنقل لـ M4، يُرحَّل Phase 1، تلغيه استبدال التقنية، أو يُغلق.
  - OPT-01 (اختياري): تنظيف `kysely`/`nestjs-cls`/الاسم المستعار `@ucs/platform-files`/`workspaces`.
  - OPT-02 (اختياري): حذف قواعد الاختبار المتبقية بعد جرد قابل للتحقق (IG-08).
- **ملفات:** تُعدَّل: `README.md`، `AGENTS.md`، `.opencode/context/source-map.md`، `tests/integration/k09-consumer.int.spec.ts` أو شيفرة الـconsumer نفسها (بحسب الجذر)، و(اختياري) `package.json` و`tsconfig.json` و`vitest.config.ts`. تُنشأ: `docs/where_we_are/others/evidence/phase-0/baseline/` (لقطة + تجزئة + ناتج التشغيل)، `docs/where_we_are/remediation/legacy-issue-register.md`. تُحذف: لا شيء في الإلزامي.
- **اعتماديات:** GOV-01.
- **مخاطر:** R-01 (تعذر تشخيص E-08)، R-04 (CI خاص)، R-15 (لقطة من قاعدة غير نظيفة).
- **قبول:** EC-02..EC-05.
- **اختبارات:** تشغيل `vitest --project integration -t K09` N=20 متتالياً بلا فشل؛ `npm run check` كاملاً أخضر؛ إعادة توليد لقطة الأساس مرتين تعطي نفس التجزئة (يثبت الحتمية).
- **DoD:** لا وثيقة نشطة تسمّي v2.1 ملزماً (فحص grep بنتيجة مسجَّلة)؛ معرّف تشغيل CI مسجَّل؛ لقطة وتجزئة في المستودع.

### M2 — حجر legacy وتخطيط الجذر

- **الهدف:** تحرير مواقع SAD (`tools/ tests/ db/`) دون فقدان oracle، وإنشاء ملفات الجذر الإلزامية.
- **العمل:**
  - REP-01: `git mv` لشجرة TS كاملة إلى `legacy/ts-kernel/` (`apps libs tools tests db/migrations db/schemas-contract package*.json tsconfig.json vitest.* .dependency-cruiser.cjs .eslintrc.cjs`). النسخة المنقولة من `db/migrations` هي **الأساس الثابت** الذي يقارَن به في DB-05.
  - REP-02: ملفات الجذر بمحتوى فعلي: `CONTRIBUTING.md`، `SECURITY.md`، `LICENSE` (بحسب DEC-14؛ لا يُكتب نص ترخيص قبل القرار)، `.editorconfig`، `.gitattributes` (LF و`linguist-generated`)، `.github/CODEOWNERS`، `.github/pull_request_template.md` (يتضمن المتطلبات المتأثرة وADR والترحيلات).
  - REP-03: إنشاء هيكل المجلدات العليا لـ §10.2 **بمحتوى لا بملفات `.gitkeep` وحدها**: كل مجلد إما يُملأ في مهمة لاحقة مسماة (قائمة في §7) أو يؤجَّل صراحةً في NI. لا يُنشأ مجلد بلا مالك مهمة.
  - REP-04: إصلاح المراجع المتضررة من النقل: `ci.yml`، مسارات `docs/traceability.json`، `apps/worker/src/config.ts`، `tools/ci/*`، `tools/db/migrate.ts`، `tools/generators/module/generate.ts`، `tests/unit/module-generator.spec.ts`، `tests/integration/k15-security-definer.int.spec.ts`، `.gitignore`، `opencode.json` (القائمة من grep على المسارات الثلاثة؛ تُعاد قبل التنفيذ).
- **ملفات:** تُنقل: كما في REP-01. تُنشأ: ملفات REP-02 + `legacy/README.md` (يعلن أن المجلد مرجع للقراءة والمقارنة ولا يُبنى عليه). تُعدَّل: ما في REP-04. تُحذف: لا شيء (الحذف بعد التكافؤ، MP-08).
- **اعتماديات:** M1 كاملة (يشمل لقطة الأساس قبل النقل)، `G0-ENTRY` (DEC-04)، DEC-14 لـ LICENSE.
- **مخاطر:** R-10 (صيانة مزدوجة)، R-06 (تجزئة SQL تتغير بالنقل؟ لا؛ `git mv` يحفظ المحتوى ويُتحقق بالتجزئة).
- **قبول:** EC-06، EC-07.
- **اختبارات:** من `legacy/ts-kernel/`: `npm ci && npm run check` أخضر بنفس الأعداد (159/159 و220 مع النتيجة الحتمية من BAS-01)؛ `git diff -M --stat` يُظهر أن النقل rename بنسبة تشابه 100% لملفات SQL؛ `sha256sum` لملفات الترحيل قبل/بعد متطابقة.
- **DoD:** الجذر لا يحتوي شيفرة TS نشطة خارج `legacy/`؛ لا مرجع مكسور (فحص).

### M3 — Rust workspace وبوابات الإنفاذ والبيئة

- **الهدف:** بناء هيكل SAD §10.2 للخادم مع بوابات تفرض القواعد DR-A1..A7 وتُثبَت سلبياً.
- **العمل:**
  - RST-01: `server/` — `Cargo.toml` (`[workspace]`، `[workspace.dependencies]`، `[profile.release] panic="unwind"`)، `rust-toolchain.toml` (الإصدار بحسب DEC-07)، `deny.toml`، `clippy.toml`، `rustfmt.toml`، `.config/nextest.toml`.
  - RST-02: 14 platform crate تُترجم (config، problem، db، idempotency، messaging، audit، cache، authn، crypto، public-id، object-store، observability، realtime، test-kit) بحدود اعتماد حسب ترتيب الطبقات في §10.3. المحتوى: واجهات/أنواع هيكلية فقط وقواعد الاعتماد؛ **لا منطق** (NI-05).
  - RST-03: 32 module crate (16 زوج `ums-{m}-api` + `ums-{m}`) حسب §10.2. لاحظ التسمية: schema `cohort`/`conversation`/`notification` مقابل crate `ums-cohorts`/`ums-conversations`/`ums-notification` (§10.6).
  - RST-04: `bin/ums-server`: `main.rs` يقرأ `UMS_ROLE` ويتحقق من القيم الستة ويرفض غيرها؛ كل دور يُرجع "غير منفَّذ" برمز خروج غير صفري؛ `pools/{api,jobs,scheduler,relay}.toml` بقيم §13.4.
  - RST-05: `xtask check-arch` — DR-A1..A5 على `cargo metadata` مع allowlist لـ DR-A4.
  - RST-06: `xtask check-pools` — Σpool_size=69، ΣClients=101، ميزانية `max_connections`=100 والسقوف (1.25: exam/integrity/identity؛ 2.0: الباقي) من ملفات Pools وجدول §13.4.
  - RST-07: `xtask check-sql` — SET/LISTEN، SECURITY DEFINER مع `search_path` (بحسب DEC-13)، وFORCE RLS على كل جدول أعمال.
  - RST-08: `xtask migrate` — ترتيب عالمي بالطابع الزمني، رفض التكرار، رفض الإدراج بين مطبَّقين، **مقارنة checksum فعلية**، `lock_timeout`، تتبع في جدول.
  - RST-09: `ums-test-kit` (Testcontainers) وتهيئة nextest، وصندوق `tests/` (`ums-system-tests`) بمجلدات `integration contract security events vectors` — كل مجلد إما فيه اختبار فعلي أو معلَن غير منفَّذ.
  - RST-10: `xtask new-module` بديل المولّد القديم (يحفظ ثوابت K-14: schema، FORCE RLS، outbox، حارس P-05). **تنبيه:** SAD §10.7 يقيّد إضافة وحدة سابعة عشرة بطلب تغيير؛ الأداة تفرض 16 فقط.
  - RST-11: آلية DR-A6/A7 (بحسب DEC-12): منع `PgPool` الخام و`tokio::spawn` داخل معاملة.
  - SPK-01: تشغيل SP-01 (سلوك `[users]` في PgBouncer على الإصدار المثبَّت ≥1.23) وتسجيل النتيجة، وعند الفشل اعتماد البديل المنصوص (alias لكل وحدة في `[databases]`).
  - ENV-01: `justfile` (`check test gen dev-up`) و`deploy/compose/compose.dev.yaml` و`tools/dev/bootstrap.sh`.
  - ENV-02: تثبيت الإصدارات (DEC-07) وإزالة مسارات Termux من الوثائق الحية ومن `opencode.json`.
- **ملفات:** تُنشأ: `server/**` (بما فيها `xtask` و`tests`)، `justfile`، `deploy/compose/compose.dev.yaml`، `tools/dev/*`، `docs/where_we_are/others/engineering_records/spikes/SP-01.md`. تُعدَّل: `opencode.json`، ملفات `.opencode` التي فيها Termux (10)، README/`agent-environment.md`. تُنقل/تُحذف: لا شيء.
- **اعتماديات:** M2؛ DEC-12، DEC-13 (RST-07)، DEC-07 (RST-01)، DEC-17 (كل ما يُشغَّل)؛ RST-08 يحتاج postgres عبر docker (ENV-01).
- **مخاطر:** R-03 (الأدوات غير مثبتة)، R-07 (جاهزية الفريق)، R-08 (هيكل بلا إنفاذ)، R-11 (SP-01 يفشل)، R-14 (عدم تطابق الحساب).
- **قبول:** EC-08..EC-15.
- **اختبارات:** `cargo metadata --no-deps | jq '.packages|length'` = 49 (بعد استثناء ما ليس عضواً)؛ لكل `check-*` مجموعة fixtures مخالفة تفشل بالرمز المتوقع وأخرى سليمة تنجح (انظر §8)؛ `cargo xtask migrate` على ثلاث حالات رفض مزروعة.
- **DoD:** كل بوابة لها برهانان (إيجابي وسلبي) في المستودع ويعمل تحت `just check`.

### M4 — إعادة تأسيس قاعدة البيانات

- **الهدف:** نقل سياسات SQL المصحَّحة إلى تخطيط ADR-38 بتكافؤ مثبت.
- **العمل:**
  - DB-01: جرد الأدوار والسياسات الحالية مقابل §12.2 وتسجيل الفروق (يُراجَع فيه IG-09 وDEC-10 وDEC-11).
  - DB-02: إنشاء `db/migrations/{_platform,<16 schema>}/` وقواعد التسمية `V{yyyymmddHHMM}__{expand|contract}_{desc}.sql` وملف `db/README.md`.
  - DB-03: إعادة تعبئة الأساس الحالي في `_platform` (أدوار، audit، messaging، امتدادات) و`kernel` (مؤقّتات) و`tenancy` بحسب DEC-05؛ **لا** جداول أعمال لبقية الوحدات (NI-03).
  - DB-04: تطبيق التصحيحات المقرَّرة: `search_path` (DEC-13)، معالجة `USING (true)` في جدول المستأجر، وFORCE على `audit.audit_entry` إن اقتضى التصميم (يُحسم في DB-01) — كل تصحيح بقرار مسجَّل.
  - DB-05: فرق التكافؤ: تطبيق السلسلة الجديدة على قاعدة فارغة ومقارنة كتالوجها بلقطة الأساس (BAS-04) واختلافات مصنَّفة (مقصود بقرار/غير مفسَّر). غير المفسَّر = فشل.
  - DB-06: اختبارات الثوابت كاملة (RLS لكل جدول، append-only، REVOKE PUBLIC، `search_path`، منع تعطيل trigger من `migrator` إن كان ذلك قراراً) تُنفَّذ بأدوار حقيقية على fixture من جدولين مستأجرَين (مصدر البيانات هنا fixtures الاختبار لا seeds الإنتاج).
  - DB-07: اختبار التوافق (مرحلة 6): تطبيق ترحيلات الفرع على لقطة الإصدار السابق وتشغيل اختبارات الإصدار السابق.
  - DB-08: فصل بذرة AA/BB من السلسلة إلى `db/seeds/dev/` (مستأجران على الأقل)، و`db/seeds/load/` يُعلَن غير منفَّذ (NI-09).
- **ملفات:** تُنشأ: `db/migrations/**`، `db/seeds/dev/*`، `db/README.md`، `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-05/reports/db-parity-report.md`. تُعدَّل: لا شيء قديماً (الأساس في `legacy/`). تُحذف: لا شيء.
- **اعتماديات:** RST-01، RST-07، RST-08 (لتشغيل السلسلة)، BAS-04، DEC-05، DEC-10، DEC-13.
- **مخاطر:** R-05 (إعادة فتح ثغرة)، R-06 (ضجيج في الفرق)، R-14.
- **قبول:** EC-16، EC-17.
- **اختبارات:** سكربت فرق الكتالوج بنتيجة صفر اختلاف غير مفسَّر؛ مجموعة DB-06 خضراء مع **حالة سلبية مزروعة لكل ثابت** (مثلاً جدول بلا FORCE يُسقط `check-sql`).
- **DoD:** السلسلة الجديدة تُطبَّق على قاعدة فارغة بلا خطأ، وتقرير التكافؤ موقَّع.

### M5 — العقود وvectors

- **الهدف:** إنشاء `contracts/` كمصدر وحيد لعقود لغات متعددة، مع vectors تتحقق منها Rust الآن.
- **العمل:**
  - CON-01: SP-08 — اختبار مولّدات عملاء OpenAPI 3.1 (TS وDart) على عقد تجريبي، وتسجيل النتيجة والأداة المختارة، وعند الفشل بديل مسجَّل (لا اختراع أداة).
  - CON-02: `contracts/events/envelope.schema.json` (حقول §17.3 بحسب DEC-09)، وهجرة الأحداث الثلاثة الحالية (`kernel.job_due`، `sample.item_created/renamed`) أو استبدالها بحسب ما تبقى من `sample` (يُحسم: `sample` ليست وحدة SAD وتبقى في legacy)، `contracts/errors/error-codes.json` بصيغة `{MODULE}-{nnn}`، و`contracts/{sync,realtime}` كمخططات هيكلية معلنة.
  - CON-03: `contracts/test-vectors/{money,time,bigint,public-id}` + `README.md` + مشغّل Rust. vectors التي تحتاج غيرها (`cbor-deterministic`, `cose-sign1`, `ble-rotating-token`, `kek-off`, `close-code`) **لا تُختلق قيمها**: تُعلَن غير منفَّذة (تعتمد SP-03/SP-04 وDEC-08).
  - CON-04: `xtask gen` لتوليد OpenAPI (utoipa) وأنواع Rust من JSON Schema، وفحص لقطات `contracts/openapi/*.json` بالمقارنة (مرحلة 6).
- **ملفات:** تُنشأ: `contracts/**`، `server/xtask/src/gen.rs`، `tools/codegen/*`، `docs/where_we_are/others/engineering_records/spikes/SP-08.md`. تُعدَّل: لا شيء. تُحذف: لا شيء.
- **اعتماديات:** RST-01، DB-03 (أسماء الأحداث/المخططات)، DEC-08، DEC-09.
- **مخاطر:** R-12 (المولّد غير صالح)، R-14.
- **قبول:** EC-18..EC-20.
- **اختبارات:** إدخال vector خاطئ عمداً يُسقط مشغّل Rust؛ تعديل لقطة OpenAPI يدوياً يُسقط فحص المقارنة؛ تعديل Schema يكسر توليد الأنواع بوضوح.
- **DoD:** لا عقد في مكانين؛ لا vector بلا مشغّل أو بلا إعلان "غير منفَّذ".

### M6 — الويب والموبايل

- **الهدف:** هيكل `web/` و`mobile/` يُبنى ويُحلَّل، مع قواعد حدود تُفرَض.
- **العمل:**
  - WEB-01: pnpm workspace (`pnpm-workspace.yaml`، `tsconfig.base.json`)، تطبيقان `admin` و`proctor` بصفحة بدء بلا ميزات، وحزم `@ums/{api-client,http,ui,i18n,realtime,money-time,tooling}` — كل حزمة بتصدير حقيقي صغير (لا ملف فارغ).
  - WEB-02: `eslint.config.js` يفرض DR-W1 (لا استيراد بين features ولا بين التطبيقين)، DR-W2 (المال لا يمر عبر `Number`) — وهذه نقل لقاعدة `no-number-money` القديمة، وDR-W3 (استدعاء العميل عبر `@ums/http` فقط).
  - WEB-03: سكربتات `lint typecheck build test` وfixtures مخالفة لكل قاعدة.
  - MOB-01: Dart pub workspace (`mobile/pubspec.yaml`)، `app/` و`packages/{ums_core,ums_api,ums_native}`، ومجلد `android/` بلا شيفرة أعمال. **قيد:** `minSdk` تحدده SAD-OI-08 (مفتوح: بدء تنفيذ)؛ القيمة هنا مؤقتة ومعلنة غير قرار. خطافات sqlite3mc/Drift (SP-05) لا تُضاف (NI-11).
  - MOB-02: `analysis_options.yaml` (منع `double` للمال) وفحص مسار DR-M1 (لا Kotlin/Java خارج `ums_native`).
  - MOB-03: قاعدة Lint مخصصة لـ DR-M2 (لا استيراد بين features)، وفحص DR-M3 (العميل المولَّد لا يحوي سوى `/bff` و`/sync`).
- **ملفات:** تُنشأ: `web/**`، `mobile/**`. تُعدَّل: لا شيء. تُحذف: لا شيء.
- **اعتماديات:** M2، CON-01/02 (العملاء المولَّدون)، DEC-17 (pnpm وFlutter)، SAD-OI-08 لـ MOB-01.
- **مخاطر:** R-03، R-13 (Flutter في CI)، R-08.
- **قبول:** EC-21، EC-22.
- **اختبارات:** fixture مخالف لكل قاعدة (DR-W1..3، DR-M1..3) يفشل بالتأكيد المتوقع؛ وبناء `web/` و`flutter analyze` ينجحان.
- **DoD:** كل قاعدة DR-W/M لها اختبار إيجابي وسلبي يعمل في المستودع.

### M7 — CI والتوثيق والإنفاذ

- **الهدف:** ربط كل شيء في خط CI من المراحل 1–8، وإقفال الاتساق الوثائقي.
- **العمل:**
  - CI-01: إعادة كتابة `ci.yml` (المراحل 1–8 مع ترشيح المسارات §23.2؛ تغيير `contracts/` يشغّل الأجزاء الثلاثة)، ويشغّل legacy كوظيفة منفصلة تُحذف في Phase 1.
  - CI-02: `nightly.yml`: المجموعة الكاملة وvectors وسلسلة التوريد (cargo-deny، تدقيق pnpm، تراخيص) — المرحلة 7.
  - CI-03: `release.yml` و`mobile-release.yml` و`load-tests.yml` كملفات `workflow_dispatch` تفشل بسرعة برسالة "NOT IMPLEMENTED (NI-15)"، وتُسجَّل في §0.8 كـ"غير منفَّذ"؛ لا تُحتسب دليلاً.
  - DOC-01: وضع `SAD_v3.2.md` في `docs/what_to_build/SAD/`، و`docs/how_to_build/policies/adr-process.md` + `docs/how_to_build/templates/adr-template.md` (جدول الأرقام المستهلكة §26.2).
  - DOC-02: `docs/how_to_build/policies/runbook-index.md` بفهرس الأدلة السبعة وحالة كل منها "غير مكتوب" (لا ملفات حشو).
  - DOC-03: `xtask check-doc` (§30.6) وتشغيله؛ يعتمد على DEC-15 لأن §0.6 الحالي لن يمر (SD-02).
  - DOC-04: تحديث `README.md` و`AGENTS.md` و`.opencode/**` إلى v3.2 وحالة Phase 0 الحقيقية.
  - DOC-05: ملء جدول §0.8 بحالة وأدلة لكل صف (نسخة في `docs/what_to_build/SAD/sad-0.8-status.md`؛ SAD نفسه لا يُعدَّل بقرار DEC-15)، وأرشفة وثائق v2.1 بوسم السلطة.
  - ENF-01: مجموعة البراهين السلبية الموحَّدة: مجلد fixtures مخالفة لكل بوابة، ومرحلة CI تتحقق أن كل fixture **يفشل** (فشل غير متوقع = فشل).
  - ENF-02: فحص أن لا شيء في الأشجار الجديدة يعتمد على `legacy/` وأن legacy لا يدخل مسارات البناء الجديدة.
- **ملفات:** تُنشأ: `.github/workflows/{nightly,release,mobile-release,load-tests}.yml`، `docs/where_we_are/others/decisions/adr/*`، `docs/how_to_build/policies/runbook-index.md`، `docs/what_to_build/SAD/{SAD_v3.2.md,sad-0.8-status.md}`، fixtures ENF. تُعدَّل: `.github/workflows/ci.yml`، `README.md`، `AGENTS.md`، `.opencode/**`. تُنقل: وثائق v2.1 (بحسب DEC-03).
- **اعتماديات:** M3..M6، DEC-15، DEC-03.
- **مخاطر:** R-08، R-09 (التسلل إلى Phase 1)، R-16.
- **قبول:** EC-23..EC-25.
- **اختبارات:** تشغيل CI مرصود أخضر؛ `cargo xtask check-doc` ناجح؛ ENF-01 يثبت أن البوابات لا تنجح على مخالفة.
- **DoD:** جدول §0.8 لا يحوي "[To be completed]"؛ كل صف بدليل أو بإعلان "غير منفَّذ".

### M8 — التحقق والبوابة النهائية

- **الهدف:** برهان نهائي من نسخة جديدة وإقفال Phase 0.
- **العمل:**
  - VER-01: استنساخ جديد للمستودع وتشغيل المراحل 1–8 كاملة على CI مع تسجيل معرّف التشغيل.
  - VER-02: مراجعة غياب NI-01..NI-15 (فحص آلي حيث أمكن: لا endpoint، لا جدول أعمال، لا منطق نطاق) وتسجيل النتيجة.
  - VER-03: تجميع تقرير الأدلة: كل EC بأمر وناتج ومرجع تشغيل (§8).
  - GAT-01: مراجعة `G0-EXIT` مع المالك وتوقيعها.
  - GAT-02: إعلان نقطة التوقف (§11): لا فرع ولا مهمة Phase 1 قبل قرار صريح.
- **ملفات:** تُنشأ: `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md`. تُعدَّل/تُنقل/تُحذف: لا شيء.
- **اعتماديات:** M7.
- **مخاطر:** R-03 (ما يتعذر تحقيقه يبقى "غير متحقَّق" لا "ناجح")، R-09.
- **قبول:** EC-26.
- **اختبارات:** VER-01 أخضر؛ وVER-02 بلا مخالفة.
- **DoD:** تقرير `G0-EXIT` موقَّع، والمشروع في حالة توقف.

---

## 7. Detailed Phase 0 Work Breakdown Structure

**قراءة الجدول.** الأولوية: **P0** حاجز لبوابة، **P1** ضروري، **P2** ضروري لكنه لا يحجب مهمة أخرى، **OPT** اختياري ولا يحجب `G0-EXIT`. "الحالي" مصدره §2. كل "التحقق" أمر أو فحص قابل للتكرار وناتجه يُحفظ كدليل (§8). المجموع: 63 مهمة (61 إلزامية + OPT-01..02).

### 7.1 الجدول الرئيسي للمهام — الحوكمة والإصلاح والمستودع (M0–M2)

| Task ID | Task | Current State | Target State | Dependencies | Priority | Files/Paths | Verification | Acceptance Criteria |
|---|---|---|---|---|---|---|---|---|
| GOV-01 | اعتماد تعريف Phase 0 وتسجيل DEC-16 | التعريف مقترح فقط؛ SAD-OI-13 مفتوح؛ BRD §0.4 بلا توقيع | DEC-01 وDEC-16 بقيمة وتاريخ ومالك | — | P0 | `docs/where_we_are/others/decisions/phase0-decisions-log.md` (جديد) | مراجعة المستند ببنود §10-أ | قيمة مسجَّلة لكل من DEC-01 وDEC-16 |
| GOV-02 | إقرار سلطة SAD v3.2 ومعاملة وثائق v2.1 | README وAGENTS يسمّيان v2.1 ملزماً | DEC-02 وDEC-03 مسجَّلان | GOV-01 | P0 | `docs/where_we_are/others/decisions/phase0-decisions-log.md` | مراجعة المستند | قيمتان مسجَّلتان |
| GOV-03 | إقرار مصير legacy وفتح سجل القرارات | لا سجل قرارات | DEC-04 مسجَّل؛ DEC-05..15 مفتوحة بعمود "مطلوب قبل" | GOV-02 | P0 | `docs/where_we_are/others/decisions/phase0-decisions-log.md` | مراجعة المستند | كل DEC له مالك وموعد "مطلوب قبل" |
| GOV-04 | إقرار بيئة التحقق | cargo/pnpm/flutter/docker غير مثبتة في بيئة الفحص | DEC-17 مسجَّل: أين تُشغَّل أوامر التحقق وبأي إصدارات | GOV-01 | P0 | `docs/where_we_are/others/decisions/phase0-decisions-log.md` | مراجعة المستند | بيئة مسماة وإصدارات مسماة |
| GOV-05 | مراجعة G0-ENTRY | لا بوابة | نتيجة مسجَّلة: مفتوحة أو مغلقة بسبب | GOV-01..04 | P0 | `docs/where_we_are/others/decisions/phase0-decisions-log.md` | مراجعة المستند | نتيجة صريحة بتاريخ |
| BAS-01 | تشخيص وتثبيت K09-T04 (E-08) | فشل في 2 من 4 تشغيلات؛ السبب غير مشخَّص | اختبار حتمي وسبب موثَّق | GOV-01 | P0 | `tests/integration/k09-consumer.int.spec.ts` (سطر ~342)، `tools/db/test-db.ts` (~195–215)، الـconsumer | `vitest run --project integration -t K09` ×N=20 متتالية | 20/20 نجاحاً + ملاحظة تشخيص تذكر السبب والدليل |
| BAS-02 | رصد تشغيل CI حقيقي | لم يُرصد أي تشغيل؛ API العامة 404 | معرّف تشغيل وحالة كل خطوة مسجَّلان | BAS-01 | P0 | `.github/workflows/ci.yml`، `docs/where_we_are/others/evidence/phase-0/baseline/ci-run.md` (جديد) | معاينة التشغيل على GitHub بحساب المالك | معرّف تشغيل صالح وحالة كل خطوة |
| BAS-03 | تصحيح السلطة الوثائقية القديمة | 40 إشارة "SAD §" بترقيم v2.1 في 24 ملفاً؛ أسطر CI والحالة قديمة | لافتة v3.2 في README وAGENTS؛ الأسطر المعطوبة مصحَّحة | GOV-02 | P1 | `README.md` (36، 253)، `AGENTS.md` (§2، §3)، `.opencode/context/source-map.md` (17) | `grep` على v2.1 كمرجع ملزم في الوثائق النشطة | صفر وثيقة نشطة تسمّي v2.1 ملزماً |
| BAS-04 | تجميد لقطة أساس قاعدة البيانات | لا لقطة؛ قاعدة `ucs` الحية تاريخها غير موثق | `pg_dump --schema-only` وكتالوج وتجزئة SHA-256 من قاعدة مبنية بالترحيلات الحالية على فارغة | BAS-01 | P0 | `docs/where_we_are/others/evidence/phase-0/baseline/*` (جديد)، `db/migrations/**` | توليد اللقطة مرتين ومقارنة التجزئتين | تجزئتان متطابقتان ومسجَّلتان |
| BAS-05 | سجل ترحيل المشكلات الموروثة ISSUE-001..028 | 28 مشكلة بنص issues.md؛ حالتها الراهنة غير مؤكدة بالكود | لكل مشكلة تصنيف: يُنقل لـ M4، يُرحَّل Phase 1، تلغيه التقنية، أو مغلقة بدليل | BAS-04 | P1 | `docs/where_we_are/remediation/phase0/issues.md` (قراءة)، `docs/where_we_are/remediation/legacy-issue-register.md` (جديد) | مراجعة الشيفرة/الاختبار لكل مشكلة | 28/28 مصنَّفة بمرجع شيفرة أو اختبار |
| OPT-01 | تنظيف التبعيات والاسم المستعار الميت | `kysely` و`nestjs-cls` بلا استيراد؛ `workspaces` لا يحلّ؛ `@ucs/platform-files` بلا مسار | تبعيات وإعدادات متسقة | BAS-01 | OPT | `package.json`، `tsconfig.json`، `vitest.config.ts` | `npm run check` | أخضر بنفس الأعداد |
| OPT-02 | حذف قواعد الاختبار المتبقية | ~15 قاعدة متبقية (IG-08) | قواعد مجرودة ومحذوفة بما يمكن إثبات أنه ينتمي للاختبار | BAS-01 | OPT | PostgreSQL المحلي فقط | استعلام `pg_database` قبل وبعد | قائمة قبل/بعد |
| REP-01 | حجر كود TS في `legacy/ts-kernel/` | الشجرة في الجذر | منقولة بـ `git mv` مع `legacy/README.md` | M1 + G0-ENTRY | P0 | `apps libs tools tests db/migrations db/schemas-contract package*.json tsconfig.json vitest.* .dependency-cruiser.cjs .eslintrc.cjs` | `git diff -M --stat`؛ `sha256sum` لملفات SQL قبل/بعد؛ `npm ci && npm run check` من `legacy/ts-kernel/` | rename بتشابه 100% للـSQL؛ بوابات legacy خضراء بنفس الأعداد |
| REP-02 | ملفات الجذر الإلزامية | غائبة: CONTRIBUTING، SECURITY، LICENSE، `.editorconfig`، `.gitattributes`، CODEOWNERS، قالب PR | موجودة بمحتوى فعلي (LICENSE بعد DEC-14) | REP-01، DEC-14 | P1 | الجذر و`.github/` | فحص وجود وعدم خلو | كل ملف غير فارغ ومطابق لوصف §10.2 |
| REP-03 | هيكل المجلدات العليا لـ §10.2 | غائب | كل مجلد له مالك مهمة أو إعلان NI | REP-01 | P1 | `server/ web/ mobile/ contracts/ deploy/ tools/dev tools/codegen db/seeds docs/{adr,runbooks}` | قائمة المجلدات مقابل §10.2 | لا مجلد بلا مالك مهمة ولا `.gitkeep` وحيد |
| REP-04 | إصلاح المراجع المتضررة من النقل | مراجع لمسارات `db/migrations` و`docs/traceability.json` و`schemas-contract` في 15 ملفاً | لا مرجع مكسور | REP-01 | P1 | `ci.yml`، `tools/ci/*`، `tools/db/migrate.ts`، `apps/worker/src/config.ts`، `.gitignore`، `opencode.json` وغيرها | `grep` للمسارات القديمة + `npm run check` من legacy | صفر مرجع مكسور |

### 7.2 الجدول الرئيسي للمهام — Rust والبيئة (M3)

| Task ID | Task | Current State | Target State | Dependencies | Priority | Files/Paths | Verification | Acceptance Criteria |
|---|---|---|---|---|---|---|---|---|
| RST-01 | هيكل `server/` وملفات الأدوات | لا Cargo | workspace وإعدادات `rust-toolchain` و`deny` و`clippy` و`rustfmt` و`nextest` | REP-03، DEC-07، DEC-17 | P0 | `server/Cargo.toml` وملفاته | `cargo metadata` | تحليل ناجح؛ `panic="unwind"` في release |
| RST-02 | 14 platform crate | 0/14 | 14 تُترجم بحدود اعتماد صحيحة وبلا منطق | RST-01 | P0 | `server/crates/platform/*` | `cargo check --workspace` + `check-arch` | 14/14 تُترجم؛ لا منطق (NI-05) |
| RST-03 | 32 module crate | 0/32 | 16 زوجاً `-api`/التنفيذ بأسماء §10.2/§10.6 | RST-02 | P0 | `server/crates/modules/*` | `cargo check --workspace` | 32/32 تُترجم؛ 49 عضواً إجمالاً |
| RST-04 | `ums-server` وقراءة `UMS_ROLE` | لا ثنائي؛ تطبيقان TS | ثنائي واحد يقبل 6 أدواراً ويرفض غيرها؛ `pools/*.toml` | RST-03 | P1 | `server/bin/ums-server/**` | تشغيل الثنائي بقيمة صحيحة وبقيمة خاطئة | قيمة خاطئة تُرفض برمز خروج غير صفري؛ الصحيحة تُعلن "غير منفَّذ" |
| RST-05 | `xtask check-arch` | `.dependency-cruiser.cjs` (5 قواعد TS) | DR-A1..A5 على `cargo metadata` مع allowlist لـ DR-A4 | RST-03 | P0 | `server/xtask/src/check_arch.rs` + fixtures | fixture مخالف لكل قاعدة + السليم | كل مخالفة تفشل بالرمز المتوقع؛ السليم ينجح |
| RST-06 | `xtask check-pools` | `tools/ci/pool-topology.ts` بقيم v2.1 | Σpool_size=69، ΣClients=101، ميزانية=100، والسقوف 1.25/2.0 | RST-04 | P0 | `server/xtask/src/check_pools.rs`، `pools/*.toml` | fixture يتجاوز سقفاً؛ fixture يكسر المجموع؛ والسليم | الحالتان المخالفتان تفشلان؛ السليم ينجح بالقيم الثلاث |
| RST-07 | `xtask check-sql` | `check-rls.ts` وغيره (TS) | SET/LISTEN، SECURITY DEFINER مع `search_path`، FORCE RLS | RST-01، DEC-13 | P0 | `server/xtask/src/check_sql.rs` + fixtures | SQL مخالف لكل قاعدة + السليم | كل مخالفة تفشل؛ السليم ينجح |
| RST-08 | `xtask migrate` | `migrate.ts`: checksum لا يُقارن؛ بلا `lock_timeout`؛ ترتيب بالاسم | ترتيب بالطابع؛ رفض التكرار والإدراج بين مطبَّقين وتغيير ملف مطبَّق؛ `lock_timeout` | RST-01، ENV-01 | P0 | `server/xtask/src/migrate.rs` | ثلاث حالات رفض مزروعة على Postgres | الحالات الثلاث تُرفض؛ التطبيق السليم ينجح |
| RST-09 | `ums-test-kit` وnextest وصندوق `tests/` | Vitest-TS فقط | Testcontainers وnextest ومجلدات الاختبار الخمسة | RST-02، ENV-01 | P1 | `server/crates/platform/test-kit`، `server/tests/**`، `.config/nextest.toml` | `cargo nextest run` | تشغيل ناجح؛ كل مجلد فيه اختبار أو إعلان غير منفَّذ |
| RST-10 | `xtask new-module` | `tools/generators/module/generate.ts` (K-14) | مولّد يحفظ ثوابت K-14 ويفرض 16 وحدة | RST-03 | P2 | `server/xtask/src/` | تشغيل على اسم صالح وآخر سابع عشر | السابع عشر مرفوض بإشارة إلى §10.7 |
| RST-11 | آلية DR-A6/A7 | غائبة | بحسب DEC-12: منع PgPool الخام و`tokio::spawn` داخل معاملة | RST-02، DEC-12 | P1 | بحسب DEC-12 | مخالفتان مزروعتان + السليم | المخالفتان تفشلان |
| SPK-01 | SP-01: سلوك `[users]` في PgBouncer | غير مجرَّب | نتيجة مسجَّلة وبديل عند الفشل | ENV-01 | P1 | `docs/where_we_are/others/engineering_records/spikes/SP-01.md` (جديد) | تشغيل PgBouncer ≥1.23 مع `pool_size` لكل مستخدم | النتيجة مسجَّلة بالإصدار الدقيق |
| ENV-01 | `justfile` وCompose وbootstrap | غائبة | `just check test gen dev-up` تعمل | RST-01، DEC-17 | P1 | `justfile`، `deploy/compose/compose.dev.yaml`، `tools/dev/bootstrap.sh` | `just dev-up` على نسخة نظيفة | بيئة تعمل بأمر واحد |
| ENV-02 | تثبيت الإصدارات وإزالة Termux | Termux في 13 ملفاً؛ لا pin | إصدارات مثبّتة بحسب DEC-07؛ صفر Termux في الوثائق الحية | DEC-06، DEC-07 | P2 | `opencode.json`، ملفات `.opencode` (10)، README، `agent-environment.md` | `grep -ri termux` | صفر نتيجة في الوثائق الحية |

### 7.3 الجدول الرئيسي للمهام — قاعدة البيانات والعقود والويب والموبايل (M4–M6)

| Task ID | Task | Current State | Target State | Dependencies | Priority | Files/Paths | Verification | Acceptance Criteria |
|---|---|---|---|---|---|---|---|---|
| DB-01 | جرد الأدوار والسياسات مقابل §12.2 | 10 أدوار حية؛ 6 مسماة في ملفات cluster (`migrator`، `app_kernel`، `app_sample`، `app_relay`، `app_audit_chainer`، `reporting_reader`) | جدول فروق مصنَّف | BAS-04، DEC-10 | P0 | `db/migrations/cluster/*` (في legacy) | استعلام الكتالوج مقابل جدول §12.2 | كل دور مصنَّف: يُنقل/يُعاد تسميته/يُحذف بقرار |
| DB-02 | تخطيط `db/migrations/{_platform,<schema>}` | سلسلة مسطحة | 17 مجلداً (`_platform` + 16) وقواعد التسمية و`db/README.md` | RST-08 | P0 | `db/migrations/**`، `db/README.md` | `xtask migrate` يقبل التسمية ويرفض غيرها | تسمية مخالفة تُرفض |
| DB-03 | إعادة تعبئة الأساس في التخطيط الجديد | SQL في الجذر | الأدوار وaudit وmessaging وkernel وtenancy في أماكنها | DB-01، DB-02، DEC-05 | P0 | `db/migrations/_platform/*`، `kernel/*`، `tenancy/*` | تطبيق على قاعدة فارغة | يُطبَّق بلا خطأ؛ لا جدول أعمال (NI-03) |
| DB-04 | تصحيحات SQL المقرَّرة | `search_path` بـ `public, pg_temp`؛ `USING (true)`؛ audit بلا FORCE | بحسب DEC-13 وDB-01 | DB-03، DEC-13 | P0 | `db/migrations/**` | `check-sql` + DB-06 | كل تصحيح له قرار مسجَّل واختبار |
| DB-05 | فرق التكافؤ مع لقطة الأساس | لا فرق | تقرير بلا اختلاف غير مفسَّر | DB-03، DB-04، BAS-04 | P0 | `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-05/reports/db-parity-report.md` (جديد) | مقارنة كتالوج السلسلة الجديدة باللقطة | صفر اختلاف غير مفسَّر |
| DB-06 | اختبارات الثوابت | تكامل TS (11 جدولاً RLS) | RLS وappend-only وREVOKE وsearch_path بأدوار حقيقية على جدولين | DB-03، RST-09 | P0 | `server/tests/security/*` | تشغيل + حالة سلبية مزروعة لكل ثابت | الإيجابية تنجح والسلبية تفشل |
| DB-07 | اختبار توافق الترحيل مع لقطة سابقة | غير موجود | مرحلة 6 تعمل | DB-05، RST-09 | P1 | `server/tests/**`، `ci.yml` | ترحيل فرع على لقطة الأساس | ينجح؛ ترحيل كاسر مزروع يفشل |
| DB-08 | فصل بذرة AA/BB | داخل `0003_tenants.sql` | `db/seeds/dev/` بمستأجرَين؛ `seeds/load` معلَن غير منفَّذ | DB-03 | P2 | `db/seeds/dev/*` | `grep` للبذور في `db/migrations` | لا بذرة بيانات في السلسلة |
| CON-01 | SP-08: مولّدات عملاء OpenAPI 3.1 | غير مجرَّب | نتيجة مسجَّلة وأداة مختارة أو بديل | RST-01، DEC-17 | P1 | `docs/where_we_are/others/engineering_records/spikes/SP-08.md` (جديد) | توليد عميل TS وDart من عقد تجريبي | النتيجة مسجَّلة بالإصدارات |
| CON-02 | `contracts/events` و`errors` وهيكل `sync`/`realtime` | 3 عقود مشتقة من Zod؛ أخطاء `{code,message,correlation_id}` | JSON Schema مصدراً؛ Envelope بحسب DEC-09 | RST-01، DEC-09، DB-03 | P0 | `contracts/**` | التحقق من الأمثلة بمخططاتها | كل مثال يطابق مخططه؛ لا عقد في مكانين |
| CON-03 | vectors (money، time، bigint، public-id) ومشغّل Rust | لا vectors | vectors ومشغّل بتطابق تام؛ البقية معلَنة غير منفَّذة | RST-09، DEC-08 | P1 | `contracts/test-vectors/**` | vector خاطئ عمداً | الصحيح ينجح والخاطئ يفشل |
| CON-04 | `xtask gen` وفحص اللقطات | لا توليد | توليد OpenAPI وأنواع Rust وفحص مقارنة | CON-01، CON-02 | P1 | `server/xtask/src/gen.rs`، `tools/codegen/*`، `contracts/openapi/*` | تعديل لقطة يدوياً | التعديل اليدوي يُسقط الفحص |
| WEB-01 | هيكل pnpm والتطبيقان والحزم | لا `web/` | `admin` و`proctor` و7 حزم `@ums/*` بتصدير حقيقي | REP-03، CON-02، DEC-17 | P1 | `web/**` | `pnpm -r build` | البناء ينجح |
| WEB-02 | قواعد ESLint (DR-W1..W3) | `no-number-money` فقط | الثلاث قواعد | WEB-01 | P1 | `web/eslint.config.js` | fixture مخالف لكل قاعدة | كل مخالفة تفشل |
| WEB-03 | سكربتات lint وtypecheck وbuild وtest | غائبة | تعمل تحت `just check` | WEB-02 | P2 | `web/package.json` | `just check` | أخضر |
| MOB-01 | هيكل Dart pub workspace | لا `mobile/` | `app` و3 حزم وبلا شيفرة أعمال | REP-03، DEC-17، SAD-OI-08 | P1 | `mobile/**` | `flutter pub get` و`flutter analyze` | تحليل ناجح؛ `minSdk` مؤقت ومعلَن |
| MOB-02 | قواعد lint للمال وDR-M1 | غائبة | `analysis_options.yaml` وفحص المسار | MOB-01 | P1 | `mobile/analysis_options.yaml`، فحص CI | ملف Kotlin خارج `ums_native` | يفشل الفحص |
| MOB-03 | DR-M2 وDR-M3 | غائبة | lint مخصص وفحص العميل المولَّد | MOB-01، CON-04 | P2 | `mobile/**` | fixture لكل قاعدة | كل مخالفة تفشل |

### 7.4 الجدول الرئيسي للمهام — CI والتوثيق والتحقق (M7–M8)

| Task ID | Task | Current State | Target State | Dependencies | Priority | Files/Paths | Verification | Acceptance Criteria |
|---|---|---|---|---|---|---|---|---|
| CI-01 | إعادة كتابة `ci.yml` (المراحل 1–8) | وظيفة `verify` واحدة | مراحل 1–8 بترشيح مسارات؛ legacy وظيفة منفصلة | RST-05..09، DB-07، WEB-03، MOB-02، CON-04 | P0 | `.github/workflows/ci.yml` | تشغيل CI مرصود | كل مرحلة خضراء بمعرّف تشغيل |
| CI-02 | `nightly.yml` | غائب | المجموعة الكاملة وvectors وsupply chain | CI-01 | P1 | `.github/workflows/nightly.yml` | تشغيل يدوي مرصود | تشغيل ناجح بمعرّف |
| CI-03 | ملفات release ومobile-release وload-tests | غائبة | تفشل بسرعة بـ "NOT IMPLEMENTED (NI-15)" | CI-01 | P2 | `.github/workflows/{release,mobile-release,load-tests}.yml` | تشغيل يدوي | فشل برسالة صحيحة؛ مسجَّلة "غير منفَّذ" |
| DOC-01 | SAD وADR | لا `docs/what_to_build/SAD/SAD_v3.2.md` ولا `adr/` | SAD منسوخ؛ `adr/README.md` و`TEMPLATE.md` | REP-03 | P1 | `docs/what_to_build/SAD/SAD_v3.2.md`، `docs/where_we_are/others/decisions/adr/*` | مقارنة SHA-256 بالأصل | مطابقة حرفية للأصل |
| DOC-02 | فهرس runbooks | لا `docs/how_to_build/policies/runbook-index.md/` | فهرس بالأدلة السبعة وحالتها "غير مكتوب" | REP-03 | P2 | `docs/how_to_build/policies/runbook-index.md` | فحص وجود | سبعة أدلة مسمّاة بلا ملفات حشو |
| DOC-03 | `xtask check-doc` | غير موجود؛ SAD لا يجتاز فحصه (SD-02) | يعمل وينجح بعد DEC-15 | RST-01، DEC-15 | P1 | `server/xtask/src/check_doc.rs` | تشغيل + حالة سلبية | مخالفة مزروعة تفشل؛ الوثائق تنجح |
| DOC-04 | تحديث README وAGENTS و`.opencode` | v2.1 وحالة قديمة | v3.2 وحالة Phase 0 الحقيقية | BAS-03، M2..M6 | P1 | `README.md`، `AGENTS.md`، `.opencode/**` | `grep` + `check:agent-config` (أو مقابله الجديد) | لا ادعاء بلا دليل |
| DOC-05 | جدول §0.8 وأرشفة v2.1 | الجدول فارغ؛ v2.1 في `docs/SAD Document` | جدول بحالة ودليل لكل صف؛ v2.1 مؤرشفة بوسم السلطة | M3..M6، DEC-03 | P1 | `docs/what_to_build/SAD/sad-0.8-status.md`، `docs/SAD Document/**` | كل صف يشير لمسار ودليل | صف بلا دليل = غير مقبول |
| ENF-01 | مجموعة البراهين السلبية الموحَّدة | لا | مرحلة CI تتحقق أن كل fixture مخالف يفشل | RST-05..07، WEB-02، MOB-02 | P0 | fixtures + `ci.yml` | تشغيل CI | فشل غير متوقع للـfixture = فشل المرحلة |
| ENF-02 | عزل legacy | legacy قد يتسرب | لا اعتماد من الأشجار الجديدة على `legacy/` | REP-01 | P1 | `xtask`/فحص CI | `grep` لمسارات legacy + حالة سلبية | مرجع مزروع يفشل |
| VER-01 | تحقق من نسخة جديدة | غير موجود | المراحل 1–8 على استنساخ جديد | CI-01..03، DOC-01..05، ENF-01..02 | P0 | CI | تشغيل مرصود | أخضر بمعرّف تشغيل |
| VER-02 | مراجعة غياب NI | لا | صفر من NI-01..NI-15 | VER-01 | P0 | المستودع | فحوص آلية وقائمة | صفر مخالفة |
| VER-03 | تقرير الأدلة | لا | كل EC بأمر وناتج ومرجع تشغيل | VER-01، VER-02 | P0 | `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` | مراجعة | 26/26 EC بدليل أو بإعلان "غير متحقَّق" بسبب |
| GAT-01 | مراجعة G0-EXIT | لا | مراجعة موقَّعة | VER-03 | P0 | `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` | توقيع المالك | توقيع مؤرَّخ |
| GAT-02 | إعلان نقطة التوقف | لا | إعلان وفق §11 | GAT-01 | P0 | `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` | مراجعة | الإعلان مكتوب |

---

## 8. Acceptance Criteria and Verification Matrix

**قاعدة الدليل.** لكل EC سجل دليل في `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` (VER-03) يتضمن: الأمر حرفياً، ناتجه، التاريخ، commit، ومعرّف تشغيل CI عند الاقتضاء. المعيار الذي يتعذر تشغيله في بيئة متاحة يُسجَّل **"غير متحقَّق"** مع السبب، ولا يُسجَّل "ناجح" (C-06، R-03).

**الحالة الراهنة لكل المعايير: غير متحقَّق (لم يبدأ التنفيذ).** لا يُعدّ ما ورد في §2.1 دليل اكتمال لأي EC؛ هو وصف للحالة الابتدائية فقط.

### 8.1 مصفوفة EC

| EC | المعيار (مختصراً) | المهام | الأمر / الدليل | بيئة لازمة | الحالة الآن |
|---|---|---|---|---|---|
| EC-01 | DEC-01/02/04/17 مسجَّلة | GOV-01..05 | مراجعة `decisions-log.md`: لكل قرار قيمة وتاريخ ومالك (`grep -E "DEC-(01\|02\|04\|17)"` ثم مراجعة يدوية) | لا شيء | غير متحقَّق |
| EC-02 | v3.2 المرجع الوحيد | BAS-03، DOC-04 | `grep -rEn "SAD[ _-]?v?2\.1" README.md AGENTS.md .opencode docs --include=*.md` — لا نتيجة خارج وثائق مؤرشفة ذات لافتة سلطة | لا شيء | غير متحقَّق |
| EC-03 | E-08 حتمي | BAS-01 | `for i in $(seq 20); do npx vitest run --project integration -t K09 \|\| break; done` من دون فشل + ملاحظة التشخيص | Node وPostgreSQL | غير متحقَّق |
| EC-04 | تشغيل CI مرصود | BAS-02، CI-01 | معرّف تشغيل وحالة الخطوات من واجهة GitHub (`gh run view <id>`) | وصول المالك | غير متحقَّق |
| EC-05 | لقطة أساس بتجزئة | BAS-04 | `sha256sum` لتوليدين متتاليين متطابقين | PostgreSQL | غير متحقَّق |
| EC-06 | legacy محجور وخضراء | REP-01، REP-04 | من `legacy/ts-kernel/`: `npm ci && npm run check`؛ `git diff -M --stat` | Node وPostgreSQL | غير متحقَّق |
| EC-07 | ملفات الجذر بمحتوى | REP-02، REP-03 | `test -s` لكل ملف في §7.1 REP-02 + مراجعة المحتوى | لا شيء | غير متحقَّق |
| EC-08 | 49 عضواً وبناء ناجح | RST-01..04 | `cargo metadata --no-deps --format-version 1 \| jq '.workspace_members\|length'` = 49؛ `cargo build --workspace` | cargo | غير متحقَّق |
| EC-09 | check-arch بقواعده | RST-05، ENF-01 | تشغيل البوابة + مجموعة fixtures (§8.2) | cargo | غير متحقَّق |
| EC-10 | check-pools بقيم §13.4 | RST-04، RST-06 | تشغيل البوابة + fixtures (§8.2) | cargo | غير متحقَّق |
| EC-11 | check-sql بقواعده | RST-07 | تشغيل البوابة + fixtures (§8.2) | cargo | غير متحقَّق |
| EC-12 | migrate يرفض الحالات | RST-08 | ثلاث حالات رفض + حالة سلبية لـ `lock_timeout` على PostgreSQL | cargo وdocker | غير متحقَّق |
| EC-13 | آلية DR-A6/A7 | RST-11 | مخالفتان مزروعتان + السليم | cargo | غير متحقَّق |
| EC-14 | نتيجة SP-01 | SPK-01 | `docs/where_we_are/others/engineering_records/spikes/SP-01.md` بإصدار PgBouncer الدقيق والنتيجة | docker | غير متحقَّق |
| EC-15 | بيئة قابلة للتكرار | ENV-01، ENV-02 | `just dev-up` على استنساخ جديد؛ فحص ملفات التثبيت | docker وjust | غير متحقَّق |
| EC-16 | تكافؤ الترحيل | DB-01..05 | تقرير الفرق: صفر اختلاف غير مفسَّر | PostgreSQL | غير متحقَّق |
| EC-17 | ثوابت DB | DB-04، DB-06، DB-07 | مجموعة `server/tests/security` + حالة سلبية لكل ثابت | cargo وdocker | غير متحقَّق |
| EC-18 | `contracts/` والـEnvelope | CON-02 | التحقق من أمثلة العقود بمخططاتها | cargo | غير متحقَّق |
| EC-19 | vectors بتطابق | CON-03 | مشغّل Rust + vector خاطئ عمداً؛ حالة اللغتين الأخريين مسجَّلة | cargo | غير متحقَّق |
| EC-20 | SP-08 واللقطات | CON-01، CON-04 | `SP-08.md` + تعديل لقطة يدوياً يُسقط الفحص | cargo ومولّدات | غير متحقَّق |
| EC-21 | web يُبنى وDR-W | WEB-01..03 | `pnpm -r build`، ESLint على fixtures | pnpm | غير متحقَّق |
| EC-22 | mobile يُحلَّل وDR-M | MOB-01..03 | `flutter analyze` + fixtures | flutter | غير متحقَّق |
| EC-23 | ci/nightly خضراء | CI-01..03 | معرّفا تشغيل مرصودان | وصول المالك | غير متحقَّق |
| EC-24 | check-doc ينجح | DOC-03 | `cargo xtask check-doc` + حالة سلبية | cargo | غير متحقَّق |
| EC-25 | §0.8 وADR وrunbooks | DOC-01، DOC-02، DOC-05 | كل صف بمسار ودليل؛ SHA-256 لنسخة SAD | لا شيء | غير متحقَّق |
| EC-26 | تحقق نظيف وغياب NI | VER-01..03، GAT-01..02 | استنساخ جديد + المراحل 1–8 + قائمة NI | كل ما سبق | غير متحقَّق |

### 8.2 مصفوفة البراهين السلبية (ENF-01)

لا تُحتسب بوابة إنفاذ منجزة إلا إذا فشلت على مخالفتها المزروعة **بالسبب المتوقع** (فشل لسبب آخر لا يُحتسب).

| البوابة | القاعدة | fixture مخالف يجب أن يفشل | المصدر |
|---|---|---|---|
| check-arch | DR-A1 | crate تنفيذ يعتمد على تنفيذ وحدة أخرى | SAD 10.5 |
| check-arch | DR-A2 | crate غير `ums-server`/`ums-system-tests` يعتمد على تنفيذ | 10.5 |
| check-arch | DR-A3 | platform crate يعتمد على وحدة | 10.5 |
| check-arch | DR-A4 | crate واجهة يعتمد على `sqlx` أو `axum` أو Tokio IO | 10.5 |
| check-arch | DR-A5 | اعتماد عكسي عبر الأحداث بين crates واجهة | 10.5 |
| RST-11 | DR-A6 | `PgPool` خام داخل وحدة | 10.5 |
| RST-11 | DR-A7 | `tokio::spawn` داخل معاملة | 10.5 |
| check-pools | مجموع pool_size | مجموع ≠ 69 | 13.4 |
| check-pools | ΣClients / الميزانية | ≠ 101 أو ميزانية ≠ 100 | 13.4 |
| check-pools | السقوف | نسبة تتجاوز 1.25 (exam/integrity/identity) أو 2.0 (غيرها) | 13.4 |
| check-sql | SET/LISTEN | `SET` غير محلي أو `LISTEN` | 13.2 |
| check-sql | SECURITY DEFINER | دالة بلا `SET search_path` أو بلا سحب EXECUTE من PUBLIC | 12.2 |
| check-sql | FORCE RLS | جدول أعمال بلا ENABLE/FORCE | 12.2، 12.3 |
| migrate | ترتيب | طابع زمني مكرر | 12.9 |
| migrate | ترتيب | إدراج بين مطبَّقين | 12.9 |
| migrate | checksum | تعديل ملف مطبَّق | 12.9 |
| migrate | `lock_timeout` | DDL بلا `lock_timeout` | 12.9 |
| web ESLint | DR-W1 | استيراد بين feature وأخرى أو بين التطبيقين | 10.5 |
| web ESLint | DR-W2 | المال عبر `Number` | 10.5 |
| web ESLint | DR-W3 | استدعاء عميل API خارج `@ums/http` | 10.5 |
| mobile | DR-M1 | ملف Kotlin/Java خارج `ums_native` | 10.5 |
| mobile | DR-M2 | feature تستورد feature | 10.5 |
| mobile | DR-M3 | عميل مولَّد فيه مسار غير `/bff` و`/sync` | 10.5 |
| check-doc | §30.6 | معرّف مذكور في §22/§26/§28 وغائب عن §0.6، أو معرّف معرَّف في موضعين | 0.6 |
| ENF-02 | عزل legacy | مرجع من شجرة جديدة إلى `legacy/` | هذه الخطة |

### 8.3 مطابقة مراحل CI (SAD §23.1) مع Phase 0

| المرحلة | الحالة في Phase 0 | المهام |
|---|---|---|
| 1 Lint وتنسيق | ضمن النطاق | RST-01، WEB-03، MOB-01 |
| 2 الحدود | ضمن النطاق | RST-05..07، RST-11، WEB-02، MOB-02/03 |
| 3 وحدات | ضمن النطاق على ما هو موجود فقط (لا منطق نطاق) | RST-09 |
| 4 vectors | ضمن النطاق للأجزاء المنفَّذة (CON-03) | CON-03 |
| 5 RLS وتكامل | ضمن النطاق لثوابت DB فقط | DB-06 |
| 6 العقود والترحيل | ضمن النطاق | DB-07، CON-04 |
| 7 سلسلة التوريد | ضمن النطاق (nightly) | CI-02 |
| 8 اتساق الوثائق | ضمن النطاق (بعد DEC-15) | DOC-03 |
| 9–13 | **خارج النطاق** (NI-07، NI-08) | — |

---

## 9. Risks, Blockers, and Open Decisions

### 9.1 تصنيف الحاجبات (بحسب SAD §0.6)

القيم الثلاث للعمود "Blocks": *بدء التنفيذ* (لا يبدأ بناء الجزء المتأثر قبل الحسم)، *الإطلاق* (البناء مسموح والتشغيل الفعلي لا)، *لا* (قابل للتأجيل).

**أ. حاجبات بدء التنفيذ (بحسب §0.6 و§28.1) وأثرها على Phase 0:**

| المعرّف | المسألة | الجزء المحجوب بحسب SAD | الأثر على Phase 0 |
|---|---|---|---|
| SAD-OI-13 | توقيع BRD | "كل الأجزاء" | **غير محسوم.** تفسير أن Phase 0 إصلاح وأساسات لا "تنفيذ" هو DEC-01. رفضه يوقف M2 فصاعداً (R-02) |
| SAD-OI-19 | جاهزية الفريق | الخلفية والموبايل | يؤثر على M3 فصاعداً بالتفسير نفسه (R-07) |
| SAD-OI-08 | أدنى إصدار Android وسياسة الفئة C | تطبيق الموبايل | يمس MOB-01 فقط؛ `minSdk` مؤقت ومعلَن غير قرار |
| SAD-OI-14 | القيمة الافتراضية لـ `conditional_sitting` | منطق الأهلية | لا أثر (NI-01) |
| ADR-22 / بند 15 | الأهلية بثلاث بوابات | منطق الأهلية | لا أثر (NI-01) |
| بند 21 (ADR-29) | Flutter وحدود native | ميزات تعتمد SP-03/04/05 | لا أثر (NI-11)؛ SP-03/04/05 لا تُنفَّذ في Phase 0 |
| بند 22 (ADR-31) | تهيئة مفاتيح الجهاز | حتى ينجح SP-04 | لا أثر (NI-11) |

**ب. حاجبات الإطلاق (لا تحجب Phase 0، وتُسجَّل فقط):** SAD-OI-04، 05، 06، 09، 15، 16، 18، 21، 22، 23، 24، 25، 26؛ والبوابات G-POOL وG-EVT وG-SEC وG-OFF وG-DR وG-BLE وG-MOB (NI-09)؛ وCR-02 (الموقَّع 2026-12-19).

**ج. مؤجَّل (Blocks = لا):** SAD-OI-07، 10، 11، 17، 20؛ وبند §0.6 رقم 39 (جرد الحالة الفعلية §0.8) — وهذا يُملأ في DOC-05 كجزء من Phase 0 رغم أنه غير حاجز.

> **ملاحظة صحة.** بحسب فحص `grep` على §28.1: المعرّفات SAD-OI-01..03 و12 غائبة عن جدول §28.1 دون تفسير ظاهر. لم أفترض أنها مستهلَكة (IG-06).

### 9.2 القرارات المفتوحة (DEC-01..DEC-17)

لا توجد قيمة مفروضة هنا لأي قرار: **الخيارات المدرجة ليست توصية**، والقرار لصاحبه. عمود "حاجز لـ" يحدد أول مهمة تتعطل.

| DEC | القرار | المالك المقترح | الخيارات المعروفة | حاجز لـ | تصنيف | أثر Phase 0 |
|---|---|---|---|---|---|---|
| DEC-01 | تعريف Phase 0 ونطاقه ونقطة توقفه (§4.3) | Product Owner | اعتماد التعريف المقترح؛ تعديله؛ رفضه | M2 (`G0-ENTRY`) | بدء التنفيذ | إن رُفض التفسير يتوقف العمل بعد M1 |
| DEC-02 | SAD v3.2 المرجع الملزم الوحيد وحالته "Proposed" | Product Owner | اعتماد كما هو؛ اعتماد بعد توقيعه | M2 (`G0-ENTRY`) | بدء التنفيذ | يحدد BAS-03 وDOC-04 |
| DEC-03 | معاملة وثائق v2.1 (`docs/SAD Document/HLD/SAD_v2-1.md` وغيرها) | Product Owner | أرشفة بلافتة؛ حذف | BAS-03، DOC-05 | بدء التنفيذ (لـ DOC-05) | يحدد شكل الأرشفة |
| DEC-04 | مصير كود TS: حجر أم حذف | Product Owner | حجر في `legacy/ts-kernel/`؛ حذف (يُفقد أساس المقارنة) | REP-01 (`G0-ENTRY`) | بدء التنفيذ | الخطة مبنية على الحجر (MP-08) |
| DEC-05 | موضع جدول المستأجر: `platform.tenant` أم `tenancy.tenant` | الفريق المعماري | نقل إلى `tenancy` (SAD §6.1: `tenant` ضمن `tenancy`)؛ إبقاؤه في `platform` | DB-03 | بدء التنفيذ (لـ M4) | يحدد DB-03 وDB-05 |
| DEC-06 | بيئة تطوير مدعومة بدل Termux | Product Owner والفريق | Linux/CI؛ غير ذلك | ENV-02 | لا | يحدد نطاق ENV-02 |
| DEC-07 | إصدارات الأدوات المثبَّتة (Rust، pnpm/Node للويب، Flutter/Dart، PostgreSQL ≥16، PgBouncer ≥1.23) | الفريق | SAD يشترط التثبيت ولا يحدد أرقام Rust (IG-02) | RST-01 | بدء التنفيذ (لـ M3) | يحدد RST-01 وENV-02 |
| DEC-08 | عرض MAC في المعرّف العام | الفريق المعماري | SAD AC-039 = `hmac8` (8 بايت)؛ المستودع يخالف أو يتعارض (IG-09) | CON-03 | لا | يحدد vectors `public-id` |
| DEC-09 | حقول الـEnvelope | الفريق المعماري | SAD §17.3: `event_id`، `event_type`، `schema_version`، `tenant_id`، `occurred_at`، `correlation_id`، `producer`، `payload`؛ المستودع يضيف `event_version`، `aggregate_type/id/seq`، `metadata`، `causation_id` | CON-02 | بدء التنفيذ (لـ M5) | يحدد `envelope.schema.json` |
| DEC-10 | الأدوار الإضافية (`app_sample` وأي دور بلا مقابل في §12.2) | الفريق المعماري | نقل؛ إعادة تسمية؛ إزالة مع `sample` | DB-01 | بدء التنفيذ (لـ M4) | يحدد DB-01 وDB-03 |
| DEC-11 | TTL للـIdempotency: 24 ساعة (SAD §11.1) أم 48 (`DEFAULT_TTL_HOURS`) | الفريق المعماري | 24؛ 48 | Phase 1 (لا حاجز لـ Phase 0) | لا | يُسجَّل ويُرحَّل |
| DEC-12 | آلية قاعدة "custom Clippy" (DR-A7) | الفريق | SAD يذكرها دون آلية (IG-04)؛ الخيارات: أداة lint مخصصة (مثل dylint)، فحص مبني على تحليل الشيفرة في `xtask`. **لا أختار.** | RST-11 | بدء التنفيذ (لـ RST-11) | يحدد RST-11 وENF-01 |
| DEC-13 | `search_path` في SECURITY DEFINER (SD-01) | الفريق المعماري والأمن | نص SAD §12.2 حرفياً (`pg_catalog, {schema}`)؛ الصيغة الحالية (`{schema}, public, pg_temp`)؛ صيغة ثالثة. يحتاج تعديل SAD أو استثناء مسجَّل | RST-07، DB-04 | بدء التنفيذ (لـ RST-07) | بدونه لا تُكتب قاعدة `check-sql` لـ SECURITY DEFINER |
| DEC-14 | ترخيص المشروع | Product Owner | SAD §10.2: "[To be completed: project license]" (IG-03) | REP-02 (ملف LICENSE وحده) | لا | يحجب EC-07 فقط حتى القرار |
| DEC-15 | اتساق SAD الداخلي (SD-02) | Product Owner والفريق المعماري | إصدار SAD معدَّل بإكمال §0.6؛ أو allowlist مسجَّلة في check-doc. SAD نفسه لا يُعدَّل هنا (C-05) | DOC-03 | بدء التنفيذ (لـ DOC-03) | بدونه لا ينجح EC-24 |
| DEC-16 | نطاق MVP في خطط المستودع مقابل SAD §1.4 ("كل وظائف BRD في الإصدار الأول") | Product Owner | اعتماد SAD §1.4؛ اعتماد تقسيم MVP بقرار صريح (ISSUE-024 وOI-07 مفتوحان) | Phase 1 (لا حاجز لـ Phase 0) | لا | يُسجَّل ويُرحَّل |
| DEC-17 | بيئة التحقق (أين تُشغَّل cargo/pnpm/flutter/docker وبأي إصدارات) | Product Owner والفريق | جهاز مطوّر؛ CI؛ غير ذلك. بيئة الفحص الحالية بلا cargo/pnpm/flutter/docker | M2 (`G0-ENTRY`) | بدء التنفيذ | إن لم تتوفر بيئة تُسجَّل معايير M3+ "غير متحقَّق" (R-03) |

### 9.3 سجل المخاطر (R-01..R-16)

| ID | الخطر | الاحتمال | الأثر | المعالجة / الإنذار المبكر | مرتبط بـ |
|---|---|---|---|---|---|
| R-01 | يتعذر تشخيص جذر E-08 | متوسط | مرتفع: الأساس غير مستقر | تشخيص بسجلات؛ ممنوع إخفاؤه بـ retry أو مهلة أطول؛ إن تعذر يُسجَّل EC-03 "غير متحقَّق" ويُرفع للمالك | F-01، BAS-01 |
| R-02 | يفسّر المالك SAD-OI-13/19 (حاجز بدء التنفيذ) كمانع لـ Phase 0 كله | متوسط | مرتفع: يتوقف M2+ | قرار DEC-01 صريح قبل `G0-ENTRY`؛ M0/M1 لا تتأثران | §9.1 |
| R-03 | أدوات التحقق غير متاحة (cargo، pnpm، flutter، docker) | مرتفع (حالياً) | مرتفع | DEC-17؛ ما لا يُشغَّل يبقى "غير متحقَّق" ولا يُقدَّم كناجح | C-06 |
| R-04 | المستودع خاص ولا يمكن رصد CI من خارجه | مرتفع | متوسط | يعتمد BAS-02 على وصول المالك | F-04 |
| R-05 | تطبيق نص SAD §12.2 حرفياً يعيد فتح ثغرة تظليل الجداول المؤقتة | متوسط | مرتفع (أمني) | لا يُغيَّر `search_path` قبل DEC-13؛ اختبار سلبي في DB-06 | SD-01 |
| R-06 | ضجيج أو انحراف في فرق التكافؤ، أو تغيّر تجزئة SQL بالنقل | متوسط | متوسط | مقارنة كتالوج لا نص؛ `git mv` مع `sha256sum` قبل/بعد؛ كل اختلاف مصنَّف | REP-01، DB-05 |
| R-07 | ضعف خبرة الفريق في Rust/Flutter (SAD AR-01، SAD-OI-19) | مرتفع | مرتفع | قوالب ومراجعة إلزامية بحسب SAD؛ لا تُخفَّض بوابات لتسريع الإنجاز | M3 |
| R-08 | هيكل بلا إنفاذ يُحتسب إنجازاً (ملفات فارغة، بوابات تنجح دائماً) | مرتفع | مرتفع | MP-03؛ ENF-01 (البراهين السلبية)؛ تحقق من نسخة جديدة في M8 | EC-09..13، EC-21..22 |
| R-09 | تسلل Phase 1 (منطق نطاق، endpoint، جدول أعمال) | متوسط | متوسط | قائمة NI؛ VER-02؛ مراجعة كل PR ضد NI | §4.5 |
| R-10 | صيانة مزدوجة بين legacy والجديد | متوسط | متوسط | legacy للقراءة والمقارنة فقط؛ ENF-02؛ لا إصلاح ميزات فيه | REP-01 |
| R-11 | يفشل SP-01 (`[users]` في PgBouncer) | منخفض-متوسط | متوسط | البديل المنصوص: alias لكل وحدة في `[databases]`؛ يُعدَّل check-pools وفق النتيجة | SPK-01 |
| R-12 | مولّدات OpenAPI 3.1 (TS/Dart) غير صالحة (SP-08) | متوسط | متوسط | تسجيل النتيجة؛ بديل مسجَّل لا اختراع أداة | CON-01 |
| R-13 | تعذر Flutter في CI | متوسط | متوسط | يُسجَّل EC-22 "غير متحقَّق" عند الاقتضاء | MOB-01 |
| R-14 | عدم تطابق حسابات الأحجام (§13.4) مع ملفات Pools أو عدم اتساق في SAD | منخفض | متوسط | الحساب المرجعي المتحقَّق: Σpool_size=69، ΣClients=101، الميزانية=69+3+4+4+3+17=100، والنسب ضمن السقوف؛ أي اختلاف يفشل check-pools | RST-06 |
| R-15 | لقطة الأساس من قاعدة غير نظيفة | منخفض | مرتفع | تُبنى من قاعدة فارغة (لا من `ucs` الحية) وتُولَّد مرتين | BAS-04 |
| R-16 | SAD v3.2 غير موقَّع (D-02 "[To be completed]"، وبنود "Proposed") ويتغير لاحقاً | متوسط | متوسط | الخطة تتبع نص v3.2 كما هو؛ تغيير SAD لاحقاً يستلزم مراجعة المهام المتأثرة | IG-01 |

### 9.4 عيوب في SAD نفسه (لا تُصحَّح هنا)

| ID | العيب | الدليل | القرار المطلوب |
|---|---|---|---|
| SD-01 | `search_path = pg_catalog, {schema}` في §12.2 بلا `pg_temp`. في PostgreSQL، إن لم يُذكر `pg_temp` صراحةً في `search_path` فإنه يُبحث فيه أولاً للعلاقات، فتظلّل الجداول المؤقتة. المستودع يستعمل `{schema}, public, pg_temp` في 40 دالة | SAD §12.2؛ استعلام الدوال الحية | DEC-13 |
| SD-02 | SP-01 وSP-02 وSP-07 وSP-08 وأرقام ADR (15، 21، 23، 24، 35 …) مذكورة في §22/§26/§28 وغائبة عن جدول §0.6، بينما نص §0.6 يشترط أن يتحقق check-doc من وجودها | SAD §0.6، §22.4، §26 | DEC-15 |

### 9.5 سجل الحمل إلى Phase 1 (Carry-forward)

| البند | المصدر | الحالة عند `G0-EXIT` المتوقعة |
|---|---|---|
| تنفيذ Rust لـ kernel (`tenant_tx()`، outbox/relay، audit، idempotency، مؤقّتات) | K-03..K-12 | غير منفَّذ؛ legacy هو oracle |
| حذف `legacy/ts-kernel/` | DEC-04، MP-08 | بعد تكافؤ Rust مثبت |
| DEC-11 (TTL) وDEC-16 (نطاق MVP) | §9.2 | مفتوحان |
| نتائج BAS-05 المصنَّفة "يُرحَّل Phase 1" | `legacy-issue-register.md` | بحسب ناتج BAS-05 (لا أعرفها الآن) |
| SP-03، SP-04، SP-05، SP-06، SP-07 | SAD §22.4 | غير مُجرَّاة |
| بنود §9.1-أ (SAD-OI-14، ADR-22، 21، 22) | SAD §0.6 | مفتوحة |

### 9.6 ما لا يمكن التحقق منه الآن (فجوات المعلومات IG-01..IG-11)

لم يُخمَّن أي منها؛ كل واحدة تحتاج مصدراً أو قراراً.

| ID | الفجوة | لماذا لا يمكن التحقق | ما يلزم |
|---|---|---|---|
| IG-01 | تاريخ قرار D-02 ومحضره/توقيعه | SAD يتركها "[To be completed]" | توقيع المالك |
| IG-02 | أرقام إصدارات Rust وأدوات الويب والموبايل | SAD يشترط التثبيت ولا يحدد القيم | DEC-07 |
| IG-03 | ترخيص المشروع | SAD "[To be completed]" | DEC-14 |
| IG-04 | آلية "custom Clippy rule" لـ DR-A7 | SAD يشير إلى §11.3 دون تحديد الآلية | DEC-12 |
| IG-05 | حالة CI التاريخية وأي تشغيل سابق | المستودع خاص؛ API العامة 404 | وصول المالك (BAS-02) |
| IG-06 | محتوى ADR-01..04، 06..09، 11، 12، 13، 14، 18، 19، 26، 27؛ وغياب SAD-OI-01..03 و12 من الجدول | SAD نفسه يقول إنها غير موجودة في النص المتاح؛ الأخيرة بلا تفسير | أرشيف النسخ 1.1/2.0 أو ملفات ADR الأصلية |
| IG-07 | أدنى إصدار Android وسياسة الفئة C | SAD-OI-08 مفتوح | قرار الفريق والمالك |
| IG-08 | أي من قواعد الاختبار المتبقية (~15) سبق تشغيلي وأيها من تشغيلي | لا سجل لإنشائها | جرد قبل OPT-02 |
| IG-09 | عرض MAC الفعلي للمعرّف العام: قراءتي لـ `public-id.ts` تشير إلى 16 بايت، وISSUE-013 يذكر 48 بت | لم أتحقق بتجربة | DB-01/CON-03 ثم DEC-08 |
| IG-10 | محتوى `SAD_v2-2.md` و`opencode-phase0-hardening-and-repo-cleanup.md` وعلاقتهما بالخطة | مرفقان لم يُقرآ (خارج المصادر المعتمدة) | تأكيد المالك أنهما خارج النطاق |
| IG-11 | تركيبة الفريق وخبرته الفعلية (SAD-OI-19) | لا معلومات في المستودع | المالك |

---

## 10. Final Phase 0 Completion Checklist

لا يُعلَّم بند إلا بدليل مرفق في `g0-exit-report.md` (§8). **الحالة الراهنة: كل البنود غير مُنجزة.**

### 10-أ. الحوكمة
- [ ] DEC-01 وDEC-02 وDEC-04 وDEC-17 مسجَّلة بقيمة وتاريخ ومالك (EC-01)
- [ ] DEC-03 وDEC-05 وDEC-07 وDEC-09 وDEC-10 وDEC-12 وDEC-13 وDEC-15 مسجَّلة قبل أول مهمة تعتمد عليها (§9.2)
- [ ] DEC-06 وDEC-08 وDEC-11 وDEC-14 وDEC-16: مسجَّلة أو مرحَّلة صراحةً مع أثرها على EC
- [ ] نتيجة `G0-ENTRY` مسجَّلة

### 10-ب. إصلاح الحالة
- [ ] E-08 حتمي بتشخيص موثَّق (EC-03)
- [ ] لا وثيقة نشطة تسمّي v2.1 ملزماً (EC-02)
- [ ] تشغيل CI حقيقي مرصود بمعرّف (EC-04)
- [ ] لقطة أساس DB بتجزئة مكرَّرة (EC-05)
- [ ] ISSUE-001..028 مصنَّفة بمرجع شيفرة أو اختبار (BAS-05)

### 10-ج. البنية
- [ ] legacy محجور وبواباته خضراء (EC-06)؛ لا مرجع مكسور
- [ ] ملفات الجذر بمحتوى حقيقي (EC-07)؛ LICENSE بحسب DEC-14
- [ ] 49 عضواً في workspace وبناء ناجح (EC-08)
- [ ] `web/` و`mobile/` و`contracts/` و`deploy/` و`db/seeds` بمحتوى لا بـ `.gitkeep` وحيد

### 10-د. بوابات الإنفاذ (كل بند يشمل برهانه السلبي)
- [ ] check-arch DR-A1..A5 (EC-09)
- [ ] check-pools: 69/101/100 والسقوف (EC-10)
- [ ] check-sql (EC-11)
- [ ] xtask migrate: التكرار، الإدراج، تغيير مطبَّق، `lock_timeout` (EC-12)
- [ ] DR-A6/A7 (EC-13)
- [ ] DR-W1..W3 (EC-21)
- [ ] DR-M1..M3 (EC-22)
- [ ] check-doc (EC-24)
- [ ] ENF-01 يثبت أن كل fixture مخالف يفشل بالسبب المتوقع
- [ ] ENF-02: لا اعتماد على `legacy/`

### 10-هـ. قاعدة البيانات والعقود
- [ ] تكافؤ الترحيل: صفر اختلاف غير مفسَّر (EC-16)
- [ ] ثوابت RLS وappend-only وREVOKE وsearch_path (EC-17)
- [ ] بذرة AA/BB خارج السلسلة (DB-08)
- [ ] `contracts/` والـEnvelope (EC-18)، vectors (EC-19)، SP-08 واللقطات (EC-20)
- [ ] SP-01 مسجَّل (EC-14)

### 10-و. CI والتوثيق
- [ ] `ci.yml` المراحل 1–8 و`nightly.yml` بتشغيل مرصود أخضر (EC-23)
- [ ] ملفات release/mobile-release/load-tests تفشل بـ NI-15 ومسجَّلة "غير منفَّذ"
- [ ] جدول §0.8 مملوء بدليل لكل صف؛ SAD منسوخ بتجزئة مطابقة؛ فهرس ADR وrunbooks (EC-25)
- [ ] README وAGENTS و`.opencode` على v3.2 وحالة حقيقية (DOC-04)
- [ ] بيئة تطوير قابلة للتكرار وإصدارات مثبتة (EC-15)

### 10-ز. الإقفال
- [ ] VER-01 على استنساخ جديد أخضر بمعرّف تشغيل
- [ ] VER-02: صفر من NI-01..NI-15
- [ ] VER-03: 26/26 EC بدليل، أو بإعلان "غير متحقَّق" بسبب (لا يُفتح `G0-EXIT` مع أي EC "غير متحقَّق" إلا بقرار المالك الصريح)
- [ ] GAT-01 موقَّعة، GAT-02 مكتوب

---

## 11. Explicit Stop Point and Phase 1 Boundary

### 11.1 نقطة التوقف

عند فتح `G0-EXIT` **يتوقف المشروع**. لا يُنشأ أي فرع أو مهمة أو ملف من Phase 1 قبل قرار صريح مكتوب من المالك. الاكتمال يُعلَن في `g0-exit-report.md` (GAT-02) ولا يُستنتج من غياب العمل.

### 11.2 شروط فتح `G0-EXIT`

1. EC-01..EC-26 كلها بدليل مرفق؛ أي EC "غير متحقَّق" يمنع الفتح ما لم يقرر المالك صراحةً وبقرار مكتوب قبوله مع تسمية المخاطرة.
2. VER-01 أخضر على استنساخ جديد بمعرّف تشغيل.
3. VER-02: لا شيء من NI-01..NI-15 موجود.
4. توقيع GAT-01.

### 11.3 ما ينتهي إليه Phase 0 (ما يوجد عند التوقف)

| موجود | غير موجود (عمداً) |
|---|---|
| مستودع بشجرة SAD §10.2 (الأجزاء المحددة) | أي وظيفة نظام |
| Rust workspace بـ 49 عضواً يُترجم، بلا منطق | منطق نطاق في أي من الوحدات الـ16 |
| بوابات الإنفاذ (المراحل 1–8) بعاملة وبراهينها السلبية | endpoint أو BFF أو sync (NI-02) |
| سلسلة ترحيل بتخطيط ADR-38 بتكافؤ مثبت مع الأساس | جداول أعمال (NI-03) |
| `contracts/` وvectors المنفَّذة | تنفيذ Rust لـ kernel (NI-05) |
| `web/` و`mobile/` هيكل يُبنى بقواعد حدود | شاشات أو ميزات (NI-11، NI-12) |
| legacy TS محجور كـ oracle | حذف legacy (NI-06) |
| وثائق على v3.2 وجدول §0.8 بدليل | بناء صور أو نشر أو E2E أو إنتاج (NI-07، NI-08) |

### 11.4 حدود Phase 1 (ما يُسمح به بعد القرار فقط)

- **يدخل Phase 1:** تنفيذ Rust لقدرات kernel المنصة (`tenant_tx()`، outbox/relay، audit، idempotency، المؤقّتات) بتكافؤ مقابل oracle؛ حذف legacy بعد التكافؤ؛ ثم حسم DEC-11 وDEC-16؛ ثم أي منطق نطاق.
- **لا يدخل Phase 1 تلقائياً:** أي حاجز إطلاق (§9.1-ب)، وأي بوابة G-*، وأي بند من §9.1-أ لم يُحسم (SAD-OI-13 وSAD-OI-19 خصوصاً إن لم يُحسما قبل بدء التنفيذ الوظيفي).
- **شرط البدء:** قرار مالك مكتوب يحدد نطاق Phase 1، ويؤكد حالة SAD-OI-13/19، ويحدد بيئة التحقق.

> **تحقق الشرط (2026-12-19):** سُجِّل القرار الكتابي في
> `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md` (نطاق Phase 1 = خطة PF
> §§1.2–1.3؛ `AD-01` معتمد؛ `SAD-OI-13` و`SAD-OI-19` مغلقان منذ 2026-12-18؛ بيئة التحقق Linux/GitHub
> Actions وفق `DEC-17`)، ووُقِّعت خطة PF v1.5 (`SIG-EP-PF`) في 2026-12-19. هذا سجل تحقق فقط ولا يغيّر
> متن الخطة المعتمدة.

### 11.5 ما لا تفعله هذه الوثيقة

لا تدّعي أن المستودع الحالي متوافق مع SAD v3.2 في أي مجال؛ ولا تستبدل قراراً من SAD بتفضيل؛ ولا تضع قيمة لأي DEC. كل ما لم يمكن التحقق منه مذكور في §9.6، وحالة كل EC الآن "غير متحقَّق" (§8.1).
