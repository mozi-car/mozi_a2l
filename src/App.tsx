import { useState, useCallback, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import Sidebar from "./components/Sidebar";
import MainContent from "./components/MainContent";
import StatusBar from "./components/StatusBar";
import {
  type SymbolRecord,
  type A2lElementType,
  type SymbolPage,
  type ElfImportStats,
  type TaskProgress,
  type A2lFileResult,
} from "./types";
import "./styles/App.css";

interface SelectedInfo {
  elementType: string;
  conversionMethod: string;
  lowerLimit: string;
  upperLimit: string;
}

function App() {
  const [activeView, setActiveView] = useState<string>("dashboard");
  const [status, setStatus] = useState("Ready");
  const [statusType, setStatusType] = useState<"info" | "success" | "error">("info");
  const [logPath, setLogPath] = useState("");

  // ELF state
  const [elfLoaded, setElfLoaded] = useState(false);
  const [elfPath, setElfPath] = useState("");
  const [elfImportStats, setElfImportStats] = useState<ElfImportStats | null>(null);

  // Symbol state
  const [symbols, setSymbols] = useState<SymbolRecord[]>([]);
  const [symbolTotal, setSymbolTotal] = useState(0);
  const [symbolOffset, setSymbolOffset] = useState(0);
  const [symbolPageSize, setSymbolPageSize] = useState(200);
  const [selectedIds, setSelectedIds] = useState<Set<number>>(new Set());
  const [selectedInfo, setSelectedInfo] = useState<Record<number, SelectedInfo>>({});
  const [nameFilter, setNameFilter] = useState("");
  const [sectionFilter, setSectionFilter] = useState("");

  // A2L state
  const [a2lOutput, setA2lOutput] = useState("");
  const [a2lOutputIsPreview, setA2lOutputIsPreview] = useState(false);
  const [lastA2lPath, setLastA2lPath] = useState("");
  const [projectName, setProjectName] = useState("MyProject");
  const [moduleName, setModuleName] = useState("ECU");

  // Merge state
  const [mergeFiles, setMergeFiles] = useState<string[]>([]);
  const [mergeOverwrite, setMergeOverwrite] = useState(false);
  const [projects, setProjects] = useState<string[]>([]);

  // Address update state
  const [addressA2lPath, setAddressA2lPath] = useState("");
  const [addressElfPath, setAddressElfPath] = useState("");
  const [addressUpdateMode, setAddressUpdateMode] = useState("ADDRESSES_STRICT");

  // Header builder state
  const [headerAmlPath, setHeaderAmlPath] = useState("");
  const [headerIfDataPath, setHeaderIfDataPath] = useState("");
  const [headerTargetTool, setHeaderTargetTool] = useState("INCA");

  // File input ref
  const elfFileRef = useRef<HTMLInputElement>(null);
  const a2lFileRef = useRef<HTMLInputElement>(null);
  const [isElfLoading, setIsElfLoading] = useState(false);
  const [elfProgress, setElfProgress] = useState(0);
  const [elfProgressMessage, setElfProgressMessage] = useState("");
  const [isTaskRunning, setIsTaskRunning] = useState(false);

  const showStatus = useCallback((msg: string, type: "info" | "success" | "error" = "info") => {
    setStatus(msg);
    setStatusType(type);
  }, []);

  const logFrontend = useCallback(
    async (level: "info" | "error", message: string, context?: unknown) => {
      try {
        await invoke<void>("cmd_log_frontend_event", {
          level,
          message,
          context:
            context === undefined
              ? null
              : typeof context === "string"
                ? context
                : JSON.stringify(context),
        });
      } catch {
        // Logging must never break the UI flow.
      }
    },
    []
  );

  const reportError = useCallback(
    (message: string, error: unknown) => {
      const detail = error instanceof Error ? error.message : String(error);
      showStatus(`${message}: ${detail}`, "error");
      void logFrontend("error", message, detail);
    },
    [logFrontend, showStatus]
  );

  const loadSymbolPage = useCallback(
    async (nextOffset = symbolOffset, nextPageSize = symbolPageSize) => {
      const page = await invoke<SymbolPage>("cmd_query_symbols_page", {
        query: nameFilter || null,
        section: sectionFilter || null,
        offset: nextOffset,
        limit: nextPageSize,
      });
      setSymbols(page.rows);
      setSymbolTotal(page.total);
      setSymbolOffset(page.offset);
      setSymbolPageSize(page.limit);
    },
    [nameFilter, sectionFilter, symbolOffset, symbolPageSize]
  );

  useEffect(() => {
    invoke<string>("cmd_get_log_path")
      .then(setLogPath)
      .catch((error) => {
        void logFrontend("error", "failed to get log path", String(error));
      });
  }, [logFrontend]);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;

    listen<TaskProgress>("task-progress", (event) => {
      if (disposed) return;
      const progress = event.payload;
      setIsTaskRunning(progress.percent < 100);
      setElfProgress(progress.percent);
      setElfProgressMessage(progress.message);
      if (progress.percent >= 100) {
        setTimeout(() => {
          setIsTaskRunning(false);
          setElfProgress(0);
          setElfProgressMessage("");
        }, 700);
      }
    })
      .then((handler) => {
        unlisten = handler;
      })
      .catch((error) => {
        void logFrontend("error", "failed to listen task-progress", String(error));
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [logFrontend]);

  // ── ELF Loading ──────────────────────────────────────────────────────────
  const handleElfFileSelected = useCallback(
    async (e: React.ChangeEvent<HTMLInputElement>) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const filePath = (file as any).path || file.name;
      try {
        setIsElfLoading(true);
        setIsTaskRunning(true);
        setElfProgress(10);
        setElfProgressMessage("准备读取 ELF 文件");
        showStatus("Loading ELF file...", "info");

        const tauriPath = (file as any).path;
        let importStats: ElfImportStats;
        if (tauriPath) {
          setElfProgress(25);
          setElfProgressMessage("后端读取 ELF 文件");
          importStats = await invoke<ElfImportStats>("cmd_load_elf", { path: tauriPath });
        } else {
          setElfProgress(20);
          setElfProgressMessage("浏览器读取 ELF bytes");
          const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
          setElfProgress(45);
          setElfProgressMessage("导入 ELF 符号与 DWARF 类型");
          importStats = await invoke<ElfImportStats>("cmd_load_elf_bytes", { fileName: file.name, bytes });
        }

        setElfPath(filePath);
        setElfImportStats(importStats);
        setElfLoaded(true);
        setElfProgress(80);
        setElfProgressMessage("加载符号数据库第一页");
        const page = await invoke<SymbolPage>("cmd_query_symbols_page", {
          query: null,
          section: null,
          offset: 0,
          limit: symbolPageSize,
        });
        setSymbols(page.rows);
        setSymbolTotal(page.total);
        setSymbolOffset(page.offset);
        setSymbolPageSize(page.limit);
        setSelectedIds(new Set());
        setSelectedInfo({});
        setElfProgress(100);
        setElfProgressMessage("完成");
        showStatus(`Loaded ${importStats.imported} valid data symbols`, "success");
        void logFrontend("info", "ELF loaded", { file: file.name, ...importStats });
        setActiveView("database");
      } catch (err) {
        reportError("Error loading ELF", err);
      } finally {
        setTimeout(() => {
          setIsElfLoading(false);
          setIsTaskRunning(false);
          setElfProgress(0);
          setElfProgressMessage("");
        }, 500);
        e.target.value = "";
      }
    },
    [logFrontend, reportError, showStatus, symbolPageSize]
  );

  const handleLoadElf = useCallback(async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "ELF / executable files", extensions: ["elf", "out", "axf"] }],
      });
      if (typeof selected !== "string") {
        return;
      }

      setIsElfLoading(true);
      setIsTaskRunning(true);
      setElfProgress(10);
      setElfProgressMessage("后端读取 ELF 文件");
      showStatus("Loading ELF file...", "info");

      const importStats = await invoke<ElfImportStats>("cmd_load_elf", { path: selected });
      setElfPath(selected);
      setElfImportStats(importStats);
      setElfLoaded(true);
      setElfProgress(85);
      setElfProgressMessage("加载符号数据库第一页");

      const page = await invoke<SymbolPage>("cmd_query_symbols_page", {
        query: null,
        section: null,
        offset: 0,
        limit: symbolPageSize,
      });
      setSymbols(page.rows);
      setSymbolTotal(page.total);
      setSymbolOffset(page.offset);
      setSymbolPageSize(page.limit);
      setSelectedIds(new Set());
      setSelectedInfo({});
      setElfProgress(100);
      setElfProgressMessage("完成");
      showStatus(`Loaded ${importStats.imported} valid data symbols`, "success");
      void logFrontend("info", "ELF loaded", { file: selected, ...importStats });
      setActiveView("database");
    } catch (err) {
      reportError("Error loading ELF", err);
    } finally {
      setTimeout(() => {
        setIsElfLoading(false);
        setIsTaskRunning(false);
        setElfProgress(0);
        setElfProgressMessage("");
      }, 500);
    }
  }, [logFrontend, reportError, showStatus, symbolPageSize]);

  // ── Symbol Refresh ───────────────────────────────────────────────────────
  const handleRefreshSymbols = useCallback(async () => {
    try {
      await loadSymbolPage(0, symbolPageSize);
    } catch (e) {
      reportError("Error refreshing symbols", e);
    }
  }, [loadSymbolPage, reportError, symbolPageSize]);

  useEffect(() => {
    if (!elfLoaded && symbols.length === 0) return;
    const timer = setTimeout(() => {
      loadSymbolPage(0, symbolPageSize).catch((error) =>
        reportError("Error searching symbols", error)
      );
    }, 180);
    return () => clearTimeout(timer);
  }, [nameFilter, sectionFilter]);

  // ── Symbol Selection ─────────────────────────────────────────────────────
  const handleSelectSymbol = useCallback(
    async (id: number, elementType: A2lElementType) => {
      try {
        await invoke<void>("cmd_select_symbol", { id, elementType });
        setSelectedIds((prev) => new Set(prev).add(id));
        setSelectedInfo((prev) => ({
          ...prev,
          [id]: { elementType, conversionMethod: "", lowerLimit: "", upperLimit: "" },
        }));
      } catch (e) {
        reportError("Error selecting symbol", e);
      }
    },
    [reportError]
  );

  const handleDeselectSymbol = useCallback(
    async (id: number) => {
      try {
        await invoke<void>("cmd_deselect_symbol", { id });
        setSelectedIds((prev) => {
          const next = new Set(prev);
          next.delete(id);
          return next;
        });
        setSelectedInfo((prev) => {
          const next = { ...prev };
          delete next[id];
          return next;
        });
      } catch (e) {
        reportError("Error deselecting symbol", e);
      }
    },
    [reportError]
  );

  const handleSelectAll = useCallback(async () => {
    for (const sym of symbols) {
      if (!selectedIds.has(sym.id)) {
        await handleSelectSymbol(sym.id, sym.is_aggregate ? "Characteristic" : "Measurement");
      }
    }
  }, [symbols, selectedIds, handleSelectSymbol]);

  const handleDeselectAll = useCallback(async () => {
    for (const id of Array.from(selectedIds)) {
      await handleDeselectSymbol(id);
    }
  }, [selectedIds, handleDeselectSymbol]);

  // ── Symbol Metadata Update ───────────────────────────────────────────────
  const handleUpdateSymbol = useCallback(
    async (id: number, field: string, value: string) => {
      try {
        const info = selectedInfo[id] || {
          elementType: "Measurement",
          conversionMethod: "",
          lowerLimit: "",
          upperLimit: "",
        };
        if (field === "conversionMethod") info.conversionMethod = value;
        else if (field === "lowerLimit") info.lowerLimit = value;
        else if (field === "upperLimit") info.upperLimit = value;
        setSelectedInfo((prev) => ({ ...prev, [id]: info }));
        await invoke<void>("cmd_update_symbol", {
          id,
          conversionMethod: info.conversionMethod || null,
          lowerLimit: info.lowerLimit ? parseFloat(info.lowerLimit) : null,
          upperLimit: info.upperLimit ? parseFloat(info.upperLimit) : null,
        });
      } catch (e) {
        reportError("Error updating symbol", e);
      }
    },
    [reportError, selectedInfo]
  );

  // ── A2L Generation ───────────────────────────────────────────────────────
  const handleGenerateA2l = useCallback(async () => {
    if (selectedIds.size === 0) {
      showStatus("No symbols selected for A2L generation", "error");
      return;
    }
    try {
      setIsTaskRunning(true);
      setElfProgress(10);
      setElfProgressMessage("准备生成 A2L");
      showStatus("Generating A2L...", "info");
      const result = await invoke<A2lFileResult>("cmd_generate_a2l_to_file", {
        projectName,
        moduleName,
        fileName: `${projectName || "output"}.a2l`,
      });
      setA2lOutput(result.preview);
      setA2lOutputIsPreview(result.preview.length < result.full_size);
      setLastA2lPath(result.saved_path);
      showStatus(
        `A2L saved: ${result.saved_path} (${result.full_size} chars, checks=${result.check_messages.length})`,
        result.check_messages.length === 0 ? "success" : "error"
      );
    } catch (e) {
      reportError("Error generating A2L", e);
    } finally {
      setTimeout(() => {
        setIsTaskRunning(false);
        setElfProgress(0);
        setElfProgressMessage("");
      }, 700);
    }
  }, [moduleName, projectName, reportError, selectedIds, showStatus]);

  const handleSaveA2l = useCallback(async () => {
    if (!a2lOutput.trim()) {
      if (selectedIds.size === 0) {
        showStatus("No symbols selected for A2L generation", "error");
        return;
      }
      try {
        setIsTaskRunning(true);
        setElfProgress(10);
        setElfProgressMessage("生成并保存 A2L");
        showStatus("Generating and saving A2L...", "info");
        const result = await invoke<A2lFileResult>("cmd_generate_a2l_to_file", {
          projectName,
          moduleName,
          fileName: `${projectName || "output"}.a2l`,
        });
        setA2lOutput(result.preview);
        setA2lOutputIsPreview(result.preview.length < result.full_size);
        setLastA2lPath(result.saved_path);
        showStatus(
          `A2L saved: ${result.saved_path} (${result.full_size} chars, checks=${result.check_messages.length})`,
          result.check_messages.length === 0 ? "success" : "error"
        );
      } catch (e) {
        reportError("Error saving A2L", e);
      } finally {
        setTimeout(() => {
          setIsTaskRunning(false);
          setElfProgress(0);
          setElfProgressMessage("");
        }, 700);
      }
      return;
    }
    if (a2lOutputIsPreview && lastA2lPath) {
      try {
        const targetPath = await save({
          defaultPath: `${projectName || "output"}.a2l`,
          filters: [{ name: "A2L files", extensions: ["a2l"] }],
        });
        if (!targetPath) return;
        const savedPath = await invoke<string>("cmd_copy_a2l_file", {
          sourcePath: lastA2lPath,
          targetPath,
        });
        showStatus(`A2L saved: ${savedPath}`, "success");
      } catch (e) {
        reportError("Error saving A2L", e);
      }
      return;
    }
    try {
      const targetPath = await save({
        defaultPath: `${projectName || "output"}.a2l`,
        filters: [{ name: "A2L files", extensions: ["a2l"] }],
      });
      if (!targetPath) return;
      const savedPath = await invoke<string>("cmd_save_a2l_to_path", {
        targetPath,
        content: a2lOutput,
      });
      showStatus(`A2L saved: ${savedPath}`, "success");
    } catch (e) {
      reportError("Error saving A2L", e);
    }
  }, [
    a2lOutput,
    a2lOutputIsPreview,
    lastA2lPath,
    moduleName,
    projectName,
    reportError,
    selectedIds.size,
    showStatus,
  ]);

  // ── A2L Parse ────────────────────────────────────────────────────────────
  const handleA2lFileSelected = useCallback(
    async (e: React.ChangeEvent<HTMLInputElement>) => {
      const file = e.target.files?.[0];
      if (!file) return;
      try {
        const content = await file.text();
        const result = await invoke<string>("cmd_parse_a2l", { content });
        setA2lOutput(result);
        setA2lOutputIsPreview(false);
        setLastA2lPath("");
        showStatus("A2L file parsed successfully", "success");
      } catch (err) {
        reportError("Error parsing A2L", err);
      }
    },
    [reportError, showStatus]
  );

  const handleParseA2l = useCallback(() => {
    a2lFileRef.current?.click();
  }, []);

  // ── A2L Merge ────────────────────────────────────────────────────────────
  const handleRefreshProjects = useCallback(async () => {
    try {
      const projs = await invoke<string[]>("cmd_list_projects");
      setProjects(projs);
    } catch (error) {
      void logFrontend("error", "Error refreshing project list", String(error));
    }
  }, [logFrontend]);

  const handleMergeA2l = useCallback(async () => {
    if (mergeFiles.length < 2) {
      showStatus("Add at least two A2L files to merge", "error");
      return;
    }
    try {
      setIsTaskRunning(true);
      setElfProgress(10);
      setElfProgressMessage("准备合并 A2L");
      const result = await invoke<A2lFileResult>("cmd_merge_a2l_files_to_file", {
        paths: mergeFiles,
        overwrite: mergeOverwrite,
        fileName: "merged_multi_a2l.a2l",
      });
      setA2lOutput(result.preview);
      setA2lOutputIsPreview(result.preview.length < result.full_size);
      setLastA2lPath(result.saved_path);
      showStatus(
        `Projects merged: ${result.saved_path} (${result.full_size} chars, checks=${result.check_messages.length})`,
        result.check_messages.length === 0 ? "success" : "error"
      );
      handleRefreshProjects();
    } catch (e) {
      reportError("Error merging", e);
    } finally {
      setTimeout(() => {
        setIsTaskRunning(false);
        setElfProgress(0);
        setElfProgressMessage("");
      }, 700);
    }
  }, [handleRefreshProjects, mergeFiles, mergeOverwrite, reportError, showStatus]);

  const handleAddMergeFiles = useCallback(async () => {
    try {
      const selected = await open({
        multiple: true,
        filters: [{ name: "A2L Files", extensions: ["a2l"] }],
      });
      if (!selected) return;
      const paths = Array.isArray(selected) ? selected : [selected];
      setMergeFiles((current) => [...new Set([...current, ...paths])]);
    } catch (error) {
      reportError("Error selecting A2L files", error);
    }
  }, [reportError]);

  const handleRemoveMergeFile = useCallback((path: string) => {
    setMergeFiles((current) => current.filter((item) => item !== path));
  }, []);

  const handleMoveMergeFile = useCallback((path: string, direction: -1 | 1) => {
    setMergeFiles((current) => {
      const index = current.indexOf(path);
      const nextIndex = index + direction;
      if (index < 0 || nextIndex < 0 || nextIndex >= current.length) {
        return current;
      }
      const next = [...current];
      [next[index], next[nextIndex]] = [next[nextIndex], next[index]];
      return next;
    });
  }, []);

  const handleClearMergeFiles = useCallback(() => {
    setMergeFiles([]);
  }, []);

  const selectSinglePath = useCallback(
    async (title: string, extensions: string[], onSelected: (path: string) => void) => {
      try {
        const selected = await open({
          multiple: false,
          title,
          filters: [{ name: title, extensions }],
        });
        if (typeof selected === "string") {
          onSelected(selected);
        }
      } catch (error) {
        reportError(`Error selecting ${title}`, error);
      }
    },
    [reportError]
  );

  const handleRunAddressUpdate = useCallback(() => {
    showStatus("A2L address update backend is queued in AGENTS.md Phase 2", "info");
  }, [showStatus]);

  const handleBuildHeader = useCallback(() => {
    showStatus("A2L header builder backend is queued in AGENTS.md Phase 2", "info");
  }, [showStatus]);

  // ── Clear Database ───────────────────────────────────────────────────────
  const handleClearDatabase = useCallback(async () => {
    try {
      await invoke<void>("cmd_clear_database");
      setSymbols([]);
      setSymbolTotal(0);
      setSymbolOffset(0);
      setSelectedIds(new Set());
      setSelectedInfo({});
      setA2lOutput("");
      setA2lOutputIsPreview(false);
      setLastA2lPath("");
      setElfLoaded(false);
      setElfImportStats(null);
      showStatus("Database cleared", "info");
    } catch (e) {
      reportError("Error clearing database", e);
    }
  }, [reportError, showStatus]);

  const handlePageChange = useCallback(
    (nextOffset: number) => {
      const safeOffset = Math.max(0, Math.min(nextOffset, Math.max(0, symbolTotal - 1)));
      loadSymbolPage(safeOffset, symbolPageSize).catch((error) =>
        reportError("Error changing symbol page", error)
      );
    },
    [loadSymbolPage, reportError, symbolPageSize, symbolTotal]
  );

  const handlePageSizeChange = useCallback(
    (nextPageSize: number) => {
      loadSymbolPage(0, nextPageSize).catch((error) =>
        reportError("Error changing page size", error)
      );
    },
    [loadSymbolPage, reportError]
  );

  return (
    <div className="app">
      <input
        ref={elfFileRef}
        type="file"
        accept=".elf,.o,.out"
        style={{ display: "none" }}
        onChange={handleElfFileSelected}
      />
      <input
        ref={a2lFileRef}
        type="file"
        accept=".a2l"
        style={{ display: "none" }}
        onChange={handleA2lFileSelected}
      />
      <header className="title-bar">
        <span className="title">MOZI.-A2L · ELF / A2L WORKBENCH</span>
      </header>
      <div className="main-container">
        <Sidebar activeView={activeView} onViewChange={setActiveView} />
        <MainContent
          activeView={activeView}
          elfLoaded={elfLoaded}
          elfPath={elfPath}
          elfImportStats={elfImportStats}
          onLoadElf={handleLoadElf}
          symbols={symbols}
          symbolTotal={symbolTotal}
          symbolOffset={symbolOffset}
          symbolPageSize={symbolPageSize}
          selectedIds={selectedIds}
          selectedInfo={selectedInfo}
          nameFilter={nameFilter}
          sectionFilter={sectionFilter}
          onNameFilterChange={setNameFilter}
          onSectionFilterChange={setSectionFilter}
          onRefreshSymbols={handleRefreshSymbols}
          onPageChange={handlePageChange}
          onPageSizeChange={handlePageSizeChange}
          onSelectSymbol={handleSelectSymbol}
          onDeselectSymbol={handleDeselectSymbol}
          onSelectAll={handleSelectAll}
          onDeselectAll={handleDeselectAll}
          onUpdateSymbol={handleUpdateSymbol}
          a2lOutput={a2lOutput}
          projectName={projectName}
          moduleName={moduleName}
          onProjectNameChange={setProjectName}
          onModuleNameChange={setModuleName}
          onGenerateA2l={handleGenerateA2l}
          onSaveA2l={handleSaveA2l}
          onParseA2l={handleParseA2l}
          projects={projects}
          mergeFiles={mergeFiles}
          mergeOverwrite={mergeOverwrite}
          onAddMergeFiles={handleAddMergeFiles}
          onRemoveMergeFile={handleRemoveMergeFile}
          onMoveMergeFile={handleMoveMergeFile}
          onClearMergeFiles={handleClearMergeFiles}
          onMergeOverwriteChange={setMergeOverwrite}
          onRefreshProjects={handleRefreshProjects}
          onMergeA2l={handleMergeA2l}
          addressA2lPath={addressA2lPath}
          addressElfPath={addressElfPath}
          addressUpdateMode={addressUpdateMode}
          onSelectAddressA2l={() => selectSinglePath("A2L File", ["a2l"], setAddressA2lPath)}
          onSelectAddressElf={() => selectSinglePath("ELF File", ["elf", "out"], setAddressElfPath)}
          onAddressUpdateModeChange={setAddressUpdateMode}
          onRunAddressUpdate={handleRunAddressUpdate}
          headerAmlPath={headerAmlPath}
          headerIfDataPath={headerIfDataPath}
          headerTargetTool={headerTargetTool}
          onSelectHeaderAml={() => selectSinglePath("AML File", ["aml", "a2ml"], setHeaderAmlPath)}
          onSelectHeaderIfData={() =>
            selectSinglePath("IF_DATA File", ["txt", "ifdata", "a2l"], setHeaderIfDataPath)
          }
          onHeaderTargetToolChange={setHeaderTargetTool}
          onBuildHeader={handleBuildHeader}
          onClearDatabase={handleClearDatabase}
          isElfLoading={isElfLoading}
          isTaskRunning={isTaskRunning}
          elfProgress={elfProgress}
          elfProgressMessage={elfProgressMessage}
          logPath={logPath}
        />
      </div>
      <StatusBar message={status} type={statusType} />
    </div>
  );
}

export default App;
