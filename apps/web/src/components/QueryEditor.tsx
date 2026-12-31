import Editor from "@monaco-editor/react";

interface QueryEditorProps {
  query: string;
  language: "sql" | "json";
  theme: "light" | "dark";
  fileName: string;
  subtitle: string;
  onChange: (value: string) => void;
  onRun: () => void;
}

export function QueryEditor({
  query,
  language,
  theme,
  fileName,
  subtitle,
  onChange,
  onRun,
}: QueryEditorProps) {
  return (
    <section
      aria-label="Query editor"
      className="overflow-hidden rounded-lg border border-omni-outline-variant bg-omni-surface-lowest"
    >
      <div className="flex items-center justify-between border-b border-omni-outline-variant bg-omni-surface-low px-4 py-2">
        <span className="font-mono text-xs font-medium text-omni-on-surface-variant">
          {fileName}
        </span>
        <span className="text-xs text-omni-on-surface-variant">{subtitle}</span>
      </div>
      <div className="h-44">
        <Editor
          height="100%"
          language={language}
          theme={theme === "dark" ? "vs-dark" : "light"}
          value={query}
          onChange={(val) => onChange(val ?? "")}
          onMount={(editor, monaco) => {
            editor.addCommand(
              monaco.KeyMod.CtrlCmd | monaco.KeyCode.Enter,
              () => onRun()
            );
          }}
          options={{
            minimap: { enabled: false },
            fontSize: 13,
            lineHeight: 20,
            scrollBeyondLastLine: false,
            automaticLayout: true,
            padding: { top: 8, bottom: 8 },
          }}
        />
      </div>
    </section>
  );
}
