import { useState } from "react";
import { ArrowLeftRight, ArrowRight } from "lucide-react";
import type { Dictionary } from "../i18n";

interface MigratorDiffViewProps {
  t: Dictionary;
  onOpenInEditor: (sql: string) => void;
}

const DEFAULT_MYSQL_DDL = `CREATE TABLE \`users\` (
  \`id\` INT AUTO_INCREMENT PRIMARY KEY,
  \`is_active\` TINYINT(1) DEFAULT 0,
  \`created_at\` DATETIME
);`;

function translateMysqlToPostgres(input: string): string {
  return input
    .replace(/`/g, '"')
    .replace(/\bINT\s+AUTO_INCREMENT\b/gi, "INTEGER GENERATED ALWAYS AS IDENTITY")
    .replace(/\bBIGINT\s+AUTO_INCREMENT\b/gi, "BIGINT GENERATED ALWAYS AS IDENTITY")
    .replace(/\bTINYINT\(1\)\s+DEFAULT\s+0\b/gi, "BOOLEAN DEFAULT FALSE")
    .replace(/\bTINYINT\(1\)\s+DEFAULT\s+1\b/gi, "BOOLEAN DEFAULT TRUE")
    .replace(/\bTINYINT\(1\)/gi, "BOOLEAN")
    .replace(/\bDATETIME\b/gi, "TIMESTAMPTZ");
}

const SAMPLE_DIFF = `+ ALTER TABLE "public"."invoices" ADD COLUMN "tax_rate" NUMERIC(5,2) NOT NULL DEFAULT 11.00;
~ ALTER TABLE "public"."users" ALTER COLUMN "phone" TYPE VARCHAR(24);`;

export function MigratorDiffView({ t, onOpenInEditor }: MigratorDiffViewProps) {
  const [mysqlSql, setMysqlSql] = useState(DEFAULT_MYSQL_DDL);
  const [pgSql, setPgSql] = useState(() => translateMysqlToPostgres(DEFAULT_MYSQL_DDL));
  const [diffOutput, setDiffOutput] = useState(SAMPLE_DIFF);
  const [notice, setNotice] = useState<string | null>(null);
  const [copiedDiff, setCopiedDiff] = useState(false);

  const handleTranslate = () => {
    setPgSql(translateMysqlToPostgres(mysqlSql));
  };

  const handleExportOrdered = () => {
    const content = [
      "-- OmniDB v2.0 Ordered Migration (MySQL/MariaDB -> PostgreSQL/pgAdmin)",
      "-- 1. CREATE TABLE (DDL)",
      translateMysqlToPostgres(mysqlSql),
      "",
      "-- 2. INSERT DATA (Batch)",
      "-- INSERT INTO \"users\" (\"is_active\") VALUES (TRUE);",
      "",
      "-- 3. INDEX & FOREIGN KEY",
      "-- CREATE INDEX idx_users_active ON \"users\" (\"is_active\");",
    ].join("\n");
    const blob = new Blob([content], { type: "text/sql" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "omnidb_migration_pg.sql";
    a.click();
    URL.revokeObjectURL(url);
    setNotice(t.migrator.exportedNotice);
  };

  const handleCopyDiff = async () => {
    try {
      await navigator.clipboard.writeText(diffOutput);
      setCopiedDiff(true);
      window.setTimeout(() => setCopiedDiff(false), 1500);
    } catch {
      // ignore
    }
  };

  return (
    <div className="flex flex-col gap-6 p-6">
      {/* Pipeline Source -> Target */}
      <section className="flex flex-wrap items-center justify-between gap-4 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-4">
        <div className="flex flex-wrap items-center gap-3">
          <div className="rounded-md border border-omni-outline-variant bg-omni-surface-low px-3 py-2">
            <span className="block text-[11px] font-semibold text-omni-on-surface-variant">
              {t.migrator.source}
            </span>
            <span className="font-mono text-xs text-omni-on-surface">
              mariadb_legacy (MariaDB 11.4)
            </span>
          </div>
          <ArrowRight className="h-5 w-5 text-omni-primary" />
          <div className="rounded-md border border-omni-outline-variant bg-omni-surface-low px-3 py-2">
            <span className="block text-[11px] font-semibold text-omni-on-surface-variant">
              {t.migrator.targetAntiMiss}
            </span>
            <span className="font-mono text-xs text-omni-on-surface">
              pg_prod_local (PostgreSQL / pgAdmin)
            </span>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={handleExportOrdered}
            className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-low"
          >
            {t.migrator.exportOrderedSql}
          </button>
          <button
            type="button"
            onClick={handleTranslate}
            className="inline-flex items-center gap-2 rounded-md bg-omni-primary px-4 py-2 text-[13px] font-semibold text-omni-on-primary hover:bg-omni-primary-hover"
          >
            <ArrowLeftRight className="h-4 w-4" />
            <span>{t.migrator.translateAst}</span>
          </button>
        </div>
      </section>

      {notice && (
        <div className="rounded-md bg-omni-success-container px-4 py-2 text-xs font-semibold text-omni-on-success-container">
          {notice}
        </div>
      )}

      {/* AST Translation Rules Table */}
      <section className="flex flex-col gap-2">
        <h2 className="font-headline text-[15px] font-semibold text-omni-on-surface">
          {t.migrator.astTitle}
        </h2>
        <div className="overflow-x-auto rounded-lg border border-omni-outline-variant bg-omni-surface-lowest">
          <table className="w-full border-collapse text-left">
            <thead className="border-b border-omni-outline-variant bg-omni-surface-low">
              <tr>
                <th className="px-4 py-2 font-mono text-xs font-medium text-omni-on-surface-variant">
                  {t.migrator.colRule}
                </th>
                <th className="px-4 py-2 font-mono text-xs font-medium text-omni-on-surface-variant">
                  {t.migrator.colMysql}
                </th>
                <th className="px-4 py-2 font-mono text-xs font-medium text-omni-on-surface-variant">
                  {t.migrator.colPg}
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-omni-outline-variant">
              <tr>
                <td className="px-4 py-2 text-[13px]">{t.migrator.rulePk}</td>
                <td className="px-4 py-2 font-mono text-xs text-omni-on-surface-variant">
                  INT AUTO_INCREMENT
                </td>
                <td className="px-4 py-2 font-mono text-xs text-omni-primary">
                  INTEGER GENERATED ALWAYS AS IDENTITY
                </td>
              </tr>
              <tr>
                <td className="px-4 py-2 text-[13px]">{t.migrator.ruleBool}</td>
                <td className="px-4 py-2 font-mono text-xs text-omni-on-surface-variant">
                  TINYINT(1) DEFAULT 0
                </td>
                <td className="px-4 py-2 font-mono text-xs text-omni-primary">
                  BOOLEAN DEFAULT FALSE
                </td>
              </tr>
              <tr>
                <td className="px-4 py-2 text-[13px]">{t.migrator.ruleQuote}</td>
                <td className="px-4 py-2 font-mono text-xs text-omni-on-surface-variant">
                  `users`.`email`
                </td>
                <td className="px-4 py-2 font-mono text-xs text-omni-primary">
                  "users"."email"
                </td>
              </tr>
              <tr>
                <td className="px-4 py-2 text-[13px]">{t.migrator.ruleDatetime}</td>
                <td className="px-4 py-2 font-mono text-xs text-omni-on-surface-variant">
                  DATETIME
                </td>
                <td className="px-4 py-2 font-mono text-xs text-omni-primary">
                  TIMESTAMPTZ
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <div className="mt-2 grid grid-cols-1 gap-4 lg:grid-cols-2">
          <label className="flex flex-col gap-1.5">
            <span className="text-xs font-medium text-omni-on-surface-variant">
              {t.migrator.inputSqlLabel}
            </span>
            <textarea
              rows={5}
              value={mysqlSql}
              onChange={(e) => setMysqlSql(e.target.value)}
              className="rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-3 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
            />
          </label>
          <div className="flex flex-col gap-1.5">
            <span className="text-xs font-medium text-omni-on-surface-variant">
              {t.migrator.outputSqlLabel}
            </span>
            <pre className="m-0 h-full min-h-[110px] overflow-x-auto rounded-lg border border-omni-outline-variant bg-omni-surface-low p-3 font-mono text-xs text-omni-on-surface">
              <code>{pgSql}</code>
            </pre>
          </div>
        </div>
      </section>

      {/* Local-to-Remote Schema Diff */}
      <section className="flex flex-col gap-3 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="font-headline text-[15px] font-semibold text-omni-on-surface">
              {t.migrator.diffTitle}
            </h2>
            <p className="text-xs text-omni-on-surface-variant">
              {t.migrator.diffDesc}
            </p>
          </div>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleCopyDiff}
              className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-1.5 text-xs font-medium text-omni-on-surface hover:bg-omni-surface-low"
            >
              {copiedDiff ? t.migrator.copiedDiff : t.migrator.copyDiff}
            </button>
            <button
              type="button"
              onClick={() => {
                setDiffOutput(
                  `${SAMPLE_DIFF}\n+ CREATE INDEX IF NOT EXISTS "idx_invoices_user_id" ON "public"."invoices" ("user_id");`
                );
              }}
              className="rounded-md bg-omni-primary px-3 py-1.5 text-xs font-medium text-omni-on-primary hover:bg-omni-primary-hover"
            >
              {t.migrator.generateAlter}
            </button>
          </div>
        </div>
        <pre className="m-0 overflow-x-auto rounded-md border border-omni-outline-variant bg-omni-surface-low p-3 font-mono text-xs text-omni-on-surface">
          <code>{diffOutput}</code>
        </pre>
        <div className="flex justify-end">
          <button
            type="button"
            onClick={() =>
              onOpenInEditor(
                diffOutput
                  .split("\n")
                  .map((line) => line.replace(/^[+~]\s*/, ""))
                  .join("\n")
              )
            }
            className="text-xs font-semibold text-omni-primary hover:underline"
          >
            {t.migrator.openInEditor} →
          </button>
        </div>
      </section>
    </div>
  );
}

