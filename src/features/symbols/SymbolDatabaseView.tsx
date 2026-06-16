import type { A2lElementType, SymbolRecord } from "../../types";
import type { SelectedInfo } from "../shared/viewTypes";

interface SymbolDatabaseViewProps {
  symbols: SymbolRecord[];
  symbolTotal: number;
  symbolOffset: number;
  symbolPageSize: number;
  selectedIds: Set<number>;
  selectedInfo: Record<number, SelectedInfo>;
  nameFilter: string;
  sectionFilter: string;
  onNameFilterChange: (value: string) => void;
  onSectionFilterChange: (value: string) => void;
  onRefreshSymbols: () => void;
  onPageChange: (offset: number) => void;
  onPageSizeChange: (pageSize: number) => void;
  onSelectSymbol: (id: number, type: A2lElementType) => void;
  onDeselectSymbol: (id: number) => void;
  onSelectAll: () => void;
  onDeselectAll: () => void;
  onUpdateSymbol: (id: number, field: string, value: string) => void;
}

export default function SymbolDatabaseView({
  symbols,
  symbolTotal,
  symbolOffset,
  symbolPageSize,
  selectedIds,
  selectedInfo,
  nameFilter,
  sectionFilter,
  onNameFilterChange,
  onSectionFilterChange,
  onRefreshSymbols,
  onPageChange,
  onPageSizeChange,
  onSelectSymbol,
  onDeselectSymbol,
  onSelectAll,
  onDeselectAll,
  onUpdateSymbol,
}: SymbolDatabaseViewProps) {
  const uniqueSections = [...new Set(symbols.map((symbol) => symbol.section))];
  const pageStart = symbolTotal === 0 ? 0 : symbolOffset + 1;
  const pageEnd = Math.min(symbolOffset + symbols.length, symbolTotal);
  const canPageBack = symbolOffset > 0;
  const canPageForward = symbolOffset + symbolPageSize < symbolTotal;

  return (

    <div className="view-database">
      <div className="view-header">
        <div>
          <h1>Symbol Database</h1>
          <p>Browse, filter, and select symbols for A2L generation.</p>
        </div>
        <div className="header-actions">
          <span className="badge">{symbolTotal} symbols</span>
          <span className="badge badge-selected">{selectedIds.size} selected</span>
        </div>
      </div>

      {symbols.length === 0 && symbolTotal === 0 && !nameFilter && !sectionFilter ? (
        <div className="empty-state">
          <p>No symbols loaded. Go to <strong>ELF Parser</strong> to load an ELF file.</p>
        </div>
      ) : (
        <>
          {/* Filter bar */}
          <div className="filter-bar">
            <input
              type="text"
              className="text-input"
              placeholder="Search name / type / section / address..."
              value={nameFilter}
              onChange={(e) => onNameFilterChange(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && onRefreshSymbols()}
            />
            <select
              className="select-input"
              value={sectionFilter}
              onChange={(e) => onSectionFilterChange(e.target.value)}
            >
              <option value="">All Sections</option>
              {uniqueSections.map((s) => (
                <option key={s} value={s}>{s}</option>
              ))}
            </select>
            <button className="btn btn-secondary" onClick={onRefreshSymbols}>
              🔄 Refresh
            </button>
            <button className="btn btn-secondary" onClick={onSelectAll}>
              Select All
            </button>
            <button className="btn btn-secondary" onClick={onDeselectAll}>
              Deselect All
            </button>
          </div>

          <div className="pager-bar">
            <span>
              Showing <strong>{pageStart}</strong>–<strong>{pageEnd}</strong> of{" "}
              <strong>{symbolTotal}</strong>
            </span>
            <div className="pager-actions">
              <select
                className="select-input page-size-select"
                value={symbolPageSize}
                onChange={(event) => onPageSizeChange(Number(event.target.value))}
              >
                <option value={100}>100 / page</option>
                <option value={200}>200 / page</option>
                <option value={500}>500 / page</option>
                <option value={1000}>1000 / page</option>
              </select>
              <button
                className="btn btn-secondary btn-small"
                disabled={!canPageBack}
                onClick={() => onPageChange(Math.max(0, symbolOffset - symbolPageSize))}
              >
                Prev
              </button>
              <button
                className="btn btn-secondary btn-small"
                disabled={!canPageForward}
                onClick={() => onPageChange(symbolOffset + symbolPageSize)}
              >
                Next
              </button>
            </div>
          </div>

          {/* Symbol table */}
          <div className="table-scroll">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Name</th>
                  <th>Address</th>
                  <th>Size</th>
                  <th>Type</th>
                  <th>Section</th>
                  <th>A2L Element</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {symbols.map((sym) => {
                  const isSelected = selectedIds.has(sym.id);
                  const info = selectedInfo[sym.id];
                  return (
                    <tr key={sym.id} className={isSelected ? "row-selected" : ""}>
                      <td className="mono name-cell">{sym.name}</td>
                      <td className="mono addr-cell">0x{sym.address.toString(16).toUpperCase().padStart(8, "0")}</td>
                      <td className="num-cell">{sym.size}</td>
                      <td>{sym.type_name}</td>
                      <td><code>{sym.section}</code></td>
                      <td>
                        {isSelected && info ? (
                          <span className="badge badge-type">{info.elementType}</span>
                        ) : "—"}
                      </td>
                      <td className="actions-cell">
                        {!isSelected ? (
                          <div className="btn-group">
                            <button
                              className="btn btn-small btn-measurement"
                              title="Add as Measurement"
                              onClick={() => onSelectSymbol(sym.id, "Measurement")}
                            >
                              M
                            </button>
                            <button
                              className="btn btn-small btn-characteristic"
                              title="Add as Characteristic"
                              onClick={() => onSelectSymbol(sym.id, "Characteristic")}
                            >
                              C
                            </button>
                            <button
                              className="btn btn-small btn-axis"
                              title="Add as Axis Pts"
                              onClick={() => onSelectSymbol(sym.id, "AxisPts")}
                            >
                              A
                            </button>
                          </div>
                        ) : (
                          <button
                            className="btn btn-small btn-danger"
                            onClick={() => onDeselectSymbol(sym.id)}
                          >
                            ✕
                          </button>
                        )}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>

          {/* Selected symbols editor */}
          {selectedIds.size > 0 && (
            <div className="editor-section">
              <h2>Edit Selected Symbols</h2>
              <div className="table-scroll">
                <table className="data-table editor-table">
                  <thead>
                    <tr>
                      <th>Name</th>
                      <th>A2L Type</th>
                      <th>Conversion Method</th>
                      <th>Lower Limit</th>
                      <th>Upper Limit</th>
                    </tr>
                  </thead>
                  <tbody>
                    {symbols
                      .filter((s) => selectedIds.has(s.id))
                      .map((sym) => {
                        const info = selectedInfo[sym.id] || {
                          elementType: "Measurement",
                          conversionMethod: "",
                          lowerLimit: "",
                          upperLimit: "",
                        };
                        return (
                          <tr key={`edit-${sym.id}`}>
                            <td className="mono">{sym.name}</td>
                            <td>{info.elementType}</td>
                            <td>
                              <input
                                type="text"
                                className="table-input"
                                placeholder="NO_COMPU_METHOD"
                                value={info.conversionMethod}
                                onChange={(e) =>
                                  onUpdateSymbol(sym.id, "conversionMethod", e.target.value)
                                }
                              />
                            </td>
                            <td>
                              <input
                                type="text"
                                className="table-input"
                                placeholder="0.0"
                                value={info.lowerLimit}
                                onChange={(e) =>
                                  onUpdateSymbol(sym.id, "lowerLimit", e.target.value)
                                }
                              />
                            </td>
                            <td>
                              <input
                                type="text"
                                className="table-input"
                                placeholder="100.0"
                                value={info.upperLimit}
                                onChange={(e) =>
                                  onUpdateSymbol(sym.id, "upperLimit", e.target.value)
                                }
                              />
                            </td>
                          </tr>
                        );
                      })}
                  </tbody>
                </table>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}
