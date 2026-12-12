# legacy/ — المرجع المحجور

هذا المجلد يحتوي شجرة كود TypeScript/NestJS السابقة (`ts-kernel`) كما نُقلت بـ `git mv` في REP-01.

- **الحالة:** مرجع للقراءة والمقارنة فقط (oracle). **لا يُبنى عليه** ولا يُضاف إليه كود جديد.
- **السبب:** MP-08 من `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md`؛ DEC-04 (حجر، لا حذف). الحذف يكون بعد إثبات التكافؤ.
- **الترحيلات:** `legacy/ts-kernel/db/migrations/` هي الأساس الثابت للمقارنة في DB-05، وتطابق hashes ما قبل النقل (`docs/where_we_are/others/evidence/phase-0/baseline/sql-pre-move.sha256`).
- **التشغيل المرجعي:** من داخل `legacy/ts-kernel/`: `npm ci && npm run check`. ملف CI يعمل من هذا المسار.
- **القيود:** المسارات داخل الشجرة نسبية إلى جذرها (`legacy/ts-kernel`)، والمسارات المكتوبة في التعليقات ما زالت تذكر المسار القديم، وتُحدَّث لاحقاً في REP-04 أو عند حذف الشجرة.
