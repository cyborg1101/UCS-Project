# سجل تنفيذ Phase 0 (سجل تشغيل — ليس تقرير G0-EXIT)

- **المصدر:** `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` (v1.1) §0 وطريقة التحقق §8.
- **التاريخ:** 2026-12-04.
- **الحالة العامة:** **Phase 0 غير مكتملة.** لم يُبلغ G0-EXIT. الشرط «ناجح» لا يُمنح إلا بدليل.
- **الفرع:** `main`. **Push:** لم يُنفَّذ (انظر البند P-1).

## 1. حالة المهام (وفق الخطة)

| المعرّف | المهمة | الحالة | الدليل |
|---|---|---|---|
| BAS-01 | إصلاح E-08 / K09-T04 | ناجح (محلياً) | `f50d542`؛ `vitest -t K09` 20/20 بعد الإصلاح؛ 3 إخفاقات من 20 قبله |
| BAS-04 | لقطة الأساس | ناجح جزئياً (EC-05) | `docs/where_we_are/others/evidence/phase-0/baseline/*`؛ بناءان متطابقان بعد إزالة `\restrict`/`\unrestrict` |
| DOC-01 | نسخة SAD v3.2 + فهرس ADR وقالبه | ناجح جزئياً | `docs/what_to_build/SAD/SAD_v3.2.md` مطابق بالـhash (`db2175e9…c0012a`)؛ `docs/how_to_build/policies/adr-process.md` و`docs/how_to_build/templates/adr-template.md` (صفر ملف ADR مكتوب — مُعلَن) |
| BAS-03 | لافتات السلطة وتصحيح المراجع | ناجح جزئياً (EC-02 غير متحقق بالكامل) | انظر §2 |
| GOV-01..05 | سجل القرارات وG0-ENTRY | ناجح (تسجيل بقيم عاملة) | `docs/where_we_are/others/decisions/phase0-decisions-log.md`؛ DEC-12..15 و16 مفتوحة |
| — | typecheck بعد تعديل K09 | ناجح | `npm run typecheck` exit 0 |
| — | lint بعد تعديل K09 | ناجح | `npm run lint` exit 0 |
| BAS-02 | رقم تشغيل CI حقيقي | **غير متحقَّق** | يتطلب push (P-1) |
| BAS-05 | تصنيف ISSUE-001..028 | ناجح (تصنيف بالدليل) | §7؛ `legacy-issue-register.md` |
| OPT-01/02 | اختياريان | لم يبدأ | — |
| REP-01..04 (M2) | حجر legacy وتخطيط الجذر | ناجح؛ REP-02 جزئي (بلا LICENSE) | §7 |
| RST-01 (M3) | Rust workspace skeleton | ناجح ضمن شروطه | §8 |
| RST-02..11، SPK-01، ENV-01..02 (M3) | الصناديق والبوابات والبيئة | لم يبدأ | §8 (RST-02 هي التالية) |
| DB-01..08 (M4) | قاعدة البيانات | لم يبدأ | — |
| CON-01..04 (M5) | العقود | لم يبدأ | — |
| WEB/MOB (M6) | الويب والموبايل | لم يبدأ | — |
| CI/DOC/ENF (M7) | CI والتوثيق والإنفاذ | جارٍ — **CI-01 مقبولة** (تشغيل `48109686742`، 11/11 مهمة، 114/114 خطوة)؛ CI-02 وCI-03 **منفَّذتان ومسجَّلتان، غير مقبولتين** (0 تشغيل لكلٍّ منهما، مُثبَت بالـAPI)؛ DOC-01/02 منفَّذتان؛ ENF-01/02 منفَّذتان محلياً (ENF-02 ليست مرحلة CI بقرار)؛ **DOC-03 منفَّذة ومتحقَّقة وEC-24 مستوفى** (DEC-15 معتمد 2026-12-09: allowlist مسجَّلة بـ15 استثناءً، البوابة تنجح وتُظهر كل استثناء) — SD-02 يبقى مفتوحاً في الوثيقة (C-05)؛ DOC-05 مالك سطر §0.8؛ المرحلة 7 محجوبة (DEC-14 + RUSTSEC)؛ **M7 غير مقبولة** — EC-23 وEC-25 مفتوحان | §15، §16، §17، §18، §19، §20 |
| VER/GAT (M8) | التحقق و`g0-exit-report.md` | لم يبدأ | — |

## 2. BAS-03 (EC-02)

- **ما تم:** إضافة تنبيه سلطة v3.2 إلى `README.md` و`AGENTS.md`. استبدال الإشارات الملزمة لـ v2.1 في `.opencode/` (ملفات الوكلاء والأوامر والسياق والمهارات وworkflow) وفي README. وسم وثائق v2.1 التي تُعدّ مرجعاً (`MVP_Implementation_Plan.md`، `Phase0_Kernel_TDD_Plan.md`، تقرير hygiene) بتنبيه سلطة دون تعديل محتواها (DEC-03 جزئياً).
- **نتيجة grep EC-02:** `grep -rEn "SAD[ _-]?v?2\.1" README.md AGENTS.md .opencode docs --include=*.md` ينتج 21 سطراً قبل الوسم وتبقى بعده إشارات في:
  - وثائق مُوسومة كمرجع تاريخي (MVP plan، Phase0 TDD plan، hygiene report)، وسطر تنبيه في كل منها.
  - `apps/worker/src/*` و`tools/ci/pool-topology.ts`: تعليقات كود تذكر SAD v2.1 §10.4 (خارج نطاق grep الوثائق، لكنها تحتاج تحديث في M1/M7).
  - سجل `issues.md`: ملاحظات تاريخية مرجعية.
- **الحكم:** EC-02 **غير متحقَّق بالمعنى الحرفي** (لا صفر حرفياً). المعيار الحرفي «صفر وثيقة نشطة تسمّي v2.1 ملزماً» مستوفى للوثائق النشطة في README/AGENTS/.opencode، ويبقى تنفيذ DOC-05 (أرشفة فعلية) والتعليقات في الكود. هذا قرار يُرفع للمالك لتحديد هل تُعدّ الوثائق المُوسومة «غير نشطة».

## 3. أدوات DEC-17 (ENV)

| الأداة | النتيجة | الدليل |
|---|---|---|
| cargo / rustc | مثبّت | `rustc 1.100.1 (20ddd0171 2026-11-25)` عبر rustup الرسمي (`--profile minimal`) |
| pnpm | مثبّت | `pnpm 9.15.9` عبر `npm install -g pnpm@9` |
| Node | موجود | `v22.23.4` |
| Flutter / Dart | **غير متحقَّق** | استُنسخ SDK من GitHub (`stable`) إلى `~/.local/flutter-sdk`. بناء أداة Flutter توقف بإنهاء العملية (exit 137، على الأرجح نفاد ذاكرة؛ الذاكرة الكلية 985MB). لم يُنفَّذ `flutter --version` بنجاح. يُعاد المحاولة على جهاز بذاكرة أكبر أو في CI |
| Docker | **غير متحقَّق / غير متوفر** | لا يوجد `dockerd` ولا daemon يعمل في البيئة |
| PostgreSQL | موجود | `psql`/`pg_dump` 17.11 |

- **ملاحظة:** `/tmp` مساحته 493MB (tmpfs) وامتلأ أثناء تنزيل Flutter؛ حُذف ما أنشأته فيه فقط. الأدوات المثبتة في `~/.cargo` و`~/.local`.

## 4. مشكلات مفتوحة وبلاغات

- **P-1 (خارجي — إذن):** `git push origin main` غير ممكن من هذه البيئة. `setup_github_environment` ردّ بأن عمليات GitHub في هذا المشروع للمالك فقط، ولا يُعاد المحاولة. **لم يُنفَّذ أي push ولا أي أمر GitHub مصادق في هذا الدور.** الالتزامات غير المدفوعة محلياً: انظر §5.
- **P-2:** Flutter لم يتحقق. تسجَّل «غير متحقَّق» (DEC-17)، وتبقى معايير `mobile/` غير متحققة.
- **P-3:** Docker غير متوفر. أي معيار يحتاج Docker يُسجَّل «غير متحقَّق».
- **P-4:** DEC-12..15 وDEC-16 لم تُعطَ قيماً عاملة (انظر `decisions-log.md`). معايير RST-07 وRST-11 وDOC-03 وREP-02 تبقى معلقة حتى قرار المالك.
- **P-5:** لا يوجد توقيع كتابي من المالك على DEC-01/02/04/17؛ التفويض شفهي/في الرسالة فقط. يُسجَّل في EC-01 كفجوة.

## 5. الالتزامات غير المدفوعة (محلياً)

راجع `git log origin/main..main`. البيانات تُحدَّث بعد كل التزام. Push مؤجل بسبب P-1.

## 6. الخطوة التالية (محدَّثة 2026-12-04)

1. **الدفع (خارجي — P-1):** `git push origin main` من بيئة المالك، دون force-push. قبل ذلك: `git log origin/main..main`.
2. **التالي محلياً: RST-02** — 14 platform crate في `server/crates/platform/*` بحدود الاعتماد من §10.3 وبلا منطق (NI-05). معيار القبول: `cargo check --workspace` ينجح بعد إضافة الأعضاء، ويُسجَّل أي فشل بدل ادعائه.
3. بعد RST-02: RST-03 (32 module crate) ثم RST-05 و RST-06 (xtask) مع fixtures مخالفة.
4. عند رفع الإذن: تسجيل رقم أول تشغيل CI (BAS-02).
5. قرارات مفتوحة تحتاج المالك: DEC-12..16، وLICENSE (DEC-14)، والتوقيع الكتابي على DEC-01/02/04/17، وتأكيد DEC-07 (الإصدار 1.100.1).

## 7. تحديث: M2 (REP-01..04) و BAS-05 — 2026-12-04

| المعرّف | الحالة | الدليل |
|---|---|---|
| BAS-05 | ناجح (تصنيف بالدليل) | `docs/where_we_are/remediation/legacy-issue-register.md`؛ ادعاءات قديمة صُحّحت، والمشكلات غير المختبرة «غير متحقَّق» |
| REP-01 | ناجح | `git mv` إلى `legacy/ts-kernel/`؛ 12 ملف SQL، hashes قبل/بعد متطابقة (`docs/where_we_are/others/evidence/phase-0/baseline/sql-pre-move.sha256`) |
| REP-02 | جزئي | CONTRIBUTING، SECURITY، .editorconfig، .gitattributes، CODEOWNERS، قالب PR بمحتوى؛ **LICENSE غير موجود** لأن DEC-14 مفتوح |
| REP-03 | ناجح | مجلدات §10.2 بـREADME يذكر مالك المهمة؛ لا `.gitkeep` وحيد |
| REP-04 | ناجح | صفر مرجع مكسور في `.github` و`.opencode` و`AGENTS.md` و`README.md` (grep)؛ CI يعمل من `legacy/ts-kernel` |
| EC-06 | ناجح | `npm run check` داخل `legacy/ts-kernel`: exit 0، 31 ملف، 380 اختباراً ناجحاً |
| EC-07 | غير متحقَّق كاملاً | الملفات بمحتوى ما عدا LICENSE (ينتظر DEC-14) |

**تعديلات بوابات legacy (منطق البوابة لم يُغيَّر):** `check:agent-config` و`check:traceability` يقرآن جذر المستودع عبر `UCS_REPO_ROOT`، بينما `package.json` يبقى في الحزمة. هذا تصحيح مسارات بعد النقل، وليس تخفيفاً.

**الدفع:** فشل مجدداً (`could not read Username`). الالتزامات غير المدفوعة: `git log origin/main..main` (17 التزاماً حتى `cc932ed`؛ الفهرس في §9).

**المتبقي:** M3 (Rust workspace، ويحتاج تثبيت Rust الذي نجح)، M4..M8، و LICENSE بعد DEC-14، وإعادة تشغيل `check:agent-config` ضمن CI بعد الدفع.

## 8. تحديث: M3 / RST-01 — 2026-12-04

**الدفع:** أُعيد `setup_github_environment` فردّ بأن عمليات GitHub **للمالك فقط** في هذا المشروع؛ لا يُعاد المحاولة ولا تُنفَّذ أوامر GitHub موثّقة. وفق §0 بند 5 يُسجَّل الرفض ويُواصَل محلياً. الالتزامات غير المدفوعة: `git log origin/main..main`.

| المعرّف | الحالة | الدليل |
|---|---|---|
| RST-01 | ناجح (الشروط الواردة في §7.2) | `server/Cargo.toml` (workspace بلا أعضاء بعد)، `rust-toolchain.toml` (1.100.1)، `rustfmt.toml`، `clippy.toml`، `deny.toml`، `.config/nextest.toml`؛ `cargo metadata --no-deps` exit 0؛ `panic = "unwind"` في `[profile.release]` |
| RST-02..RST-11، SPK-01، ENV-01..02 | لم تُنفَّذ | — |

**قرارات:** DEC-07 يبقى `PENDING-CONFIRM` (القيمة العاملة 1.100.1 المثبّتة فعلياً). `license-file` أُزيل من `server/Cargo.toml` لأن `LICENSE` غير موجود بانتظار DEC-14.

**ملاحظة:** `cargo check --workspace` يفشل بـ «virtual manifest ... no members» وهذا متوقع قبل RST-02؛ لم يُدَّع نجاحه. تشغيل `cargo check` كبوابة يبدأ بعد إضافة الأعضاء.

**المتبقي:** RST-02 (14 platform crate)، ثم RST-03..11، SPK-01، ENV-01..02، ثم M4..M8 وG0-EXIT.

## 9. فهرس الالتزامات غير المدفوعة (تحقق 2026-12-04)

| # | الالتزام | الموضوع |
|---|---|---|
| 1 | `18304b0` | docs(architecture): add SAD v3.2 migration & remediation plan (Phase 0) |
| 2 | `f50d542` | test(k09): make E-08 replica assertion deterministic (BAS-01) |
| 3 | `c131106` | docs(plan): add execution protocol and record BAS-01 root cause (v1.1) |
| 4 | `0258e97` | docs(arch): add SAD v3.2 copy and DB baseline snapshot (BAS-04, DOC-01) |
| 5 | `fedb9e4` | docs(governance): BAS-03 authority banners, v3.2 references, decisions log (GOV-01..05) |
| 6 | `22a1487` | docs(phase0): execution log with toolchain evidence and blockers (DEC-17, P-1..P-5) |
| 7 | `37655d4` | docs(plan): add owner-only push refusal rule to §0 (agent protocol) |
| 8 | `26e2546` | docs(bas-05): classify ISSUE-001..028 against current code (evidence-based, unverified marked) |
| 9 | `c3d1b7f` | refactor(repo): quarantine TS kernel in legacy/ts-kernel (REP-01, MP-08) and point CI at it |
| 10 | `7a53257` | fix(legacy): agent-config gate resolves agent config at repo root after REP-01 (gate logic unchanged) |
| 11 | `a135272` | fix(legacy): traceability gate resolves docs/ at repo root after REP-01 (gate logic unchanged) |
| 12 | `3218cf6` | docs(repo): root governance files CONTRIBUTING, SECURITY, editorconfig, gitattributes, CODEOWNERS, PR template (REP-02 partial; LICENSE pending DEC-14) |
| 13 | `5291ee2` | docs(repo): create SAD §10.2 top-level folders with owner-task READMEs (REP-03; no empty placeholders) |
| 14 | `d4c70ad` | docs(readme): repository layout points at legacy/ts-kernel and target folders (REP-04) |
| 15 | `2bd86fe` | docs(phase0): record M2 evidence (REP-01..04, BAS-05, EC-06) in execution log |
| 16 | `78c1989` | build(server): add Rust workspace skeleton and tool configs (RST-01) |
| 17 | `cc932ed` | docs(phase0): add unpushed-commit index to execution log and correct count (§9) |

المصدر الموثوق للفهرس هو `git log origin/main..main`. يُحدَّث هذا الجدول عند كل التزام جديد.

## 10. تحديث: M3 / RST-02..RST-08 + ENF-01 — 2026-12-04 (دور التنفيذ الحالي)

**الدفع:** لم يُنفَّذ أي `push` في هذا الدور (انظر P-1 و§11 أدناه). العمل محلي بالكامل.

### 10.1 ما أُنجز بدليل قابل للتكرار

| المعرّف | الحالة | الدليل (أمر + ناتج) |
|---|---|---|
| RST-02 | **ناجح** | 14 platform crate في `server/crates/platform/{problem,config,observability,crypto,public-id,db,cache,object-store,idempotency,audit,messaging,authn,realtime,test-kit}`؛ `cargo build --workspace` exit 0 بلا تحذير. الحدود حسب ترتيب §10.3 (لا crate أدنى يعتمد على أعلى) |
| RST-03 | **ناجح** | 32 module crate (16 زوج `ums-{m}-api` + `ums-{m}`) بأسماء §10.2 وملاحظة §10.6 (`ums-cohorts` ← schema `cohort`، `ums-conversations` ← `conversation`، `ums-notifications` ← `notification`) |
| EC-08 (49 عضواً) | **ناجح** | `cargo metadata --no-deps --format-version 1 \| jq '.workspace_members\|length'` = **49**؛ `cargo build --workspace` = Finished, 0 warning |
| RST-04 | **ناجح** | `server/bin/ums-server` يقرأ `UMS_ROLE`، يقبل `{api,jobs,scheduler,relay,realtime,migrate}` ويرفض غيرها بـ exit **64**؛ كل دور مقبول يعلن "NOT IMPLEMENTED in Phase 0" بـ exit **78**؛ `pools/{api,jobs,scheduler,relay}.toml` بالقيم الفعلية |
| RST-05 | **ناجح** | `cargo xtask check-arch` = PASS على الشجرة الحقيقية؛ DR-A1..A5 + allowlist DR-A4 (`server/xtask/arch-allowlist.txt`)؛ exit 41 عند المخالفة |
| RST-06 / EC-10 | **ناجح** | `cargo xtask check-pools` = PASS؛ البيانات من `server/xtask/limits-13.4.toml` (69 / 101 / 100 / السقوف 1.25 و2.0) والبواية **تعيد اشتقاق الحساب** ولا تثق بالملف؛ exit 42 |
| RST-07 / EC-11 | **جزئي مقصود** | `cargo xtask check-sql` = FAIL على الشجرة بـ `SQL-WALK` لأن `db/migrations/` غير موجودة بعد (M4 لم تبدأ). البوابة نفسها مُثبتة على fixtures: FORCE-RLS, LISTEN, SET-SESSION, SECDEF-SEARCHPATH, SECDEF-PUBLIC كلها تفشل بالسبب المتوقع. سياسة `search_path` = `UNDECIDED` (DEC-13 مفتوح) فترفض بـ `SQL-SECDEF-POLICY-UNDECIDED` بدل التخمين |
| RST-08 / EC-12 | **منفَّذ مُثبَت جزئياً** | `cargo xtask migrate` يرفض: `MIGRATE-DUPLICATE-TIMESTAMP`, `MIGRATE-NAME`, `MIGRATE-NO-LOCK-TIMEOUT`, `MIGRATE-CHECKSUM-CHANGED`, `MIGRATE-INSERTED-BEFORE-APPLIED` (كلها مُثبتة على fixtures). التطبيق الحقيقي في `server/xtask/src/migrate_apply.rs` (معاملة لكل ترحيل + `SET LOCAL lock_timeout` + جدول تتبّع `platform.schema_migration` بتجزئة). **غير متحقَّق:** التشغيل الفعلي على PostgreSQL في نهاية M3، لأن `db/migrations/` تُنشأ في M4 |
| DOC-03 / EC-24 | **أداة موجودة، المعيار غير متحقَّق** | `cargo xtask check-doc` يرفض SAD v3.2 الحالي بـ 98 مخالفة `DOC-0.6-VS-28` و`DOC-UNDEFINED-ID` — وهذا **هو SD-02 المتوقع**، وDEC-15 مفتوح (allowlist فارغ `server/xtask/doc-allowlist.txt`). البوابة تُثبت سلبيًا على ثلاثة fixtures |
| ENF-01 | **ناجح** | `python3 tools/dev/prove_gates.py` → **26/26 proofs hold**: 21 مخالفة مزروعة تفشل بالرمز والقاعدة المتوقعين + 5 ضوابط سليمة تنجح. المولّد: `tools/dev/make_gate_fixtures.py` (74 ملفاً) |
| اختبارات Rust | **ناجح** | `cargo test --workspace` → 27 اختباراً ناجحاً (unit داخل `xtask`, `ums-server`, `ums-test-kits`) |

### 10.2 عيوب اكتُشفتها البراهين السلبية وأُصلحت (دليل على أن ENF-01 يعمل)

1. `check-sql` كان يمرّر `SET search_path = ...` (غير محلي) — أُصلح ليسمح `SET LOCAL` فقط (§13.2).
2. `check-doc` كان يقصّ §0.6 عند `Section 1` فيبتلع §22/§26/§28 — أُصلح القصّ عند `Section `.
3. `check-pools` كان يقارن ملفات الدور بالجدول بلا اشتقاق — أُعيد بناؤه ليقرأ `limits-13.4.toml` ويعيد الحساب.
4. `check-sql` كان يقرأ سياسة `search_path` من مسار المستودع لا من `server/xtask/` — أُصلح.

### 10.3 ما لم يُنجز في هذا الدور (ولم يُدَّعَ)

| المتبقي | السبب | الأثر على G0-EXIT |
|---|---|---|
| RST-09 (test-kit/nextest/مجلدات `server/tests/*`) | الحزمة موجودة بإعلان المجموعات الخمسة، لكن لا اختبارات تكامل فعلية بعد (لا شيء لاختباره قبل M4) | EC-17 غير متحقَّق |
| RST-10 (`new-module` مُنفَّذ ومعطَّل على 17) | منفَّذ ومُختبَر (يرفض الوحدة السابعة عشرة بإشارة §10.7) | ناجح |
| RST-11 (DR-A6/A7) | ينتظر DEC-12 (آلية custom lint لم تُحسم) | EC-13 غير متحقَّق |
| SPK-01 | يحتاج PgBouncer ≥1.23 غير مثبّت، وDocker غير متوفر | EC-14 غير متحقَّق |
| ENV-01/ENV-02 | `just`/`docker` غير مثبتين في هذه البيئة؛ Termux لم يُزل بعد | EC-15 غير متحقَّق |
| M4..M8 | خارج ما نُفّذ في هذا الدور | EC-16..EC-26 غير متحقَّق |

## 11. الالتزامات غير المدفوعة — الفهرس بعد دور M3

`git log origin/main..main` هو المصدر الموثوق.

| # | الالتزام | الموضوع |
|---|---|---|
| 18 | `14d04dc` | build(server): 14 platform + 32 module crates, ums-server roles, xtask gates (RST-02..RST-08) and ENF-01 proofs |

**حالة الدفع:** لم يُنفَّذ push في هذا الدور. سياسة §0 بند 5 تمنع إعادة محاولة `setup_github_environment` بعد رد «المالك فقط»، لذا سُجِّل الرفض ولم تُكرَّر المحاولة. الالتزامات 1..18 محلية على فرع `main`.)

## 12. دور M4 — إعادة تأسيس قاعدة البيانات (2026-12-06)

### 12.1 الفحص النهائي لـ git والدفع (نتيجة)

| البند | النتيجة |
|---|---|
| `main` مقابل `origin/main` | **متطابقان** — 0 ahead / 0 behind، HEAD `d43d2cb` |
| شجرة العمل | نظيفة |
| `gh auth status` | غير مسجّل الدخول |
| `~/.git-credentials` | 0 بايت |
| `git push --dry-run` | **يرفض** — لا يمكن قراءة بيانات الاعتماد من الطرفية |

**P-1 (صلاحية خارجية):** الرفض مسجَّل ولم تُعَد المحاولة، بحسب §0.5. الالتزامات
الجديدة من هذا الدور **محلية وغير مدفوعة**. دفع المالك السابق (`d43d2cb`) نجح
وأُدمج بـ `--ff-only`، فطور الاستعادة (Phase 8) مكتمل.

### 12.2 ما أُنجز في M4

| المهمة | الحالة | الدليل |
|---|---|---|
| DB-01 | **ناجح** | `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-01/reports/db-01-role-inventory.md` — جرد كامل مقابل §12.2 ولقطة الأساس، مع تصنيف كل فرق ودقّة الفروق الخمسة F-01..F-05 |
| DB-02 | **ناجح** | 17 مجلداً (`_platform` + 16) + `db/README.md` بقواعد التسمية وطوري التنفيذ؛ `cargo xtask migrate` = **PASS** على 6 ترحيلات |
| DB-03 | **ناجح** | `_platform/{schemas,audit,messaging,kernel,audit_guards}` + `tenancy/tenant`؛ لا جدول أعمال (NI-03) |
| DB-04 | **ناجح** | `search_path` (DEC-13 قيمة عاملة)، `tenancy.tenant` ENABLE+FORCE، إلغاء شامل لـPUBLIC، ملكية الحرّاس لـ`migrator` |
| DB-05 | **جزئي — إعادة بناء مثبتة، تقرير التكافؤ غير مكتوب** | السلسلة طُبِّقت على قاعدة فارغة `ucs_m4_rebuild`: **6/6 OK**؛ طُبِّق طور التصليب أيضاً. الفروق المصنَّفة في DB-01. لم يُكتب `db-parity-report.md` كملف مستقل |
| DB-06 | **جزئي** | `db/tests/invariants.sql` مكتوب مع حالات سلبية مزروعة لكل ثابت (I-1..I-6)؛ **لم يُشغَّل** بسبب نفاد الميزانية |
| DB-07 | **لم يبدأ** | يحتاج لقطة إصدار سابق |
| DB-08 | **ناجح** | `db/seeds/dev/V202612061000__dev_tenants.sql` (AA/BB) + `db/seeds/load/README.md` معلَن غير منفَّذ؛ السلسلة تؤكّد سجل المستأجرين فارغ |

### 12.3 أدلة الكتالوج من القاعدة المُعاد بناؤها

```
الترحيلات المطبَّقة: 6 (202612061010..202612061050)
الأدوار: 41 (migrator + owner_*×16 + app_*×16 + 7 خدمية)
الجداول: audit 2، kernel 3، messaging 6، platform 1، tenancy 1
RLS+FORCE: kernel.* (3/3)، tenancy.tenant
دوال قابلة للتنفيذ من PUBLIC: 0
```

### 12.4 عيوب كشفتها البوابات وأُصلحت (دليل عمل)

1. `check-sql` التقط أسطر `UPDATE ... SET` كـ`SET` جلسة — أُعيدت صياغة 5 أسطر.
2. نص `SECURITY DEFINER` داخل رسائل `RAISE` عُدّ دالة — أُعيدت الصياغة.
3. عدّاد التريجر في تأكيد التدقيق روى نسخ الأقسام — أُصلح بـ`tgparentid = 0`.
4. بت `TRUNCATE` هو 32 لا 1 في `tgtype` — أُصلح.
5. دوال مساعدة بقيت PUBLIC-قابلة — أُضيف `REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA`.
6. سكربت التطبيق اليدوي تجاهل الترتيب العالمي بالطابع — التُقط وأُصلح (خطأ في الأداة لا في السلسلة).

### 12.5 حالة EC-16 وEC-17

- **EC-16:** غير متحقَّق كمَعيار — تقرير التكافؤ الرسمي غير مكتوب. الأساس: الفروق مصنَّفة بالكامل في DB-01 ولا يوجد فرق غير مفسَّر معلوم.
- **EC-17:** غير متحقَّق — الاختبارات مكتوبة ولم تُشغَّل.
- **EC-11 (بند `search_path`):** يبقى غير متحقَّق ما دام DEC-13 مفتوحاً؛ `check-sql` = exit 43 بـ21 `SQL-SECDEF-POLICY-UNDECIDED`، وهو السلوك المصمَّم.

## 13. دور M4 المكمِّل — DB-05 وDB-06 وDB-07 (2026-12-06، الدور الحالي)

### 13.1 الفحص الأولي (مسجَّل قبل أي تعديل)

`main` = `1a53435`، `origin/main` = `d43d2cb`، **ahead 1 / behind 0**، شجرة العمل
نظيفة، worktrees: `main` + `recovery/github-reconciliation-20261205`.
`gh auth status` = غير مسجّل، `~/.git-credentials` = 0 بايت ⇒ **P-1 مستمرّ**؛ لم تُعَد
محاولة الدفع (§0.5).

### 13.2 DB-05 — تقرير التكافؤ: **مكتمل**

- **المادة:** `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-05/reports/db-parity-report.md` (جديد).
- **الأداة:** `db/tests/parity-catalogue.sql` (جديد) — نفس الاستعلام على الطرفين.
- **البناء:** قاعدة فارغة `ucs_m4_final` ⇒ bootstrap ⇒ `cargo xtask migrate --apply`
  = **7/7 بلا خطأ** ⇒ `db/hardening/0001` + `0002` = نجاح.
- **النتيجة:** 20 فرقاً مصنَّفاً (P-01..P-20)، منها **عيبان حقيقيان** (P-17، P-18)
  أُصلحا، و**صفر فرق غير مفسَّر**.
- **`PUBLIC_EXEC` = 36 على الطرفين**، وكلها دوال `pgcrypto` في `public` لا دوال
  مشروع؛ `has_function_privilege('public','audit.append(…)')` = `false` على الطرفين.
- **EC-16:** متحقَّق بمعناه المضبوط في الخطة («صفر اختلاف غير مفسَّر») وليس بادّعاء
  تطابق كامل — الفروق مقصودة بـDEC-05/DEC-10/§12.2.

### 13.3 DB-06 — اختبارات الثوابت: **مكتمل، وكشف عيبين**

تشغيل: `sudo -u postgres psql -X -v ON_ERROR_STOP=1 -d ucs_m4_final -f db/tests/invariants.sql`
⇒ **exit 0** مع I-1، I-2، I-3، I-3b، I-3c، I-4، I-5، I-6.

**العيوب التي كشفها التشغيل (لا المراجعة):**

1. **D-1 — أقسام بلا حارس.** `ensure_month_partition()` ينشئ قسماً شهرياً، وحارس
   `TRUNCATE` **لا يُورَّث** من الأب. أُثبت: `TRUNCATE audit.audit_entry_202703`
   نُفِّذ بنجاح كـ`migrator`. الإصلاح: `V202612061100` (الحارس داخل الدالة + ملء
   الأقسام القائمة) + `db/hardening/0002` (إصلاح أي مسار إنشاء آخر عبر
   `ddl_command_end`).
2. **D-2 — حارس قابل للتعطيل.** `migrator` مالك الجدول، فـ`ALTER TABLE … DISABLE
   TRIGGER` كان مقبولاً (الـevent trigger الحالي يعمل على `sql_drop` فقط). أُثبت
   تجريبياً. الإصلاح: `db/hardening/0002` يرفض أي حارس في حالة غير `O`.
   **متبقٍّ معلن:** superuser يستطيع دائماً تعطيل event trigger؛ الكشف يعتمد على
   WORM anchor (SAD §15.5) وهو عمل Phase 1 ⇒ ISSUE-005 يبقى مفتوحاً.

**ملاحظة على الملف السابق:** I-5 لم يكن يحوي `RAISE EXCEPTION` (لا يمكن أن يفشل)،
وI-6 كانت تعمل على قاعدة فيها بذور فتفشل دائماً. صار I-6 يعمل على قاعدة السلسلة
(بلا بذور) كما نصّ شرطه، والتحقق من التسريب البذري يبقى داخل السلسلة نفسها
(تأكيد `tenancy/V…1035`).

### 13.4 DB-07 — التوافق الخلفي (المرحلة 6): **مكتمل بنتيجة سلبية موثَّقة**

الأمر: `db/tests/stage6-compat.sh` (جديد).
الخطوات: نسخ `ucs_baseline_a` (لقطة الإصدار السابق، 10 ترحيلات مطبَّقة) إلى
`ucs_m4_compat`، ثم `cargo xtask migrate --apply`.

**النتيجة: يفشل عند `V202612061020` برسالة**
`relation "audit_entry" already exists` ⇒ **exit 44**.

**التفسير (لا اختراع ضمان):** السلسلة الجديدة **إعادة بناء لقاعدة فارغة**، ليست
دلتا فوق المخطط القديم؛ فملف `1020` ينشئ `audit.audit_entry` من الصفر. لذلك:

- **لا يوجد ضمان ترقية في المكان** من الإصدار السابق إلى هذا التخطيط، ولم أدّعِه.
- **التوافق المطلوب فعلاً** هو العقد (§12.2/§12.9)، وواجهات الترحيل في
  `legacy/ts-kernel/db/migrations`، لا التخطيط. كل كائن قديم إمّا أُعيد إنشاؤه
  (audit/messaging/kernel) أو حُذف بقرار (sample/DEC-10) — تفصيله P-01..P-20.
- **الرجوع (rollback):** السلسلة كلها `expand`، والتراجع المعلن هو حذف قاعدة
  إعادة البناء؛ **لا يوجد contract revert ولا نزول في المكان** — لم أفعّل شيئاً
  غير موجود.
- **expand/contract:** لا يوجد ملف `contract` في هذه السلسلة، فقاعدة «الدمج بعد
  إصدار» (§12.9) لا تُطبَّق بعد؛ لا شيء يُحذف من مخطط قائم هنا.
- **مخاطر القراءة/الكتابة القديمة:** `app_sample`/`sample.*` وسياسات
  `relay_reader`/`consumer_reader` لم تُعَد، فكود `legacy/` لا يعمل على القاعدة
  الجديدة — وهذا مقصود بـDEC-04/DEC-10 ومسجَّل هنا صراحةً.

**EC-17:** متحقَّق (المجموعة خضراء مع حالة سلبية عاملة لكل ثابت).
**EC-16:** متحقَّق بمعناه المضبوط. **DB-07:** منفَّذ بنتيجة موثَّقة، وليس «ناجحاً».

### 13.5 الالتزامات غير المدفوعة (محدَّث)

لا دفع. P-1 قائم. الالتزامات الجديدة أدناه.

### 13.6 فهرس الالتزامات غير المدفوعة بعد دور M4 المكمِّل

`main` = `0eda095` (قبل سجل هذا الفهرس)، `origin/main` = `d43d2cb`،
**ahead 4 / behind 0**. لا دفع، ولا `--force`، ولا إعادة كتابة تاريخ.

| # | Commit | المهمة | الملخص |
|---|---|---|---|
| 1 | `1a53435` | DB-01..04، DB-08 | إعادة بناء سلسلة الترحيل في تخطيط ADR-38 |
| 2 | `67a7a27` | **DB-05** | `db-parity-report.md` + `parity-catalogue.sql` (EC-16) |
| 3 | `3b25832` | **DB-06** | إغلاق D-1/D-2 + إصلاح تأكيدين لا يمكن أن يفشلا (EC-17) |
| 4 | `0eda095` | **DB-07** | `stage6-compat.sh` + نتيجة المرحلة 6 الموثَّقة |

**أوامر التحقق المنفَّذة في هذا الدور:**

```
createdb -O migrator ucs_m4_final
psql -v ON_ERROR_STOP=1 -d ucs_m4_final -f db/bootstrap/0001_roles.sql
DATABASE_URL=postgres://migrator@127.0.0.1:5432/ucs_m4_final cargo xtask migrate --apply   # 7/7 OK
psql -v ON_ERROR_STOP=1 -d ucs_m4_final -f db/hardening/0001_audit_event_trigger.sql       # OK
psql -v ON_ERROR_STOP=1 -d ucs_m4_final -f db/hardening/0002_audit_guard_repair.sql        # OK
psql -X -v ON_ERROR_STOP=1 -d ucs_m4_final -f db/tests/invariants.sql                      # exit 0
psql -X -q -d ucs_baseline_a -f db/tests/parity-catalogue.sql > baseline.catalogue
psql -X -q -d ucs_m4_final    -f db/tests/parity-catalogue.sql > final.catalogue
cargo xtask migrate          # exit 0 (تحقق فقط)
cargo xtask check-pools      # PASS
cargo xtask check-sql        # exit 43 — 22 × SQL-SECDEF-POLICY-UNDECIDED فقط (DEC-13 مفتوح)
```

**حدود معلنة (لم أدّعِ إنجازها):**

- `check-sql` لا يزال يفشل **بالتصميم** بـ`SQL-SECDEF-POLICY-UNDECIDED` ما دام
  DEC-13 مفتوحاً؛ BR-11 في الخطة يسمح بذلك صراحةً. لم أخفض البوابة.
- `cargo xtask check-arch` و`check-doc`/`check-trace`/`gen` لم تُعَد في هذا الدور
  (لا علاقة لها بقاعدة البيانات، ولم أغيّر ما يمسّها).
- WORM anchor (ISSUE-005) لم يُنفَّذ: Phase 1.
- الدفع مستحيل (P-1)؛ الحزمة البديلة أدناه.

### 13.7 إصلاح أداة كشفه DB-07، وملاحظة نزاهة على رسالة التزام

**عيب الأداة (أُصلح في `cfc74f3`):** `postgres::Error`'s `Display` يطبع `db error`
فقط؛ الرسالة الحقيقية وSQLSTATE في `DbError`. لذلك كان كل فشل `MIGRATE-SQL`
يظهر كسطر غير قابل للتشخيص، ولا يمكن تمييز تصادم مخطط عن انقطاع اتصال. أضفت
`describe()` التي تُخرج `message (SQLSTATE code)`. قبل الإصلاح كان سكربت DB-07
يعيد `UNEXPECTED` لأن الشرط يبحث عن نص لا يُطبع أصلاً.

**سكربت DB-07 (أُصلح في نفس الالتزام):** كان ينفّذ `cargo xtask` من جذر
المستودع حيث لا ينطبق alias المعرَّف في `server/.cargo/config.toml` (exit 101)،
ويمرّر `CARGO_TARGET_DIR` ككلمة أمر (exit 127). صار يعمل من `server/` مع
`--root`، ويتحقق أن اللقطة هي الإصدار السابق (≥5 ترحيلات) حتى لا ينجح نسخ فارغ.

**نتيجة نهائية بعد الإصلاح:**

```
stage6: cloned ucs_baseline_a -> ucs_m4_compat
stage6: previous-release migrations already applied = 10
stage6: cargo xtask migrate --apply exit=44
stage6: first failing file = V202612061020__expand_platform_audit.sql failed
  [MIGRATE-SQL] … failed: relation "audit_entry" already exists (SQLSTATE 42P07)
stage6: PASS — recorded incompatibility reproduced
```

**ملاحظة نزاهة على `cfc74f3`:** رسالة الالتزام أُنشئت عبر صدفة فسّرت الشرائط
المائلة العكسية (`backticks`) كأوامر، فسقطت أجزاء من نصها (عبارات بين قوسين
فارغة). **محتوى الالتزام البرمجي سليم ومختبَر**؛ العيب في نص الرسالة فقط.
لم أُصلحها بـ`--amend` لأن البروتوكول يمنع إعادة كتابة التاريخ. النص الصحيح هو
هذا القسم، ويُقرأ معه.

### 13.8 نتيجة التحقق النهائية (كل أمر ونتيجته)

| الأمر | النتيجة |
|---|---|
| `cargo xtask migrate --apply` على `ucs_m4_final` | **7/7**، exit 0 |
| `db/hardening/0001` + `0002` | exit 0، التأكيدات تمرّ |
| `db/tests/invariants.sql` (إعادة تشغيل نهائية) | **exit 0** — I-1، I-2، I-3، I-3b، I-3c، I-4، I-5، I-6 |
| `db/tests/stage6-compat.sh` | **exit 0** (الرفض المتوقَّع مُعاد إنتاجه) |
| `cargo xtask migrate` (تحقق) | exit 0 |
| `cargo xtask check-pools` | **PASS** |
| `cargo xtask check-arch` | **PASS** |
| `cargo test -p xtask` | **21 passed**، 0 failed |
| `cargo xtask check-sql` | exit 43 — 22 × `SQL-SECDEF-POLICY-UNDECIDED` فقط (DEC-13 مفتوح) |
| `git diff --check` | نظيف |
| فحص الأسرار في الالتزامات | لا `.env`/credentials/`*.pem` |

## 14. دور M6 — `justfile` الجذري وتنظيف دَين Rust (2026-12-07)

### 14.1 الفحص الأولي (مسجَّل قبل أي تعديل)

| البند | القيمة المرصودة |
|---|---|
| HEAD عند البدء | `5d42d4e` — 6 التزامات قبل `origin/main`، لا شيء مدفوع |
| شجرة العمل | نظيفة عدا `justfile` غير متعقَّب |
| `just` | غير مثبَّت؛ ثُبِّت 1.38.0 في `~/.local/bin` (غير مُودَع في المستودع) |

### 14.2 الفجوة الحقيقية الوحيدة في M6

`justfile` الجذري **غائب**، وهو مطلوب بـ:
SAD §10.2 القاعدة 2 (طبقة التنسيق الوحيدة بين Cargo/pnpm/pub)، وشجرة §10.2،
وGAP-02 وGAP-30، وENV-01، و**معيار قبول WEB-03 حرفياً** («تعمل تحت `just check`»).
وهو الفجوة الوحيدة في M6 غير المحجوبة بغياب Dart SDK.

### 14.3 بوابتان حمراوان لم تكن لهما مهمة مالكة (دَين M5)

كشف تشغيل `just fmt-check` و`just clippy` دَيناً سابقاً غير مسنَد:

| البوابة | الحالة قبل | السبب |
|---|---|---|
| `cargo fmt --all -- --check` | **exit 1** — 12 ملفاً في `server/xtask/src/` | الشيفرة رُفضت من `rustfmt` منذ `14d04dc` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 101** — 33 خطأ | 11 في المكتبة، 22 في وحدات `#[cfg(test)]` |

**السبب الجذري:** `rustfmt.toml` و`clippy.toml` و`[workspace.lints]`
(`unwrap_used/expect_used/panic = "deny"`) موجودة منذ RST-01، لكن **لا بوابة في CI
تُلزم بها**: `ci.yml` يعمل على `legacy/ts-kernel` وحده ولا مهمة Rust فيه إطلاقاً.
فبقيت الحمرة صامتة.

**فحص ما قبل القرار (لا افتراض):** DEC-12 `OPEN` لكنه يخصّ *آلية قاعدة Clippy
المخصّصة لـ DR-A7* (dylint مقابل فحص في `xtask`) — لا يمنع `rustfmt`/`clippy`
العادية. SAD §23.1 المرحلة 1 هي «Lint and formatting | Zero warnings»، أي أن
للمرحلة سنداً معمارياً. **لا قرار سابق يحظر التنظيف.**

### 14.4 ما أُصلح (ملتزَم منفصلاً عن `justfile`)

**الإنتاج (11 موضعاً) — إصلاح جوهري لا كبت:**
- `check_doc`: إزالة `&` زائدة في 3 استدعاءات (`needless_borrow`).
- `contracts`: `.split(|c| c == '.' || c == '_')` → `.split(['.', '_'])`؛
  وإزالة `format!` حول نص ثابت.
- `check_sql`: حذف فرع `key.replace('.', ".")` — كان يستبدل `.` بـ`.`
  فلا يغيّر شيئاً، أي أنه أعاد الشرط السابق حرفياً؛ و`map_or(.., |i| i)` → `unwrap_or`.
  **تحقق:** مخرجات `check-sql` بعد الإصلاح **مطابقة بايتاً ببايت** لما قبلها (22 مخالفة، exit 43).
- `json_schema`: `(b'A'..=b'Z').contains(b)` → `is_ascii_uppercase()`؛
  `map_or` → `unwrap_or`؛ و`too_many_arguments` حُلّ بـ**بنية `Repeat`** تحمل الحالة
  بدل كبت الـlint.

**وحدات الاختبار (22 موضعاً) — سماح موضعي مبرَّر:**
`#![allow(clippy::expect_used, clippy::unwrap_used)]` داخل `mod tests` في
`vectors` و`json_schema` و`gen` و`check_pools`، و`+ clippy::panic` في `new_module`
(فرع فشل الاختبار). **`server/Cargo.toml` و`clippy.toml` لم يُمسّا** — السياسة العامة
كما هي، والسماح محصور بنطاق الوحدة.

### 14.5 نتيجة التحقق (كل أمر ونتيجته الفعلية)

| الأمر | النتيجة |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** (كان 1) |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**، 0 خطأ (كان 101/33) |
| `cargo test --workspace` | **exit 0** — 50 ناجح، 0 فاشل |
| `cargo test -p xtask` | **44 ناجح**، 0 فاشل |
| `cargo xtask check-sql` | exit 43 — 22 مخالفة، **مطابقة لخط الأساس** |
| `python3 tools/dev/prove_gates.py` | **exit 0** — 26/26 |
| `just rust-lint` | **exit 0** |
| `just check` | **exit 0** — Rust lint + بوابات Rust + web 7/7 + mobile 4/4 |
| `just test` | **exit 0** |
| `just prove` | **exit 0** — 26/26 |
| `just check-blocked` | **exit 0** — 43/45/46 مثبَّتة |
| `just gen` | exit 0، لا يترك فرقاً في الشجرة (idempotent) |
| `just dev-up` | **exit 69** — docker غائب؛ ENV-01 يبقى **غير متحقَّق** |

### 14.6 إعادة تقييم M6 مقابل معايير الخروج

| المعيار | الحالة | السند |
|---|---|---|
| **EC-21**: `web/` يُبنى وESLint يفرض DR-W1..W3 ببرهان سلبي | **متحقَّق** | lint 0، typecheck 0، build 0، test 8/8، prove:boundaries 7/7، وكلها داخل `just check` |
| **EC-22**: `mobile/` **يُحلَّل** وتُفرض DR-M1..M3 ببرهان سلبي | **نصف متحقَّق** | DR-M1..M3: 4/4 مع برهان سلبي. أما «يُحلَّل» (`flutter analyze`) فلم يُشغَّل: **Dart SDK غائب**. لا يُدَّعى. |

WEB-01/WEB-02/WEB-03 وMOB-01/MOB-02/MOB-03 منفَّذة في المستودع؛ النقص الوحيد
في M6 هو نصف EC-22 المحجوب بـ`dart pub get` + `flutter analyze` على جهاز فيه SDK.

### 14.7 ما بقي خارج النطاق (مُوثَّق لا مُوسَّع)

| البند | المالك | المرحلة |
|---|---|---|
| إضافة fmt/clippy إلى `ci.yml` (المرحلة 1 من §23.1) | CI-01 | M7 |
| `flutter analyze` لإقفال نصف EC-22 | MOB-01 | M6 (يحتاج SDK) |
| DEC-12 (آلية DR-A7) | الفريق | RST-11 |
| DEC-13/15 و DOC-05 (تُبقي 43/45/46 حمراء بالتصميم) | كما في §13 | M7 |

## 15. دور M7 — CI-01: إعادة كتابة `ci.yml` (2026-12-07)

### 15.1 الفحص الأولي (مسجَّل قبل أي تعديل)

| البند | القيمة المرصودة |
|---|---|
| HEAD عند البدء | `8b6928c` — 9 التزامات قبل `origin/main`، لا شيء مدفوع |
| `.github/workflows/ci.yml` قبل | **وظيفة `verify` واحدة** على `legacy/ts-kernel` + خدمة PostgreSQL 17؛ **لا مهمة Rust إطلاقاً** |
| أثر ذلك | هذا هو السبب الجذري لدَين §14.3: `rustfmt`/`clippy` لم تُلزَمهما أي بوابة، فبقيت الحمراء صامتة حتى M6 |
| `just` | 1.38.0 مثبَّت محلياً (غير مُودَع)، يُثبَّت في CI بـSHA-256 |
| المراجع | خطة §7.4 (CI-01)، SAD §23.1 (المراحل 1–8)، §23.2 (ترشيح المسارات) |

### 15.2 ما نُفِّذ

`ci.yml` أُعيدت كتابته: 11 مهمة تغطي المراحل 1–8 بترشيح مسارات، وlegacy مهمة منفصلة،
ومهمة `CI` جامعة. كل مرحلة تستدعي **وصفة `just`** لا أمراً مكتوباً بيد، لئلا ينفصل CI
عمّا يشغّله المطوّر محلياً (§10.2 القاعدة 2؛ ومعيار WEB-03 حرفياً «تعمل تحت `just check`»).

| الملف | التغيير |
|---|---|
| `.github/workflows/ci.yml` | إعادة كتابة كاملة (11 مهمة) |
| `.github/scripts/install-just.sh` | تثبيت `just` 1.38.0 من أرشيف الإصدار بعد التحقق من SHA-256 المنشور |
| `.github/scripts/ci-changes.sh` | تحويل المسارات المتغيّرة إلى أشجار حسب §23.2 |
| `docs/where_we_are/what_is_built/rising_up/phase-0-remediation/ci-01/reports/ci-01.md` | سجل CI-01: التصميم، الأدلة، وما لم يُتحقَّق |

### 15.3 البوابات الثلاث المحجوبة — مُثبَّتة لا مُعفاة

`check-sql` (DEC-13، 43) و`check-doc` (DEC-15، 45) و`check-trace` (DOC-05، 46)
تبقى حمراء **بالتصميم**. مهمة `blocked-gates` تشغّل `just check-blocked` الذي يؤكد أن
كل بوابة تُخرج رمزها الموثَّق بالضبط: خروج **0** يُفشل المهمة (الدَين غيّر شكله)، وأي رمز
آخر يُفشلها (قاعدة أخرى اشتغلت). **لذا فشهادة CI خضراء لا تعني «كل البوابات ناجحة»**،
بل «المراحل الثماني والبوابات الثلاث معروفة الحمراء كلها في حالتها الموثَّقة».

### 15.4 Flutter: يُبلَّغ عنه، ولا يُزوَّر

قواعد DR-M1..M3 تعمل على Node فلا تحتاج Dart SDK. أما خطوة التحليل فإن وُجد `flutter`
**تُفشل المهمة صراحةً** (يجب ترقيتها إلى بوابة حقيقية)، وإن غاب تطبع
`flutter analyze: SKIPPED (Flutter/Dart SDK absent on this runner)` وتكتبه في ملخّص
المهمة. فنصف EC-22 المتعلق بالتحليل يبقى **غير متحقَّق**، والملخّص يقول ذلك.

### 15.5 المرحلة 5 — الترتيب مُستنبَط بالملاحظة لا بالافتراض

كل قيد أدناه أُثبت بتشغيل السلسلة على PostgreSQL حقيقي قبل كتابته في سير العمل:

| # | الخطوة | سبب الترتيب (مرصود) |
|---|---|---|
| 1 | `db/bootstrap/0001_roles.sql` | `CREATE ROLE` يحتاج superuser؛ `migrator` بـ`NOCREATEROLE` (§12.2) |
| 2 | `ALTER DATABASE ucs_ci OWNER TO migrator` | `migrate` ينشئ `platform.schema_migration`، وغير المالك يُرفض: `MIGRATE-TRACKING` **exit 44** (مرصود) |
| 3 | `cargo xtask migrate --apply` | fail-fast بلا أنبوب ولا `tail`؛ خطأ الترحيل يوقف المهمة هنا |
| 4 | hardening ← ثم invariants | hardening ينشئ event triggers بمستوى superuser (0/0 محلياً) |
| 5 | seeds **أخيراً** | I-6 يشترط أن سلسلة الترحيل بلا بذور: قراءة `tenancy.tenant` = صفر. تشغيل البذور قبلها أعطى `I-6: seeded 2 tenant row(s)` → **exit 3** |
| 6 | إعادة `migrate` للتحقق | تكراره idempotent: `applied 0, skipped 7`، **exit 0** — فالخطوة تأكيد حقيقي |

**تناقض موثَّق لا مُصلَح:** ترويسة `db/tests/invariants.sql` تقول إن البذور يجب أن
تسبقه (لأجل I-5)، لكن I-6 يمنع ذلك. الحاكم هو I-6؛ وI-5 يتحوّل إلى NOTICE عند اختلاف
المنح. تعديل ملف الـinvariant خارج نطاق CI-01.

### 15.6 نتيجة التحقق (كل أمر ونتيجته الفعلية)

| الأمر | النتيجة |
|---|---|
| `actionlint 1.7.7 .github/workflows/ci.yml` | **exit 0**، بلا ملاحظات |
| تحليل YAML + سلامة `needs` + وجود `runs-on`/`timeout-minutes` | سليم، 11 مهمة |
| تدقيق تثبيت الأدوات (مهمة تستخدم `just`/`cargo` يجب أن تثبّته) | **كشف عيباً حقيقياً**: مهمة `mobile` استدعت `just` دون تثبيته — أُصلح |
| تطابق وصفات `just` (7 وصفات مستدعاة) | كلها موجودة |
| `install-just.sh` (تشغيل فعلي) | sha256 مطابق، `just 1.38.0` |
| جدول تحويل المسارات (§23.2) | مطابق، بما فيه: `contracts/**` يشغّل Rust+web+mobile |
| `just rust-lint` / `rust-check` / `rust-test` / `web-check` / `mobile-check` / `prove` / `check-blocked` | **exit 0** لكلٍّ (prove: 26/26، check-blocked: 43/45/46) |
| سلسلة المرحلة 5 كاملة بالترتيب النهائي | **exit 0** لكل خطوة |

### 15.7 ما لم يُتحقَّق (لا يُدَّعى)

1. **لم يُرصد أي تشغيل GitHub Actions.** لا معرّف تشغيل، فـCI-01 **غير مقبول** (EC-23/EC-04).
2. سلوك خاص بالـrunner لم يُختبر هنا: مفاتيح `actions/cache`، حاوية خدمة `postgres:17`،
   `pnpm/action-setup`، وتنزيل `rustup` الأول داخل `working-directory: server`.
3. `flutter analyze` لا يعمل (SDK غائب) — EC-22 نصف متحقَّق.
4. المرحلة 7 (سلسلة التوريد) **ليست هنا**: خطة CI-02 تسندها إلى `nightly.yml`.
5. `check-doc` يبقى exit 45 (DEC-15) — المرحلة 8 جزئية بنيوياً.

### 15.8 الخطوة التالية

دفع الفرع ورصد تشغيل واحد لـ`CI` وتسجيل معرّفه ونتيجة كل مرحلة في `g0-exit-report.md`
(VER-03). حتى ذلك الحين CI-01 «منفَّذ، غير مقبول». ثم **CI-02**: `nightly.yml`.

## 16. دور M7 — CI-02: `nightly.yml` وسلسلة التوريد (2026-12-07)

### 16.1 الفحص الأولي (مسجَّل قبل أي تعديل)

| البند | القيمة المرصودة |
|---|---|
| HEAD عند البدء | `635f148` — شجرة نظيفة، 11 التزاماً قبل `origin/main` |
| `nightly.yml` قبل | **غائب** (GAP-26) |
| `cargo-deny` | غير مثبَّت؛ نُزِّل 0.22.3 للفحص |
| `pnpm audit` | **نظيف** — "No known vulnerabilities found" |

### 16.2 اكتشاف حاكم: المرحلة 7 **غير ممتثلة** الآن

`cargo deny check` على `server/Cargo.lock` عند `635f148` → **exit 7**:
`advisories FAILED, bans FAILED, licenses FAILED, sources ok`.

| الفحص | العدد | التفصيل |
|---|---|---|
| `error[vulnerability]` | **2** | `serde_json 1.0.154` — **RUSTSEC-2026-0649** و**RUSTSEC-2026-0650**؛ الإصلاح ≥ 1.0.157 |
| `error[unlicensed]` | **49** | كل صناديق الـworkspace: `publish = false` بلا حقل `license` |
| `warning[no-license-field]` | 49 | السبب نفسه |
| `error[wildcard]` | **46** | اعتماديات مسار داخلية مقابل `bans.wildcards = "deny"` |
| `warning[duplicate]` | 7 | `syn`, `sha2`, `digest`, `crypto-common`, `cpufeatures`, `block-buffer`, `wasi` |

### 16.3 قرار عدم الإصلاح — مسنَد بالخطة لا بالافتراض

فُحصت الخطة: **لا مهمة تُسند** ترقية `serde_json` ولا إضافة حقول ترخيص ولا تخفيف
`deny.toml`. و**DEC-14 مفتوح** (ترخيص المشروع، مالكه Product Owner، ويحجب EC-07).
إضافة `license` إلى نحو 49 بياناً تسبق قرار المالك؛ وتخفيف `bans.wildcards` يعكس
قصد RST-01 («هيكل تُشدَّد قوائمه في مهام لاحقة»). لذلك: **لم يُعدَّل أي بيان ولا
السياسة ولا أي إصدار اعتمادية.**

### 16.4 القرار الثاني: 7 ليست «خط أساس مقبول»

نمط `just check-blocked` (تثبيت رمز الخروج) صحيح لبوابة **فشلها صحيح بالتصميم**،
وهو خطأ هنا لأن §23.1 تشترط شرطاً معيارياً **مخالفاً حالياً**. فالبوابة:

| الرمز | المعنى | نتيجة المهمة |
|---|---|---|
| 0 | ممتثلة فعلاً | نجاح |
| **78** | الحاجز الموثَّق قائم وكل الأعداد مطابقة | **فشل** (أحمر صادق) |
| **79** | انزياح خط الأساس (عثور جديد أو إصلاح) | **فشل** (تحقَّق، لا تُعِد التثبيت أعمى) |

### 16.5 عيبان اكتُشفا وأُصلحا أثناء التكامل

1. **المرحلة 5 كانت تزعم تحققاً لا تفعله.** `cargo xtask migrate` بلا `--apply`
   **لا يفتح قاعدة البيانات**: طبع السبع `[pending]` على قاعدة مطبَّقة بالكامل
   واكتفى بالتحقق خارج الاتصال — ملاحظة مباشرة. أُصلح في `db-chain.sh` و`ci.yml`
   إلى تأكيد حقيقي: إعادة `--apply` واشتراط `applied 0` (يقرأ
   `platform.schema_migration` ويقارن checksums، ويفشل بـ`MIGRATE-CHECKSUM-CHANGED`
   عند الانزياح). مرصود: `applied 0 migration(s), skipped 7 already-applied`.
2. **`tee` كان سيُخضرّ المرحلة 7 كذباً.** في مسودتي الأولى: `script | tee` — وحالة
   الأنبوب هي حالة آخر أمر، فكان فشل البوابة سيُقرأ نجاحاً. استُبدل بـ`rc=$?` ثم
   `exit "${rc}"`.

### 16.6 نتيجة التحقق (كل أمر ونتيجته الفعلية)

| الأمر | النتيجة |
|---|---|
| `actionlint` على `nightly.yml` و`ci.yml` | **exit 0** بلا ملاحظات |
| تحليل YAML + سلامة `needs` + `runs-on`/`timeout-minutes` | سليم، 7 مهام |
| تطابق وصفات `just` (7 مستدعاة) ومراجع السكربتات | كلها موجودة |
| `bash -n` للسكربتات الستة | سليم |
| `install-cargo-deny.sh` (تشغيل فعلي) | sha256 مطابق، `cargo-deny 0.22.3` |
| `flutter-analyze.sh` (SDK غائب) | SKIPPED، `analyzed=false`، exit 0 |
| `db-chain.sh` كاملاً على PostgreSQL 17 | **PASS** — ثماني خطوات |
| `supply-chain-report.sh` (المسار المحجوب) | exit **78**، تقرير 3321 سطراً بالـRUSTSECين |
| `supply-chain-report.sh` (انزياح مفتعل) | exit **79** |
| `pnpm audit --audit-level=high` | **PASS** |

### 16.7 ما لم يُتحقَّق (لا يُدَّعى)

1. **لم يُرصد أي تشغيل لـ`nightly`.** لا معرّف تشغيل، فـCI-02 **غير مقبول**.
2. **تشغيل أخضر لـ`nightly` غير ممكن الآن** ما دامت المرحلة 7 محجوبة — مسجَّل لا مُلتفّ عليه.
3. سلوك خاص بالـrunner لم يُختبر: `actions/upload-artifact`، جدولة cron، خدمتا
   `postgres:17` في تشغيل واحد.
4. `flutter analyze` لا يعمل — EC-22 نصف متحقَّق.

### 16.8 أصغر خطوة تالية لبلوغ امتثال حقيقي

**قرار واحد:** السماح بـ`cargo update -p serde_json --precise 1.0.157`. هذا التغيير
وحده يمحو تحذيري RUSTSEC، وهو الحاجز الوحيد الذي لا يحتاج قرار منتج. أما حقول
الترخيص فتحتاج **DEC-14**، وسياسة wildcard تحتاج تعديلاً صريحاً لـRST-01.

## 17. دور M7 — CI-03: خطوط «غير منفَّذة» المعلنة (NI-15) (2026-12-07)

### 17.1 الفحص الأولي (مسجَّل قبل أي تعديل)

| البند | القيمة المرصودة |
|---|---|
| HEAD عند البدء | `18d9408` — شجرة نظيفة، 13 التزاماً قبل `origin/main` |
| الملفات الثلاثة قبل | **غائبة** (`release.yml`، `mobile-release.yml`، `load-tests.yml`) |
| `docs/what_to_build/SAD/sad-0.8-status.md` | **غائب** — وهو مُسلَّم DOC-05 لا CI-03 |
| الملفات الموجودة | `ci.yml`، `nightly.yml` فقط |

### 17.2 النص المُلزِم

خطة §7.4/§496: الملفات الثلاثة تكون `workflow_dispatch` **تفشل بسرعة** برسالة
`NOT IMPLEMENTED (NI-15)`، وتُسجَّل «غير منفَّذ»، **ولا تُحتسب دليلاً**. القبول:
«فشل برسالة صحيحة؛ مسجَّلة غير منفَّذ» — أي أن **الفشل هو المُسلَّم**.

### 17.3 ما نُفِّذ

| الملف | يغطّي |
|---|---|
| `.github/workflows/release.yml` | بناء الصور وSBOM والتوقيع والنشر — المراحل 9–13 |
| `.github/workflows/mobile-release.yml` | بناء الموبايل وتوقيعه ونشره للقناة الداخلية |
| `.github/workflows/load-tests.yml` | LT-01..LT-10 على بيئة القياس |

ثلاث خصائص حاملة في كل ملف، ولا يجوز «إصلاحها»:

1. **`workflow_dispatch` فقط** — لا `push`/`pull_request`/`schedule`، فلا يمكن
   لدمج أن يشغّل خطاً يدّعي إصدار شيء.
2. **`permissions: {}`** — لا صلاحيات إطلاقاً لخط غير منفَّذ.
3. **المهمة تُخرج 1** — تشغيل أخضر هنا ادّعاء كاذب (إصدار بُني ووُقّع، أو APK/IPA
   نُشر، أو أن p95/quota/pool تحققت). NI-15 يمنع هذا الادّعاء تحديداً، وVER-02
   يشترط غيابها **كتنفيذ** لا حضورها كتشغيل أخضر.

### 17.4 لماذا هذا هو الناتج الصحيح في Phase 0

| الخط | يستبعده |
|---|---|
| `release.yml` | **NI-07** (الصور/SBOM/التوقيع — مرحلة 9)، **NI-08** (staging 10، E2E 11، اعتماد 12، إنتاج 13) |
| `mobile-release.yml` | **NI-11** (ميزات Flutter وPigeon)، **NI-07/NI-08** (التوقيع والنشر) |
| `load-tests.yml` | **NI-09** (اختبارات الحمل وبوابات الأداء)، **NI-10** (لا Patroni/Valkey/OpenBao/PgBouncer فعلياً) |

`mobile-release.yml` **لا** يستضيف `flutter analyze` عمداً: تحليل الموبايل مكانه
`ci.yml`/`nightly.yml` (EC-22) ويُبلَّغ عنه هناك كـ«متخطّى» عند غياب SDK؛ ووضعه هنا
أيضاً ينشئ بوابة مكرَّرة يسهل الخلط بينها وبين الحقيقية.

### 17.5 نتيجة التحقق (كل أمر ونتيجته الفعلية)

| الأمر | النتيجة |
|---|---|
| `actionlint` على الملفات الخمسة | **exit 0** بلا ملاحظات |
| شكل المشغِّل: `workflow_dispatch` فقط | سليم للثلاثة (لا مشغِّلات أخرى) |
| `permissions: {}` | موجود للثلاثة |
| `timeout-minutes` و`runs-on` | موجود للثلاثة |
| **تنفيذ كتلة `run` محلياً** لكل ملف | **exit 1** للثلاثة |
| الرسالة الدقيقة كأول سطر خرج | `NOT IMPLEMENTED (NI-15)` للثلاثة |

نُفِّذت كتل `run` فعلياً لا بالقراءة، لأن معيار القبول هو رمز الخروج **والرسالة** معاً:

```
release          exit=1 first_line='NOT IMPLEMENTED (NI-15)'
mobile-release   exit=1 first_line='NOT IMPLEMENTED (NI-15)'
load-tests       exit=1 first_line='NOT IMPLEMENTED (NI-15)'
```

`load-tests.yml` يعرّف مُدخلَي `scenario` و`duration_minutes` ليكون نموذج التشغيل
اليدوي موضِّحاً لذاته؛ ويُطبعان كـ«مطلوب فقط، لم يُنفَّذ شيء»، لأن المهمة ترفض قبل
استخدامهما.

### 17.6 تسجيل §0.8 — اعتمادية موثَّقة لا إغفال

يشترط CI-03 تسجيل هذه الملفات في §0.8 كـ«غير منفَّذ». وهذا **لا يمكن الآن** لسبب
موثَّق: `docs/what_to_build/SAD/sad-0.8-status.md` غير موجود، وإنشاؤه مُسلَّم **DOC-05**
(§7.4/§501)، وSAD نفسه لا يُعدَّل بقرار **DEC-15**. وكتابة جدول §0.8 جزئياً هنا
تسبق DOC-05 وقد تتعارض مع جدوله الكامل. لذلك سُجِّل إعلان NI-15 في هذا السجل وفي
`docs/where_we_are/in_building/ci-03/reports/ci-03.md`، وسطر §0.8 مسجَّل **معلَّقاً على DOC-05**.

فبند قائمة التحقق «الملفات الثلاثة تفشل بـNI-15 ومسجَّلة غير منفَّذ» **نصف متحقَّق**:
سلوك الفشل منفَّذ ومُتحقَّق، أما تسجيل §0.8 فمحجوب بـDOC-05.

### 17.7 ما لم يُتحقَّق (لا يُدَّعى)

1. **لم يُرصد أي تشغيل يدوي.** لا معرّف تشغيل، فـCI-03 **غير مقبول**.
2. قد يرفض GitHub *تشغيل* خط وظيفته الوحيدة تفشل دائماً — وهذا متوقَّع ومقصود؛
   معيار القبول هو رسالة الفشل لا تشغيل أخضر.
3. تسجيل §0.8 معلَّق على DOC-05.

### 17.8 الخطوة التالية

تشغيل الملفات الثلاثة من تبويب Actions (`workflow_dispatch`) وتسجيل معرّفات التشغيل
ومخرجات `NOT IMPLEMENTED (NI-15)` لكلٍّ في `g0-exit-report.md` (VER-03). ثم
**DOC-05** لتسجيل سطر §0.8.

---

## 18. دور M7 — DOC-01 وDOC-02 وENF-02 (2026-12-08)

**سياق الدور:** CI-01..CI-03 منفَّذة ومُلتزَمة، لكن قبولها معلَّق على تشغيل مرصود لا
يمكن إنتاجه من هذه البيئة. لذلك عُومل هذا الدور على أنه **تأجيل صريح لقبول CI عن
بُعد**، ونُفِّذت المهام الثلاث التالية المستقلة عن أي تشغيل مرصود ولا تعتمد على
قرارات مفتوحة (DEC-15، DOC-05). لم يُعاد فتح أي حاجز سابق ولم يُعاد تدقيق M7.

### 18.1 DOC-01 — فهرس ADR وقالبه

**الفحص الأولي:** `docs/where_we_are/others/decisions/adr/` كان يحوي `README.md` بسطرين فقط ("not started")، ولا
`TEMPLATE.md`. وSAD v3.2 §26.1/§26.2 هما المرجع الحرفي للقرارات والترقيم.

**ما نُفِّذ:**
- `docs/how_to_build/policies/adr-process.md`: فهرس يسرد كل قرار في §26.1 **بحالته منقولة حرفياً**، وعمود
  «File present = No» لكل صف، وجدول الأرقام المستهلكة/المحجوزة (ADR-13/14/18/19/26/27
  مستهلكة، ADR-35 محجوز)، وأن التالي الحر هو **ADR-39** ولا يُخصَّص هنا.
- `docs/how_to_build/templates/adr-template.md`: بنية الملف وفق §26.2 (context → decision → alternatives →
  consequences) + open items.

**ما لم يُفعَل (مقصود):** لم يُنشأ أي ملف `ADR-NN-*.md`، ولم يُختَرع أي قرار، ولم
تُغيَّر أي حالة. الفهرس يعلن صراحة أن **صفر** ملف ADR مكتوب حتى الآن.

**تعارض أُعلن ولم يُحلّ:** SAD §10.2 يسمّي الملفات `ADR-05-...` (أحرف كبيرة، رقمان)،
و`docs/README.md` يقول `adr-NNNN-<topic>.md` (أحرف صغيرة، أربعة أرقام). القالب يتبع
SAD ويُسجِّل التعارض ليحسمه المالك — لم يُحسم من تلقاء نفسه.

**التحقق:** `test -s` للملفين؛ تدقيق يدوي بأن كل صف في جدول §26.1 مقابل لسطر في
SAD (22 صفاً + صف الأرقام التاريخية). لا بوابة آلية لهذا بعد (DOC-03 محجوب بـDEC-15).

### 18.2 DOC-02 — فهرس runbooks

**الفحص الأولي:** `docs/how_to_build/policies/runbook-index.md/` كان يحوي `README.md` بسطر واحد ("not started")،
ولا يوجد أي من الأدلة السبعة.

**ما نُفِّذ:** `docs/how_to_build/policies/runbook-index.md` يسرد **الأدلة السبعة بأسماء §10.2 حرفياً**،
وكل صف حالته **«Not written»** و`File present = No`، مع قسم SAD ذي الصلة لكل دليل،
واقتباس §21.4 (الذي يسمّي `dr-exercise.md` صراحةً ويشترط قياس RTO والتحقق من سلسلة
التدقيق والعزل — شرط على المحتوى لا دليل وجود)، وجدول متطلبات §24.2 التشغيلية
وحالتها في Phase 0.

**لم يُنشأ أي ملف دليل حشو** (قرار مقصود: صرّحت الخطة «لا ملفات حشو»؛ ملف بعنوان
فقط لا يُميَّز عن دليل مُنجَز).

**التحقق:** فحص وجود لكل اسم من السبعة في `docs/how_to_build/policies/runbook-index.md/` → **0/7 موجود**، وهو ما
يُسجّله الفهرس.

### 18.3 ENF-02 — بوابة عزل legacy

**الفحص الأولي:** لا توجد بوابة عزل legacy. المرجع: §7.4 («لا شيء في الأشجار الجديدة
يعتمد على `legacy/`، وlegacy لا يدخل مسارات البناء الجديدة»)، و§8.2 (الصف الأخير:
«مرجع مزروع من شجرة جديدة إلى `legacy/`»، وحالة سلبية مطلوبة).

**قرار النطاق (مسنَد):** البوابة تفحص **إعلانات الاعتماد** لا النثر: جداول
`Cargo.toml` (بما فيها `[workspace]` و`[target.*.*]`)، وجداول `package.json`،
و`pnpm-workspace.yaml`، و`pubspec.yaml`. السبب: المستودع **يجب** أن يذكر `legacy/`
كأصل (provenance) في تعليقات و`x-migrated-from`، وبوابة ترفض ذلك تعاقب التتبّع
المطلوب. القاعدة: **مسار في جدول اعتماد = اعتماد؛ مسار في تعليق = إسناد.**
تُستثنى `fixtures/` لأنها تحوي أشجاراً مخالفة عمداً لبراهين ENF-01.

**ما نُفِّذ:**
- `server/xtask/src/check_legacy.rs`: بوابة على إطار `Gate`، **رمز خروج 52** (حر:
  41..48، 50، 51، 64 مستخدمة). قواعد: `LEGACY-CARGO-DEP`،
  `LEGACY-CARGO-WORKSPACE`، `LEGACY-NPM-DEP`، `LEGACY-NPM-WORKSPACE`،
  `LEGACY-PUB-DEP`، و`LEGACY-UNREADABLE`/`LEGACY-MALFORMED` حتى يكون «تعذّر النظر»
  مخالفة لا نجاحاً. المطابقة **على مقطع مسار تام**، فلا يُخطئ `@ums/legacy-api` أو
  `legacy-shared`.
- `lib.rs`: `pub mod check_legacy;`؛ `main.rs`: الأمر في المُوزِّع ونص الاستخدام
  وتجميعة `xtask all`.
- `tools/dev/make_gate_fixtures.py`: `legacy_fixtures()` — ست أشجار (خمس مخالفات +
  ضابط سليم).
- `tools/dev/prove_gates.py`: خمس حالات سلبية + ضابط إيجابي.
- `justfile`: وصفة مستقلة `legacy-check`.
- `docs/where_we_are/in_building/enf-02/reports/enf-02.md`: سجل المهمة الكامل.

**قيد مُعلَن لا مخفي:** `pnpm-workspace.yaml` و`pubspec.yaml` يُفحصان سطراً سطراً لا
بمُحلِّل YAML، لأن إضافة مُحلِّل تعدّل `server/Cargo.toml` وهو خارج تفويض ENF-02.
النتيجة: تعليق YAML يذكر `legacy/` داخل هذين النوعين سيُبلَّغ عنه؛ البقية تُحلَّل
بنيوياً.

### 18.4 نتيجة التحقق (كل أمر ونتيجته الفعلية)

| الأمر | النتيجة |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p xtask --all-targets -- -D warnings` | exit 0، صفر تحذير |
| `cargo test -p xtask check_legacy` | **8 passed، 0 failed** |
| `just rust-lint` | exit 0 |
| `just rust-test` (المساحة كاملة) | exit 0 |
| `just rust-check` | exit 0 (arch، pools، contracts، vectors 41 حالة، gen، migrate) |
| `just legacy-check` | exit 0 — `PASS (0 violations)` |
| `python3 tools/dev/prove_gates.py` | **32/32** (كان 26/26؛ +5 سلبي، +1 إيجابي) |
| `just check-blocked` | PASS — 43/45/46 كما هي بالضبط |
| `just web-check` | PASS (7/7) |
| `just mobile-check` | PASS (4/4) |

**عقد الرموز المثبَّت محفوظ:** لم تُمَس `check-sql` 43 ولا `check-doc` 45 ولا
`check-trace` 46.

### 18.5 لماذا لم تُوصَل البوابة بـCI ولا بـ`just check` (قرار مقصود)

التعليم كان صريحاً: لا تُوصَل إن كان الوصل يغيّر سلوكاً قائماً أو يحتاج نطاقاً غير
مصرَّح. وهو يغيّر: `just check` هو **مجموعة الخضر المطلوبة** (WEB-03) فتوسيعها تغيير
مُراقَب، و`ci.yml` مراحل مرتبطة بـ§23.1 وقد قُبل (محلياً، بانتظار تشغيل) ضمن CI-01.
لذلك المطلوب **سطر واحد** موثَّق في `enf-02.md` §5:

```yaml
- name: just legacy-check (ENF-02)
  run: just legacy-check
```

وهذا السطر **سينجح اليوم** (خروج 0). الوصل متروك للمراجعة مع سؤال عضوية `just check`.

### 18.6 ما لم يُتحقَّق (لا يُدَّعى)

1. **لا تشغيل CI مرصود** لأي من الثلاث؛ ENF-02 ليست مقبولة كمرحلة CI. ولا معرّف تشغيل.
2. **M7 غير مقبولة.** EC-23 (ci/nightly خضراء بمعرّف) وEC-25 (جدول §0.8) لم تُستوفَ.
3. DOC-03 ما زال محجوباً بـ**DEC-15** (لم يُمَس)؛ DOC-05 ما زال مالك سطر §0.8 (لم يُمَس).
4. المرحلة 7 (سلسلة التوريد) ما زالت غير ممتثلة (RUSTSEC-2026-0649/0650، DEC-14، RST-01).

### 18.7 الخطوة التالية

مراجعة سطر ENF-02 الواحد في `rust-gates` وتسجيله كتغيير قبول ENF-02، ثم حسم
عضوية `legacy-check` في `just check`. الحاجز الحقيقي المتبقي لقبول M7 هو تشغيل
مرصود على GitHub Actions يعطي معرّفات تشغيل لـCI-01/02/03 — وهو خارج هذه البيئة.

---

## 19. دور M7 — إغلاق CI-01 وتشخيص CI-02/CI-03 (2026-12-09)

**سياق الدور:** رُفع الفرع إلى GitHub، فـ`origin/main` = `94e43e7` = HEAD (0 متقدّم،
0 متأخر، شجرة نظيفة). وبذلك زال الحاجز الذي أوقف §15–§18: «لا تشغيل مرصود».
هذا الدور **يقرأ** أدلة التشغيل من GitHub (المستودع عام، فقراءة البيانات الوصفية
بلا مصادقة تعمل) ولا يدفع شيئاً.

**قيد البيئة (مسجَّل، غير معالج كعيب):** `setup_github_environment` يرفض منح بيانات
اعتماد GitHub في هذه البيئة (المشروع للمالك؛ عمليات GitHub للمالك فقط). لذلك:
قراءة فقط بلا مصادقة، ولا `workflow_dispatch`، ولا تحميل سجلات (403).

### 19.1 الفحص الأولي

| البند | القيمة المرصودة |
|---|---|
| HEAD / `origin/main` | `94e43e7bf448a99b54dd1ef113f63333f16af001` (متطابقان) |
| الشجرة | نظيفة — `git status --porcelain -uall` فارغ |
| `GET /repos/.../actions/workflows` | **5 مسارات نشطة**: `CI`، `Nightly`، `Release`، `Mobile Release`، `Load Tests` |
| `GET /actions/runs` | **17 تشغيلاً، كلها `event=push`، كلها `CI`** |
| `event=schedule` / `event=workflow_dispatch` | **0 / 0** |

### 19.2 CI-01 — مقبولة على تشغيل مرصود

**معرّف التشغيل: `48109686742`** (`CI` #17، محاولة 1)، `event=push` بواسطة
`cyborg1101`، SHA `94e43e7`، من `2026-12-08T16:44:31Z` إلى `2026-12-08T16:46:26Z`،
`completed`/`success`، **11/11 مهمة ناجحة**، **114/114 خطوة `success`** (0 متجاوَزة،
0 فاشلة).

**الدليل على أن هذا هو الشكل الجديد لا القديم:** التشغيل السابق على `main`
(`47784363908`، `7b5ff9b`) كانت له **مهمة واحدة** اسمها `Phase 0 gates`؛ هذا التشغيل
له 11 مهمة بمسماها المرحلي. فالفرق مثبت بالملاحظة لا بالافتراض.

**الدليل على عدم تجاوز أي مرحلة بترشيح المسارات:** المدى `7b5ff9b..94e43e7` يمسّ
`justfile` و`.github/**` و`contracts/**`، و§23.2 يوجب عليها تشغيل كل شجرة معنية.
لذا لم تُتجاوَز مرحلة، ونتائج المهام هي تنفيذ فعلي.

| job_id | المهمة | النتيجة |
|---|---|---|
| `147630985998` | Affected paths | `success` |
| `147631094111` | Stage 1: Rust format + Clippy | `success` |
| `147631094477` | Stage 2/4/6: arch, pools, contracts, vectors, gen, migrate | `success` |
| `147631093990` | Stage 2/3: web workspace (DR-W1..W3) | `success` |
| `147631094050` | Stage 2: mobile rules + analysis availability | `success` |
| `147631094193` | Stage 3: Rust unit tests | `success` |
| `147631094213` | Stage 5: migrate, hardening, invariants, seeds | `success` |
| `147631094234` | Stage 8: document consistency | `success` |
| `147631094215` | Blocked gates: pinned baseline | `success` |
| `147631094268` | Legacy TS kernel (quarantined) | `success` |
| `147632302091` | CI (جامعة) | `success` |

**شكل المرحلة 5:** خمس خطوات داخل مهمة واحدة (`Create database and bootstrap roles`
→ `5a migrate --apply` → `5b hardening` → `5c invariants` → `5d seeds` →
`5e idempotency`)، وكلها `success`، والمهمة أدارت حاوية `postgres:17` حقيقية
(خطوة `Initialize containers`). أي أن المرحلة 5 نُفِّذت على قاعدة حيّة على الـrunner،
لا على محاكاة.

**ما لا يشمله هذا الدليل (معلَن):**
1. **لم تُقرأ السجلات.** `GET .../actions/jobs/<id>/logs` = **HTTP 403** بلا مصادقة.
   المُسجَّل هو: معرّف التشغيل + SHA + التوقيتات + نتائج المهام والخطوات. ولا ادعاء
   بفحص على مستوى السجل. صياغة EC-04 هي «معرّف تشغيل وحالة الخطوات» — والبيانات
   الوصفية تستوفيها، ولم يُضَف شرط سجلات.
2. **المرحلة 7 لا تُنفَّذ هنا** (هي CI-02)؛ شهادة خضراء لـ`ci.yml` لا تقول شيئاً عن
   سلسلة التوريد.
3. **المرحلة 8 خضراء بشكلها المثبَّت فقط:** `check-doc` ما زال 45 (DEC-15)، ومهمة
   `blocked-gates` تنجح **لأن** البوابة حمراء بالضبط كما هو موثَّق.
4. **`flutter analyze` لم يعمل:** خطوته `success` بموجب بوابة توفّر SDK، وهي بالعقد
   **ليست نجاحاً** (تطبع SKIPPED وتُخرج `analyzed=false`). EC-22 يبقى نصف متحقَّق.
5. تشغيل واحد لا يُثبت خلوّ المسار من التذبذب.

**الحكم:** CI-01 **مقبولة** — معيارها «كل مرحلة خضراء بمعرّف تشغيل» وEC-04 «معرّف
تشغيل وحالته» كلاهما مستوفى عند `94e43e7`. و**EC-23 غير مستوفى** لأنه يشترط خضرة
`ci.yml` **و**`nightly.yml` معاً، والثاني لم يعمل قط.

### 19.3 CI-02 — صفر تشغيل، مُثبَت لا مفترَض

| الفحص | النتيجة |
|---|---|
| `GET /actions/workflows` | `Nightly` موجود، `state=active`، `id=445799155` |
| `GET /actions/workflows/nightly.yml/runs` | **`total_count = 0`** |
| `GET /actions/runs?event=schedule` (المستودع كله) | **0** |
| `GET /actions/runs?event=workflow_dispatch` (المستودع كله) | **0** |

ثلاث وقائع:
1. **الملف وصل الفرع الافتراضي في `2026-12-08T16:44:28Z`** (توقيت GitHub لكائن
   الـworkflow، مطابق لدفعة `94e43e7`) — أي **بعد** حدّ الـcron في
   `2026-12-08T02:17Z`.
2. **مرّ حدّ cron واحد بعده** (`2026-12-09T02:17Z`؛ الفحص في `2026-12-09T14:21:30Z`)
   ولم يُطلَق مجدول. هذا **متسق** مع «التسجيل لم يتزامن بعد مع أول occurrence»، لكنه
   **تفسير لا إثبات**: الـAPI لا يكشف حالة الجدولة لغير المصادَق، فالسّبب الدقيق **غير
   مُثبَت ولا يُدَّعى**. يُسجَّل **شذوذاً مفتوحاً** يحتاج تأكيد المالك.
3. **لا تشغيل `workflow_dispatch` وقع في المستودع قط** — لأي سير عمل. فمسار اليدوي
   نفسه غير مُختبَر على مستوى الحساب، مستقلاً عن هذه المرحلة.

`GET /actions/permissions` = **401** بلا مصادقة، فكون Actions مفعَّلاً للمستودع وكون
الجدولة مسموحة **غير متحقَّق** — بند فحص للمالك.

**الحكم:** CI-02 **منفَّذة ومسجَّلة ومتحقَّقة محلياً، غير مقبولة**. صفر تشغيل لا
يُقرأ نجاحاً. وتشغيل أخضر **غير ممكن** أصلاً ما دامت المرحلة 7 محجوبة (خروج 78
محجوب / 79 انزياح، كلاهما فشل بالتصميم).

### 19.4 CI-03 — صفر تشغيل، والقبول لا يزال على السلوك الفاشل

الملفات الثلاثة `release.yml` و`mobile-release.yml` و`load-tests.yml` **مسجَّلة ونشطة**
(`id` 445799157 / 445799154 / 445799152) و**`total_count = 0`** لكلٍّ منها. القبول
هنا **ليس** خضرة بل **فشل بالرسالة الصحيحة** — وهذا مُثبَت محلياً (exit 1 و
`NOT IMPLEMENTED (NI-15)`)، والناقص هو التشغيل المرصود الذي يسجّل الرسالة على
GitHub. تسجيل §0.8 ما زال معلَّقاً على **DOC-05**.

### 19.5 ENF-02 — تصحيح دقة بلا ادعاء قبول

`grep -rn "legacy-check" .github/` → **لا نتيجة**، ووصفات `ci.yml` المستدعاة هي
`check`، `check-blocked`، `mobile-check`، `prove`، `rust-check`، `rust-lint`،
`rust-test`، `web-check`. أي أن **ENF-02 ليست مرحلة CI** (قرار §18.5)، فلا يمكن أن
يكون لها معرّف تشغيل، و**تشغيل CI-01 `48109686742` لا يُحتسب دليلاً لها**. دليلها هو
التنفيذ المحلي: `just legacy-check` exit 0 و**32/32** برهاناً.

### 19.6 الإغلاق المحلي — كل البوابات على HEAD الحالي

| الأمر | النتيجة |
|---|---|
| `just rust-lint` | exit 0 |
| `just rust-check` | exit 0 |
| `just rust-test` | exit 0 |
| `just check-blocked` | PASS — `check-sql` 43، `check-doc` 45، `check-trace` 46 (لم تُمَس) |
| `python3 tools/dev/prove_gates.py` | **32/32 proofs hold** |
| `just legacy-check` | exit 0 — `PASS (0 violations)` |
| `just web-check` | exit 0 |
| `just mobile-check` | exit 0 |
| `flutter --version` | **غائب** — EC-22 نصف متحقَّق (كما هو متوقع) |

### 19.7 الحواجز المتبقية، مصنَّفة

| الحاجز | التصنيف | الأثر |
|---|---|---|
| لا تشغيل `nightly` (0، مُثبَت) | **تبعية خارجية** — تشغيل يدوي بيد المالك | قبول CI-02؛ EC-23 |
| لا تشغيل لأي من الثلاثة (0، مُثبَت) | **تبعية خارجية** — `workflow_dispatch` بيد المالك | قبول CI-03 |
| الـcron لم يُطلَق رغم مرور حدّ | **شذوذ تقني غير مُفسَّر** (غير قابل للتحقق بلا مصادقة) | هل تعمل التشغيلات المجدولة إطلاقاً |
| المرحلة 7: `serde_json 1.0.154` | **فشل تقني حقيقي** يحتاج تصريحاً | RUSTSEC-2026-0649/0650؛ لا خضرة ممكنة |
| المرحلة 7: 49 بلا ترخيص | **قرار مالك** (DEC-14) | 49 `unlicensed` |
| المرحلة 7: 46 wildcard | **قرار مالك** (تعديل RST-01) | 46 `wildcard` |
| DOC-03 | **قرار مالك** (DEC-15) | `check-doc` مثبَّت 45 |
| DOC-05 (§0.8 + أرشفة v2.1) | **قرار مالك** — ملكية سطر §0.8 | EC-25؛ تسجيل NI-15 |
| SDK Flutter غائب | **تبعية خارجية** (البيئة، DEC-17) | EC-22 نصف متحقَّق |
| لا سجلات تشغيل (403) | **قيد بيئة**، ليس عيباً | لا فحص على مستوى السجل |

### 19.8 تسليم المالك — ما يلزم بالضبط

1. **تصريح تحديث الاعتمادية:** `cargo update -p serde_json --precise 1.0.157`
   (يمحو تحذيري RUSTSEC وحدهما).
2. **قرار DEC-14** (ترخيص المشروع) و**تعديل RST-01** (wildcard) لإغلاق المرحلة 7.
3. **تأكيد تفعيل Actions والجدولة** للمستودع (لأن `0` تشغيل مجدول شذوذ مفتوح).
4. **`Nightly`** (`.github/workflows/nightly.yml`): Actions → Nightly → **Run
   workflow** → الفرع `main`. متوقع الآن **أحمر** بخروج 78. لا يُسجَّل قبولاً؛
   يُسجَّل دليلاً على أن المرحلة 7 تفشل للسبب الصحيح.
5. **`Release` / `Mobile Release` / `Load Tests`**: Actions → السير العمل → **Run
   workflow** → `main`. **متوقع أحمر** برسالة `NOT IMPLEMENTED (NI-15)` — وهذا
   **هو** النجاح المطلوب؛ لا «يُصلَح» إلى أخضر.
6. لكل تشغيل: تسجيل **معرّف التشغيل** والنتيجة في `g0-exit-report.md` (VER-03).

### 19.9 حالة قبول M7 (تمييز صريح)

| المهمة | منفَّذة | متحقَّقة | مقبولة |
|---|---|---|---|
| CI-01 | ✅ | ✅ محلياً + **تشغيل `48109686742`** | ✅ **نعم** |
| CI-02 | ✅ | ✅ محلياً؛ **0 تشغيل** | ❌ لا |
| CI-03 | ✅ | ✅ محلياً؛ **0 تشغيل** | ❌ لا |
| DOC-01 | ✅ | ✅ (0 ملف ADR مزعوم) | جزئي — EC-25 ينتظر DOC-05 |
| DOC-02 | ✅ | ✅ (0/7 ملفات حشو) | جزئي — كما أعلن |
| DOC-03 | ❌ | ❌ | ❌ محجوب بـDEC-15 |
| DOC-05 | ❌ | ❌ | ❌ ملكية المالك |
| ENF-01 | ✅ | ✅ 32/32 | ✅ محلياً |
| ENF-02 | ✅ | ✅ 32/32 + exit 0 | ❌ ليست مرحلة CI (بقرار) |
| **M7 ككل** | ✅ تنفيذ | ✅ معظمه | ❌ **غير مقبولة** — EC-23 وEC-25 مفتوحان |

**M7 ليست مقبولة.** التنفيذ شبه كامل، لكن معيار الخروج الرسمي (EC-23: `ci.yml`
و`nightly.yml` خضراوان بمعرّفي تشغيل؛ EC-25: §0.8 وADR وrunbooks) لم يُستوفَ.
لم يُخفَّض أي معيار ولم يُعَد تعريف القبول لتمرير غياب الدليل.

## 20. دور M7 — DOC-03: إصلاح `check-doc` وتفعيل قرار DEC-15 (2026-12-09)

### 20.1 نقطة البدء: ما كان موجوداً فعلاً

`server/xtask/src/check_doc.rs` كان قائماً لكن معطوباً. `cargo xtask check-doc` كان
يرفض SAD v3.2 بـ**98 مخالفة** (`DOC-0.6-VS-28` + `DOC-UNDEFINED-ID`) لا تصف الوثيقة
بشكل صحيح. لم يُعَد العمل من الصفر: أُبقيت التغييرات الصحيحة القائمة (مسار الـallowlist
على نمط `check_sql`، وتمييز التعريف من الإشارة) وأُكمل ما كان ناقصاً.

### 20.2 الجذر — تشخيص مثبَت لا مُخمَّن

**العيب الأول (الجذر).** `extract_section` كان يبحث بـ`text.find("0.6")`. أول ظهور
لـ`"0.6"` في SAD هو **السطر 18**، داخل عبارة `(automated check in 30.6)`. لذلك كان
«القسم 0.6» المستخرج يبدأ في منتصف جملة ولا يحتوي **جدول §0.6 إطلاقاً**. النتيجة:
كل ADR بدا غير معرَّف، ومقارنة §0.6/§28 قارنت مجموعتين لا علاقة لإحداهما بالأخرى.

**العيوب الثلاثة التالية** (كلها مثبتة بالفحص، لا بالحدس):

| # | العيب | الأثر |
|---|---|---|
| 2 | مسار الـallowlist كان `root.join("xtask/doc-allowlist.txt")` — ملف غير موجود؛ كل البوابات الشقيقة تقرأ من `server/xtask/` | الـallowlist لم يُقرأ قط |
| 3 | التعريفات كانت تُحصى من **كل خلية** في كل سطر، فـ`(ADR-20)` و`SAD-OI-04` في عمودَي Blocks/Resolver أنتجا «تكرارات» وهمية | 6 تقارير `DOC-DUPLICATE-ID` كاذبة |
| 4 | `0.6 vs 28` قارن **كل** عائلات المعرّفات بـ§28، و§28 لا يحوي أي ADR أو SP إطلاقاً | 25 مخالفة كاذبة تسمّي كل ADR |
| 5 | الإشارات كانت تُجمع من النثر، فجملة §26.2 «ADR-13, ADR-14, ADR-18 … are consumed numbers» عُدّت إشارات | إدخالات وهمية في مجموعة الإشارات |

### 20.3 الإصلاح

**أ. محلّل عناوين واعٍ بنمط الوثيقة.** استُبدل `find_heading` بمطابق يعرف الشكلين
الموجودين فعلاً في SAD، ويعيد **المستوى** مع الرمز القانوني:

* `Section 22: Testing` → المستوى 1، الرمز `Section 22` (بأخذ الأرقام فقط، فلا يلتبس
  `Section 2` بـ`Section 22`)؛
* `0.6 …`، `22.4 …` → المستوى 2؛ `7.4.1 …` → المستوى 3؛
* بند قائمة مرقّمة مثل `1. The signed annex (ANX).` **ليس** عنواناً (الرمز ينتهي بنقطة،
  أي أن مكوّنه الأخير فارغ).

**ب. حدود بالأسلوب الهرمي لا بقائمة نهايات مسمّاة.** `extract_section` الآن يأخذ بداية
العنوان ويقف عند أول عنوان **بمستوى مساوٍ أو أعلى**، أيّاً كان. القائمة المسمّاة السابقة
(`["0.7", "Section "]`) كانت تخميناً عن الوثيقة، وقد فشل: في وثيقة تنتقل من `0.6` إلى
`Section 22` مباشرةً امتدّ المقطع إلى آخر الملف فاجتاح جداول §22/§26/§28.

**ج. انحدار أدخلتُه أنا، واكتشفه الاختبار الإيجابي.** أول نسخة من المطابق رفضت
`Section 22` لأن الحرف التالي لـ`"Section "` رقم. في fixture نظيف بلا `0.7` امتدّ
§0.6 إلى نهاية الملف، فظهرت `DOC-DUPLICATE-ID` كاذبة على وثيقة سليمة. **هذا هو سبب
وجود الاختبار الإيجابي**: `doc/clean` فشل، فأُعيد التصميم على المستويات بدل البادئة.

**د. تمييز «تعريف» من «وجود».** §0.6 يسمح بأن يذكر عمود Resolver معرّفاً (الصف 21
يحلّ عبر SP-03/04/05). لذلك: **الوجود** = أي خلية، و**التعريف مرة واحدة** = عمود القرار
وحده. الخلط بينهما كان يُبلّغ SP-03/04/05/06 كغير معرَّفة رغم أن الجدول يسمّيها.

**هـ. قصر المقارنة على عائلات §28.** `check_zero_six_vs_twenty_eight` مقصور الآن على
`SAD-OI-*` و`CR-*` — وهما ما §28 سجلّ له. ADR مطلوب في §26 (وقد فُحص أعلاه)، وSP في §22.4.

### 20.4 آلية DEC-15: استثناء **مسجَّل** لا إخفاء

اعتُمد الخيار الثاني المنصوص في الخطة §9.2 حرفياً: allowlist مسجَّلة، وSAD غير معدَّل
(C-05). أضيفت `Verdict.waived` كي يظهر كل استثناء في التقرير موسوماً `[WAIVED …]`
مع مرجعه، ويُعلَن عدده في سطر النتيجة. صيغة كل إدخال:

```
RULE: needle | reference
```

وأربع ضمانات تمنع الإخفاء:

| الضمان | القاعدة | الاختبار |
|---|---|---|
| لا تجاوز بلا مرجع | `DOC-WAIVER-UNJUSTIFIED` | `waiver_without_reference_is_refused` |
| لا تجاوز لعيب لا معنى للاستثناء فيه | `DOC-WAIVER-UNJUSTIFIED` (`DOC-VERSION`، `DOC-DUPLICATE-ID` غير قابلتين) | `non_waivable_rule_is_refused` |
| لا استثناء ميت يتراكم كتغطية وهمية | `DOC-WAIVER-STALE` | `stale_waiver_is_reported` |
| لا تجاوز لأكثر من مخالفته | مطابقة `needle` وحدها | `a_recorded_exception_waives_only_its_needle` |

وأُثبتت الضمانات الثلاثة الأولى أيضاً على مستوى CLI على نسخة مقيَّدة من SAD في دليل
مؤقت: كل حالة خرجت بـ**45** مع القاعدة المتوقعة، ثم حُذف الدليل المؤقت.

### 20.5 الأدلة — الأوامر والنواتج الفعلية

| الأمر | الناتج |
|---|---|
| `cargo build -p xtask` | `Finished dev profile` |
| `cargo fmt --all -- --check` | نظيف |
| `cargo clippy -p xtask --all-targets -- -D warnings` | نظيف، 0 تحذير |
| `cargo test -p xtask` | **65 passed**، 0 failed (كانت 60 قبل إضافة 5 اختبارات DEC-15) |
| `cargo test --workspace` | 98 حزمة اختبار، لا فشل |
| `python3 tools/dev/prove_gates.py` | **32/32** برهاناً |
| `just check-blocked` | PASS — `check-sql 43`، `check-trace 46` |
| `just rust-check` | PASS — ويتضمن الآن `check-doc` |

**البرهان الإيجابي والسلبي على الـfixtures:**

| fixture | الخروج | الناتج |
|---|---|---|
| `doc/clean` | **0** | PASS (0 violations) |
| `doc/undefined-id` | **45** | FAIL — `DOC-UNDEFINED-ID` (ADR-05، SP-01) |
| `doc/duplicate-id` | **45** | FAIL — `DOC-DUPLICATE-ID` (SAD-OI-13 ×2) |
| `doc/version` | **45** | FAIL — `DOC-VERSION` |

**تشغيل البوابة على SAD الفعلية:**

```
check-doc: PASS (0 unrecorded violations, 15 recorded exception(s))
```

**التحقق من اكتشاف ADR-05 وADR-36 وADR-37 وADR-38 في مواضعها الفعلية** — مُثبَت
باختبار دائم لا بملاحظة بصرية (`real_sad_detects_required_adrs_in_place`): الأربعة
مستخرجة كصفوف مستقلة من جدول §26، وADR-05 معرَّف في عمود قرار الصف 10، وADR-36/37/38
مذكورة في صفوف 35/36/37، ولا واحدة منها تُبلَّغ كتكرار.

### 20.6 تصنيف المخالفات الخمس عشرة

**لا إنذار كاذب واحد في القائمة، ولا مخالفة حقيقية أُخفيت.**

| الفئة | المعرّفات | لماذا ليست عيباً في الأداة |
|---|---|---|
| نص تاريخي غير موجود | ADR-01، ADR-04، ADR-06، ADR-09، ADR-11، ADR-12 | §26.1 يصرّح: «The historical content is not present in the available text of 3.1؛ لا يمكن استرجاعه بلا أرشيف 1.1 و2.0». إضافتها إلى §0.6 تعني اختراع محتوى، و§0.5 يمنعه |
| مقرَّرة بلا صف في §0.6 | ADR-15، ADR-21، ADR-23، ADR-24، ADR-35 | الخطة §2 (سطر 777، SD-02) تعدّدها بالاسم |
| سبايكس منفَّذة بلا صف في §0.6 | SP-01، SP-02، SP-07، SP-08 | الخطة §2 (سطر 777) تعدّدها بالاسم |

**ما أُصلح في المحلّل ولم يُدرَج في الـallowlist** (إنذارات كاذبة، بقيت خارج الملف
بحكم DEC-15 نفسه): SP-03/04/05/06، وكل ADR في مقارنة §0.6/§28، واستخراج `30.6` مكان
`0.6`، والتكرارات الوهمية الستة.

### 20.7 الحالة — تمييز صريح

| البند | الحالة |
|---|---|
| DOC-03 **منفَّذة** | ✅ نعم |
| DOC-03 **متحقَّقة** | ✅ نعم — إيجابي + 3 سلبيات + تشغيل على SAD + 3 ضوابط CLI |
| **EC-24** | ✅ **مستوفى** بمعياره الحرفي (`cargo xtask check-doc` + حالة سلبية)، عبر الطريق الذي تعرّفه الخطة نفسها في §9.2 |
| SD-02 في الوثيقة | ❌ **يبقى مفتوحاً** — SAD لم يُعدَّل (C-05)؛ 15 استثناءً مسجَّلاً هي الفرق بين «متسق» و«لا شيء غير مسجَّل» |
| تعديل SAD | ❌ لم يحدث إطلاقاً |

**تنبيه على قراءة النتيجة.** نجاح `check-doc` يعني «لا مخالفة **غير مسجَّلة**»، ولا يعني
«SAD متسق». هذا الفرق مطبوع في كل تشغيل ومكتوب في تعليق `justfile` وفي وصف المهمة في
CI، كي لا يُقرأ الأخضر كإصلاح للمستند.

**لم يُنفَّذ في هذا الدور:** لا `commit` ولا `push`، ولا تعديل SAD، ولا سطر واحد في
الـallowlist لإخفاء إنذار كاذب، ولا إضعاف قاعدة فحص.

## 21. إقفال M3/M7/M8 — SP-01، ENV-01، nightly أخضر، DOC-05، Flutter analyze (2026-12-16)

**الحالة:** كل ECs لها دليل تشغيل مرصود حتى `059a02b3`؛ `G0-EXIT` جاهز في
`docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` وينتظر فقط
توقيعات المالك (القرارات المعلّقة وGAT-01). لم يُفتح G0-EXIT رسمياً ولم يبدأ أي عمل Phase 1.

### 21.1 ما أُنجز ودُفع إلى `main`

| Commit | التغيير |
|---|---|
| `42895c51` | DOC-05 (`sad-0.8-status.md` + `check-trace` exit 46)؛ DEC-13 سياسة SQL وقيم عمل `PENDING-CONFIRM`؛ RST-11 `check-runtime` (DR-A6/A7) + fixtures + prove؛ تحديث justfile وprove_gates. CI `49902077074` أخضر. |
| `50e5fe4b` | إصلاح nightly: بناء لقطة legacy باسم `ucs` ثم `ALTER DATABASE ucs RENAME TO ucs_baseline_a` (ترحيلات legacy تثبّت اسم `ucs`). CI `49903950133` وNightly `49903950554` أخضران. |
| `07897b01` | إضافة وظيفة SP-01 إلى nightly: `db/tests/sp-01-pgbouncer-users.sh` (PgBouncer 1.23.1 عبر `mirror.gcr.io`). فشل SP-01 في `49904870514` بسبب Docker Hub HTTP 429 فقط. |
| `cd9bd4a8` | تحويل صورة PgBouncer إلى `mirror.gcr.io/edoburu/pgbouncer:v1.23.1-p3`؛ Nightly `49905563520` أخضر (SP-01: 4037ms/4034ms). |
| `5c2ec61c` | ENV-01: `deploy/compose/compose.dev.yaml` (Digest-pinned postgres 17 + pgbouncer 1.23.1) + `tools/dev/bootstrap.sh` + `just dev-up`؛ Nightly `49906123819` أخضر (job ENV-01 `153806290781`). |
| `82b64bf8` | تحديث تقارير CI-02/ENF-02/deploy/tools + `SP-01.md`؛ تشغيل Flutter 3.50.3 مثبّت في nightly. فشل mobile في `49907356399` لأخطاء lint حقيقية، وفشل SP-01 بسبب عتبة توقيت 3234ms. |
| `e572427c` | SP-01 يقيس عدد backends الفعلي من `pg_stat_activity` (3 عملاء→2، 2→1)؛ Nightly `49907689274` SP-01 أخضر. |
| `059a02b3` | إصلاح `flutter analyze`: إضافة `flutter_lints`، استثناء `fixtures/**` من التحليل، توثيق constructor. CI `49907983032` وNightly `49907982584` أخضران؛ `flutter analyze: PASS` و`analyzed=true` (job `153813414255`). |

### 21.2 نتائج nightlies المؤكدة

| Run | Commit | النتيجة |
|---|---|---|
| `49903950554` | `50e5fe4b` | SUCCESS (كل المراحل بما فيها Database وLegacy وstage 7) |
| `49905563520` | `cd9bd4a8` | SUCCESS (SP-01) |
| `49906123819` | `5c2ec61c` | SUCCESS (ENV-01 dev-up) |
| `49907689274` | `e572427c` | FAIL فقط في mobile lint (SP-01 أخضر بالطريقة الجديدة) |
| `49907982584` | `059a02b3` | SUCCESS (كل الوظائف: Rust, Web, Mobile+flutter analyze, Database, Supply-chain, Legacy, SP-01, ENV-01) |

### 21.3 إغلاق البنود

- **SP-01/EC-14:** `SP-01.md` يسجّل النتيجة: PgBouncer 1.23.1 يفرض `pool_size` لكل مستخدم في `[users]`؛ لا حاجة لـ alias في `[databases]`.
- **ENV-01/EC-15:** `just dev-up` نجح على استنساخ نظيف؛ الصور مثبّتة بالـdigest.
- **EC-22:** `flutter analyze` يعمل فعلياً على SDK مثبّت (Flutter 3.50.3 / Dart 3.14.3) بدون أي ملاحظات.
- **EC-23/EC-25:** CI وNightly أخضران بمعرّفات تشغيل؛ DOC-05 والـ§0.8 وفهرسا ADR/runbooks مستوفاة.
- **EC-11/EC-13:** البوابتان تعملان بقيم العمل (`PENDING-CONFIRM`) وتوقيعا DEC-13 وDEC-12 مطلوبان من المالك.
- **EC-26/G0-EXIT:** تقرير `g0-exit-report.md` معدّ؛ ينتظر توقيع GAT-01 وتوقيعات DEC-01/02/04/17 (وغيرها من صفوف `PENDING-CONFIRM`).

## 22. التوقيع على `G0-EXIT` وفتح البوابة (2026-12-16)

**القرار:** وقّع Product Owner وأيّد The Architect جدول الاعتماد في
`docs/where_we_are/others/decisions/phase0-decisions-log.md` و
`docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` بتاريخ 2026-12-16.
اعتُمدت `DEC-07` و`DEC-08` و`DEC-09` و`DEC-12` و`DEC-13` نهائياً (`APPROVED`).
سُجِّل `GAT-01` وفُتح `G0-EXIT` رسمياً (GAT-02) مع تحديث حالة التقرير و`properties.md`.

**التشغيل:** لم تتغيّر أي شيفرة تنفيذية في هذا القرار؛ آخر تحقق أخضر: CI `49907983032`
وNightly `49907982584` على `059a02b3`، وCI `49909950955` على `39f0c3f4`، وNightly
`49909429426` على `6da583a1`.

## 23. اعتماد `DEC-10` والإقفال الكامل (2026-12-16)

وافق المالك (Product Owner) بتاريخ 2026-12-16 على `DEC-10` (`app_sample` roles) بالقيمة
العاملة المسجّلة، فحُوِّلت حالته إلى `APPROVED`. لم يعد هناك أي قرار `PENDING-CONFIRM`؛
`DEC-11` وحدها مُرحَّلة إلى Phase 1 بحسب الخطة. حُدِّثت حالة `g0-exit-report.md` و
`properties.md` و`.opencode/context/repository-map.md` إلى **Phase 0 closed**، و`G0-EXIT`
مفتوح رسمياً منذ 2026-12-16. بدء Phase 1 يبقى مشروطاً بقرار نطاق مكتوب منفصل للمالك (§11.4).

