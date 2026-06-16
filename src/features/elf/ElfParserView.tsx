import type { ElfImportStats } from "../../types";
import ProgressCard from "../shared/ProgressCard";

interface ElfParserViewProps {
  elfLoaded: boolean;
  elfPath: string;
  elfImportStats: ElfImportStats | null;
  isElfLoading: boolean;
  isTaskRunning: boolean;
  elfProgress: number;
  elfProgressMessage: string;
  logPath: string;
  onLoadElf: () => void;
}

export default function ElfParserView({
  elfLoaded,
  elfPath,
  elfImportStats,
  isElfLoading,
  isTaskRunning,
  elfProgress,
  elfProgressMessage,
  logPath,
  onLoadElf,
}: ElfParserViewProps) {
  return (
    <div className="view-elf">
      <h1>ELF Parser</h1>
      <p>Load an ELF file to extract symbols from .rodata, .data, and .bss sections.</p>
      {(isElfLoading || isTaskRunning) && (
        <ProgressCard message={elfProgressMessage || "Working..."} percent={elfProgress} />
      )}
      {!elfLoaded ? (
        <div className="elf-empty">
          <button className="btn btn-primary btn-large" onClick={onLoadElf}>
            📂 Select ELF File
          </button>
        </div>
      ) : (
        <div className="elf-loaded">
          <p className="elf-path-info">Loaded: <code>{elfPath}</code></p>
          <button className="btn btn-secondary" onClick={onLoadElf}>
            Load Different File
          </button>
        </div>
      )}
      {elfImportStats && (
        <div className="import-summary">
          <span>Imported: <strong>{elfImportStats.imported}</strong></span>
          <span>Raw: <strong>{elfImportStats.raw_symbols}</strong></span>
          <span>DWARF typed: <strong>{elfImportStats.dwarf_typed}</strong></span>
          <span>addr=0 filtered: <strong>{elfImportStats.filtered_zero_address}</strong></span>
          <span>size=0 filtered: <strong>{elfImportStats.filtered_zero_size}</strong></span>
          <span>non-data filtered: <strong>{elfImportStats.filtered_non_data_section}</strong></span>
        </div>
      )}
      {logPath && (
        <p className="log-path-info">Log file: <code>{logPath}</code></p>
      )}
    </div>
  );
}
