// ── Backend-matching types ────────────────────────────────────────────────────

export type A2lElementType = "Measurement" | "Characteristic" | "AxisPts";

export interface SymbolRecord {
  id: number;
  name: string;
  address: number;
  size: number;
  type_name: string;
  section: string;
  selected: boolean;
  a2l_element_type: A2lElementType | null;
  is_array: boolean;
  is_aggregate: boolean;
  array_dimensions: number[] | null;
  conversion_method: string | null;
  lower_limit: number | null;
  upper_limit: number | null;
}

export interface SymbolPage {
  rows: SymbolRecord[];
  total: number;
  offset: number;
  limit: number;
}

export interface ElfImportStats {
  imported: number;
  raw_symbols: number;
  filtered_zero_address: number;
  filtered_zero_size: number;
  filtered_non_data_section: number;
  dwarf_typed: number;
}

export interface TaskProgress {
  task: string;
  percent: number;
  message: string;
}

export interface A2lFileResult {
  preview: string;
  full_size: number;
  saved_path: string;
  check_messages: string[];
}

export interface Project {
  name: string;
  content: string;
}

export interface ProjectInfo {
  name: string;
  content: string;
}

export interface MergeResult {
  name: string;
  content: string;
  element_count: number;
}

// ── Filter ────────────────────────────────────────────────────────────────────

export interface FilterOptions {
  name_pattern?: string;
  address_min?: number;
  address_max?: number;
  section?: string;
  selected_only?: boolean;
}
