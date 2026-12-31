import { useMemo, useState } from "react";
import { Wand2 } from "lucide-react";
import type { Dictionary } from "../i18n";
import type { SchemaInfo, TableInfo } from "../types";

interface ErdSqlMakerViewProps {
  t: Dictionary;
  schema: SchemaInfo | null;
  onOpenInEditor: (sql: string) => void;
}

const DEMO_TABLES: TableInfo[] = [
  {
    name: "users",
    kind: "table",
    columns: [
      { name: "id", data_type: "uuid", nullable: false, is_primary_key: true },
      { name: "full_name", data_type: "varchar", nullable: false, is_primary_key: false },
      { name: "email", data_type: "varchar", nullable: false, is_primary_key: false },
    ],
  },
  {
    name: "invoices",
    kind: "table",
    columns: [
      { name: "id", data_type: "uuid", nullable: false, is_primary_key: true },
      {
        name: "user_id",
        data_type: "uuid",
        nullable: false,
        is_primary_key: false,
        foreign_key_table: "users",
        foreign_key_column: "id",
      },
      { name: "total_idr", data_type: "numeric", nullable: false, is_primary_key: false },
    ],
  },
  {
    name: "payments",
    kind: "table",
    columns: [
      { name: "id", data_type: "uuid", nullable: false, is_primary_key: true },
      {
        name: "invoice_id",
        data_type: "uuid",
        nullable: false,
        is_primary_key: false,
        foreign_key_table: "invoices",
        foreign_key_column: "id",
      },
      { name: "paid_at", data_type: "timestamptz", nullable: true, is_primary_key: false },
    ],
  },
];

function buildErdSvg(tables: TableInfo[]): string {
  const cardW = 220;
  const gap = 48;
  const startX = 24;
  const startY = 24;
  const width = Math.max(400, tables.length * (cardW + gap) + 24);
  const maxCols = Math.max(3, ...tables.map((t) => t.columns.length));
  const height = startY + 56 + maxCols * 26 + 32;

  const rects = tables
    .map((tbl, i) => {
      const x = startX + i * (cardW + gap);
      const bodyH = tbl.columns.length * 26 + 8;
      const rows = tbl.columns
        .map((c, ci) => {
          const y = startY + 52 + ci * 26;
          const tag = c.is_primary_key ? " PK" : c.foreign_key_table ? " FK" : "";
          return `<text x="${x + 12}" y="${y}" font-family="monospace" font-size="12" fill="#191C1E">${c.name}</text><text x="${x + cardW - 12}" y="${y}" font-family="monospace" font-size="11" text-anchor="end" fill="${c.is_primary_key ? "#0037B0" : c.foreign_key_table ? "#904D00" : "#434655"}">${c.data_type}${tag}</text>`;
        })
        .join("");
      const arrow =
        i < tables.length - 1
          ? `<line x1="${x + cardW}" y1="${startY + 48}" x2="${x + cardW + gap}" y2="${startY + 48}" stroke="#0037B0" stroke-width="1.5" stroke-dasharray="4 3" />`
          : "";
      return `<rect x="${x}" y="${startY}" width="${cardW}" height="${32 + bodyH}" rx="8" fill="#FFFFFF" stroke="#C4C5D7" /><rect x="${x}" y="${startY}" width="${cardW}" height="32" rx="8" fill="${i === 0 ? "#0037B0" : "#E6E8EA"}" /><text x="${x + 12}" y="${startY + 21}" font-family="monospace" font-size="13" font-weight="bold" fill="${i === 0 ? "#FFFFFF" : "#191C1E"}">${tbl.name}</text>${rows}${arrow}`;
    })
    .join("");

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}" style="background:#F2F4F6">${rects}</svg>`;
}

export function ErdSqlMakerView({ t, schema, onOpenInEditor }: ErdSqlMakerViewProps) {
  const tables = schema?.tables.length ? schema.tables : DEMO_TABLES;
  const fkCount = tables.reduce(
    (sum, tbl) => sum + tbl.columns.filter((c) => c.foreign_key_table).length,
    0
  );

  const [compact, setCompact] = useState(false);
  const [includeJoin, setIncludeJoin] = useState(true);
  const [whereExpr, setWhereExpr] = useState("invoices.total_idr >= 1000000");
  const [selectedCols, setSelectedCols] = useState<string[]>([
    "users.full_name",
    "invoices.total_idr",
  ]);
  const [copied, setCopied] = useState(false);

  const baseTable = tables[0]?.name ?? "users";
  const joinTable = tables[1]?.name ?? "invoices";
  const joinCol = tables[1]?.columns.find((c) => c.foreign_key_table);

  const generatedSql = useMemo(() => {
    const cols = selectedCols.length ? selectedCols.join(", ") : "*";
    const lines = [`SELECT ${cols}`, `FROM ${baseTable}`];
    if (includeJoin && tables[1]) {
      const onClause = joinCol
        ? `${joinCol.foreign_key_table}.${joinCol.foreign_key_column ?? "id"} = ${joinTable}.${joinCol.name}`
        : `${baseTable}.id = ${joinTable}.user_id`;
      lines.push(`INNER JOIN ${joinTable} ON ${onClause}`);
    }
    if (whereExpr.trim()) {
      lines.push(`WHERE ${whereExpr.trim()}`);
    }
    return `${lines.join("\n")};`;
  }, [selectedCols, baseTable, includeJoin, tables, joinCol, joinTable, whereExpr]);

  const toggleCol = (colRef: string) => {
    setSelectedCols((prev) =>
      prev.includes(colRef) ? prev.filter((c) => c !== colRef) : [...prev, colRef]
    );
  };

  const downloadBlob = (blob: Blob, filename: string) => {
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleExportSvg = () => {
    const svg = buildErdSvg(tables);
    downloadBlob(new Blob([svg], { type: "image/svg+xml" }), "omnidb-erd.svg");
  };

  const handleExportPng = () => {
    const svg = buildErdSvg(tables);
    const img = new Image();
    const svgUrl = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
    img.onload = () => {
      const canvas = document.createElement("canvas");
      canvas.width = img.width;
      canvas.height = img.height;
      const ctx = canvas.getContext("2d");
      if (ctx) {
        ctx.drawImage(img, 0, 0);
        canvas.toBlob((blob) => {
          if (blob) downloadBlob(blob, "omnidb-erd.png");
        }, "image/png");
      }
      URL.revokeObjectURL(svgUrl);
    };
    img.src = svgUrl;
  };

  const handleCopySql = async () => {
    try {
      await navigator.clipboard.writeText(generatedSql);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    } catch {
      // ignore
    }
  };

  const candidateCols = tables.slice(0, 2).flatMap((tbl) =>
    tbl.columns.slice(0, 3).map((c) => `${tbl.name}.${c.name}`)
  );

  return (
    <div className="flex flex-col gap-4 p-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => setCompact((v) => !v)}
            className="inline-flex items-center gap-2 rounded-md bg-omni-primary px-4 py-2 text-[13px] font-semibold text-omni-on-primary hover:bg-omni-primary-hover"
          >
            <Wand2 className="h-4 w-4" />
            {t.erd.autoLayout}
          </button>
          <button
            type="button"
            onClick={handleExportSvg}
            className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-low"
          >
            {t.erd.exportSvg}
          </button>
          <button
            type="button"
            onClick={handleExportPng}
            className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-low"
          >
            {t.erd.exportPng}
          </button>
        </div>
        <span className="text-xs text-omni-on-surface-variant">
          {t.erd.stats(tables.length, fkCount)}
        </span>
      </div>

      {/* ERD Visual Canvas */}
      <section className="rounded-lg border border-omni-outline-variant bg-omni-surface-low p-6">
        {tables.length === 0 ? (
          <p className="text-center text-xs text-omni-on-surface-variant">
            {t.erd.noEntities}
          </p>
        ) : (
          <div
            className={`grid grid-cols-1 items-start md:grid-cols-3 ${
              compact ? "gap-3" : "gap-6"
            }`}
          >
            {tables.map((tbl, idx) => (
              <article
                key={tbl.name}
                className="overflow-hidden rounded-lg border border-omni-outline-variant bg-omni-surface-lowest"
              >
                <header
                  className={`flex items-center justify-between px-3 py-2 font-mono text-[13px] font-semibold ${
                    idx === 0
                      ? "bg-omni-primary text-omni-on-primary"
                      : "border-b border-omni-outline-variant bg-omni-surface-high text-omni-on-surface"
                  }`}
                >
                  <span>{tbl.name}</span>
                  <span
                    className={`text-xs ${
                      idx === 0 ? "text-omni-on-primary" : "text-omni-warning"
                    }`}
                  >
                    {idx === 0 ? "PK" : "1:N"}
                  </span>
                </header>
                <ul className="divide-y divide-omni-outline-variant font-mono text-xs">
                  {tbl.columns.map((col) => (
                    <li
                      key={col.name}
                      className="flex items-center justify-between px-3 py-1.5"
                    >
                      <span className="text-omni-on-surface">{col.name}</span>
                      <span
                        className={
                          col.is_primary_key
                            ? "text-omni-primary"
                            : col.foreign_key_table
                            ? "text-omni-warning"
                            : "text-omni-on-surface-variant"
                        }
                      >
                        {col.data_type || "any"}
                        {col.is_primary_key
                          ? " PK"
                          : col.foreign_key_table
                          ? " FK"
                          : ""}
                      </span>
                    </li>
                  ))}
                </ul>
              </article>
            ))}
          </div>
        )}
      </section>

      {/* No-Code SQL Builder */}
      <section className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <div className="flex flex-col gap-3 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-4">
          <h3 className="font-headline text-[15px] font-semibold text-omni-on-surface">
            {t.erd.builderTitle}
          </h3>
          <div className="flex flex-col gap-2.5 text-xs">
            <div className="flex items-start gap-2">
              <span className="w-16 shrink-0 pt-1 font-mono font-semibold text-omni-primary">
                {t.erd.selectCols}
              </span>
              <div className="flex flex-wrap gap-1.5">
                {candidateCols.map((col) => {
                  const active = selectedCols.includes(col);
                  return (
                    <button
                      key={col}
                      type="button"
                      onClick={() => toggleCol(col)}
                      className={`rounded-sm border px-2 py-1 font-mono text-xs transition-colors ${
                        active
                          ? "border-omni-primary bg-omni-surface-variant text-omni-on-surface"
                          : "border-omni-outline-variant bg-omni-surface-low text-omni-on-surface-variant"
                      }`}
                    >
                      {col}
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="flex items-center gap-2">
              <span className="w-16 shrink-0 font-mono font-semibold text-omni-primary">
                {t.erd.joinClause}
              </span>
              <label className="flex cursor-pointer items-center gap-2 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1.5 font-mono text-xs text-omni-on-surface">
                <input
                  type="checkbox"
                  checked={includeJoin}
                  onChange={(e) => setIncludeJoin(e.target.checked)}
                />
                <span>{t.erd.includeJoin}</span>
              </label>
            </div>

            <div className="flex items-center gap-2">
              <span className="w-16 shrink-0 font-mono font-semibold text-omni-primary">
                {t.erd.whereClause}
              </span>
              <input
                type="text"
                value={whereExpr}
                onChange={(e) => setWhereExpr(e.target.value)}
                className="flex-1 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1.5 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
              />
            </div>
          </div>
        </div>

        <div className="flex flex-col justify-between gap-3 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-4">
          <div className="flex flex-col gap-2">
            <div className="flex items-center justify-between">
              <h3 className="font-headline text-[15px] font-semibold text-omni-on-surface">
                {t.erd.previewTitle}
              </h3>
              <span className="font-mono text-xs text-omni-on-surface-variant">
                {t.erd.dialectLabel}
              </span>
            </div>
            <pre className="m-0 overflow-x-auto rounded-md border border-omni-outline-variant bg-omni-surface-low p-3 font-mono text-xs text-omni-on-surface">
              <code>{generatedSql}</code>
            </pre>
          </div>
          <div className="flex items-center justify-end gap-2">
            <button
              type="button"
              onClick={handleCopySql}
              className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-1.5 text-xs font-medium text-omni-on-surface hover:bg-omni-surface-low"
            >
              {copied ? t.erd.copiedSql : t.erd.copySql}
            </button>
            <button
              type="button"
              onClick={() => onOpenInEditor(generatedSql)}
              className="rounded-md bg-omni-primary px-3 py-1.5 text-xs font-medium text-omni-on-primary hover:bg-omni-primary-hover"
            >
              {t.erd.openInEditor}
            </button>
          </div>
        </div>
      </section>
    </div>
  );
}

