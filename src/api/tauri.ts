import { invoke } from "@tauri-apps/api/core";
import type { SymbolRecord, A2lElementType } from "../types";

// ── ELF commands ──────────────────────────────────────────────────────────────

export async function loadElf(filePath: string): Promise<string> {
  return invoke<string>("cmd_load_elf", { path: filePath });
}

export async function getSymbols(nameFilter?: string): Promise<SymbolRecord[]> {
  return invoke<SymbolRecord[]>("cmd_get_symbols", { nameFilter });
}

export async function getAllSymbols(): Promise<SymbolRecord[]> {
  return invoke<SymbolRecord[]>("cmd_get_all_symbols");
}

// ── Symbol selection commands ─────────────────────────────────────────────────

export async function selectSymbol(id: number, elementType: A2lElementType): Promise<void> {
  return invoke<void>("cmd_select_symbol", { id, elementType });
}

export async function deselectSymbol(id: number): Promise<void> {
  return invoke<void>("cmd_deselect_symbol", { id });
}

export async function getSelectedSymbols(): Promise<SymbolRecord[]> {
  return invoke<SymbolRecord[]>("cmd_get_selected");
}

export async function updateSymbol(
  id: number,
  conversionMethod?: string,
  lowerLimit?: number,
  upperLimit?: number
): Promise<void> {
  return invoke<void>("cmd_update_symbol", {
    id,
    conversionMethod,
    lowerLimit,
    upperLimit,
  });
}

export async function clearDatabase(): Promise<void> {
  return invoke<void>("cmd_clear_database");
}

// ── A2L commands ──────────────────────────────────────────────────────────────

export async function generateA2l(
  projectName: string,
  moduleName: string
): Promise<string> {
  return invoke<string>("cmd_generate_a2l", { projectName, moduleName });
}

export async function parseA2l(content: string): Promise<string> {
  return invoke<string>("cmd_parse_a2l", { content });
}

export async function mergeA2l(
  aName: string,
  bName: string,
  overwrite: boolean
): Promise<string> {
  return invoke<string>("cmd_merge_a2l", { aName, bName, overwrite });
}

// ── Export commands ───────────────────────────────────────────────────────────

export async function exportCanape(
  projectName: string,
  moduleName: string,
  measurements: SymbolRecord[],
  characteristics: SymbolRecord[]
): Promise<string> {
  return invoke<string>("cmd_export_canape", {
    projectName,
    moduleName,
    measurements,
    characteristics,
  });
}

export async function exportInca(
  projectName: string,
  moduleName: string,
  measurements: SymbolRecord[],
  characteristics: SymbolRecord[]
): Promise<string> {
  return invoke<string>("cmd_export_inca", {
    projectName,
    moduleName,
    measurements,
    characteristics,
  });
}

// ── Project management ────────────────────────────────────────────────────────

export async function listProjects(): Promise<string[]> {
  return invoke<string[]>("cmd_list_projects");
}

export async function getProject(name: string): Promise<string> {
  return invoke<string>("cmd_get_project", { name });
}
