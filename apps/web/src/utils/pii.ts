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

