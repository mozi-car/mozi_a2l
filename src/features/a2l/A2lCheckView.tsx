export default function A2lCheckView() {
  return (
    <div className="view-a2l-tools">
      <div className="view-header">
        <div>
          <h1>A2L Check</h1>
          <p>Consistency checks are currently run after generation and merge. A standalone file check panel is tracked in AGENTS.md Phase 2.</p>
        </div>
      </div>
      <div className="empty-state">
        <p>Use <strong>A2L Operations → 多 A2L 合并</strong> for now; the output is checked with a2ltool automatically.</p>
      </div>
    </div>
  );
}
