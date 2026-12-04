# سجل تنفيذ Phase 0 (سجل تشغيل — ليس تقرير G0-EXIT)

- **المصدر:** `docs/architecture/Migration_Remediation_Plan_Phase0.md` (v1.1) §0 وطريقة التحقق §8.
- **التاريخ:** 2026-12-04.
- **الحالة العامة:** **Phase 0 غير مكتملة.** لم يُبلغ G0-EXIT. الشرط «ناجح» لا يُمنح إلا بدليل.
- **الفرع:** `main`. **Push:** لم يُنفَّذ (انظر البند P-1).

## 1. حالة المهام (وفق الخطة)

| المعرّف | المهمة | الحالة | الدليل |
|---|---|---|---|
| BAS-01 | إصلاح E-08 / K09-T04 | ناجح (محلياً) | `f50d542`؛ `vitest -t K09` 20/20 بعد الإصلاح؛ 3 إخفاقات من 20 قبله |
| BAS-04 | لقطة الأساس | ناجح جزئياً (EC-05) | `docs/architecture/baseline/*`؛ بناءان متطابقان بعد إزالة `\restrict`/`\unrestrict` |
| DOC-01 | نسخة SAD v3.2 | ناجح جزئياً | `docs/architecture/SAD_v3.2.md` مطابق بالـhash (`db2175e9…c0012a`) |
| BAS-03 | لافتات السلطة وتصحيح المراجع | ناجح جزئياً (EC-02 غير متحقق بالكامل) | انظر §2 |
| GOV-01..05 | سجل القرارات وG0-ENTRY | ناجح (تسجيل بقيم عاملة) | `docs/architecture/decisions-log.md`؛ DEC-12..15 و16 مفتوحة |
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
| CI/DOC/ENF (M7) | CI والتوثيق والإنفاذ | لم يبدأ | — |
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
| BAS-05 | ناجح (تصنيف بالدليل) | `docs/architecture/legacy-issue-register.md`؛ ادعاءات قديمة صُحّحت، والمشكلات غير المختبرة «غير متحقَّق» |
| REP-01 | ناجح | `git mv` إلى `legacy/ts-kernel/`؛ 12 ملف SQL، hashes قبل/بعد متطابقة (`docs/architecture/baseline/sql-pre-move.sha256`) |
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
