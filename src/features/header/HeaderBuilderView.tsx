interface HeaderBuilderViewProps {
  headerAmlPath: string;
  headerIfDataPath: string;
  headerTargetTool: string;
  onSelectHeaderAml: () => void;
  onSelectHeaderIfData: () => void;
  onHeaderTargetToolChange: (value: string) => void;
  onBuildHeader: () => void;
}

export default function HeaderBuilderView({
  headerAmlPath,
  headerIfDataPath,
  headerTargetTool,
  onSelectHeaderAml,
  onSelectHeaderIfData,
  onHeaderTargetToolChange,
  onBuildHeader,
}: HeaderBuilderViewProps) {
  return (
    <div className="view-header-builder">
      <div className="view-header">
        <div>
          <h1>A2L Header Builder</h1>
          <p>Combine AML and IF_DATA snippets into an ASAP header for INCA or CANape.</p>
        </div>
      </div>
      <div className="tool-card">
        <div className="form-row">
          <label>
            AML / A2ML File
            <div className="path-picker">
              <input className="text-input" value={headerAmlPath} readOnly placeholder="Select AML/A2ML..." />
              <button className="btn btn-secondary" onClick={onSelectHeaderAml}>Browse</button>
            </div>
          </label>
          <label>
            IF_DATA File
            <div className="path-picker">
              <input className="text-input" value={headerIfDataPath} readOnly placeholder="Select IF_DATA..." />
              <button className="btn btn-secondary" onClick={onSelectHeaderIfData}>Browse</button>
            </div>
          </label>
        </div>
        <label>
          Target Tool
          <select
            className="select-input"
            value={headerTargetTool}
            onChange={(event) => onHeaderTargetToolChange(event.target.value)}
          >
            <option value="INCA">INCA / ETAS</option>
            <option value="CANAPE">CANape / Vector</option>
          </select>
        </label>
        <div className="btn-row">
          <button className="btn btn-primary" onClick={onBuildHeader} disabled={!headerAmlPath || !headerIfDataPath}>
            ▣ Build ASAP Header
          </button>
        </div>
      </div>
    </div>
  );
}
