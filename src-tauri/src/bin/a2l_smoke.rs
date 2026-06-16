use std::path::PathBuf;

use rust_a2l::a2l;
use rust_a2l::database::schema::SymbolRecord;
use rust_a2l::elf;

fn main() {
    let args = std::env::args_os().collect::<Vec<_>>();
    let Some(path) = args.get(1).map(PathBuf::from) else {
        eprintln!("usage: a2l_smoke <path-to-elf> [output.a2l] [limit] [name-filter]");
        std::process::exit(2);
    };
    let output_path = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("smoke_generated.a2l"));
    let limit = args
        .get(3)
        .and_then(|value| value.to_string_lossy().parse::<usize>().ok())
        .unwrap_or(200);
    let name_filter = args.get(4).map(|value| value.to_string_lossy().to_string());

    let parser = match elf::parser::ElfParser::load(&path) {
        Ok(parser) => parser,
        Err(error) => {
            eprintln!("failed to load ELF {}: {error}", path.display());
            std::process::exit(1);
        }
    };

    let imported = elf::pipeline::extract_importable_symbols(&parser);
    let selected = imported
        .symbols
        .iter()
        .filter(|symbol| {
            name_filter
                .as_deref()
                .map(|filter| symbol.name.contains(filter))
                .unwrap_or(true)
        })
        .take(limit)
        .enumerate()
        .map(|(index, symbol)| SymbolRecord {
            id: index as i64,
            name: symbol.name.clone(),
            address: symbol.address,
            size: symbol.size,
            type_name: if symbol.type_name.is_empty() {
                symbol.sym_type.clone()
            } else {
                symbol.type_name.clone()
            },
            section: symbol.section.clone(),
            selected: true,
            a2l_element_type: None,
            is_array: symbol.is_array,
            is_aggregate: symbol.is_aggregate,
            array_dimensions: symbol.array_dimensions.clone(),
            conversion_method: None,
            lower_limit: None,
            upper_limit: None,
        })
        .collect::<Vec<_>>();

    let generated = match a2l::commands::generate_a2l_from_symbols_checked(
        "mozi_smoke_project".to_string(),
        "ECU".to_string(),
        &selected,
    ) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("failed to generate A2L: {error}");
            std::process::exit(1);
        }
    };

    if let Err(error) = std::fs::write(&output_path, &generated.content) {
        eprintln!("failed to write {}: {error}", output_path.display());
        std::process::exit(1);
    }

    println!("file={}", path.display());
    println!("raw_symbols={}", imported.stats.raw_symbols);
    println!("dwarf_typed={}", imported.stats.dwarf_typed);
    println!("imported_total={}", imported.stats.imported);
    println!("selected={}", selected.len());
    println!(
        "filtered_zero_address={}",
        imported.stats.filtered_zero_address
    );
    println!("filtered_zero_size={}", imported.stats.filtered_zero_size);
    println!(
        "filtered_non_data_section={}",
        imported.stats.filtered_non_data_section
    );
    println!("a2l_output={}", output_path.display());
    println!("a2l_size={}", generated.content.len());
    println!("a2l_check_messages={}", generated.check_messages.len());
    for message in generated.check_messages.iter().take(20) {
        println!("  check: {message}");
    }
}
