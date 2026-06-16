import A2lPreview from "../shared/A2lPreview";

interface BaseA2lViewProps {
  selectedCount: number;
  a2lOutput: string;
  projectName: string;
  moduleName: string;
  onProjectNameChange: (value: string) => void;
  onModuleNameChange: (value: string) => void;
  onGenerateA2l: () => void;
  onSaveA2l: () => void;
  onParseA2l: () => void;
}

export default function BaseA2lView({
  selectedCount,
  a2lOutput,
  projectName,
  moduleName,
  onProjectNameChange,
  onModuleNameChange,
  onGenerateA2l,
  onSaveA2l,
  onParseA2l,
}: BaseA2lViewProps) {
  return (
    <div className="view-a2l">
      <div className="view-header">
        <div>
          <h1>A2L Generator</h1>
          <p>Generate ASAP2 (A2L 1.7.1) files from selected symbols.</p>
        </div>
        <span className="badge badge-selected">{selectedCount} selected</span>
      </div>

      <div className="a2l-config">
        <div className="form-row">
          <label>
            Project Name
            <input
              type="text"
              className="text-input"
              value={projectName}
              onChange={(event) => onProjectNameChange(event.target.value)}
            />
          </label>
          <label>
            Module Name
            <input
              type="text"
              className="text-input"
              value={moduleName}
              onChange={(event) => onModuleNameChange(event.target.value)}
            />
          </label>
        </div>
        <div className="btn-row">
          <button className="btn btn-primary" onClick={onGenerateA2l} disabled={selectedCount === 0}>
            ⚙️ Generate A2L
          </button>
          <button className="btn btn-secondary" onClick={onSaveA2l} disabled={!a2lOutput && selectedCount === 0}>
            💾 Save A2L
          </button>
          <button className="btn btn-secondary" onClick={onParseA2l}>
            📄 Parse A2L File
          </button>
        </div>
      </div>

      {a2lOutput && (
        <A2lPreview title="Output Preview" content={a2lOutput} onSave={onSaveA2l} showSave />
      )}
    </div>
  );
}
