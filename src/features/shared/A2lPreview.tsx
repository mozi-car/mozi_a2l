import { useEffect, useState } from "react";

export const A2L_PREVIEW_LIMIT = 200_000;

interface A2lPreviewProps {
  title: string;
  content: string;
  onSave?: () => void;
  showSave?: boolean;
}

export default function A2lPreview({ title, content, onSave, showSave = false }: A2lPreviewProps) {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), 2000);
    return () => clearTimeout(timer);
  }, [copied]);

  const preview =
    content.length > A2L_PREVIEW_LIMIT
      ? `${content.slice(0, A2L_PREVIEW_LIMIT)}\n\n/* Preview truncated at ${A2L_PREVIEW_LIMIT.toLocaleString()} characters. Use Save A2L for the full file (${content.length.toLocaleString()} characters). */`
      : content;

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(content);
      setCopied(true);
    } catch {
      const textarea = document.createElement("textarea");
      textarea.value = content;
      document.body.appendChild(textarea);
      textarea.select();
      document.execCommand("copy");
      document.body.removeChild(textarea);
      setCopied(true);
    }
  };

  return (
    <div className="a2l-preview">
      <div className="preview-header">
        <h2>{title}</h2>
        <div className="btn-row">
          {showSave && onSave && (
            <button className="btn btn-primary" onClick={onSave}>
              💾 Save A2L
            </button>
          )}
          <button className="btn btn-secondary" onClick={handleCopy}>
            {copied ? "✓ Copied!" : "📋 Copy"}
          </button>
        </div>
      </div>
      {content.length > A2L_PREVIEW_LIMIT && (
        <p className="preview-note">Preview is truncated for GUI performance. Save A2L writes the full output.</p>
      )}
      <pre className="a2l-output">{preview}</pre>
    </div>
  );
}
