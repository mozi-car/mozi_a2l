import type { ElfImportStats, SymbolRecord } from "../../types";

interface DashboardViewProps {
  symbols: SymbolRecord[];
  selectedIds: Set<number>;
  projects: string[];
  elfLoaded: boolean;
  elfPath: string;
  elfImportStats: ElfImportStats | null;
  logPath: string;
  onLoadElf: () => void;
  onClearDatabase: () => void;
}

export default function DashboardView({
  symbols,
  selectedIds,
  projects,
  elfLoaded,
  elfPath,
  elfImportStats,
  logPath,
  onLoadElf,
  onClearDatabase,
}: DashboardViewProps) {
  return (
    <div className="view-dashboard">
      <h1>Dashboard</h1>
      <p>Load an ELF file to extract symbols and generate A2L files for ECU calibration.</p>
      <div className="dashboard-stats">
        <div className="stat-card">
          <span className="stat-value">{symbols.length}</span>
          <span className="stat-label">Symbols Loaded</span>
        </div>
        <div className="stat-card">
          <span className="stat-value">{selectedIds.size}</span>
          <span className="stat-label">Selected</span>
        </div>
        <div className="stat-card">
          <span className="stat-value">{projects.length}</span>
          <span className="stat-label">Projects</span>
        </div>
      </div>
      <div className="dashboard-actions">
        <button className="btn btn-primary" onClick={onLoadElf}>
          📂 Load ELF File
        </button>
        <button className="btn btn-secondary" onClick={onClearDatabase}>
          🗑 Clear Database
        </button>
      </div>
      {elfLoaded && elfPath && (
        <p className="elf-path-info">Loaded: <code>{elfPath}</code></p>
      )}
      {elfImportStats && (
        <div className="import-summary">
          <span>Imported valid data symbols: <strong>{elfImportStats.imported}</strong></span>
          <span>Raw symbols: <strong>{elfImportStats.raw_symbols}</strong></span>
          <span>DWARF typed: <strong>{elfImportStats.dwarf_typed}</strong></span>
          <span>Filtered addr=0: <strong>{elfImportStats.filtered_zero_address}</strong></span>
          <span>Filtered size=0: <strong>{elfImportStats.filtered_zero_size}</strong></span>
          <span>Filtered non-data section: <strong>{elfImportStats.filtered_non_data_section}</strong></span>
        </div>
      )}
      {logPath && (
        <p className="log-path-info">Log: <code>{logPath}</code></p>
      )}
    </div>
  );
}
