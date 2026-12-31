import { useEffect, useMemo, useState } from "react";
import "@xyflow/react/dist/style.css";
import {
  Background,
  Controls,
  Handle,
  MarkerType,
  MiniMap,
  Position,
  ReactFlow,
  useEdgesState,
  useNodesState,
  type Edge,
  type Node,
  type NodeProps,
  type NodeTypes,
} from "@xyflow/react";
import dagre from "@dagrejs/dagre";
import { Plus, Trash2, Wand2 } from "lucide-react";
import type { Dictionary } from "../i18n";
import type { SchemaInfo, TableInfo } from "../types";

interface ErdSqlMakerViewProps {
  t: Dictionary;
  schema: SchemaInfo | null;
  onOpenInEditor: (sql: string) => void;
}

type LayoutDirection = "LR" | "TB";
type SqlMode = "select" | "create";

interface TableNodeData extends Record<string, unknown> {
  table: TableInfo;
  isRoot: boolean;
  direction: LayoutDirection;
}

type ErdNode = Node<TableNodeData, "tableNode">;

interface CreateColumnDraft {
  id: number;
  name: string;
  dataType: string;
  primaryKey: boolean;
  notNull: boolean;
}

const NODE_WIDTH = 240;
const HEADER_HEIGHT = 34;
const ROW_HEIGHT = 24;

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

function nodeHeight(table: TableInfo): number {
  return HEADER_HEIGHT + Math.max(1, table.columns.length) * ROW_HEIGHT + 8;
}

function TableNode({ data }: NodeProps<ErdNode>) {
  const { table, isRoot, direction } = data;
  const targetPos = direction === "LR" ? Position.Left : Position.Top;
  const sourcePos = direction === "LR" ? Position.Right : Position.Bottom;

  return (
    <div className="w-[240px] overflow-hidden rounded-lg border border-omni-outline-variant bg-omni-surface-lowest shadow-sm">
      <Handle
        type="target"
        position={targetPos}
        className="!h-2 !w-2 !border-0 !bg-omni-primary"
      />
      <div
        className={`flex items-center justify-between px-3 py-1.5 font-mono text-xs font-semibold ${
          isRoot
            ? "bg-omni-primary text-omni-on-primary"
            : "border-b border-omni-outline-variant bg-omni-surface-high text-omni-on-surface"
        }`}
      >
        <span className="truncate">{table.name}</span>
        <span
          className={`rounded-sm px-1 text-[10px] ${
            isRoot
              ? "bg-white/20 text-omni-on-primary"
              : "text-omni-warning"
          }`}
        >
          {isRoot ? "PK" : "1:N"}
        </span>
      </div>
      <ul className="divide-y divide-omni-outline-variant font-mono text-[11px]">
        {table.columns.map((col) => (
          <li
            key={col.name}
            className="flex h-6 items-center justify-between gap-2 px-3"
          >
            <span className="truncate text-omni-on-surface">{col.name}</span>
            <span
              className={`shrink-0 ${
                col.is_primary_key
                  ? "font-semibold text-omni-primary"
                  : col.foreign_key_table
                  ? "font-semibold text-omni-warning"
                  : "text-omni-on-surface-variant"
              }`}
            >
              {col.is_primary_key
                ? "PK"
                : col.foreign_key_table
                ? "FK"
                : col.data_type || "any"}
            </span>
          </li>
        ))}
      </ul>
      <Handle
        type="source"
        position={sourcePos}
        className="!h-2 !w-2 !border-0 !bg-omni-primary"
      />
    </div>
  );
}

const NODE_TYPES: NodeTypes = {
  tableNode: TableNode,
};

function layoutWithDagre(
  tables: TableInfo[],
  direction: LayoutDirection
): { nodes: ErdNode[]; edges: Edge[] } {
  const tableNames = new Set(tables.map((t) => t.name));
  const childTables = new Set<string>();
  const edges: Edge[] = [];

  for (const tbl of tables) {
    for (const col of tbl.columns) {
      if (col.foreign_key_table && tableNames.has(col.foreign_key_table)) {
        childTables.add(tbl.name);
        edges.push({
          id: `${col.foreign_key_table}->${tbl.name}:${col.name}`,
          source: col.foreign_key_table,
          target: tbl.name,
          label: col.name,
          animated: true,
          style: { stroke: "#0037b0", strokeWidth: 1.6 },
          labelStyle: { fontSize: 10, fill: "#434655", fontFamily: "monospace" },
          markerEnd: { type: MarkerType.ArrowClosed, color: "#0037b0" },
        });
      }
    }
  }

  const g = new dagre.graphlib.Graph();
  g.setDefaultEdgeLabel(() => ({}));
  g.setGraph({ rankdir: direction, nodesep: 50, ranksep: 80, marginx: 24, marginy: 24 });

  for (const tbl of tables) {
    g.setNode(tbl.name, { width: NODE_WIDTH, height: nodeHeight(tbl) });
  }
  for (const edge of edges) {
    g.setEdge(edge.source, edge.target);
  }
  dagre.layout(g);

  const nodes: ErdNode[] = tables.map((tbl) => {
    const pos = g.node(tbl.name);
    const h = nodeHeight(tbl);
    return {
      id: tbl.name,
      type: "tableNode",
      position: {
        x: (pos?.x ?? 120) - NODE_WIDTH / 2,
        y: (pos?.y ?? 80) - h / 2,
      },
      data: {
        table: tbl,
        isRoot: !childTables.has(tbl.name),
        direction,
      },
    };
  });

  return { nodes, edges };
}

function xmlEscape(s: string): string {
  return s
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function buildErdSvg(nodes: ErdNode[], edges: Edge[]): string {
  if (nodes.length === 0) {
    return '<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200"></svg>';
  }
  const minX = Math.min(...nodes.map((n) => n.position.x)) - 32;
  const minY = Math.min(...nodes.map((n) => n.position.y)) - 32;
  const maxX = Math.max(...nodes.map((n) => n.position.x + NODE_WIDTH)) + 32;
  const maxY =
    Math.max(...nodes.map((n) => n.position.y + nodeHeight(n.data.table))) + 32;
  const width = Math.max(400, Math.ceil(maxX - minX));
  const height = Math.max(240, Math.ceil(maxY - minY));

  const byId = new Map(nodes.map((n) => [n.id, n]));
  const edgePaths = edges
    .map((e) => {
      const s = byId.get(e.source);
      const t = byId.get(e.target);
      if (!s || !t) return "";
      const x1 = s.position.x - minX + NODE_WIDTH;
      const y1 = s.position.y - minY + HEADER_HEIGHT + 16;
      const x2 = t.position.x - minX;
      const y2 = t.position.y - minY + HEADER_HEIGHT + 16;
      const cx = (x1 + x2) / 2;
      return `<path d="M ${x1} ${y1} C ${cx} ${y1}, ${cx} ${y2}, ${x2} ${y2}" fill="none" stroke="#0037B0" stroke-width="1.6" stroke-dasharray="5 3" marker-end="url(#arrow)" />`;
    })
    .join("");

  const cards = nodes
    .map((n) => {
      const x = n.position.x - minX;
      const y = n.position.y - minY;
      const h = nodeHeight(n.data.table);
      const hdrFill = n.data.isRoot ? "#0037B0" : "#E6E8EA";
      const hdrText = n.data.isRoot ? "#FFFFFF" : "#191C1E";
      const rows = n.data.table.columns
        .map((c, ci) => {
          const ry = y + HEADER_HEIGHT + (ci + 1) * ROW_HEIGHT - 7;
          const tag = c.is_primary_key
            ? "PK"
            : c.foreign_key_table
            ? "FK"
            : c.data_type || "any";
          const color = c.is_primary_key
            ? "#0037B0"
            : c.foreign_key_table
            ? "#904D00"
            : "#434655";
          return `<text x="${x + 12}" y="${ry}" font-family="monospace" font-size="11" fill="#191C1E">${xmlEscape(c.name)}</text><text x="${x + NODE_WIDTH - 12}" y="${ry}" font-family="monospace" font-size="10" text-anchor="end" fill="${color}">${xmlEscape(tag)}</text>`;
        })
        .join("");
      return `<rect x="${x}" y="${y}" width="${NODE_WIDTH}" height="${h}" rx="8" fill="#FFFFFF" stroke="#C4C5D7" /><rect x="${x}" y="${y}" width="${NODE_WIDTH}" height="${HEADER_HEIGHT}" rx="8" fill="${hdrFill}" /><text x="${x + 12}" y="${y + 21}" font-family="monospace" font-size="12" font-weight="bold" fill="${hdrText}">${xmlEscape(n.data.table.name)}</text>${rows}`;
    })
    .join("");

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}" style="background:#F2F4F6"><defs><marker id="arrow" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="#0037B0" /></marker></defs>${edgePaths}${cards}</svg>`;
}

export function ErdSqlMakerView({ t, schema, onOpenInEditor }: ErdSqlMakerViewProps) {
  const tables = useMemo(() => {
    if (!schema?.tables.length) return DEMO_TABLES;
    if (schema.database) {
      const scoped = schema.tables.filter((tbl) => tbl.schema === schema.database);
      if (scoped.length > 0) return scoped;
    }
    return schema.tables;
  }, [schema]);
  const fkCount = useMemo(
    () =>
      tables.reduce(
        (sum, tbl) => sum + tbl.columns.filter((c) => c.foreign_key_table).length,
        0
      ),
    [tables]
  );

  const [direction, setDirection] = useState<LayoutDirection>("LR");
  const initial = useMemo(() => layoutWithDagre(tables, "LR"), [tables]);
  const [nodes, setNodes, onNodesChange] = useNodesState<ErdNode>(initial.nodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>(initial.edges);

  useEffect(() => {
    const next = layoutWithDagre(tables, direction);
    setNodes(next.nodes);
    setEdges(next.edges);
  }, [tables, direction, setNodes, setEdges]);

  const applyLayout = (dir: LayoutDirection) => {
    setDirection(dir);
    const next = layoutWithDagre(tables, dir);
    setNodes(next.nodes);
    setEdges(next.edges);
  };

  // Visual SQL Maker state
  const [mode, setMode] = useState<SqlMode>("select");
  const [baseTable, setBaseTable] = useState(tables[0]?.name ?? "users");
  const [selectedCols, setSelectedCols] = useState<string[]>([
    `${tables[0]?.name ?? "users"}.${tables[0]?.columns[0]?.name ?? "id"}`,
  ]);
  const [joinEnabled, setJoinEnabled] = useState(tables.length > 1);
  const [joinType, setJoinType] = useState<"INNER JOIN" | "LEFT JOIN">("INNER JOIN");
  const [joinTable, setJoinTable] = useState(tables[1]?.name ?? "invoices");
  const [joinOn, setJoinOn] = useState("");
  const [whereExpr, setWhereExpr] = useState("");
  const [groupBy, setGroupBy] = useState("");
  const [orderBy, setOrderBy] = useState("");
  const [limitVal, setLimitVal] = useState("50");

  const [createTableName, setCreateTableName] = useState("audit_logs");
  const [createCols, setCreateCols] = useState<CreateColumnDraft[]>([
    { id: 1, name: "id", dataType: "UUID", primaryKey: true, notNull: true },
    { id: 2, name: "action", dataType: "VARCHAR(120)", primaryKey: false, notNull: true },
  ]);
  const [nextColId, setNextColId] = useState(3);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    const first = tables[0];
    const second = tables[1];
    if (first && !tables.some((tbl) => tbl.name === baseTable)) {
      setBaseTable(first.name);
      setSelectedCols(first.columns.slice(0, 2).map((c) => `${first.name}.${c.name}`));
    }
    if (second && !tables.some((tbl) => tbl.name === joinTable)) {
      setJoinTable(second.name);
    }
    if (!joinOn && second) {
      const fk = second.columns.find((c) => c.foreign_key_table);
      setJoinOn(
        fk
          ? `${fk.foreign_key_table}.${fk.foreign_key_column ?? "id"} = ${second.name}.${fk.name}`
          : `${first?.name ?? "users"}.id = ${second.name}.user_id`
      );
    }
  }, [tables, baseTable, joinTable, joinOn]);

  const generatedSql = useMemo(() => {
    if (mode === "create") {
      const name = createTableName.trim() || "new_table";
      const lines = createCols
        .filter((c) => c.name.trim())
        .map((c) => {
          const parts = [`  ${c.name.trim()} ${c.dataType.trim() || "TEXT"}`];
          if (c.primaryKey) parts.push("PRIMARY KEY");
          if (c.notNull) parts.push("NOT NULL");
          return parts.join(" ");
        });
      return `CREATE TABLE ${name} (\n${lines.join(",\n")}\n);`;
    }

    const cols = selectedCols.length ? selectedCols.join(", ") : "*";
    const lines = [`SELECT ${cols}`, `FROM ${baseTable || tables[0]?.name || "users"}`];
    if (joinEnabled && joinTable.trim() && joinOn.trim()) {
      lines.push(`${joinType} ${joinTable.trim()} ON ${joinOn.trim()}`);
    }
    if (whereExpr.trim()) lines.push(`WHERE ${whereExpr.trim()}`);
    if (groupBy.trim()) lines.push(`GROUP BY ${groupBy.trim()}`);
    if (orderBy.trim()) lines.push(`ORDER BY ${orderBy.trim()}`);
    if (limitVal.trim()) lines.push(`LIMIT ${limitVal.trim()}`);
    return `${lines.join("\n")};`;
  }, [
    mode,
    createTableName,
    createCols,
    selectedCols,
    baseTable,
    tables,
    joinEnabled,
    joinType,
    joinTable,
    joinOn,
    whereExpr,
    groupBy,
    orderBy,
    limitVal,
  ]);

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
    const svg = buildErdSvg(nodes, edges);
    downloadBlob(new Blob([svg], { type: "image/svg+xml" }), "omnidb-erd.svg");
  };

  const handleExportPng = () => {
    const svg = buildErdSvg(nodes, edges);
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

  const candidateCols = tables.flatMap((tbl) =>
    tbl.columns.slice(0, 4).map((c) => `${tbl.name}.${c.name}`)
  );

  return (
    <div className="flex flex-col gap-4 p-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => applyLayout("LR")}
            className={`inline-flex items-center gap-1.5 rounded-md px-3.5 py-2 text-[13px] font-semibold ${
              direction === "LR"
                ? "bg-omni-primary text-omni-on-primary hover:bg-omni-primary-hover"
                : "border border-omni-outline-variant bg-omni-surface-lowest text-omni-on-surface hover:bg-omni-surface-low"
            }`}
          >
            <Wand2 className="h-4 w-4" />
            {t.erd.layoutLr}
          </button>
          <button
            type="button"
            onClick={() => applyLayout("TB")}
            className={`inline-flex items-center gap-1.5 rounded-md px-3.5 py-2 text-[13px] font-semibold ${
              direction === "TB"
                ? "bg-omni-primary text-omni-on-primary hover:bg-omni-primary-hover"
                : "border border-omni-outline-variant bg-omni-surface-lowest text-omni-on-surface hover:bg-omni-surface-low"
            }`}
          >
            <Wand2 className="h-4 w-4" />
            {t.erd.layoutTb}
          </button>
          <button
            type="button"
            onClick={handleExportSvg}
            className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3.5 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-low"
          >
            {t.erd.exportSvg}
          </button>
          <button
            type="button"
            onClick={handleExportPng}
            className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3.5 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-low"
          >
            {t.erd.exportPng}
          </button>
        </div>
        <span className="text-xs text-omni-on-surface-variant">
          {t.erd.stats(tables.length, fkCount)}
        </span>
      </div>

      {/* Interactive React Flow + Dagre ERD Canvas */}
      <section className="h-[380px] overflow-hidden rounded-lg border border-omni-outline-variant bg-omni-surface-low">
        <ReactFlow
          nodes={nodes}
          edges={edges}
          onNodesChange={onNodesChange}
          onEdgesChange={onEdgesChange}
          nodeTypes={NODE_TYPES}
          fitView
          fitViewOptions={{ padding: 0.2 }}
          proOptions={{ hideAttribution: true }}
        >
          <Background gap={18} size={1} />
          <Controls />
          <MiniMap zoomable pannable className="!bg-omni-surface-lowest" />
        </ReactFlow>
      </section>

      {/* No-Code SQL Builder */}
      <section className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <div className="flex flex-col gap-3 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-4">
          <div className="flex items-center justify-between gap-2">
            <h3 className="font-headline text-[15px] font-semibold text-omni-on-surface">
              {t.erd.builderTitle}
            </h3>
            <div className="flex rounded-md border border-omni-outline-variant bg-omni-surface-low p-0.5 text-xs">
              <button
                type="button"
                onClick={() => setMode("select")}
                className={`rounded px-2.5 py-1 font-mono font-semibold ${
                  mode === "select"
                    ? "bg-omni-primary text-omni-on-primary"
                    : "text-omni-on-surface-variant hover:text-omni-on-surface"
                }`}
              >
                {t.erd.modeSelect}
              </button>
              <button
                type="button"
                onClick={() => setMode("create")}
                className={`rounded px-2.5 py-1 font-mono font-semibold ${
                  mode === "create"
                    ? "bg-omni-primary text-omni-on-primary"
                    : "text-omni-on-surface-variant hover:text-omni-on-surface"
                }`}
              >
                {t.erd.modeCreate}
              </button>
            </div>
          </div>

          {mode === "select" ? (
            <div className="flex flex-col gap-2.5 text-xs">
              <div className="flex items-center gap-2">
                <span className="w-20 shrink-0 font-mono font-semibold text-omni-primary">
                  FROM
                </span>
                <select
                  value={baseTable}
                  onChange={(e) => setBaseTable(e.target.value)}
                  className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                >
                  {tables.map((tbl) => (
                    <option key={tbl.name} value={tbl.name}>
                      {tbl.name}
                    </option>
                  ))}
                </select>
              </div>

              <div className="flex items-start gap-2">
                <span className="w-20 shrink-0 pt-1 font-mono font-semibold text-omni-primary">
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
                        className={`rounded-sm border px-2 py-1 font-mono text-[11px] transition-colors ${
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

              <div className="flex flex-wrap items-center gap-2">
                <span className="w-20 shrink-0 font-mono font-semibold text-omni-primary">
                  {t.erd.joinClause}
                </span>
                <label className="flex cursor-pointer items-center gap-1.5 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 font-mono text-xs text-omni-on-surface">
                  <input
                    type="checkbox"
                    checked={joinEnabled}
                    onChange={(e) => setJoinEnabled(e.target.checked)}
                  />
                  <span>{t.erd.includeJoin}</span>
                </label>
                {joinEnabled && (
                  <>
                    <select
                      value={joinType}
                      onChange={(e) =>
                        setJoinType(e.target.value as "INNER JOIN" | "LEFT JOIN")
                      }
                      className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                    >
                      <option value="INNER JOIN">INNER JOIN</option>
                      <option value="LEFT JOIN">LEFT JOIN</option>
                    </select>
                    <select
                      value={joinTable}
                      onChange={(e) => setJoinTable(e.target.value)}
                      className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                    >
                      {tables.map((tbl) => (
                        <option key={tbl.name} value={tbl.name}>
                          {tbl.name}
                        </option>
                      ))}
                    </select>
                    <input
                      type="text"
                      value={joinOn}
                      onChange={(e) => setJoinOn(e.target.value)}
                      placeholder="users.id = invoices.user_id"
                      className="min-w-[160px] flex-1 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                    />
                  </>
                )}
              </div>

              <div className="flex items-center gap-2">
                <span className="w-20 shrink-0 font-mono font-semibold text-omni-primary">
                  {t.erd.whereClause}
                </span>
                <input
                  type="text"
                  value={whereExpr}
                  onChange={(e) => setWhereExpr(e.target.value)}
                  placeholder="total_idr >= 1000000"
                  className="flex-1 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1.5 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                />
              </div>

              <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
                <input
                  type="text"
                  value={groupBy}
                  onChange={(e) => setGroupBy(e.target.value)}
                  placeholder={t.erd.groupByClause}
                  className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1.5 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                />
                <input
                  type="text"
                  value={orderBy}
                  onChange={(e) => setOrderBy(e.target.value)}
                  placeholder={t.erd.orderByClause}
                  className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1.5 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                />
                <input
                  type="text"
                  value={limitVal}
                  onChange={(e) => setLimitVal(e.target.value)}
                  placeholder={t.erd.limitClause}
                  className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1.5 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                />
              </div>
            </div>
          ) : (
            <div className="flex flex-col gap-2.5 text-xs">
              <div className="flex items-center gap-2">
                <span className="w-24 shrink-0 font-mono font-semibold text-omni-primary">
                  {t.erd.tableName}
                </span>
                <input
                  type="text"
                  value={createTableName}
                  onChange={(e) => setCreateTableName(e.target.value)}
                  className="flex-1 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1.5 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                />
                <button
                  type="button"
                  onClick={() => {
                    setCreateCols((prev) => [
                      ...prev,
                      {
                        id: nextColId,
                        name: "new_col",
                        dataType: "VARCHAR(255)",
                        primaryKey: false,
                        notNull: false,
                      },
                    ]);
                    setNextColId((id) => id + 1);
                  }}
                  className="inline-flex items-center gap-1 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2.5 py-1.5 font-semibold text-omni-on-surface hover:bg-omni-surface-container"
                >
                  <Plus className="h-3.5 w-3.5" />
                  {t.erd.addColumn}
                </button>
              </div>
              <div className="flex flex-col gap-1.5">
                {createCols.map((col) => (
                  <div key={col.id} className="flex flex-wrap items-center gap-2">
                    <input
                      type="text"
                      value={col.name}
                      onChange={(e) =>
                        setCreateCols((prev) =>
                          prev.map((c) =>
                            c.id === col.id ? { ...c, name: e.target.value } : c
                          )
                        )
                      }
                      className="w-32 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                    />
                    <input
                      type="text"
                      value={col.dataType}
                      onChange={(e) =>
                        setCreateCols((prev) =>
                          prev.map((c) =>
                            c.id === col.id ? { ...c, dataType: e.target.value } : c
                          )
                        )
                      }
                      className="w-32 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                    />
                    <label className="flex items-center gap-1 font-mono text-[11px]">
                      <input
                        type="checkbox"
                        checked={col.primaryKey}
                        onChange={(e) =>
                          setCreateCols((prev) =>
                            prev.map((c) =>
                              c.id === col.id
                                ? { ...c, primaryKey: e.target.checked }
                                : c
                            )
                          )
                        }
                      />
                      PK
                    </label>
                    <label className="flex items-center gap-1 font-mono text-[11px]">
                      <input
                        type="checkbox"
                        checked={col.notNull}
                        onChange={(e) =>
                          setCreateCols((prev) =>
                            prev.map((c) =>
                              c.id === col.id
                                ? { ...c, notNull: e.target.checked }
                                : c
                            )
                          )
                        }
                      />
                      NOT NULL
                    </label>
                    <button
                      type="button"
                      onClick={() =>
                        setCreateCols((prev) => prev.filter((c) => c.id !== col.id))
                      }
                      aria-label="Remove column"
                      className="rounded p-1 text-omni-on-surface-variant hover:text-omni-error"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}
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
