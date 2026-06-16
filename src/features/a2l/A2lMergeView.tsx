import A2lPreview from "../shared/A2lPreview";

interface A2lMergeViewProps {
  projects: string[];
  mergeFiles: string[];
  mergeOverwrite: boolean;
  a2lOutput: string;
  onAddMergeFiles: () => void;
  onRemoveMergeFile: (path: string) => void;
  onMoveMergeFile: (path: string, direction: -1 | 1) => void;
  onClearMergeFiles: () => void;
  onMergeOverwriteChange: (value: boolean) => void;
  onRefreshProjects: () => void;
  onMergeA2l: () => void;
}

const basename = (path: string) => path.split(/[\\/]/).pop() || path;

export default function A2lMergeView({
  projects,
  mergeFiles,
  mergeOverwrite,
  a2lOutput,
  onAddMergeFiles,
  onRemoveMergeFile,
  onMoveMergeFile,
  onClearMergeFiles,
  onMergeOverwriteChange,
  onRefreshProjects,
  onMergeA2l,
}: A2lMergeViewProps) {
  return (
    <div className="view-merge">
      <div className="view-header">
        <div>
          <h1>A2L Operations</h1>
          <p>Add multiple A2L files, order them left-to-right, and merge into one output.</p>
        </div>
      </div>

      <div className="merge-config">
        <div className="section-toolbar">
          <div>
            <h2>Merge File List</h2>
            <p>Files are merged from top to bottom. Later files can overwrite duplicates.</p>
          </div>
          <div className="btn-row">
            <button className="btn btn-primary" onClick={onAddMergeFiles}>
              ＋ Add A2L Files
            </button>
            <button className="btn btn-secondary" onClick={onClearMergeFiles} disabled={mergeFiles.length === 0}>
              Clear
            </button>
          </div>
        </div>

        {mergeFiles.length === 0 ? (
          <div className="empty-inline">No A2L files selected. Add at least two files to merge.</div>
        ) : (
          <ul className="file-list">
            {mergeFiles.map((path, index) => (
              <li key={path} className="file-list-item">
                <span className="file-index">{index + 1}</span>
                <div className="file-main">
                  <strong>{basename(path)}</strong>
                  <code>{path}</code>
                </div>
                <div className="btn-row">
                  <button className="btn btn-ghost" onClick={() => onMoveMergeFile(path, -1)} disabled={index === 0}>
                    ↑
                  </button>
                  <button
                    className="btn btn-ghost"
                    onClick={() => onMoveMergeFile(path, 1)}
                    disabled={index === mergeFiles.length - 1}
                  >
                    ↓
                  </button>
                  <button className="btn btn-secondary" onClick={() => onRemoveMergeFile(path)}>
                    Remove
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}

        <label className="checkbox-label">
          <input
            type="checkbox"
            checked={mergeOverwrite}
            onChange={(event) => onMergeOverwriteChange(event.target.checked)}
          />
          Overwrite duplicates
        </label>
        <div className="btn-row">
          <button className="btn btn-primary" onClick={onMergeA2l} disabled={mergeFiles.length < 2}>
            🔀 Merge Files
          </button>
          <button className="btn btn-secondary" onClick={onRefreshProjects}>
            🔄 Refresh Stored Projects
          </button>
        </div>
      </div>

      {projects.length > 0 && (
        <div className="project-list">
          <h2>Stored Parsed Projects</h2>
          <p>Legacy parsed projects are still cached for troubleshooting and compatibility.</p>
          <ul>
            {projects.map((project) => (
              <li key={project}>
                <code>{project}</code>
              </li>
            ))}
          </ul>
        </div>
      )}

      {a2lOutput && <A2lPreview title="Merged Output" content={a2lOutput} />}
    </div>
  );
}
