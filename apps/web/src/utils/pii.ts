export const MASK_PLACEHOLDER = "••••••••";

const PII_PATTERNS = [
  "email",
  "phone",
  "telp",
  "hp",
  "mobile",
  "nik",
  "ktp",
  "ssn",
  "password",
  "passwd",
  "secret",
  "token",
  "api_key",
  "credit_card",
  "card_number",
  "cvv",
  "address",
  "alamat",
];

export function isPiiKey(name: string): boolean {
  const lower = name.toLowerCase();
  return PII_PATTERNS.some((pattern) => lower.includes(pattern));
}

export function formatCellValue(value: unknown): string {
  if (value === null || value === undefined) return "NULL";
  if (typeof value === "string") return value;
  if (typeof value === "object") return JSON.stringify(value);
  return String(value);
}

/**
 * Formats PII cell values cleanly (e.g. `n***@kargo.id`, `+62 812-****-9012`).
 */
export function maskPiiValue(value: unknown, colName?: string): string {
  if (value === null || value === undefined) return "NULL";
  const text = formatCellValue(value);
  const key = (colName ?? "").toLowerCase();

  if (text.includes("@") || key.includes("email")) {
    const [local, domain] = text.split("@");
    if (local && domain) {
      return `${local[0]}***@${domain}`;
    }
  }

  if (key.includes("phone") || key.includes("telp") || key.includes("hp") || key.includes("mobile")) {
    const parts = text.split("-");
    if (parts.length >= 3) {
      return `${parts[0]}-****-${parts[parts.length - 1]}`;
    }
    if (text.length >= 8) {
      return `${text.slice(0, 4)}****${text.slice(-4)}`;
    }
  }

  return MASK_PLACEHOLDER;
}

export type DestructiveReason = "DELETE_NO_WHERE" | "TRUNCATE" | "DROP";

/**
 * Detects potentially destructive SQL statements before execution.
 */
export function detectDestructiveSql(sql: string): DestructiveReason | null {
  const stripped = sql
    .replace(/--.*$/gm, "")
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .trim();
  if (!stripped) return null;

  const statements = stripped
    .split(";")
    .map((s) => s.trim())
    .filter(Boolean);

  for (const stmt of statements) {
    const upper = stmt.toUpperCase();
    if (/^DROP\s+(TABLE|DATABASE|SCHEMA|VIEW|INDEX)\b/.test(upper)) {
      return "DROP";
    }
    if (/^TRUNCATE\b/.test(upper)) {
      return "TRUNCATE";
    }
    if (/^DELETE\s+FROM\b/.test(upper) && !/\bWHERE\b/.test(upper)) {
      return "DELETE_NO_WHERE";
    }
  }
  return null;
}

/**
 * Lightweight offline SQL formatter for common clauses.
 */
export function formatSqlBasic(sql: string): string {
  const normalized = sql.trim().replace(/\s+/g, " ");
  if (!normalized) return "";
  const keywords = [
    "SELECT",
    "FROM",
    "INNER JOIN",
    "LEFT JOIN",
    "RIGHT JOIN",
    "JOIN",
    "WHERE",
    "GROUP BY",
    "HAVING",
    "ORDER BY",
    "LIMIT",
  ];
  let out = normalized;
  for (const kw of keywords) {
    const re = new RegExp(`\\s+\\b(${kw})\\b`, "gi");
    out = out.replace(re, `\n${kw}`);
  }
  return out.replace(/;\s*/g, ";\n").trim();
}
