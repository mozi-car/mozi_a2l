//! Plain helper functions for A2L generation, parsing, and merging.

use std::collections::HashMap;

use crate::database::schema::SymbolRecord;
use crate::database::store::DbState;

use super::backend::{A2lBackend, DanielTA2lBackend};
use super::builder::A2lBuilder;

#[derive(Debug, Clone)]
pub struct GeneratedA2l {
    pub content: String,
    pub check_messages: Vec<String>,
}

/// Generate A2L file content from selected symbols in the database.
pub fn generate_a2l(
    project_name: String,
    module_name: String,
    db_state: &DbState,
    projects: &mut HashMap<String, String>,
) -> Result<String, String> {
    let symbols = db_state.symbols.lock().unwrap();
    let selected: Vec<SymbolRecord> = symbols.values().filter(|s| s.selected).cloned().collect();
    drop(symbols);

    let content = generate_a2l_from_symbols(project_name.clone(), module_name, &selected)?;
    projects.insert(project_name, content.clone());
    Ok(content)
}

/// Generate A2L file content from an already cloned selected-symbol snapshot.
pub fn generate_a2l_from_symbols(
    project_name: String,
    module_name: String,
    selected: &[SymbolRecord],
) -> Result<String, String> {
    Ok(generate_a2l_from_symbols_checked(project_name, module_name, selected)?.content)
}

pub fn generate_a2l_from_symbols_checked(
    project_name: String,
    module_name: String,
    selected: &[SymbolRecord],
) -> Result<GeneratedA2l, String> {
    if selected.is_empty() {
        return Err("No symbols selected".to_string());
    }

    let mut builder = A2lBuilder::new(&project_name, &module_name);
    for symbol in selected {
        let default_element_type = if symbol.is_aggregate {
            super::super::database::schema::A2lElementType::Characteristic
        } else {
            super::super::database::schema::A2lElementType::Measurement
        };

        match symbol
            .a2l_element_type
            .as_ref()
            .unwrap_or(&default_element_type)
        {
            super::super::database::schema::A2lElementType::Measurement => {
                builder.add_measurement(symbol).map_err(|e| e.to_string())?;
            }
            super::super::database::schema::A2lElementType::Characteristic => {
                builder
                    .add_characteristic(symbol)
                    .map_err(|e| e.to_string())?;
            }
            super::super::database::schema::A2lElementType::AxisPts => {
                builder.add_axis_pts(symbol).map_err(|e| e.to_string())?;
            }
        }
    }
    let raw_content = builder.build();
    let content = super::writer::format_with_comments(&raw_content);
    let check_messages = a2ltool::check_string(&content, false)?;
    Ok(GeneratedA2l {
        content,
        check_messages,
    })
}

/// Parse an existing A2L file and return its JSON representation.
pub fn parse_a2l_file(
    content: String,
    projects: &mut HashMap<String, String>,
) -> Result<String, String> {
    let backend = DanielTA2lBackend;
    let project = backend.parse_project(&content)?;
    let json = serde_json::to_string(&project).map_err(|e| e.to_string())?;

    projects.insert(project.name.clone(), content);
    Ok(json)
}

/// Merge two previously stored A2L projects by name.
pub fn merge_a2l_projects(
    a_name: String,
    b_name: String,
    overwrite: bool,
    projects: &mut HashMap<String, String>,
) -> Result<String, String> {
    let a_content = projects.get(&a_name).ok_or("Project A not found")?.clone();
    let b_content = projects.get(&b_name).ok_or("Project B not found")?.clone();

    let backend = DanielTA2lBackend;
    let content = backend.merge_projects(&a_content, &b_content, overwrite)?;
    projects.insert(format!("{a_name}+{b_name}"), content.clone());
    Ok(content)
}

pub fn merge_a2l_contents(contents: &[String], overwrite: bool) -> Result<String, String> {
    let Some((first, rest)) = contents.split_first() else {
        return Err("No A2L files selected".to_string());
    };

    let backend = DanielTA2lBackend;
    let mut merged = first.clone();
    for content in rest {
        merged = backend.merge_projects(&merged, content, overwrite)?;
    }
    Ok(merged)
}
