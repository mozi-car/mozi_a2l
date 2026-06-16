import type { A2lElementType, ElfImportStats, SymbolRecord } from "../types";
import DashboardView from "../features/elf/DashboardView";
import ElfParserView from "../features/elf/ElfParserView";
import SymbolDatabaseView from "../features/symbols/SymbolDatabaseView";
import BaseA2lView from "../features/a2l/BaseA2lView";
import A2lMergeView from "../features/a2l/A2lMergeView";
import A2lCheckView from "../features/a2l/A2lCheckView";
import AddressUpdateView from "../features/address/AddressUpdateView";
import HeaderBuilderView from "../features/header/HeaderBuilderView";
import LogsView from "../features/logs/LogsView";
import type { SelectedInfo } from "../features/shared/viewTypes";
import "../styles/MainContent.css";

export type { SelectedInfo } from "../features/shared/viewTypes";

interface MainContentProps {
  activeView: string;
  elfLoaded: boolean;
  elfPath: string;
  elfImportStats: ElfImportStats | null;
  onLoadElf: () => void;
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
  a2lOutput: string;
  projectName: string;
  moduleName: string;
  onProjectNameChange: (value: string) => void;
  onModuleNameChange: (value: string) => void;
  onGenerateA2l: () => void;
  onSaveA2l: () => void;
  onParseA2l: () => void;
  projects: string[];
  mergeFiles: string[];
  mergeOverwrite: boolean;
  onAddMergeFiles: () => void;
  onRemoveMergeFile: (path: string) => void;
  onMoveMergeFile: (path: string, direction: -1 | 1) => void;
  onClearMergeFiles: () => void;
  onMergeOverwriteChange: (value: boolean) => void;
  onRefreshProjects: () => void;
  onMergeA2l: () => void;
  addressA2lPath: string;
  addressElfPath: string;
  addressUpdateMode: string;
  onSelectAddressA2l: () => void;
  onSelectAddressElf: () => void;
  onAddressUpdateModeChange: (value: string) => void;
  onRunAddressUpdate: () => void;
  headerAmlPath: string;
  headerIfDataPath: string;
  headerTargetTool: string;
  onSelectHeaderAml: () => void;
  onSelectHeaderIfData: () => void;
  onHeaderTargetToolChange: (value: string) => void;
  onBuildHeader: () => void;
  onClearDatabase: () => void;
  isElfLoading: boolean;
  isTaskRunning: boolean;
  elfProgress: number;
  elfProgressMessage: string;
  logPath: string;
}

export default function MainContent(props: MainContentProps) {
  const selectedCount = props.selectedIds.size;

  const views: Record<string, () => React.ReactNode> = {
    dashboard: () => (
      <DashboardView
        symbols={props.symbols}
        selectedIds={props.selectedIds}
        projects={props.projects}
        elfLoaded={props.elfLoaded}
        elfPath={props.elfPath}
        elfImportStats={props.elfImportStats}
        logPath={props.logPath}
        onLoadElf={props.onLoadElf}
        onClearDatabase={props.onClearDatabase}
      />
    ),
    elf: () => (
      <ElfParserView
        elfLoaded={props.elfLoaded}
        elfPath={props.elfPath}
        elfImportStats={props.elfImportStats}
        isElfLoading={props.isElfLoading}
        isTaskRunning={props.isTaskRunning}
        elfProgress={props.elfProgress}
        elfProgressMessage={props.elfProgressMessage}
        logPath={props.logPath}
        onLoadElf={props.onLoadElf}
      />
    ),
    database: () => (
      <SymbolDatabaseView
        symbols={props.symbols}
        symbolTotal={props.symbolTotal}
        symbolOffset={props.symbolOffset}
        symbolPageSize={props.symbolPageSize}
        selectedIds={props.selectedIds}
        selectedInfo={props.selectedInfo}
        nameFilter={props.nameFilter}
        sectionFilter={props.sectionFilter}
        onNameFilterChange={props.onNameFilterChange}
        onSectionFilterChange={props.onSectionFilterChange}
        onRefreshSymbols={props.onRefreshSymbols}
        onPageChange={props.onPageChange}
        onPageSizeChange={props.onPageSizeChange}
        onSelectSymbol={props.onSelectSymbol}
        onDeselectSymbol={props.onDeselectSymbol}
        onSelectAll={props.onSelectAll}
        onDeselectAll={props.onDeselectAll}
        onUpdateSymbol={props.onUpdateSymbol}
      />
    ),
    a2l: () => (
      <BaseA2lView
        selectedCount={selectedCount}
        a2lOutput={props.a2lOutput}
        projectName={props.projectName}
        moduleName={props.moduleName}
        onProjectNameChange={props.onProjectNameChange}
        onModuleNameChange={props.onModuleNameChange}
        onGenerateA2l={props.onGenerateA2l}
        onSaveA2l={props.onSaveA2l}
        onParseA2l={props.onParseA2l}
      />
    ),
    merge: () => (
      <A2lMergeView
        projects={props.projects}
        mergeFiles={props.mergeFiles}
        mergeOverwrite={props.mergeOverwrite}
        a2lOutput={props.a2lOutput}
        onAddMergeFiles={props.onAddMergeFiles}
        onRemoveMergeFile={props.onRemoveMergeFile}
        onMoveMergeFile={props.onMoveMergeFile}
        onClearMergeFiles={props.onClearMergeFiles}
        onMergeOverwriteChange={props.onMergeOverwriteChange}
        onRefreshProjects={props.onRefreshProjects}
        onMergeA2l={props.onMergeA2l}
      />
    ),
    "a2l-check": () => <A2lCheckView />,
    "address-update": () => (
      <AddressUpdateView
        addressA2lPath={props.addressA2lPath}
        addressElfPath={props.addressElfPath}
        addressUpdateMode={props.addressUpdateMode}
        onSelectAddressA2l={props.onSelectAddressA2l}
        onSelectAddressElf={props.onSelectAddressElf}
        onAddressUpdateModeChange={props.onAddressUpdateModeChange}
        onRunAddressUpdate={props.onRunAddressUpdate}
      />
    ),
    "header-builder": () => (
      <HeaderBuilderView
        headerAmlPath={props.headerAmlPath}
        headerIfDataPath={props.headerIfDataPath}
        headerTargetTool={props.headerTargetTool}
        onSelectHeaderAml={props.onSelectHeaderAml}
        onSelectHeaderIfData={props.onSelectHeaderIfData}
        onHeaderTargetToolChange={props.onHeaderTargetToolChange}
        onBuildHeader={props.onBuildHeader}
      />
    ),
    logs: () => (
      <LogsView
        logPath={props.logPath}
        isTaskRunning={props.isTaskRunning}
        elfProgress={props.elfProgress}
        elfProgressMessage={props.elfProgressMessage}
      />
    ),
  };

  return <main className="main-content">{(views[props.activeView] || views.dashboard)()}</main>;
}
