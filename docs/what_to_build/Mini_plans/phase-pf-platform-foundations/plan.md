EP-PF + TTP-PF: خطة أسس المنصة (Platform Foundations)

derived-from: rising_up v2.0 (القسم 5، المرحلة PF) · Migration_Remediation_Plan_Phase0 v1.1 (§3.2، §9.5، §11.4) · SAD v3.2
نوع الوثيقة: خطة تنفيذ (EP-PF) وخطة تقنية بمنهج TDD (TTP-PF) في وثيقة واحدة
الحالة: مسودة للاعتماد. تُعتمد بالتوقيع SIG-EP-PF، ولا يبدأ التنفيذ قبله (rising_up §0.5)

0. ضبط الوثيقة

0.1 البيانات

| البند | القيمة |
|---|---|
| المعرّف | EP-PF / TTP-PF v1.0 |
| المرحلة | PF: أسس المنصة. تقابل "Phase 1" في خطة الإصلاح (NI-04 وNI-05 وK-03..K-12)، وتعالج CF-03 |
| المرحلة السابقة | P0، وتنتهي بـ G0-EXIT موقّع |
| المرحلة التالية | P1 (BRD م1). وP6 تتوازى معها ابتداءً من PF |
| جهة الاعتماد | مالك المنتج |
| المستودع | cyborg1101/UCS-Project، فرع main، بلا force-push (C-04) |

0.2 الأسبقية

تسري قاعدة rising_up §0.1 كما هي: ANX، ثم قرارات المالك، ثم BRD، ثم SAD v3.2، ثم خطة الإصلاح v1.1، ثم rising_up، ثم هذه الخطة. هذه الخطة لا تحسم أي تعارض بين المستويات العليا. كل تعارض تصادفه يُسجَّل في §16 ويُسمّى من يحسمه.

0.3 قواعد الاشتقاق الملزمة (rising_up §9.3)

- DR-01: كل قيمة رقمية في هذه الخطة مصدرها SAD أو خطة الإصلاح، ويُذكر القسم بجانبها. القيمة غير الموجودة في المصادر تُوسم [TBC] وتُحال إلى سجل القرارات، ولا تُخترع.
- DR-02: المهمة التي حاجزها [O] من فئة "بدء التنفيذ" لا يُنفَّذ كودها. يجوز كتابة اختباراتها الحمراء فقط.
- DR-03: كل انحراف عن rising_up يُعامل كطلب تغيير CR-MIP.
- DR-04: الخروج من PF يُقاس بمعايير §13 فقط.
- لا تقدير زمني: OI-01 (تاريخ الإطلاق والميزانية) ما زالت مفتوحة، فالمهام تُحجَّم نسبيًا فقط (S/M/L) بلا مدد.

1. الغرض والحدود

1.1 الهدف

إعادة تنفيذ سلوك النواة بـ Rust بتكافؤ مثبت مع الـ oracle الموجود في legacy/ts-kernel/، وتحويل الـ platform crates الأربعة عشر من هياكل إلى مكتبات مختبرة بتبعيات حقيقية. يشمل ذلك بناء المحوّلات التشغيلية (PostgreSQL وPgBouncer وValkey وOpenBao وتخزين S3)، وجذر التركيب بأدواره الستة، وخط المرحلة 9 (الصور وSBOM والتوقيع). وفي النهاية يُحذف كود legacy بعد ثبوت التكافؤ (MP-08 وNI-06).

1.2 داخل النطاق

| # | البند | المصدر |
|---|---|---|
| IN-01 | K-03: سياق الطلب وعقد المصادقة | Migration §3.2، SAD §7.4.3 |
| IN-02 | K-04: tenant_tx() وحارس P-05 | SAD §11.3، §12.3، §13.2 |
| IN-03 | K-05: تغطية RLS وAC-039 على مستوى المنصة | SAD §12.3 |
| IN-04 | K-06: المفاهيم المشتركة (المعرّفات، والمعرّف العام، والمال، والوقت، والأخطاء) بتنفيذ Rust يطابق الـ vectors | SAD §6.5، §11.6 |
| IN-05 | K-07: التدقيق (append وتسلسل التجزئة ومرساة WORM عبر واجهة) | SAD §15.5 |
| IN-06 | K-08: Outbox وRelay بكاتب واحد (ADR-05) | SAD §17.1–17.2 |
| IN-07 | K-09: المستهلكون (inbox وoffset وترتيب aggregate وbackoff وDLQ) | SAD §17.4–17.5 |
| IN-08 | K-10: Idempotency داخل المعاملة (DEC-11) | SAD §10.9، §11.1 |
| IN-09 | K-12: مؤقّتات kernel وحدث kernel.job_due | SAD §7.6 |
| IN-10 | ums-authn (JWT ES256 وDPoP وNonce وقائمة الإبطال في الذاكرة) | SAD §15.1 |
| IN-11 | ums-cache (Valkey وLRU المحلي ونبضة الإبطال) | SAD §14 |
| IN-12 | ums-config مع OpenBao | SAD §12.2، §15.4، §15.9 |
| IN-13 | ums-object-store (واجهة S3 والتشفير DEK/KEK) (ADR-32) | SAD §15.4 |
| IN-14 | ums-realtime والتذاكر (ADR-33) | SAD §15.3 |
| IN-15 | ums-observability | SAD §24.1 |
| IN-16 | جذر التركيب ums-server بأدواره الستة، وMiddleware النواة، وحصة التزامن، والتقاط panic | SAD §7.1، §7.3، §7.5 |
| IN-17 | Spikes: SP-01 (إن لم يُغلق في P0)، وSP-03 وSP-04 وSP-05 وSP-06 وSP-07، وSP-08 (إن لم يُغلق في CON-01). أما SP-02 فمحجوز | SAD §22.4 |
| IN-18 | المرحلة 9 (الصور وSBOM والتوقيع) | SAD §23.1، §15.7 |
| IN-19 | Compose للتطوير بتبعيات حقيقية | SAD §10.2، rising_up PF |
| IN-20 | قوالب التطوير على مستوى الوحدة (SAD §10.9) وتحديث xtask new-module لتوليدها | SAD §10.9 |
| IN-21 | حذف legacy/ts-kernel/ بعد التكافؤ | NI-06، MP-08 |

1.3 خارج النطاق (يبقى ممنوعًا في PF)

| # | البند | يُنفَّذ في |
|---|---|---|
| OUT-01 | أي منطق نطاق في الوحدات الخمس عشرة غير Kernel | P1+ |
| OUT-02 | أي endpoint عمل. المسموح في PF فقط /health/live و/health/ready ومسارات اختبار تقنية تعيش داخل ums-system-tests | P1+ |
| OUT-03 | جداول الأعمال. المسموح جداول المنصة وKernel التقنية، والجداول الأمنية الثلاثة في identity بحسب DEC-PF-03 | P1+ |
| OUT-04 | إصدار الرموز (POST /auth/token) والتحقق من Google وتدوير refresh. هذه من منطق Identity. ما يبنيه PF هو التحقق من الرموز ومكتبات التوقيع فقط | P1 |
| OUT-05 | مُصدِر تذاكر WS كـ endpoint، لأن Kernel تفتحه في P1. PF تبني مكتبة التوقيع والبوابة التي تتحقق | P1 |
| OUT-06 | محرك Saga (kernel.saga_*). يُبنى مع أول Saga، وهي SAGA-01 | P1 |
| OUT-07 | ميزات Flutter. الـ spikes تُنفَّذ كنماذج معزولة خارج mobile/app | P1+ |
| OUT-08 | النشر إلى staging (المرحلة 10) وما بعده | P6/P7 |
| OUT-09 | اختيار منتج التخزين (SAD-OI-23) ومنتج WORM. PF تختبر على حاوية S3-compatible دون أن يُعتبر ذلك قرارًا | الإطلاق |
| OUT-10 | التشغيل الفعلي لـ Patroni وSentinel الثلاثية، وOpenBao Raft ×3 | P6 |

تنبيه نطاق (يحتاج تأكيد المالك عبر AD-01): Kernel وحدة من الست عشرة، لكن ما يُبنى منها في PF تقني فقط: المؤقّتات والـ Middleware وجدولا leader_lease وjob_schedule. ولا يدخلها أي منطق أعمال (SAD §7.4.2).

2. شروط الدخول والحواجز والقرارات

2.1 شروط الدخول (لا يبدأ أي PF-Txx قبلها)

| # | الشرط | الدليل | المصدر |
|---|---|---|---|
| EN-01 | G0-EXIT موقّع: EC-01..EC-26 بأدلة، وVER-01 أخضر | g0-exit-report.md | rising_up PF |
| EN-02 | CF-01 محسوم، أي إغلاق SAD-OI-13 بطلب تغيير على SAD | CR موقّع | rising_up §7 |
| EN-03 | SAD-OI-19 (جاهزية الفريق) محسوم أو مقبول كتابيًا | قرار مكتوب | SAD §0.6 بند 30 |
| EN-04 | AD-01 (اعتماد PF مرحلة مستقلة) | قرار مكتوب | rising_up §8.2 |
| EN-05 | P-1 محلول، أي أن الدفع إلى origin main يعمل وتشغيل CI مرصود | معرّف تشغيل | rising_up §3 |
| EN-06 | المرحلة 7 خضراء: RUSTSEC-2026-0649/0650، والتراخيص الـ 49، ومخالفات wildcard الـ 46 مغلقة | تشغيل nightly.yml | rising_up §3 |
| EN-07 | SIG-EP-PF | توقيع | rising_up §0.5 |

2.2 قرارات موروثة يجب أن تكون محسومة قبل المهمة التي تعتمد عليها

| DEC | المسألة | القيمة العاملة إن لم تُحسم (PENDING-CONFIRM) | تحجب |
|---|---|---|---|
| DEC-08 | عرض MAC في المعرّف العام | نص SAD AC-039: hmac8 يساوي أول 8 بايت | PF-T05 |
| DEC-09 | حقول الـ Envelope | الحقول الثمانية في SAD §17.3، إلا إن حسمها P0 بغير ذلك | PF-T12 |
| DEC-11 | TTL مفاتيح Idempotency: 24 ساعة (SAD §11.1) أم 48 (legacy) | 24 ساعة، لأن SAD أعلى أسبقية | PF-T10 |
| DEC-12 | آلية DR-A7 | ما اعتمده P0 في RST-11 | PF-T07 |
| DEC-13 | search_path في SECURITY DEFINER | لا قيمة عاملة. هذا قرار أمني (SD-01 وR-05). أي دالة جديدة تتبع ما يقرره P0، وإن لم يُحسم توقفت مهام SQL في PF (التوقف المسموح (ب)) | PF-T08، PF-T10..T13 |
| DEC-16 | نطاق MVP | لا أثر على PF | — |

2.3 قرارات جديدة تطلبها PF (تُسجَّل في decisions-log.md وتُحال إلى ADR بدءًا من ADR-39)

الخيارات المذكورة هنا ليست توصيات، والقرار لمالكه.

| المعرّف | المسألة | الخيارات المعروفة | المالك | تحجب | ADR المقترح |
|---|---|---|---|---|---|
| DEC-PF-01 | مكتبات JWT/JOSE وCOSE/CBOR في Rust | coset وciborium منصوصتان في SAD §3.4. أما JOSE فبلا نص [TBC] | الفريق | PF-T04، PF-T14 | ADR-39 |
| DEC-PF-02 | عميل Valkey في Rust | [TBC]، وشرطه دعم Sentinel وPub/Sub | الفريق | PF-T09 | ADR-40 |
| DEC-PF-03 | مكان الجداول الأمنية التي يعتمد عليها ums-authn: identity.token_revocation وidentity.dpop_jti_used وidentity.signing_key_ref | (أ) ترحيل expand لهذه الجداول الثلاثة فقط في PF، وهذه هي القيمة العاملة. (ب) fixture للاختبار، والجداول الحقيقية في P1 | المعمارية | PF-T14 | ADR-41 |
| DEC-PF-04 | جدول backoff للمستهلك | SAD لا يحدده، والمحدد فقط هو DLQ بعد 10 محاولات (E-11). القيمة العاملة: جدول الـ oracle كما هو مقروء من legacy/ts-kernel [TBC: يُستخرج في PF-T01] | المعمارية | PF-T13 | ADR-42 |
| DEC-PF-05 | مكان جدول Idempotency | (أ) جدول في كل schema بحسب قالب الكتابة SAD §10.9، وهذه القيمة العاملة. (ب) جدول مركزي، وفيه مخاطرة مع P-02 | المعمارية | PF-T10 | ADR-43 |
| DEC-PF-06 | قبول نافذة Nonce السابقة. SAD §15.1 تذكر "HMAC لنافذة 5 دقائق" ولا تذكر النافذة السابقة | (أ) الحالية فقط. (ب) الحالية والسابقة | الأمن | PF-T14 | ADR-39 |
| DEC-PF-07 | aws-sdk-s3 أم object_store، وكلاهما في SAD §3.4 | خياران | الفريق | PF-T15 | ADR-44 |
| DEC-PF-08 | أداة SBOM (CycloneDX) وسجل الصور في CI. SAD-OI-26 حاجز إطلاق | سجل مؤقت داخل CI لا يُعتبر قرارًا لـ SAD-OI-26 | الفريق | PF-T22 | ADR-45 |
| DEC-PF-09 | حاوية S3-compatible للتطوير والاختبار. MinIO ممنوع (CR-02) | أحد مرشحي SAD-OI-23 (Garage أو SeaweedFS أو Ceph) دون أن يكون ذلك حسمًا للمسألة | الفريق | PF-T15 | — |
| DEC-PF-10 | أسماء المقاييس (metrics) | SAD §24.1 تسمي p95 والحصة والـ Pools وoutbox_lag والـ DLQ وتأخر النسخ. الأسماء الدقيقة [TBC] | الفريق | PF-T03 | ADR-46 |

3. خط الأساس الموروث من P0 (يُعاد التحقق منه في PF-T00)

بحسب rising_up §3 وسجل التنفيذ، وكلها تُعاد قبل البدء ولا تُفترض:

| البند | الحالة المتوقعة | أمر التحقق |
|---|---|---|
| Workspace | 49 عضوًا، تُبنى | cargo metadata --no-deps --format-version 1 \| jq '.workspace_members\|length' |
| البوابات | check-arch وcheck-pools وcheck-sql وmigrate وcheck-doc وcheck-legacy، وجميع البراهين السلبية تفشل كما ينبغي | just check، ومجموعة ENF-01 |
| الترحيلات | db/migrations/{_platform,kernel,tenancy} بتخطيط ADR-38، وتقرير تكافؤ بصفر فرق غير مفسَّر، والثوابت I-1..I-6 خضراء | cargo xtask migrate على قاعدة فارغة |
| العقود | contracts/events/envelope.schema.json وerrors/error-codes.json، وvectors للمال والوقت وbigint والمعرّف العام | runner الـ vectors |
| Legacy | legacy/ts-kernel/ أخضر بنفس الأعداد (159 و220) | npm ci && npm run check |
| CI | المراحل 1 إلى 8 خضراء ومرصودة | معرّف التشغيل |

قاعدة: أي بند من هذه لا يتحقق يعيد PF إلى P0، ولا يُصلَح داخل PF دون CR-MIP.

4. المبادئ الحاكمة لـ PF

| ID | المبدأ | يعني عمليًا |
|---|---|---|
| PFP-01 | الاختبار أولًا (Red-first) | لا commit لكود إنتاج قبل commit سابق فيه اختبار يفشل للسبب المتوقع. يُثبت ذلك ترتيب الـ commits في الـ PR (§7.3) |
| PFP-02 | تبعيات حقيقية لا mocks | التكاملات التشغيلية (PostgreSQL وPgBouncer وValkey وOpenBao وS3) تُختبر على Testcontainers أو Compose. الـ mocks مسموحة فقط لحدود الوحدات (traits الواجهات) |
| PFP-03 | PgBouncer في المسار | كل اختبار يمس tenant_tx() أو الأقفال أو الإعدادات يمر عبر PgBouncer في وضع transaction، لأن هذا هو موضع العيوب (SAD §13.2) |
| PFP-04 | التكافؤ قبل الحذف | لا يُحذف أي ملف legacy قبل توقيع تقرير التكافؤ (MP-08) |
| PFP-05 | الاختلاف المقصود يُوثَّق | أي سلوك يختلف عن الـ oracle عمدًا يحتاج سطرًا في مصفوفة التكافؤ وقرارًا مسمى (مثال: قفل الجلسة في legacy يقابله قفل المعاملة في Rust، §12.3) |
| PFP-06 | لا تخفيض للبوابات | لا زيادة لمهلة ولا retry لإخفاء فشل (R-01 وR-07). ومعيار N تشغيلًا متتاليًا يُنفَّذ كاملًا (Migration §0.2) |
| PFP-07 | حدود الطبقات | ترتيب SAD §10.3: problem وconfig وobservability، ثم crypto وpublic-id، ثم db وcache وobject-store، ثم idempotency وaudit وmessaging وauthn، ثم realtime. check-arch يفرضه |
| PFP-08 | التتبع آلي | كل اختبار يحمل وسم trace: يقرؤه check-trace (SAD §29، rising_up §6) |

5. التصميم التقني (TTP-PF): crate بعد crate

صيغة كل قسم: المسؤولية، ثم الواجهة العامة (رسم تقريبي)، ثم السلوك الملزم ومراجعه، ثم اختبارات Red-first، ثم مرجع الـ oracle.
تسمية الاختبارات: ::_، وكل منها يحمل // trace: PF-Txx, , K-xx.

5.1 ums-problem (الطبقة 1)

المسؤولية: تحويل الأخطاء إلى application/problem+json (RFC 9457) بالحقول type وtitle وstatus وdetail وinstance وcode وcorrelation_id، مع رسالة عربية (SAD §11.1، §7.5).

pub trait DomainError: std::error::Error + Send + Sync + 'static {
    fn code(&self) -> ErrorCode;          // مولَّد من contracts/errors/error-codes.json
    fn status(&self) -> http::StatusCode;
}
pub struct Problem { /* الحقول السبعة */ }
impl Problem { pub fn from_error(e: &E, cid: CorrelationId) -> Self; }
pub fn internal(cid: CorrelationId) -> Problem; // 500 بلا أي تفاصيل داخلية

السلوك: رموز {MODULE}-{nnn} تُولَّد ثوابت من error-codes.json (SAD §11.6)، والرمز المحذوف لا يُعاد استعماله. رسائل SQL والرسائل الداخلية لا تتسرب أبدًا (S-09 على مستوى المنصة). وanyhow ممنوع خارج الجذر والأدوات.

| ID | الاختبار (Red-first) | النوع |
|---|---|---|
| PRB-01 | كل خطأ يُسلسَل بالحقول السبعة وContent-Type: application/problem+json | وحدة |
| PRB-02 | خطأ sqlx مغلف لا يظهر نصه ولا اسم جدول في detail (proptest على نصوص عشوائية) | خصائص |
| PRB-03 | كل ErrorCode في Rust له مدخل في error-codes.json والعكس صحيح | عقد |
| PRB-04 | رمز مكرر أو محذوف أُعيد استعماله في error-codes.json يُفشل التوليد (برهان سلبي) | عقد |
| PRB-05 | title بالعربية ولا يكون فارغًا لأي رمز | عقد |

oracle: شكل الأخطاء القديم {code,message,correlation_id} (GAP-06)، والاختلاف مقصود بقرار SAD.

5.2 ums-config (الطبقة 1)

المسؤولية: تحميل الإعداد من ملف وبيئة، وجلب الأسرار من OpenBao عند بدء التشغيل فقط، ثم الإبقاء عليها في الذاكرة (SAD §12.2، §15.9).

pub struct Secret(T);     // لا Debug ولا Display ولا Serialize
pub struct Settings { pub role: Role, pub pools_file: PathBuf, pub db: DbSettings, ... }
pub async fn load(role: Role, src: &dyn SecretSource) -> Result;
pub trait SecretSource { async fn read(&self, path: &str) -> Result>, ConfigError>; }

| ID | الاختبار | النوع |
|---|---|---|
| CFG-01 | إعداد ناقص يُفشل البدء برمز خروج غير صفري ورسالة تسمي المفتاح | وحدة |
| CFG-02 | Secret لا يظهر في Debug ولا في السجلات: التقاط مخرجات tracing وفحصها | وحدة |
| CFG-03 | جلب سر حقيقي من OpenBao (Testcontainer) ببيانات اعتماد AppRole أو token | تكامل |
| CFG-04 | OpenBao غير متاح عند البدء: فشل سريع، ولا بدء جزئي (SAD §15.9: "لا بدء لمثيلات جديدة") | تكامل |
| CFG-05 | OpenBao يتوقف بعد البدء: لا أثر على الأسرار المحمّلة | تكامل |
| CFG-06 | Zeroize عند الإغلاق: فحص الذاكرة بعد drop | وحدة |

5.3 ums-observability (الطبقة 1)

المسؤولية: tracing بصيغة JSON يحمل correlation_id في كل سجل، وتصدير OpenTelemetry (إلى Tempo)، ومقاييس Prometheus (SAD §24.1، §13.6).

المقاييس الدنيا (الأسماء [TBC] بحسب DEC-PF-10): زمن الطلب p95 لكل مجموعة مسارات، وعدد الطلبات قيد التنفيذ مقابل الحصة، وزمن الاقتراض من كل Pool وحدة، وoutbox_lag، وحجم الـ DLQ لكل اشتراك، وتأخر المستهلك، وعدد panics الملتقطة.

| ID | الاختبار | النوع |
|---|---|---|
| OBS-01 | كل سجل داخل span طلب يحمل correlation_id | وحدة |
| OBS-02 | Correlation-ID وارد بصيغة ULID صحيحة يُعاد استعماله، والوارد غير الصالح يُستبدل بجديد | وحدة |
| OBS-03 | نقطة /metrics تعرض المقاييس الدنيا بأسمائها المعتمدة | تكامل |
| OBS-04 | تصدير trace إلى مجمّع OTLP في حاوية واستلامه | تكامل |

5.4 ums-crypto (الطبقة 2)

المسؤولية: CBOR حتمي (RFC 8949 §4.2)، والتحقق من COSE_Sign1 بـ ES256، وHKDF، وHMAC-SHA256، وتشفير AES-256-GCM بنمط DEK/KEK، وzeroize (SAD §6.5، §15.4).

pub fn cbor_deterministic_encode(v: &T) -> Result, CryptoError>;
pub fn cose_sign1_verify(msg: &[u8], pubkey: &P256PublicKey, expected_kid: &[u8]) -> Result;
pub fn hkdf_sha256(ikm: &Secret, info: &[u8]) -> Secret;
pub fn hmac_sha256(key: &Secret, data: &[u8]) -> [u8;32];
pub struct Dek(Secret);
pub fn aead_seal(dek: &Dek, aad: &[u8], pt: &[u8]) -> Sealed;

| ID | الاختبار | النوع |
|---|---|---|
| CRY-01 | vectors cbor-deterministic/ تطابق بايتًا ببايت | vectors |
| CRY-02 | خاصية: ترميز الخريطة نفسها بترتيب مفاتيح مختلف ينتج بايتات متطابقة | خصائص |
| CRY-03 | vectors cose-sign1/: توقيع صالح يُقبل، وتعديل بايت واحد يُرفض، وkid مخالف يُرفض، وalg غير ES256 يُرفض | vectors |
| CRY-04 | AEAD: AAD مختلف يُفشل الفتح | وحدة |
| CRY-05 | HKDF وHMAC تطابق vectors RFC 5869 وRFC 4231 | vectors |
| CRY-06 | التطابق مع Dart في CBOR وCOSE، بالتنسيق مع SP-03 وM-15 | vectors عبر اللغات |

ملاحظة: الـ vectors التي أعلنها P0 "غير منفَّذة" (cbor-deterministic وcose-sign1) تُنشأ هنا من تنفيذ مرجعي مستقل (مكتبة أو أداة ثانية غير المكتبة المختبرة)، حتى لا يُختبر الكود بنفسه.

5.5 ums-public-id (الطبقة 2)

المسؤولية: الصيغة {tenantCode}{base32(UUIDv7)}{hmac8}، حيث hmac8 = أول 8 بايت من HMAC-SHA256(platform_key, tenant_id ‖ id) (SAD §12.3، AC-039). المفتاح غير قابل للتدوير (TD-07).

pub struct PublicIdCodec { key: Secret }
impl PublicIdCodec {
    pub fn encode(&self, tenant: &TenantRef, id: Uuid) -> PublicId;
    pub fn decode(&self, tenant: &TenantRef, s: &str) -> Result; // الفشل يتحول إلى 403
}

| ID | الاختبار | النوع |
|---|---|---|
| PID-01 | vectors public-id/ تطابق | vectors |
| PID-02 | خاصية: decode(encode(x)) == x | خصائص |
| PID-03 | معرّف مستأجر آخر يُرجع CrossTenant، والطبقة العليا تحوله إلى 403 مع حدث SECURITY.CROSS_TENANT_ACCESS | وحدة |
| PID-04 | ترميز غير قانوني (حالة أحرف، أو حشو، أو طول) يُرفض. هذه الحالة تغلق ISSUE-014 إن صُنِّفت "تُنقل" في BAS-05 | خصائص |
| PID-05 | المقارنة بزمن ثابت (constant-time) عبر استعمال واجهة verify الخاصة بالمكتبة | مراجعة واختبار وحدة |

oracle: public-id.ts بطول MAC قدره 16 بايت (IG-09). الاختلاف مقصود بحسب DEC-08، ويُسجل في المصفوفة.

5.6 ums-db (الطبقة 3): قلب K-04

المسؤولية: Pool لكل وحدة، وtenant_tx() كطريق وحيد للمعاملة، والعلم task-local لحارس P-05، والمهلات، والإيجارات ذات الـ epoch، والأقفال على مستوى المعاملة فقط (SAD §11.3، §12.3، §13.1–13.3).

pub struct ModulePool { /* pub(crate) sqlx::PgPool — لا يُكشف أبدًا (DR-A6) */ }
pub struct PoolSpec { module: ModuleName, size: u32, acquire_timeout: Duration, idle: Duration, max_lifetime: Duration }
pub struct TxContext { pub tenant_id: Uuid, pub user_id: Option, pub correlation_id: CorrelationId, pub profile: TxProfile }
pub enum TxProfile { Interactive, Background } // يحدد المهلات في §13.3

pub async fn tenant_tx(pool: &ModulePool, ctx: &TxContext, f: F) -> Result
where F: for AsyncFnOnce(&'t mut TenantTx) -> Result;

pub fn assert_outside_tx(op: &'static str); // تستدعيه محوّلات S3 والذكاء الاصطناعي وSMTP وFCM
pub mod lease { pub async fn acquire(..) -> Result; pub async fn renew(..); }

السلوك الملزم:

1. داخل المعاملة يُنفَّذ set_config('app.tenant_id',$1,true) وapp.user_id وapp.correlation_id (SAD §12.3). أي SET على مستوى الجلسة ممنوع.
2. المهلات بحسب SAD §13.3 تُضبط محليًا في المعاملة. للتفاعلي: statement_timeout 5 ثوانٍ (تقبل الرفع لكل استعلام حتى 30 ثانية)، وidle_in_transaction_session_timeout 10 ثوانٍ، وlock_timeout ثانيتان. للخلفي: 300 ثانية و60 ثانية و10 ثوانٍ على الترتيب.
3. Pool بحد أدنى 0، وidle_timeout قدره 30 ثانية، ومهلة اقتراض 1,000 ms للتفاعلي و30 ثانية للخلفي، وعمر أقصى للاتصال 30 دقيقة. الأحجام تُقرأ من pools/{role}.toml، وPool يُنشأ فقط للوحدات المذكورة في ملف الدور (SAD §13.1).
4. علم task-local يُرفع عند الدخول ويُنزل عند الخروج حتى في حالة panic أو الإلغاء. assert_outside_tx يُطلق panic في التطوير والاختبار، ويسجل مقياسًا وتنبيهًا في الإنتاج (SAD §11.3).
5. إلغاء الـ future (انتهاء مهلة الطلب) يُرجع المعاملة كاملة (SAD §7.5).
6. الأقفال تكون pg_advisory_xact_lock وpg_try_advisory_xact_lock فقط. أقفال الجلسة وLISTEN/NOTIFY ممنوعة (SAD §13.2).
7. الإيجار بـ epoch يُنفَّذ عبر kernel.leader_lease لـ Kernel، وmessaging.writer_lease_*() للـ Relay.
8. max_prepared_statements = 200 في PgBouncer، وsqlx يعمل بالبروتوكول الموسع (SAD §13.2).

| ID | الاختبار (كلها عبر PgBouncer transaction ما لم يُذكر غير ذلك) | النوع |
|---|---|---|
| DB-T01 | tenant_tx يضبط الإعدادات الثلاثة، وتُقرأ داخل المعاملة | تكامل |
| DB-T02 | تسرب السياق: معاملتان متتاليتان لمستأجرين مختلفين على اتصال خلفي واحد، والثانية لا ترى app.tenant_id الخاص بالأولى (PgBouncer بـ default_pool_size=1 لإجبار المشاركة) | تكامل |
| DB-T03 | بلا app.tenant_id، الجدول FORCE RLS يُرجع صفر صفوف، والإدراج يُرفض (NULLIF) | تكامل |
| DB-T04 | المستأجر AA لا يرى صفوف BB ولا يكتبها (WITH CHECK) | تكامل |
| DB-T05 | خطأ داخل الـ closure يُرجع المعاملة | تكامل |
| DB-T06 | إلغاء الـ future منتصف المعاملة: لا أثر، والاتصال يعود سليمًا إلى الـ Pool | تكامل |
| DB-T07 | panic داخل الـ closure: رجوع، والعلم task-local يُنزل | تكامل |
| DB-T08 | استدعاء assert_outside_tx داخل المعاملة يُطلق panic في وضع الاختبار (P-05) | وحدة |
| DB-T09 | tokio::spawn داخل المعاملة يُرفض بآلية DEC-12 (fixture مخالف) | بوابة سلبية |
| DB-T10 | trybuild: وحدة تحاول الوصول إلى PgPool خام تفشل في الترجمة (DR-A6) | compile-fail |
| DB-T11 | statement_timeout التفاعلي: pg_sleep أطول من 5 ثوانٍ يُلغى برمز خطأ مصنف | تكامل |
| DB-T12 | استنفاد الـ Pool: الطلب الزائد يفشل بعد 1,000 ms بخطأ يتحول إلى 503 مع Retry-After (SAD §7.1) | تكامل |
| DB-T13 | pg_advisory_xact_lock يتحرر عند commit وعند rollback | تكامل |
| DB-T14 | الإيجار: مثيلان يتنافسان على إيجار واحد، فيفوز واحد، والآخر يحصل على epoch أكبر بعد الانتهاء. وكتابة بـ epoch قديم تُرفض | تكامل |
| DB-T15 | SET على مستوى الجلسة في أي ملف SQL أو Rust تكشفه check-sql (موروث، وتُضاف fixtures لـ Rust) | بوابة سلبية |
| DB-T16 | الـ Pool يُنشأ فقط للوحدات المذكورة في ملف الدور، ومحاولة الحصول على Pool غير مسجل تفشل | وحدة |
| DB-T17 | Prepared statements عبر PgBouncer: 500 استعلام مختلف بلا خطأ prepared statement does not exist | تكامل |

oracle: withTenantTx وحارس P-05 (K-04). يُستخرج كل اختبار legacy يخص K-04 ويُطابَق في PF-T01.

5.7 ums-cache (الطبقة 3)

المسؤولية: Valkey لـ cache-aside وPub/Sub وحدود المعدل غير الحرجة وتذاكر SET NX والطبقة الأولى لـ jti، مع LRU محلي، ونبضة الإبطال. Valkey ليس مصدر حقيقة (P-03، SAD §14.1).

pub trait Cache { async fn get(&self,k:&str)->Result,CacheError>; async fn set_nx_ex(&self,k:&str,v:&[u8],ttl:Duration)->Result; ... }
pub struct LocalLru { ttl: Duration /* 60s لـ permission_scope، SAD §7.4.1 */ }
pub struct RateLimiter { remote: Option>, local: LocalBuckets } // fallback محلي عند فشل Valkey
pub struct RevocationPulse; // اشتراك Pub/Sub ومزامنة دورية من PostgreSQL كل 5 ثوانٍ (SAD §14.3)

حدود المعدل (SAD §11.2): تسجيل الدخول والبوابة 600/دقيقة للعنوان المسموح و30/دقيقة لغيره (والإنفاذ في Nginx)، و/sync/v1 12/دقيقة لكل (مستأجر، جهاز)، و/bff و/api 120/دقيقة لكل (مستأجر، مستخدم)، وإشعارات الدفع 10/ساعة، وتذاكر WS 30/دقيقة، ورموز القاعة والإغلاق 600/دقيقة. عند فشل Valkey: حد محلي لكل مثيل، صارم للدخول والبوابة.

| ID | الاختبار | النوع |
|---|---|---|
| CCH-01 | cache-aside: miss يقرأ من المصدر ويخزن، وhit لا يقرأ من المصدر | تكامل |
| CCH-02 | set_nx_ex مرتين على المفتاح نفسه: الأولى true والثانية false | تكامل |
| CCH-03 | Valkey متوقف: get يُرجع خطأ مصنفًا خلال مهلة قصيرة، والمستدعي يكمل بلا cache | تكامل |
| CCH-04 | محدد المعدل: الطلب 121 خلال دقيقة لـ (مستأجر، مستخدم) يُرجع 429 مع Retry-After | تكامل |
| CCH-05 | محدد المعدل مع Valkey متوقف ينتقل إلى الحد المحلي ولا يسمح بغير حد | تكامل |
| CCH-06 | LRU: انتهاء TTL قدره 60 ثانية (بساعة مُحقنة لا بـ sleep) | وحدة |
| CCH-07 | نبضة الإبطال: رسالة Pub/Sub تُبطل المدخل المحلي. وعند فقد الرسالة تلتقطه المزامنة الدورية خلال 5 ثوانٍ | تكامل |
| CCH-08 | إعادة تشغيل Valkey Primary في Compose: إعادة الاتصال تلقائيًا بلا panic | تكامل (Compose) |

5.8 ums-object-store (الطبقة 3)

المسؤولية: واجهة S3 فقط في الكود (ADR-32)، وروابط موقعة، وتشفير DEK/KEK بمفتاح KEK لكل مستأجر في OpenBao Transit، وcrypto-shredding عند الإنهاء (SAD §15.4، §25.2).

pub trait ObjectStore { async fn put(&self, b:&Bucket, k:&Key, body:Sealed) -> Result; async fn get(..)->Result;
  async fn presign_get(..,ttl)->Url; async fn presign_put(..,ttl)->Url; }
pub trait KeyWrapper { async fn wrap(&self, tenant:&Uuid, dek:&Dek)->Wrapped; async fn unwrap(..)->Dek; } // OpenBao Transit
pub async fn assert_outside_tx(); // يُستدعى في كل عملية (P-05)

| ID | الاختبار | النوع |
|---|---|---|
| OBJ-01 | put ثم get مع فك التشفير يُرجع المحتوى نفسه، والكائن المخزن مشفر (لا يحتوي النص الأصلي) | تكامل (S3 وOpenBao) |
| OBJ-02 | KEK مستأجر آخر لا يفك DEK هذا المستأجر | تكامل |
| OBJ-03 | تدمير KEK المستأجر في OpenBao يجعل كل كائناته غير قابلة للقراءة (crypto-shredding) | تكامل |
| OBJ-04 | رابط موقع ينتهي بعد TTL | تكامل |
| OBJ-05 | استدعاء put داخل tenant_tx يُطلق panic في وضع الاختبار (P-05) | تكامل |
| OBJ-06 | لا اعتماد على API خاص بمنتج بعينه: المجموعة نفسها تُشغَّل على منتجين مرشحين إن أمكن (اختياري، SAD-OI-23) | تكامل |

5.9 ums-idempotency (الطبقة 4): K-10

المسؤولية: المفتاح يُحفظ داخل معاملة الكتابة نفسها (P-07)، والطلب المكرر بالمفتاح نفسه يُرجع الاستجابة نفسها (SAD §11.1). TTL بحسب DEC-11.

التصميم (بحسب DEC-PF-05، القيمة العاملة (أ)): جدول {schema}.idempotency_key(tenant_id, key, request_hash, status, response_status, response_body, created_at, expires_at) بمفتاح أساسي (tenant_id, key) وFORCE RLS. ويُولَّد الجدول من قالب new-module.

pub enum Claim { Fresh(ClaimToken), Replay(StoredResponse), Conflict /* المفتاح نفسه بجسم مختلف */ }
pub async fn claim(tx:&mut TenantTx, key:&IdemKey, req_hash:[u8;32]) -> Result;
pub async fn complete(tx:&mut TenantTx, token:ClaimToken, resp:&StoredResponse) -> Result;

الخوارزمية: INSERT ... ON CONFLICT DO NOTHING RETURNING. فإن لم يُدرج شيء: SELECT ... FOR UPDATE. إن كان request_hash مطابقًا والحالة مكتملة فهي إعادة (Replay). وإن اختلف الـ hash فهو تعارض برمز [TBC: رمز الخطأ يُضاف إلى error-codes.json بحسب الـ oracle].

| ID | الاختبار | النوع |
|---|---|---|
| IDM-01 | الطلب الأول ينفذ ويخزن، والثاني بالمفتاح نفسه يُرجع الاستجابة نفسها بايتًا ببايت دون تنفيذ ثانٍ | تكامل |
| IDM-02 | المفتاح نفسه بجسم مختلف يُرجع تعارضًا مصنفًا | تكامل |
| IDM-03 | تزامن: 20 طلبًا متوازيًا بالمفتاح نفسه تعطي تأثيرًا واحدًا، و19 إعادة أو انتظارًا ثم إعادة. يُكرر 20 مرة متتالية (PFP-06) | تكامل |
| IDM-04 | رجوع معاملة العمل يُرجع المفتاح أيضًا، فإعادة المحاولة تنفذ من جديد | تكامل |
| IDM-05 | المفتاح نفسه من مستأجر آخر مستقل تمامًا (RLS) | تكامل |
| IDM-06 | مهمة التنظيف تحذف ما تجاوز TTL (DEC-11) بساعة مُحقنة | تكامل |
| IDM-07 | POST أو PATCH أو DELETE بلا Idempotency-Key يُرفض بـ problem+json في Middleware | تكامل |

oracle: Idempotency داخل المعاملة في legacy، مع DEFAULT_TTL_HOURS = 48. اختلاف مقصود بحسب DEC-11.

5.10 ums-audit (الطبقة 4): K-07

المسؤولية: audit.append() في معاملة العملية نفسها، وتسلسل التجزئة بـ audit.chain_pending() كل ثانيتين من دور scheduler، ومرساة WORM كل ساعة في bucket audit-anchor. المدخل لا يحمل بيانات شخصية (SAD §15.5، §7.6، §12.5).

pub async fn append(tx:&mut TenantTx, e:&AuditEntry) -> Result; // EXECUTE audit.append فقط
pub struct Chainer { lease: Lease } // app_audit_chainer، وقائد واحد
pub async fn verify_chain(ro:&ReadOnlyPool, from:i64, to:i64) -> Result;
pub struct Anchorer; // WORM عبر الواجهة. المنتج الفعلي SAD-OI-23

| ID | الاختبار | النوع |
|---|---|---|
| AUD-01 | append داخل معاملة تُرجَع لا يترك أي مدخل | تكامل |
| AUD-02 | UPDATE أو DELETE على audit.audit_entry يُرفض لكل دور تطبيقي (append-only) | تكامل |
| AUD-03 | chain_pending يربط المدخلات، وverify_chain ينجح | تكامل |
| AUD-04 | تعديل مدخل مسلسل بصلاحية superuser في الاختبار يكشفه verify_chain ويحدد موضعه | تكامل |
| AUD-05 | قائدان للـ chainer: واحد فقط يعمل، والآخر خامل (epoch) | تكامل |
| AUD-06 | AuditEntry يرفض حقولًا غير معرفة. فحص ثابت بأن النوع لا يحمل حقول محتوى (X-29) | وحدة |
| AUD-07 | المرساة تُكتب إلى bucket عبر ObjectStore وتحمل آخر hash | تكامل |
| AUD-08 | ISSUE-005: مالك غير superuser لا يستطيع تعطيل trigger التدقيق، أو يُسجَّل القيد كما صنفه BAS-05 | تكامل |

5.11 ums-messaging (الطبقة 4): K-08 وK-09، الأعلى خطورة

المسؤولية: Outbox في schema الوحدة، وRelay بكاتب واحد بإيجار مسيَّج بـ epoch، وسجل messaging.event_log مرتب بـ log_seq، ومستهلكون بـ inbox وoffset في schema المستهلك، وترتيب لكل aggregate، وDLQ بعد 10 محاولات (SAD §17، E-11).

5.11.1 الواجهات

// يُستدعى داخل tenant_tx للوحدة المنتجة
pub async fn outbox_write(tx:&mut TenantTx, ev: Envelope) -> Result;

pub struct Relay { lease: WriterLease, schemas: Vec, batch: usize }
impl Relay { pub async fn run_once(&mut self) -> Result; }

pub trait Handler { async fn handle(&self, tx:&mut TenantTx, ev:&RawEnvelope) -> Result; }
pub enum PollOutcome { Processed{n:usize}, Idle, LostLock, Halted{aggregate:AggregateKey} }
pub struct Consumer { sub: SubscriptionId, schema: SchemaName, handler: H, backoff: BackoffPolicy /* DEC-PF-04 */ }
impl Consumer { pub async fn poll_once(&self) -> Result; }

5.11.2 خوارزمية الـ Relay (ADR-05)

1. writer_lease_acquire() تُرجع epoch. التجديد دوري، وفقد الإيجار يوقف الكتابة فورًا.
2. في معاملة واحدة بدور app_relay: {schema}.outbox_fetch(limit) لكل schema، ثم messaging.relay_batch(epoch, events) التي ترفض أي epoch قديم وتُسند log_seq وتمنع التكرار عبر event_dedup، ثم {schema}.outbox_ack(ids).
3. commit، ثم نشر اختياري على relay:wake في Valkey. فشل Valkey لا يؤثر على الصحة (E-10).
4. الحذف: ما أُرسل من الـ outbox يُحذف بعد 7 أيام، وevent_dedup بعد 30 يومًا، وevent_log بعد 90 يومًا ثم أرشيف (SAD §12.5، [Proposed]).

5.11.3 خوارزمية المستهلك

1. معاملة في schema المستهلك. pg_try_advisory_xact_lock(hash(sub))، فإن فشل فالنتيجة LostLock. قفل معاملة لا جلسة (§12.3).
2. قراءة offset، ثم messaging.read_subscribed(sub, after=offset). إن كانت الدفعة فارغة فالنتيجة Idle.
3. لكل حدث SAVEPOINT:
   - INSERT inbox(event_id) ON CONFLICT DO NOTHING. إن كان موجودًا يُتخطى (G2).
   - ضبط app.tenant_id من envelope.tenant_id (SAD §12.3).
   - فحص aggregate_seq. إن وُجدت فجوة يتوقف هذا الـ aggregate وحده (E-09).
   - استدعاء handler. عند الفشل ROLLBACK TO SAVEPOINT، وزيادة attempts، وجدولة إعادة بحسب backoff. عند المحاولة العاشرة ينتقل الحدث إلى {schema}.dead_letter ويتوقف الـ aggregate وحده (E-11).
4. تقدم الـ offset بحسب أقل حدث غير معالج في الـ aggregates المتوقفة، ثم commit.

5.11.4 الاختبارات (SAD E-01..E-11، القابلة للأتمتة محليًا)

| ID | الحالة (SAD §17.5) | الاختبار في PF | البيئة |
|---|---|---|---|
| MSG-E01 | الـ Relay ينهار قبل الإلحاق | حقن فشل (failpoint) بعد outbox_fetch وقبل relay_batch. النتيجة المطلوبة: نقل الصفوف في الدورة التالية بلا فقد | Testcontainers |
| MSG-E02 | انهيار بعد الإلحاق وقبل commit | failpoint قبل commit، ثم قتل الاتصال. النتيجة: رجوع كامل، ثم إعادة النقل، وصفر تكرار في event_log | Testcontainers |
| MSG-E03 | فقد الإيجار أثناء الدفعة | سرقة الإيجار من مثيل ثانٍ منتصف الدفعة. النتيجة: رفض بسبب epoch، ورجوع، والقائد الجديد يكمل | Testcontainers |
| MSG-E04 | قائد قديم مجمّد (SIGSTOP ثم SIGCONT) | تشغيل ثنائي ums-server بدور relay في حاوية، ثم إيقافه وإعادته بعد انتهاء الإيجار. النتيجة: كل كتاباته مرفوضة | Testcontainers (عملية) |
| MSG-E05 | انقطاع قاعدة البيانات | إعادة تشغيل PostgreSQL (نسخة الملف التجريبي بحسب SAD §17.5). النتيجة: لا دفعة جزئية، واستئناف | Compose |
| MSG-E06 | commit متزامن من 16 وحدة بمعدل 500 حدث في الثانية | 16 schema اختبارية (fx_m01..fx_m16) بـ outbox من القالب، ومولّد حمل. النتيجة: G1 وG2 بمقارنة آلية (كل event_id منتج يظهر مرة واحدة فقط) | Compose (nightly) |
| MSG-E07 | المستهلك ينهار قبل commit | failpoint بعد handler وقبل commit. النتيجة: إعادة بلا أثر مزدوج | Testcontainers |
| MSG-E08 | مثيلان للمستهلك | قفل يدوي بـ pg_advisory_xact_lock من معاملة مفتوحة ينتج LostLock حتميًا، وتسابق حر ينتج {Processed, LostLock\|Idle} بأثر واحد. 20 تشغيلًا متتاليًا (درس BAS-01) | Testcontainers |
| MSG-E09 | aggregate_seq متقدم | حقن الحدث 3 قبل 2. النتيجة: توقف الـ aggregate، وaggregate آخر يتقدم، ثم وصول 2 يحرر الاثنين | Testcontainers |
| MSG-E10 | Valkey متوقف طوال الاختبار | النتيجة: لا أثر على الصحة، والتأخر ضمن 5 ثوانٍ (بالاعتماد على polling) | Compose |
| MSG-E11 | حدث سام | handler يفشل دائمًا لحدث معين. النتيجة: DLQ بعد 10 محاولات، وتوقف الـ aggregate وحده، ثم إعادة معالجة ناجحة بعد الإصلاح عبر {schema}.dlq_*() بدور ops_operator | Testcontainers |

اختبارات إضافية:

| ID | الاختبار |
|---|---|
| MSG-T01 | outbox_write داخل معاملة تُرجَع لا يترك صفًا |
| MSG-T02 | الـ Envelope المكتوب يطابق envelope.schema.json (DEC-09) |
| MSG-T03 | app_relay لا يملك أي صلاحية على الجداول، بل EXECUTE فقط (SAD §12.2) |
| MSG-T04 | المستهلك يضبط سياق المستأجر من الـ Envelope، وheader بمستأجر مزور لا يكتب في مستأجر آخر |
| MSG-T05 | خاصية (proptest): أي تسلسل من الأحداث والانهيارات المحقونة يحفظ G1 وG2 وG3 |
| MSG-T06 | schema_version جديد: المستهلك يقرأ الإصدار السابق (SAD §11.6) |
| MSG-T07 | مقياس outbox_lag يعكس عمر أقدم صف غير مرسل |

oracle: الـ consumer في K-09، وحالات k09-consumer.int.spec.ts (منها K09-T04 والاختبار الحتمي الذي أُضيف في BAS-01)، والـ relay في K-08.

5.12 ums-authn (الطبقة 4)

المسؤولية: التحقق من رمز الوصول ES256 المربوط بـ cnf.jkt، والتحقق من إثبات DPoP (RFC 9449)، والـ Nonce، والإبطال من الذاكرة، وبناء RequestContext (SAD §15.1، §7.4.1، §7.4.3). لا يتحقق من Google ولا يصدر رموز وصول (SAD §7.4.1).

pub struct VerificationKeys { current: P256PublicKey, previous: Option } // السابق صالح 24 ساعة بعد التدوير
pub trait SigningKeySource { async fn load_unwrapped(&self) -> Result; } // OpenBao Transit عند البدء
pub struct NonceIssuer { k: Secret /* HKDF من سر البدء /, window: Duration / 5 دقائق */ }
pub trait JtiStore { async fn first_use(&self, jti:&str, ttl:Duration) -> Result; } // Valkey أولًا ثم identity.dpop_jti_used
pub struct RevocationList { /* في الذاكرة، تُزامن كل 5 ثوانٍ مع نبضة Pub/Sub */ }
pub trait PermissionScopeSource { async fn scope(&self, user:&Uuid) -> Result; } // Valkey ثم LRU 60s ثم واجهة Identity
pub async fn authenticate(req:&RequestParts, deps:&AuthnDeps) -> Result;

قواعد التحقق:

- رمز الوصول: ES256، وعمره 15 دقيقة، وcnf.jkt يطابق بصمة مفتاح DPoP.
- إثبات DPoP: typ=dpop+jwt، وalg=ES256، وhtm وhtu مطابقان للطلب، وiat ضمن ±300 ثانية، وath يساوي hash رمز الوصول، وjti يُقبل مرة واحدة ويُنظف بعد 10 دقائق، وnonce صالح.
- عند Nonce مفقود أو منتهٍ: 401 مع DPoP-Nonce جديد.
- الإبطال: مصدره identity.token_revocation (بحسب DEC-PF-03).

| ID | الاختبار | النوع |
|---|---|---|
| ATH-01 | رمز صالح وإثبات صالح ينتجان RequestContext كاملًا بحقول §7.4.3 | وحدة وتكامل |
| ATH-02 | رمز منتهٍ، أو توقيع خاطئ، أو alg=none، أو alg=HS256 (هجوم الخلط): كلها 401 | وحدة |
| ATH-03 | S-03: إعادة إثبات DPoP، وإثبات بلا Nonce، وإثبات بـ ath خاطئ: كلها تُرفض. وإعادة المحاولة التلقائية بالـ Nonce الجديد تُقبل | تكامل |
| ATH-04 | cnf.jkt لا يطابق مفتاح الإثبات (رمز مسروق): 401 | وحدة |
| ATH-05 | iat خارج ±300 ثانية يُرفض، والحدود الدقيقة تُختبر بساعة مُحقنة | وحدة |
| ATH-06 | Nonce من نافذة سابقة: بحسب DEC-PF-06 | وحدة |
| ATH-07 | تدوير مفتاح التوقيع: رمز موقع بالمفتاح السابق يُقبل لمدة 24 ساعة ثم يُرفض | وحدة |
| ATH-08 | jti مستعمل مع Valkey متوقف يُكشف عبر identity.dpop_jti_used (SAD §14.4) | تكامل |
| ATH-09 | S-01 (جزء المنصة): إيقاف Valkey تحت الحمل، والإبطال صحيح 100%، ولا يُقبل أي رمز مُبطل | Compose |
| ATH-10 | S-08 (جزء المنصة): إبطال أثناء انقطاع Valkey يُرفض خلال 5 ثوانٍ في كل المثيلات (3 مثيلات api) | Compose |
| ATH-11 | permission_scope: حدث identity.permissions_changed يُبطل الـ cache خلال ثوانٍ (SAD §7.4.3) | تكامل |
| ATH-12 | S-07 (جزء المنصة): إيقاف OpenBao 4 ساعات فعلية: التحقق والتوقيع يستمران من الذاكرة، وصفر رفض لرموز صالحة. لا تُضغط المدة (PFP-06)، ويُشغَّل في nightly أو يدويًا مع حفظ السجل | Compose (طويل) |

5.13 ums-realtime (الطبقة 5)

المسؤولية: بوابة WS بلا قاعدة بيانات فوق Valkey Pub/Sub، تقبل الاتصال بتذكرة موقعة فقط (ADR-33، SAD §15.3).

السلوك: التذكرة JWS ES256 بـ exp قدره 30 ثانية، ومفتاح التحقق يُحمّل عند البدء، وSET NX jti في Valkey يجعل التذكرة لاستعمال واحد. الاتصال يُغلق بالرمز 4001 بعد 15 دقيقة، وطلب قناة غير مصرح بها يغلقه بالرمز 4003. ping كل 25 ثانية (وNginx proxy_read_timeout 75s). المكتبة توفر TicketSigner لتستعمله Kernel في P1.

| ID | الاختبار | النوع |
|---|---|---|
| RT-01 | تذكرة صالحة تفتح الاتصال وتشترك في القنوات المصرح بها | تكامل |
| RT-02 | S-06: تذكرة منتهية، أو مكررة، أو لامتحان آخر، أو لمستأجر آخر: كلها تُرفض | تكامل |
| RT-03 | قناة غير مصرح بها تُغلق بـ 4003 | تكامل |
| RT-04 | بعد 15 دقيقة (ساعة مُحقنة) يُغلق الاتصال بـ 4001 | تكامل |
| RT-05 | إبطال الجلسة يغلق الاتصال خلال 5 ثوانٍ (S-06) | تكامل |
| RT-06 | دور realtime لا يفتح أي اتصال بقاعدة البيانات: فحص ثابت في compose.rs واختبار تشغيلي بلا متغيرات DB | وحدة وتكامل |
| RT-07 | Valkey متوقف: رفض اتصالات جديدة (لا SET NX)، دون panic | تكامل |

5.14 Kernel (تقني فقط): K-12 والـ Middleware

المؤقّتات: kernel.job_schedule وقائد واحد بإيجار في kernel.leader_lease بـ epoch، وحدث kernel.job_due لكل (مهمة، مستأجر) يُكتب في outbox الخاص بـ kernel (SAD §7.6، §12.3). قائمة المستأجرين تأتي عبر trait في tenancy-api يُقرأ خارج المعاملة. وفي PF يُنفَّذ بقراءة tenancy.tenant التقنية (DEC-05) على أن يُستبدل بالواجهة الحقيقية في P1.

الـ Middleware (بترتيب الطبقات):
1. Correlation-ID.
2. حد حجم الجسم: 1MB لـ /api و/sync، و256KB لـ /bff، و25MB للرفع. هذه دفاع ثانٍ خلف Nginx.
3. التقاط panic، فيُرجع 500 ويُسجل مقياسًا (يتطلب panic="unwind").
4. حصة التزامن: 512 طلبًا لكل مثيل، منها 256 محجوزة لمجموعة "exam" المعرّفة ببادئات مسارات في الإعداد، والباقي يتشارك 256. عند الامتلاء 503 مع Retry-After (SAD §7.1).
5. المصادقة عبر ums-authn.
6. المستأجر.
7. حد المعدل.
8. Idempotency-Key إلزامي لـ POST وPATCH وDELETE.
9. مهلة الطلب والإلغاء.

| ID | الاختبار | النوع |
|---|---|---|
| KRN-01 | قائدان للمؤقّت: حدث job_due واحد لكل (مهمة، مستأجر، موعد) | تكامل |
| KRN-02 | قائد مجمد يعود بعد انتهاء إيجاره: كتاباته مرفوضة بالـ epoch | تكامل |
| KRN-03 | مستأجران ينتجان حدثين بـ tenant_id صحيح لكل منهما | تكامل |
| KRN-04 | حصة: 257 طلبًا متزامنًا على مسار غير امتحاني، فيحصل الأخير على 503 مع Retry-After، بينما مسار exam ما زال يُخدم | تكامل |
| KRN-05 | panic في handler اختباري يُرجع 500 ويرفع المقياس، والعملية لا تموت | تكامل |
| KRN-06 | ترتيب الـ Middleware: طلب بلا مصادقة لا يستهلك من حد المعدل الخاص بالمستخدم | تكامل |
| KRN-07 | S-09 (جزء المنصة): محاولة تجاوز RLS، وخطف search_path (جدول مؤقت يظلل جدولًا حقيقيًا ويستدعي دالة SECURITY DEFINER)، وSET على مستوى الجلسة: كلها تُرفض، وفحوص CI تنجح. يعتمد على DEC-13 | تكامل |
| KRN-08 | جسم يتجاوز الحد يُرفض بـ 413 problem+json | تكامل |

5.15 جذر التركيب ums-server

البنية (SAD §7.3): حقن عبر المُنشئ بـ Arc، بلا إطار DI. كل وحدة تكشف fn register(deps) -> ModuleRegistration { facade, router, consumers, jobs, pool_name }. التركيب بحسب الدور:

| الدور | يحمّل | لا يحمّل |
|---|---|---|
| api | المسارات (في PF: الصحة والجاهزية فقط) والـ Middleware | المستهلكون |
| jobs | منفّذ المستهلكين | المسارات |
| scheduler | المؤقّتات والـ chainer والمرساة | المسارات |
| relay | الـ Relay | الوحدات |
| realtime | البوابة | الوحدات وقاعدة البيانات |
| migrate | منفّذ الترحيل (مكتبة مشتركة مع xtask migrate) ثم الخروج | كل ما سواه |

الجاهزية: /health/ready تكون خضراء فقط إن كانت Pools الدور سليمة ومفاتيح التوقيع محمّلة (SAD §7.1). الإغلاق الرشيد: عند SIGTERM يتوقف القبول، وتُكمل الطلبات الجارية خلال 25 ثانية، وتُحرر إيجارات القيادة، وتُصفَّر المفاتيح (SAD §7.5).

| ID | الاختبار | النوع |
|---|---|---|
| SRV-01 | UMS_ROLE غير صالح يخرج برمز غير صفري (موروث من RST-04 ويبقى) | تكامل |
| SRV-02 | كل دور يحمّل ما في الجدول فقط: فحص ModuleRegistration المحمّل | وحدة |
| SRV-03 | الجاهزية حمراء قبل تحميل المفاتيح وخضراء بعده | تكامل |
| SRV-04 | SIGTERM أثناء طلب يستغرق 10 ثوانٍ: يكتمل الطلب، ويُرفض الطلب الجديد، ويتحرر الإيجار، والخروج قبل 25 ثانية | تكامل |
| SRV-05 | migrate وxtask migrate يعطيان النتيجة نفسها على قاعدة فارغة (checksum الجدول) | تكامل |
| SRV-06 | [profile.release] panic="unwind": فحص CI موروث ويبقى | بوابة |

6. قاعدة البيانات في PF

6.1 الترحيلات الجديدة (كلها expand فقط، وبتسمية V{yyyymmddHHMM}_expand{desc}.sql)

CF-12: نمط الاسم في SAD §10.2 بشرطة واحدة وفي §10.6 بشرطتين. يُتبع ما اعتمده P0 في DB-02 دون تغيير.

| المجلد | المحتوى | المهمة | ملاحظات |
|---|---|---|---|
| platform/ | أي دوال messaging أو audit ناقصة عن §17 و§15.5، مثل writer_lease وread_subscribed وdlq_، إن لم تكن موجودة بعد في P0 | PF-T12، PF-T13 | يُتحقق أولًا مما نُقل في DB-03 |
| kernel/ | kernel.leader_lease وkernel.job_schedule وoutbox الـ kernel وinbox وoffset وdead_letter وidempotency_key | PF-T16 | جداول تقنية (SAD §6.1، بند 16) |
| identity/ | token_revocation وdpop_jti_used وsigning_key_ref فقط | PF-T14 | بحسب DEC-PF-03، وتحتاج AD-01 |
| db/seeds/dev/ | مستأجران على الأقل (موروث من DB-08)، ومستخدمو اختبار ومفاتيح | PF-T02 | ليست في سلسلة الترحيل |
| fixtures الاختبار | fx_m01..fx_m16 لـ E-06 تُنشأ من القالب داخل ums-test-kit فقط | PF-T13 | لا تدخل db/migrations |

6.2 قواعد إلزامية على كل ملف SQL جديد

- REVOKE ALL ... FROM PUBLIC، ولا BYPASSRLS، وENABLE مع FORCE RLS على كل جدول، وكل فهرس يبدأ بـ tenant_id (SAD §12.2–12.3).
- كل SECURITY DEFINER بـ search_path بحسب DEC-13 وEXECUTE مسحوب من PUBLIC، وcheck-sql يفرض ذلك.
- CONNECTION LIMIT لكل دور يساوي pool_size في SAD §13.4. أي تغيير يمر على check-pools: Σpool_size=69، وΣClients=101، والميزانية 100.

6.3 اختبارات قاعدة البيانات

| ID | الاختبار |
|---|---|
| DBM-01 | السلسلة كاملة تُطبق على قاعدة فارغة بلا خطأ |
| DBM-02 | المرحلة 6: الترحيلات الجديدة على لقطة R0 (CF-08 وAD-09)، ثم اختبارات الإصدار السابق تنجح |
| DBM-03 | check-sql أخضر على كل الملفات الجديدة، وfixture مخالف لكل قاعدة يفشل |
| DBM-04 | لكل جدول جديد اختبار RLS إيجابي وسلبي (يُولَّد من القالب) |
| DBM-05 | لا بذرة بيانات في db/migrations، بفحص grep موروث |

7. استراتيجية TDD

7.1 الهرم والمواضع (SAD §22.1، §10.1)

| المستوى | الموضع | الأداة | متى يُشغَّل |
|---|---|---|---|
| وحدة | بجانب الكود (#[cfg(test)]) | nextest | كل PR (المرحلة 3) |
| خصائص | داخل الـ crate | proptest | كل PR |
| compile-fail | crate/tests/ui/ | trybuild (مرشح) | كل PR (المرحلة 2) |
| Vectors | server/tests/vectors/ | runner | كل PR (المرحلة 4) |
| تكامل وقاعدة بيانات | crate/tests/ وserver/tests/integration/ | Testcontainers عبر ums-test-kit | كل PR (المرحلة 5) |
| أحداث | server/tests/events/ | Testcontainers والعمليات | كل PR، وE-06 في nightly |
| أمن | server/tests/security/ | Testcontainers | كل PR |
| مرونة | tests/resilience/ | Compose | nightly ويدويًا |
| بوابات سلبية | fixtures لكل بوابة (ENF-01) | xtask | كل PR |

7.2 ums-test-kit (يُبنى أولًا، PF-T02)

- حاويات PostgreSQL (الإصدار المثبّت في DEC-07) وPgBouncer بإعداد [users] بحسب نتيجة SP-01، وValkey، وOpenBao (وضع حقيقي مختوم، لا وضع dev، حتى يكون S-07 صادقًا)، وحاوية S3 بحسب DEC-PF-09، ومجمّع OTLP.
- TestDb::fresh(): قاعدة جديدة لكل اختبار بتطبيق السلسلة عبر مكتبة migrate، مع أدوار حقيقية.
- Tenants::aa_bb() ومُصدِر رموز اختباري (TestIssuer) يوقّع رموز ES256 وإثباتات DPoP صالحة أو مشوهة.
- ساعة مُحقنة (Clock trait) تجعل اختبارات الزمن لا تعتمد على sleep.
- failpoints لحقن الانهيارات في E-01 وE-02 وE-07، بآلية [TBC: مكتبة أو feature flag، تُحسم في ADR-39]، ومفعّلة في بناء الاختبار فقط.
- قاعدة: يُمنع استعمال ums-test-kit إلا كـ dev-dependency، وcheck-arch يفرض ذلك (SAD §10.3).

7.3 دورة Red → Green → Refactor مُثبتة في git

1. commit الأحمر: test():  red — . يُضاف الاختبار ويفشل. يُرفق ناتج الفشل في وصف الـ PR ويُتأكد أن سبب الفشل هو السلوك الغائب، لا خطأ ترجمة غير مقصود.
2. commit الأخضر: feat():  green، بأقل كود يكفي لنجاح الاختبار.
3. commit إعادة الهيكلة (اختياري): refactor(): ...، ويبقى كل شيء أخضر.
4. فحص آلي في CI (PF-T21): لكل ملف كود إنتاج جديد في الـ PR يجب أن يسبقه في السجل اختبار يحمل trace: إلى المهمة نفسها. المخالفة تفشل المرحلة 2.

7.4 منهج التكافؤ مع الـ oracle

1. الاستخراج (PF-T01): جرد كل اختبار في legacy/ts-kernel/tests لأصول K-03..K-12 بمعرّفه (K0x-Tyy) وبصيغة Given/When/Then، في parity-matrix.md.
2. التصنيف: لكل صف واحدة من أربع حالات:

| الحالة | المعنى | الشرط |
|---|---|---|
| EQ | سلوك مكافئ | اختبار Rust مسمى ومرتبط، وأخضر |
| DIFF-D | اختلاف مقصود | قرار مسمى (DEC أو ADR أو نص SAD) |
| N/A | لا ينطبق | سبب مكتوب، مثل sample أو NestJS أو Express |
| GAP | غير مغطى | يمنع الخروج |

3. السلوك غير المختبر في legacy: يُقرأ الكود القديم، وما يُكتشف فيه من سلوك يُضاف صفًا جديدًا ثم يُصنف.
4. التحقق المزدوج لـ SQL: حيث يستعمل الطرفان دوال SQL نفسها (messaging وaudit)، تُشغَّل سيناريوهات الحدود على المخطط الجديد بالـ runner القديم إن أمكن ذلك دون تعديل legacy. وإن لم يمكن يُكتفى بـ EQ.
5. الاعتماد: تقرير التكافؤ يُوقَّع (PF-T25) قبل الحذف (PF-T26).

7.5 سياسة الاختبارات غير الحتمية

- كل اختبار تزامن (DB-T02 وDB-T14 وIDM-03 وMSG-E03 وMSG-E04 وMSG-E08 وKRN-01) يُشغَّل 20 مرة متتالية في nightly، ويُسجل الفشل إن وقع. N=20 هي قيمة EC-03 PENDING-CONFIRM.
- الاختبار الذي يفشل ولو مرة يُعزل بوسم quarantine مع تذكرة تشخيص، ويبقى معيار الخروج المرتبط به غير متحقق حتى يُشخَّص السبب الجذري. ممنوع إصلاحه بزيادة مهلة أو retry (R-01).
- تعديلات التشخيص المؤقتة على ملفات الاختبار تُعاد قبل الـ commit ويُتحقق من ذلك بـ git diff (Migration §0.2).

7.6 وسوم التتبع

#[test] // trace: PF-T13, E-08, K-09, SAD-17.4
fn msg_e08_two_replicas_single_effect() { ... }

يُحدَّث check-trace (DOC-05) ليقرأ PF-Txx وK-xx ومعرّفات SAD، ويُنتج قسم PF في R-TM.

8. ربط اختبارات SAD المسماة بـ PF

| اختبار SAD | الحالة في PF | اختبار PF | ما يبقى لـ P7 |
|---|---|---|---|
| E-01..E-04، E-07..E-09، E-11 | محلي كامل | MSG-E01..E04، E07..E09، E11 | إعادتها على staging (G-EVT) |
| E-05 | نسخة الملف التجريبي (إعادة تشغيل PostgreSQL) | MSG-E05 | Failover حقيقي على Patroni |
| E-06 | محلي على Compose بـ 16 schema اختبارية | MSG-E06 | على 16 وحدة حقيقية في staging |
| E-10 | Compose | MSG-E10 | staging |
| S-01 | جزء المنصة | ATH-09 | staging |
| S-02 | البنية فقط (PID-03 وDB-T04). المصفوفة الكاملة تأتي مع endpoints الأعمال | — | P1+ |
| S-03 | كامل على مستوى المنصة | ATH-03 | staging |
| S-04 | خارج PF، لأنه يتطلب تدوير refresh في Identity | — | P1 |
| S-05 | حد المعدل والقفل جزئيًا (CCH-04). قفل البوابة خارج PF | — | P1/P4 |
| S-06 | كامل على مستوى البوابة | RT-02، RT-05 | staging |
| S-07 | جزء المنصة بأربع ساعات فعلية | ATH-12 | staging مع التسليم (P4) |
| S-08 | جزء المنصة | ATH-10 | staging |
| S-09 | كامل (يعتمد على DEC-13) | KRN-07، PRB-02 | staging |
| S-10 | خارج PF (SP-04 فقط) | — | P1 |
| S-11 | كامل في المرحلة 9 | IMG-03، IMG-04 | staging |

9. خطة التنفيذ (EP-PF)

9.1 المراحل الداخلية

| المرحلة | الاسم | المهام | تبدأ بعد |
|---|---|---|---|
| PF-M0 | الدخول والتحضير | T00، T01، T02 | EN-01..EN-07 |
| PF-M1 | الطبقة 1 | T03 | T02 |
| PF-M2 | الطبقة 2 | T04، T05 | T03 |
| PF-M3 | الطبقة 3 | T06، T07، T08، T09، T15 | T04 (T15 يعتمد أيضًا على T08) |
| PF-M4 | الطبقة 4 | T10، T11، T12، T13، T14 | T08، T09 |
| PF-M5 | الطبقة 5 والتركيب | T16، T17، T18، T19 | M4 |
| PF-M6 | البيئة والمرونة | T20 | T19 |
| PF-M7 | CI والمرحلة 9 | T21، T22 | T19 (T21 يبدأ مبكرًا تدريجيًا) |
| PF-M8 | Spikes (متوازية) | T23، T24 | M0 |
| PF-M9 | التكافؤ والحذف والخروج | T25، T26، T27 | كل ما سبق |

المسار الحرج: T00 ← T02 ← T03 ← T04 ← T06/T08 ← T12 ← T13 ← T19 ← T20 ← T25 ← T26 ← T27.

ما يمكن توازيه: T05 مع T04. وT09 وT15 مع T08. وT10 وT11 وT14 بعد T08 بالتوازي. وT23 وT24 (الـ spikes) من بداية M0. وT22 بعد T19.

9.2 بطاقات المهام

صيغة البطاقة: الهدف، الملفات، التبعيات، القرارات الحاجزة، Red-first، خطوات التنفيذ، القبول، الدليل، الحجم.

PF-T00: التحقق من خط الأساس وتسجيل الدخول (S)

- الهدف: إثبات أن خط أساس P0 (§3) قائم على نسخة مستنسخة جديدة، وتسجيل EN-01..EN-07.
- الملفات: docs/where_we_are/in_building/PF/pf-entry-report.md (أو المسار الذي اعتمده P0، انظر CF-PF-01).
- التبعيات: G0-EXIT.
- Red-first: لا ينطبق، فهذه مهمة تحقق.
- الخطوات:
  1. استنساخ جديد.
  2. تشغيل أوامر §3 كلها وحفظ نواتجها.
  3. تسجيل حالة DEC-08 وDEC-09 وDEC-11 وDEC-12 وDEC-13 وDEC-PF-01..10 في decisions-log.md.
  4. فتح ملفات ADR-39..ADR-46 بحالة Proposed (السياق والخيارات فقط، بلا قرار).
- القبول: كل بند في §3 بأمر وناتج. EN-01..EN-07 كلها مستوفاة، وإلا يتوقف المشروع.
- الدليل: commit ومعرّف تشغيل CI.

PF-T01: استخراج مصفوفة التكافؤ من الـ oracle (M)

- الهدف: جرد سلوك K-03..K-12 كاملًا قبل كتابة أي كود Rust.
- الملفات: docs/.../PF/parity-matrix.md (أعمدته: Legacy-ID | K | Given/When/Then | مصدر (ملف:سطر) | Rust-Test-ID | الحالة | القرار).
- التبعيات: T00.
- الخطوات:
  1. سرد ملفات legacy/ts-kernel/tests/{unit,integration} الخاصة بـ K-03..K-12.
  2. لكل it(...) صف في المصفوفة.
  3. قراءة كود الـ consumer والـ relay والـ idempotency والمؤقّتات لاستخراج سلوك غير مختبر، مع جدول backoff الفعلي الذي يغذي DEC-PF-04، وقيمة DEFAULT_TTL_HOURS، وحقول الـ Envelope القديمة.
  4. وسم الاختلافات المعروفة سلفًا بـ DIFF-D: MAC (DEC-08)، وTTL (DEC-11)، والـ Envelope (DEC-09)، وقفل الجلسة مقابل قفل المعاملة (SAD §13.2)، وشكل الأخطاء (SAD §11.1).
  5. ممنوع تعديل أي ملف داخل legacy/.
- القبول: كل اختبار legacy لـ K-03..K-12 له صف. عدد الصفوف يطابق عدد حالات it المعنية (فحص آلي بسكربت عدّ).
- الدليل: المصفوفة وسكربت العدّ وناتجه.

PF-T02: ums-test-kit والـ seeds والبنية التحتية للاختبار (M)

- الهدف: §7.2 كاملًا.
- الملفات: server/crates/platform/test-kit/، وserver/tests/{integration,events,security,vectors}/، وdb/seeds/dev/، و.config/nextest.toml (ملفات تعريف default وci وnightly).
- التبعيات: T00، وSP-01 (إعداد [users]).
- Red-first:
  - TK-01: TestDb::fresh() يُرجع قاعدة مطبّق عليها checksum السلسلة.
  - TK-02: اتصال بدور app_kernel عبر PgBouncer ينجح، وبدور غير موجود يفشل.
  - TK-03: OpenBao مختوم يُفتح بثلاث حصص من خمس (Shamir، SAD §15.4) داخل الحاوية.
  - TK-04: TestIssuer ينتج رمزًا يفكه jsonwebtoken المرجعي.
  - TK-05: الساعة المحقنة تتقدم دون sleep.
- الخطوات: صور الحاويات مثبتة بـ digest (SAD §15.7). مكتبة migrate تُستخرج من xtask إلى crate داخلي يستعمله كل من xtask وums-server (تمهيدًا لـ SRV-05).
- القبول: TK-01..05 خضراء، وزمن إقلاع بيئة الاختبار مسجل كمرجع لا كمعيار.
- الحجم: M.

PF-T03: ums-problem وums-config وums-observability (M)

- Red-first: PRB-01..05، وCFG-01..06، وOBS-01..04.
- الخطوات:
  1. مولّد ثوابت ErrorCode من error-codes.json ضمن xtask gen، مع فحص snapshot.
  2. Secret بلا Debug (اختبار trybuild يؤكد أن format!("{:?}", secret) لا يُترجم).
  3. SecretSource بمحوّل OpenBao (KV وTransit).
  4. tracing بصيغة JSON ومصدّر OTLP ونقطة /metrics (الأسماء بحسب DEC-PF-10).
- القبول: كل الاختبارات خضراء، وcheck-arch يؤكد أن هذه الـ crates الثلاثة لا تعتمد على أي crate أعلى.
- الحاجز: DEC-PF-10 لأسماء المقاييس فقط.

PF-T04: ums-crypto (M)

- الحاجز: DEC-PF-01.
- Red-first: CRY-01..05 (وCRY-06 بالتنسيق مع T23/SP-03).
- الخطوات:
  1. إنشاء vectors cbor-deterministic/ وcose-sign1/ من تنفيذ مرجعي مستقل، وتحديث contracts/test-vectors/README.md.
  2. التنفيذ بـ ciborium وcoset (SAD §3.4).
  3. AES-256-GCM وHKDF وHMAC بمكتبات مُراجعة، مع zeroize.
- القبول: vectors بتطابق تام في المرحلة 4، وproptest يمر بالإعدادات الافتراضية.

PF-T05: ums-public-id وvectors K-06 في Rust (S)

- الحاجز: DEC-08.
- Red-first: PID-01..05، وتشغيل vectors money/ وtime/ وbigint/ على أنواع Rust (rust_decimal، وi64 كنص، وtimestamptz UTC بدقة الميكروثانية، بحسب SAD §6.5).
- الخطوات: التنفيذ، ثم ربط الـ runner القائم من P0 بالأنواع الحقيقية بدل أي stub.
- القبول: كل vectors K-06 تطابق في Rust، وTS للمال والوقت (من P0)، وDart بحسب SP-03.

PF-T06: ums-db (الجزء أ): الـ Pools والمهلات (M)

- Red-first: DB-T11، وDB-T12، وDB-T16، وDB-T17.
- الخطوات:
  1. قراءة pools/{role}.toml.
  2. ModulePool بـ PgPool مخفي pub(crate).
  3. TxProfile يطبق جدول §13.3.
  4. مقياس زمن الاقتراض لكل وحدة.
- القبول: الاختبارات خضراء عبر PgBouncer، وcheck-pools أخضر (موروث).

PF-T07: حارس P-05 وDR-A6/A7 على مستوى التشغيل (S)

- الحاجز: DEC-12.
- Red-first: DB-T08، وDB-T09، وDB-T10.
- الخطوات: علم task-local بـ tokio::task_local!، وassert_outside_tx (panic في الاختبار، ومقياس وتنبيه في الإنتاج عبر feature أو إعداد)، وfixtures سلبية في ENF-01.
- القبول: الثلاثة خضراء، والـ fixture المخالف يفشل للسبب المتوقع.

PF-T08: ums-db (الجزء ب): tenant_tx() والإيجارات والأقفال (L)

- الحاجز: DEC-13 (للدوال الجديدة إن وُجدت).
- Red-first: DB-T01..T07، وDB-T13، وDB-T14، وDB-T15. DB-T02 أولًا، فهو أهم اختبار في PF.
- الخطوات:
  1. tenant_tx بـ set_config(...,true) ×3 والمهلات المحلية.
  2. ضمان الرجوع عند الخطأ أو panic أو الإلغاء.
  3. lease::{acquire,renew,release} على kernel.leader_lease (يحتاج ترحيل T16 الأول، لذلك يُكتب ترحيل الإيجار هنا مبكرًا).
  4. مساعدات الأقفال على مستوى المعاملة فقط.
- القبول: كل الاختبارات خضراء، واختبارات التزامن 20/20، ومصفوفة التكافؤ لـ K-04 كلها EQ أو DIFF-D.

PF-T09: ums-cache (M)

- الحاجز: DEC-PF-02.
- Red-first: CCH-01..07 (وCCH-08 في T20).
- الخطوات: المحوّل، وLRU بساعة محقنة، وRateLimiter بالقيم المأخوذة من إعداد لكل مستأجر مع القيم الافتراضية في §11.2 (NFR-SCL-002)، ونبضة الإبطال.
- القبول: الاختبارات خضراء. ولا كود يعامل Valkey كمصدر حقيقة: كل get فاشل له مسار بديل، ويُتحقق من ذلك بمراجعة وبـ CCH-03.

PF-T10: ums-idempotency (M)

- الحاجز: DEC-11، وDEC-PF-05، وDEC-13.
- Red-first: IDM-01..07.
- الخطوات: قالب SQL للجدول داخل xtask new-module، وتطبيقه على kernel وعلى schema اختبارية، وclaim وcomplete، ومهمة التنظيف كـ job عبر kernel.job_due.
- القبول: الاختبارات خضراء، وIDM-03 20/20، ومصفوفة K-10 مغلقة.

PF-T11: ums-audit (M)

- Red-first: AUD-01..08.
- الخطوات: append، وChainer بإيجار وتكرار كل ثانيتين في scheduler، وverify_chain كأداة (cargo xtask audit-verify أو أمر في الثنائي)، وAnchorer عبر ObjectStore (تُربط بعد T15).
- القبول: الاختبارات خضراء، ومصفوفة K-07 مغلقة، وISSUE-005 مصنفة ومختبرة بحسب BAS-05.

PF-T12: ums-messaging (الجزء أ): Outbox والـ Envelope والـ Relay (L)

- الحاجز: DEC-09، وDEC-13.
- Red-first: MSG-T01، وT02، وT03، وT06، وT07، وMSG-E01..E04.
- الخطوات:
  1. أنواع Envelope مولّدة من envelope.schema.json (CON-04).
  2. outbox_write.
  3. قالب {schema}.outbox، وoutbox_fetch() وoutbox_ack().
  4. Relay::run_once بالخوارزمية في §5.11.2.
  5. failpoints.
  6. نشر relay:wake.
- القبول: الاختبارات خضراء، وE-03 وE-04 20/20، ومصفوفة K-08 مغلقة.

PF-T13: ums-messaging (الجزء ب): المستهلكون والـ DLQ (L)

- الحاجز: DEC-PF-04.
- Red-first: MSG-E07، وE08، وE09، وE11، وMSG-T04، وT05.
- الخطوات:
  1. Consumer::poll_once بالخوارزمية في §5.11.3 (قفل معاملة، وSAVEPOINT لكل حدث، وتوقف لكل aggregate).
  2. BackoffPolicy بحسب DEC-PF-04.
  3. DLQ ودوال dlq_* لدور ops_operator.
  4. مُشغّل المستهلكين في دور jobs مع polling واستيقاظ اختياري عبر relay:wake.
  5. قالب inbox وoffset وdead_letter في new-module.
- القبول: الاختبارات خضراء، وE-08 20/20 (مع الاختبار الحتمي)، ومصفوفة K-09 مغلقة (بما فيها K09-T04 وDIFF-D لقفل الجلسة).

PF-T14: ums-authn (L)

- الحاجز: DEC-PF-01، وDEC-PF-03، وDEC-PF-06.
- Red-first: ATH-01..08، وATH-11 (وATH-09 وATH-10 وATH-12 في T20).
- الخطوات:
  1. ترحيل جداول identity الثلاثة بحسب DEC-PF-03.
  2. SigningKeySource عبر OpenBao Transit (فك التغليف عند البدء).
  3. NonceIssuer بـ HKDF.
  4. JtiStore بمستويين.
  5. RevocationList بمزامنة كل 5 ثوانٍ ونبضة.
  6. PermissionScopeSource بثلاث طبقات.
  7. authenticate() الذي يبني RequestContext.
- القبول: الاختبارات خضراء، ومصفوفة K-03 مغلقة.

PF-T15: ums-object-store (M)

- الحاجز: DEC-PF-07، وDEC-PF-09.
- Red-first: OBJ-01..05.
- الخطوات: المحوّل، وKeyWrapper عبر Transit، والروابط الموقعة، ثم ربط Anchorer من T11.
- القبول: الاختبارات خضراء، ولا اسم منتج في كود الإنتاج (فحص grep).

PF-T16: Kernel التقني: المؤقّتات (M)

- Red-first: KRN-01..03.
- الخطوات: ترحيلات kernel (§6.1)، وقائد المؤقّت، وjob_due إلى outbox الـ kernel، وtrait قائمة المستأجرين.
- القبول: الاختبارات خضراء ومصفوفة K-12 مغلقة.

PF-T17: الـ Middleware وحصة التزامن (M)

- Red-first: KRN-04..08، وIDM-07.
- الخطوات: طبقات tower بالترتيب في §5.14، وتصنيف مجموعة exam بالإعداد، والتقاط panic.
- القبول: الاختبارات خضراء، وKRN-07 مشروط بـ DEC-13 (إن لم يُحسم يُسجل "غير متحقق").

PF-T18: ums-realtime (M)

- Red-first: RT-01..07.
- الخطوات: TicketSigner وTicketVerifier، وبوابة axum WS، وSET NX، وأكواد الإغلاق، وping.
- القبول: الاختبارات خضراء، وRT-06 يثبت غياب قاعدة البيانات.

PF-T19: جذر التركيب والأدوار الستة (M)

- Red-first: SRV-01..05.
- الخطوات:
  1. compose.rs وModuleRegistration.
  2. roles/*.rs بالجدول في §5.15.
  3. الجاهزية والإغلاق الرشيد.
  4. دور migrate عبر المكتبة المشتركة.
  5. تحديث xtask new-module ليولد القوالب التسعة في SAD §10.9 التي تخص الخادم (الكتابة، والمستهلك، والمهمة الخلفية، والواجهة العامة، وملف الـ Pools، والترحيل، والمسار المصادق).
- القبول: الاختبارات خضراء. ووحدة اختبارية مولّدة بـ new-module (في fixture، لا في الشجرة) تمر على check-arch وcheck-sql وcheck-pools.

PF-T20: Compose بتبعيات حقيقية واختبارات المرونة (L)

- الملفات: deploy/compose/compose.dev.yaml (موسع)، وdeploy/config/{pgbouncer,valkey,openbao,ums-server}/، وtests/resilience/**.
- Red-first: CCH-08، وMSG-E05، وMSG-E06، وMSG-E10، وATH-09، وATH-10، وATH-12.
- الخطوات:
  1. Compose فيه PostgreSQL وPgBouncer وValkey مع Sentinel إن أمكن محليًا، وOpenBao بختم Shamir، وS3، وthree api، وjobs، وscheduler، وrelay، وrealtime، والمراقبة.
  2. just dev-up يرفع كل ذلك.
  3. سكربتات المرونة.
- القبول: كل الاختبارات المذكورة خضراء ومسجلة بمعرّف تشغيل. S-07 بأربع ساعات فعلية مع حفظ السجل.

PF-T21: تحديث CI (M، تدريجي من M1)

- الملفات: .github/workflows/ci.yml وnightly.yml.
- الخطوات:
  1. المرحلة 3: كل اختبارات الوحدة والخصائص.
  2. المرحلة 4: الـ vectors الجديدة.
  3. المرحلة 5: Testcontainers (يحتاج Docker في الـ runner).
  4. nightly: اختبارات التزامن ×20، وE-06، ومجموعة المرونة. أما S-07 فأسبوعيًا أو يدويًا بقرار [TBC] لأن مدته 4 ساعات.
  5. فحص Red-first (§7.3).
  6. إزالة مهمة legacy من CI في T26.
- القبول: المراحل 1–8 خضراء ومرصودة بعد كل مرحلة داخلية.

PF-T22: المرحلة 9: الصور وSBOM والتوقيع (M)

- الحاجز: DEC-PF-08.
- الملفات: deploy/images/ums-server.Dockerfile وums-web.Dockerfile، وخطوة في ci.yml.
- Red-first:
  - IMG-01: الصورة تعمل بمستخدم غير root.
  - IMG-02: Typst وlibvips و7zz موجودة في الصورة وتستجيب لـ --version.
  - IMG-03 (S-11): نشر صورة غير موقعة يُرفض بخطوة cosign verify (SAD §15.7).
  - IMG-04 (S-11): تبعية بترخيص ممنوع تُفشل البناء (fixture على cargo-deny).
  - IMG-05: SBOM بصيغة CycloneDX يُنتج ويُرفق.
  - IMG-06: الصور الأساسية مثبتة بـ digest.
- الخطوات: بناء متعدد المراحل، وSBOM، وتوقيع cosign، والتحقق.
- القبول: المرحلة 9 تنتج "صورة موقعة" (SAD §23.1). NI-07 يُرفع لهذا البند فقط، وNI-15 يبقى لـ release.yml.

PF-T23: Spikes الخادم والعقود: SP-01 وSP-08 (إن لم يُغلقا في P0) (S لكل منهما)

- SP-01: سلوك [users] في PgBouncer ≥1.23 (pool_size لكل مستخدم). النجاح أو الفشل يُسجل مع الإصدار. عند الفشل يُطبق البديل المنصوص: alias لكل وحدة في [databases]، ويُعدَّل check-pools وT02.
- SP-08: مولّدات عملاء OpenAPI 3.1 لـ TS وDart. تُسجل النتيجة مع الإصدارات، والبديل يُوثق دون اختراع أداة.

PF-T24: Spikes الموبايل: SP-03..SP-07 (متوازية، L)

نماذج معزولة في spikes/ خارج شجرة mobile/app، ولا تدخل الإنتاج. كل spike يُنتج docs/.../spikes/SP-0x.md بالسؤال والطريقة والإصدارات والنتيجة (ناجح أو فاشل مع البديل). معايير النجاح الرقمية غير موجودة في SAD، فلا تُخترع: النجاح نوعي بحسب نص السؤال.

| Spike | السؤال (SAD §22.4) | الطريقة | النجاح | يحجب |
|---|---|---|---|---|
| SP-03 | CBOR حتمي وCOSE في Dart | تنفيذ أو مكتبة Dart تُشغَّل على vectors cbor-deterministic/ وcose-sign1/ التي أنتجها T04 | تطابق تام في كل الـ vectors، وتحقق Rust من توقيع Dart (M-15) | المزامنة، وميزات الموبايل (بند 21) |
| SP-04 | الاستيراد الملفوف (WrappedKeyEntry، API 28+) على الفئات A وB وC | تطبيق اختباري وKotlin داخل نموذج ums_native، وأجهزة حقيقية من الفئات الثلاث (§22.3) على علامتين تجاريتين لكل فئة | استيراد ناجح على A وB، وسلوك C موثق بحسب SAD-OI-08 | §15.10، وبندا 21 و22 |
| SP-05 | Drift مع SQLite3MultipleCiphers عبر build hooks (Drift 2.32+) | نموذج يفتح قاعدة مشفرة ويتحقق بـ PRAGMA cipher ويرفض القاعدة غير المشفرة | التشفير مؤكد، والرفض يعمل | §9.2 |
| SP-06 | MDM (Headwind) أو DPC بسيط، وLock Task | جهاز Device Owner بتوفير QR | Lock Task حقيقي، والخروج فقط بـ stopLockTask() | §9.5 (ADR-34) |
| SP-07 | أداة أعطال للموبايل مستضافة داخل السودان | تقييم مرشحين ذاتيي الاستضافة | أداة تعمل ذاتيًا بلا خدمة خارجية (P-11) | §24.1 |

- تبعيات خارجية: أجهزة حقيقية (R-PF-07)، وSAD-OI-08 لتعريف الفئة C.
- القبول: خمسة تقارير، لكل منها نتيجة صريحة. الفشل نتيجة مقبولة إن رافقها بديل أو تصعيد.

PF-T25: تقرير التكافؤ وتوقيعه (M)

- الهدف: إغلاق parity-matrix.md.
- الخطوات:
  1. لكل صف رابط اختبار Rust أخضر (EQ)، أو قرار (DIFF-D)، أو سبب (N/A).
  2. صفر GAP.
  3. ملخص لكل أصل من K-03..K-12.
  4. مراجعة بحضور المالك.
- القبول: توقيع مؤرخ على التقرير.

PF-T26: حذف legacy (S)

- الحاجز: T25 موقّع (MP-08).
- الخطوات:
  1. git rm -r legacy/ts-kernel/.
  2. إزالة مهمة legacy من CI.
  3. تحويل check-legacy وENF-02 إلى فحص يمنع عودة المجلد.
  4. تحديث README وAGENTS و.opencode.
  5. وسم git قبل الحذف (legacy-oracle-final) للرجوع التاريخي.
- القبول: لا مرجع لـ legacy/ في الشجرة (grep)، والمراحل 1–8 خضراء بعد الحذف.

PF-T27: تقرير خروج PF (S)

- الملفات: pf-exit-report.md.
- الخطوات:
  1. كل معيار في §13 بأمر وناتج وcommit ومعرّف تشغيل.
  2. تحديث جدول §0.8 (sad-0.8-status.md): الـ platform crates تصبح "منفَّذة ومختبَرة" بالدليل.
  3. تحديث R-TM.
  4. قائمة ما يُرحَّل إلى P1.
- القبول: SIG-G-PF.

10. تغييرات CI بالتفصيل

| المرحلة (SAD §23.1) | ما تضيفه PF | الشرط |
|---|---|---|
| 1 | fmt وclippy على الـ crates الجديدة | صفر تحذيرات |
| 2 | fixtures سلبية جديدة (DB-T09، وDB-T10، وPRB-04) وفحص Red-first | صفر مخالفات |
| 3 | اختبارات الوحدة والخصائص وcompile-fail | نجاح كامل |
| 4 | vectors CBOR وCOSE وpublic-id وmoney وtime وbigint في Rust، وDart بعد SP-03 | تطابق تام |
| 5 | Testcontainers: db وidempotency وaudit وmessaging (E-xx محليًا) وauthn وrealtime وkernel | نجاح كامل |
| 6 | توافق الترحيلات الجديدة مع لقطة R0، وsnapshots العقود | لا كسر |
| 7 | cargo-deny وpnpm audit لكل التبعيات الجديدة | لا ثغرة حرجة ولا ترخيص ممنوع |
| 8 | check-doc | نجاح |
| 9 (جديد) | الصور وSBOM والتوقيع والتحقق | صورة موقعة |
| nightly | التزامن ×20، وE-06، والمرونة. أما S-07 فبجدول [TBC] | نجاح، والفشل يُسجل ولا يُخفى |

11. التكافؤ: الاختلافات المقصودة المعروفة سلفًا

| # | السلوك في legacy | السلوك في Rust | السند |
|---|---|---|---|
| D-01 | pg_advisory_lock (قفل جلسة) في الـ consumer واختبار BAS-01 | pg_try_advisory_xact_lock | SAD §13.2: أقفال الجلسة ممنوعة تحت transaction pooling |
| D-02 | MAC بطول 16 بايت في public-id.ts | hmac8 | SAD §12.3 وDEC-08 |
| D-03 | TTL للـ Idempotency قدره 48 ساعة | 24 ساعة أو بحسب DEC-11 | SAD §11.1 |
| D-04 | Envelope بحقول event_version وaggregate_* وmetadata وcausation_id | حقول §17.3 أو بحسب DEC-09 | DEC-09 |
| D-05 | أخطاء بصيغة {code,message,correlation_id} | problem+json برموز {MODULE}-{nnn} | SAD §11.1 و§7.5 |
| D-06 | search_path = {schema}, public, pg_temp | بحسب DEC-13 | SD-01 |
| D-07 | مستأجر في platform.tenant | tenancy.tenant | DEC-05 |
| D-08 | وحدة sample | لا مقابل (N/A) | sample ليست وحدة في SAD |

12. التتبع (مقتطف R-TM لـ PF)

| PF-T | K | SAD § | اختبارات SAD | اختبارات PF | معيار الخروج |
|---|---|---|---|---|---|
| T03 | K-06 (الأخطاء) | 7.5، 11.1، 24.1 | S-09 (جزء) | PRB، CFG، OBS | XC-03 |
| T04، T05 | K-06 | 6.5، 11.6، 12.3 | M-15 (مع SP-03) | CRY، PID | XC-05 |
| T06–T08 | K-04، K-05 | 11.3، 12.3، 13.1–13.3 | S-09 (جزء) | DB-T01..17 | XC-01، XC-03 |
| T09 | — | 14، 11.2 | S-01، S-08 (جزء) | CCH | XC-03، XC-04 |
| T10 | K-10 | 10.9، 11.1 | — | IDM | XC-01 |
| T11 | K-07 | 15.5، 7.6 | — | AUD | XC-01 |
| T12، T13 | K-08، K-09 | 17 | E-01..E-11 | MSG | XC-02 |
| T14 | K-03 | 15.1، 7.4 | S-01، S-03، S-07، S-08 | ATH | XC-03، XC-04 |
| T15 | — | 15.4، ADR-32 | — | OBJ | XC-03 |
| T16 | K-12 | 7.6 | — | KRN-01..03 | XC-01 |
| T17 | — | 7.1، 11.2 | S-09 | KRN-04..08 | XC-03 |
| T18 | — | 15.3، ADR-33 | S-06 | RT | XC-03 |
| T19 | — | 7.1، 7.3، 7.5، 10.9 | — | SRV | XC-03 |
| T22 | — | 23.1 (9)، 15.7 | S-11 | IMG | XC-06 |
| T23، T24 | — | 22.4 | M-15 | SP-xx | XC-07 |
| T25، T26 | K-03..K-12 | — | — | المصفوفة | XC-01، XC-08 |

13. معايير الخروج من PF (XC-PF)

| ID | المعيار | الدليل | المصدر |
|---|---|---|---|
| XC-01 | تكافؤ سلوكي موثق لكل أصل K-03..K-12: صفر GAP، وكل DIFF-D بقرار، والتقرير موقّع | parity-matrix.md | rising_up PF |
| XC-02 | E-01..E-11 القابلة للأتمتة محليًا خضراء على Testcontainers أو Compose، واختبارات التزامن 20/20 | معرّفات تشغيل CI | rising_up PF |
| XC-03 | كل اختبارات §5 خضراء في المراحل 3 و4 و5 | معرّف تشغيل | TTP |
| XC-04 | S-01 وS-07 (أربع ساعات فعلية) وS-08 تُشغَّل على Compose وتنجح | سجلات التشغيل | rising_up PF |
| XC-05 | كل vectors K-06 بتطابق تام في Rust، وفي Dart لـ CBOR وCOSE (SP-03) | المرحلة 4 | SAD §6.5 |
| XC-06 | المرحلة 9 خضراء (صورة موقعة وSBOM)، وS-11 ينجح | معرّف تشغيل | rising_up PF |
| XC-07 | SP-01 وSP-03..SP-08 كلها بنتيجة مسجلة (ناجح أو فاشل مع بديل) | spikes/SP-0x.md | rising_up PF |
| XC-08 | legacy/ts-kernel/ محذوف بعد XC-01، ولا مرجع له | grep وتشغيل CI | NI-06، MP-08 |
| XC-09 | لا منطق نطاق ولا endpoint عمل ولا جدول عمل خارج المسموح في §1.3 | مراجعة وفحص آلي يرث VER-02 | rising_up §2 |
| XC-10 | المراحل 1–9 خضراء على نسخة مستنسخة جديدة | معرّف تشغيل | SAD §23.1 |
| XC-11 | ADR-39..ADR-46 مكتوبة، ولكل منها قرار مسجل أو حالة Proposed مع أثرها | docs/adr/ | rising_up §9.2 |
| XC-12 | جدول §0.8 محدّث، والـ platform crates "منفَّذة ومختبَرة" بمسار ودليل | sad-0.8-status.md | SAD §0.8 |
| XC-13 | R-TM مُحدّث لـ PF، وcheck-trace لا يُظهر أي اختبار PF بلا وسم | ناتج check-trace | rising_up §6 |
| XC-14 | SIG-G-PF موقّع | pf-exit-report.md | rising_up §0.5 |

قاعدة: المعيار الذي لا يمكن تشغيله يُسجل "غير متحقق" مع السبب ولا يُعرض كناجح. وPF لا تُغلق بأي معيار "غير متحقق" إلا بقرار مكتوب من المالك يسمي المخاطرة (على قياس Migration §11.2).

14. سجل المخاطر الخاص بـ PF

| ID | الخطر | الاحتمال | الأثر | المعالجة | مرتبط بـ |
|---|---|---|---|---|---|
| R-PF-01 | قلة خبرة الفريق في Rust | عالٍ | عالٍ | القوالب، ومراجعة إلزامية، والبدء بالطبقات الدنيا، وعدم خفض البوابات | AR-01، SAD-OI-19 |
| R-PF-02 | تسرب سياق المستأجر عبر PgBouncer | متوسط | حرج | DB-T02 أول اختبار، وPgBouncer في مسار كل اختبار (PFP-03) | AR-08 |
| R-PF-03 | DEC-13 لا يُحسم | متوسط | عالٍ | توقف مهام SQL الجديدة (التوقف المسموح (ب))، وKRN-07 غير متحقق | SD-01، R-05 |
| R-PF-04 | اختبارات تزامن غير حتمية | عالٍ | عالٍ | 20 تشغيلًا، وعزل مع تشخيص، ومنع retry | R-01، BAS-01 |
| R-PF-05 | غموض سلوك الـ oracle حيث لا اختبار له | متوسط | متوسط | قراءة الكود في T01، وصف جديد في المصفوفة، والقرار يُسجل | MP-08 |
| R-PF-06 | تعقيد OpenBao المختوم في CI | متوسط | متوسط | فتح آلي بحصص اختبارية داخل test-kit فقط، وفصل أسرار الاختبار عن أي سر حقيقي | §15.4 |
| R-PF-07 | عدم توفر أجهزة حقيقية للفئات A وB وC | متوسط | عالٍ (لبدء ميزات الموبايل) | طلب مبكر، والنتيجة "غير متحقق" تحجب بند 21 و22 ولا تحجب خروج الخادم | SP-04، SP-06 |
| R-PF-08 | نضج مكتبات COSE وCBOR | منخفض إلى متوسط | متوسط | vectors من مصدر مستقل، وSP-03 | AR-05 |
| R-PF-09 | تسرب نطاق P1 إلى PF (مثل إصدار رموز وsaga وendpoints) | متوسط | متوسط | §1.3 وXC-09 ومراجعة كل PR | R-09 |
| R-PF-10 | سجل الصور غير محسوم (SAD-OI-26) | عالٍ | منخفض لـ PF | سجل مؤقت في CI دون أن يُعتبر قرارًا | DEC-PF-08 |
| R-PF-11 | P-1 (الدفع) يعود | منخفض | عالٍ | EN-05، وبدونه لا تشغيل مرصود ولا خروج | P-1 |
| R-PF-12 | طول S-07 (أربع ساعات) يضغط على CI | متوسط | منخفض | جدول دوري أو يدوي مع سجل محفوظ، ولا تُضغط المدة | PFP-06 |

15. ما يُرحَّل إلى P1 عند خروج PF

| البند | السبب |
|---|---|
| إصدار الرموز، وGoogle، وتدوير refresh (S-04)، وSAGA-03 | منطق Identity |
| مُصدِر تذاكر WS كـ endpoint | Kernel في P1 |
| محرك Saga وkernel.saga_* | مع SAGA-01 |
| مصفوفة S-02 الكاملة على endpoints الأعمال | لا endpoints في PF |
| تنفيذ ميزات الموبايل المعتمدة على SP-03 وSP-04 وSP-05 | بحسب نتائجها (بندا 21 و22) |
| DEC-16 | نطاق MVP |
| قائمة المستأجرين الحقيقية عبر tenancy-api | Tenancy في P1 |

16. تعارضات جديدة تكشفها PF (تُضاف إلى rising_up §7)

| CF | التعارض | من يحسم | الأثر |
|---|---|---|---|
| CF-PF-01 | مسارات الوثائق: خطة الإصلاح تستعمل docs/architecture/ وdocs/adr/، بينما شجرة SAD §10.2 الحالية تعرض docs/what_to_build/ وdocs/where_we_are/ ولا تذكر docs/adr | الفريق، ثم كاتب SAD (يرتبط بـ CF-12) | مكان تقارير PF. القيمة العاملة: ما اعتمده P0 فعليًا |
| CF-PF-02 | الـ oracle يستعمل قفل جلسة، وSAD §13.2 تحظره | محسوم بنص SAD (D-01 في §11) | توثيق فقط |
| CF-PF-03 | SAD §7.6 تحيل إلى "17.8" للـ Sagas والصحيح 17.6 (CF-12) | كاتب SAD | تحريري |
| CF-PF-04 | SAD تحدد DLQ بعد 10 محاولات ولا تحدد جدول backoff | المعمارية (DEC-PF-04) | T13 |
| CF-PF-05 | جداول identity الأمنية مطلوبة لـ ums-authn في PF، وIdentity نطاق P1 | المالك (DEC-PF-03 وAD-01) | T14 |
| CF-PF-06 | الملف التجريبي (SAD §19.3) بلا Patroni، فـ E-05 محليًا هو إعادة تشغيل وليس failover | محسوم بنص SAD §17.5 | E-05 الكامل يبقى لـ P7 |

17. ما لا تدعيه هذه الخطة

- لا تدعي أن خط أساس P0 قائم. المهمة T00 تتحقق منه.
- لم تُقرأ شيفرة legacy/ts-kernel/ ولا issues.md مباشرة عند كتابة الخطة. لذلك لم تُثبَّت هنا قيم مثل جدول backoff، وDEFAULT_TTL_HOURS، وأسماء اختبارات K0x-Tyy الكاملة، ونتائج تصنيف BAS-05، وأسماء جدولي fixtures في DB-06. كلها تُستخرج في T01 وتُسجل في المصفوفة.
- لا تسند أي قيمة لقرار DEC أو DEC-PF. القيم العاملة موسومة PENDING-CONFIRM.
- لا تعطي مددًا زمنية، لأن OI-01 مفتوحة.
- معايير نجاح الـ spikes رقميًا غير موجودة في SAD، ولم تُخترع.

ملحق أ: نموذج بطاقة اختبار في TTP

MSG-E08 — مثيلان للمستهلك
- trace: PF-T13, E-08, K-09, SAD-17.4
- Given: اشتراك sub-1 فيه دفعة من 5 أحداث، ومثيلا Consumer على Pool منفصلين عبر PgBouncer
- When: (أ) معاملة خارجية تمسك pg_advisory_xact_lock(hash(sub-1)) ثم poll_once()
        (ب) poll_once() متوازيان بلا تدخل
- Then: (أ) PollOutcome::LostLock، وصفر صفوف في inbox
        (ب) نتيجة من {Processed{5}} ∪ {LostLock|Idle}، وكل event_id في inbox مرة واحدة، والـ offset = 5
- Red evidence: فشل قبل التنفيذ بسبب "Consumer::poll_once not implemented"
- Flakiness: 20/20 في nightly
- Parity: K09-T04 → EQ (+ D-01 قفل المعاملة)

ملحق ب: Definition of Done لكل مهمة PF-Txx

1. اختبارات Red-first مُثبتة في commit سابق للتنفيذ.
2. كل اختبارات البطاقة خضراء محليًا وفي CI بمعرّف تشغيل.
3. اختبارات التزامن المعنية 20/20.
4. just check أخضر، والمراحل 1–8 (و9 بعد T22) خضراء.
5. صفوف مصفوفة التكافؤ المعنية مُصنفة.
6. وسوم trace: موجودة، وcheck-trace لا يُظهر يتيمًا.
7. لا تعديل داخل legacy/ (قبل T26).
8. القرارات المستعملة مسجلة في decisions-log.md بحالتها.