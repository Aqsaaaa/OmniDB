import { AlertTriangle, History, Shield, X } from "lucide-react";
import type { Dictionary } from "../i18n";
import type { SnapshotMetadata } from "../types";
import type { DestructiveReason } from "../utils/pii";

interface DestructiveQueryModalProps {
  open: boolean;
  t: Dictionary;
  connectionName: string;
  sql: string;
  reason: DestructiveReason;
  nextSnapshotId: string;
  snapshots: SnapshotMetadata[];
  onCancel: () => void;
  onConfirm: () => void;
  onRollback: (snapshotId: string) => void;
}

export function DestructiveQueryModal({
  open,
  t,
  connectionName,
  sql,
  reason,
  nextSnapshotId,
  snapshots,
  onCancel,
  onConfirm,
  onRollback,
}: DestructiveQueryModalProps) {
  if (!open) return null;

  const badgeText =
    reason === "DELETE_NO_WHERE"
      ? t.destructiveModal.deleteNoWhere
      : reason === "TRUNCATE"
      ? t.destructiveModal.truncateBadge
      : t.destructiveModal.dropBadge;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-5 backdrop-blur-[1px]">
      <div
        role="dialog"
        aria-modal="true"
        className="w-full max-w-2xl overflow-hidden rounded-xl border border-omni-outline-variant bg-omni-surface-lowest shadow-xl"
      >
        <header className="flex items-center justify-between gap-3 border-b border-omni-outline-variant bg-omni-warning-container px-6 py-4 text-omni-on-warning-container">
          <div className="flex items-center gap-3">
            <AlertTriangle className="h-6 w-6 shrink-0" />
            <div>
              <h2 className="font-headline text-lg font-semibold">
                {t.destructiveModal.title}
              </h2>
              <p className="text-xs">{t.destructiveModal.subtitle}</p>
            </div>
          </div>
          <button
            type="button"
            onClick={onCancel}
            aria-label={t.destructiveModal.cancel}
            className="flex h-8 w-8 items-center justify-center rounded-md hover:bg-white/25"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        <div className="flex flex-col gap-4 p-6">
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs font-medium text-omni-on-surface-variant">
                {t.destructiveModal.commandLabel(connectionName)}
              </span>
              <span className="rounded-sm bg-omni-error-container px-2 py-0.5 font-mono text-[11px] font-semibold text-omni-on-error-container">
                {badgeText}
              </span>
            </div>
            <pre className="m-0 overflow-x-auto rounded-md border border-omni-outline-variant bg-omni-surface-low p-3 font-mono text-xs text-omni-on-surface">
              <code>{sql}</code>
            </pre>
            <p className="text-xs text-omni-error">
              {t.destructiveModal.impactWarning}
            </p>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 rounded-md border border-omni-outline-variant bg-omni-surface-low p-3">
            <div className="flex items-center gap-2.5">
              <History className="h-5 w-5 text-omni-primary" />
              <div className="flex flex-col">
                <span className="font-headline text-[13px] font-semibold text-omni-on-surface">
                  {t.destructiveModal.autoSnapTitle(nextSnapshotId)}
                </span>
                <span className="font-mono text-[11px] tabular-nums text-omni-on-surface-variant">
                  {t.destructiveModal.autoSnapMeta}
                </span>
              </div>
            </div>
            <span className="rounded-sm bg-omni-success-container px-2 py-1 text-[11px] font-semibold text-omni-on-success-container">
              {t.destructiveModal.autoEnabled}
            </span>
          </div>

          {snapshots.length > 0 && (
            <div className="flex flex-col gap-1.5">
              <span className="text-xs font-medium text-omni-on-surface-variant">
                {t.destructiveModal.recentHistory(connectionName)}
              </span>
              <div className="divide-y divide-omni-outline-variant rounded-md border border-omni-outline-variant font-mono text-xs">
                {snapshots.slice(0, 3).map((snap) => (
                  <div
                    key={snap.id}
                    className="flex items-center justify-between px-3 py-2"
                  >
                    <div className="flex min-w-0 items-center gap-3">
                      <span className="text-omni-primary">#{snap.id}</span>
                      <span className="truncate font-body text-xs text-omni-on-surface-variant">
                        {snap.label} ({snap.tables_captured}t / {snap.rows_captured}r)
                      </span>
                    </div>
                    <button
                      type="button"
                      onClick={() => onRollback(snap.id)}
                      className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1 font-body text-[11px] font-semibold text-omni-on-surface hover:bg-omni-surface-container"
                    >
                      {t.destructiveModal.rollback}
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>

        <footer className="flex flex-wrap items-center justify-between gap-2 border-t border-omni-outline-variant bg-omni-surface-low px-6 py-4">
          <button
            type="button"
            onClick={onCancel}
            className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-container"
          >
            {t.destructiveModal.cancel}
          </button>
          <button
            type="button"
            onClick={onConfirm}
            className="inline-flex items-center gap-2 rounded-md bg-omni-primary px-4 py-2 text-[13px] font-semibold text-omni-on-primary hover:bg-omni-primary-hover"
          >
            <Shield className="h-4 w-4" />
            {t.destructiveModal.createAndRun}
          </button>
        </footer>
      </div>
    </div>
  );
}

