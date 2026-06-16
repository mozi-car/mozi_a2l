use std::path::PathBuf;

use rust_a2l::elf;

fn main() {
    let args = std::env::args_os().collect::<Vec<_>>();
    let Some(path) = args.get(1).map(PathBuf::from) else {
        eprintln!("usage: elf_diag <path-to-elf> [symbol-name-filter]");
        std::process::exit(2);
    };
    let name_filter = args.get(2).map(|value| value.to_string_lossy().to_string());

    let parser = match elf::parser::ElfParser::load(&path) {
        Ok(parser) => parser,
        Err(error) => {
            eprintln!("failed to load ELF {}: {error}", path.display());
            std::process::exit(1);
        }
    };

    let imported = elf::pipeline::extract_importable_symbols(&parser);

    println!("file={}", path.display());
    println!("raw_symbols={}", imported.stats.raw_symbols);
    println!("dwarf_typed={}", imported.stats.dwarf_typed);
    println!("imported={}", imported.stats.imported);
    println!(
        "filtered_zero_address={}",
        imported.stats.filtered_zero_address
    );
    println!("filtered_zero_size={}", imported.stats.filtered_zero_size);
    println!(
        "filtered_non_data_section={}",
        imported.stats.filtered_non_data_section
    );
    println!();

    if let Some(filter) = name_filter.as_deref() {
        println!("matching_symbols filter={filter}:");
        for symbol in imported
            .symbols
            .iter()
            .filter(|symbol| symbol.name.contains(filter))
        {
            println!(
                "  {} addr=0x{:X} size={} section={} type={} array={} aggregate={} dimensions={}",
                symbol.name,
                symbol.address,
                symbol.size,
                symbol.section,
                symbol.type_name,
                symbol.is_array,
                symbol.is_aggregate,
                symbol
                    .array_dimensions
                    .as_ref()
                    .map(|dimensions| format!("{dimensions:?}"))
                    .unwrap_or_else(|| "-".to_string())
            );
        }
    } else {
        println!("data_like_sections:");
        for section in &imported.data_like_sections {
            println!(
                "  {} range=0x{:X}..0x{:X} size={}",
                section.name,
                section.start,
                section.end,
                section.end.saturating_sub(section.start)
            );
        }
        println!();
        println!("top_symbol_sections:");
        println!(
            "  {}",
            elf::pipeline::format_top_sections(imported.section_counts)
        );
        println!();
        println!("import_samples:");
        for symbol in imported.symbols.iter().take(20) {
            println!(
                "  {} addr=0x{:X} size={} section={} type={} array={} aggregate={}",
                symbol.name,
                symbol.address,
                symbol.size,
                symbol.section,
                symbol.type_name,
                symbol.is_array,
                symbol.is_aggregate
            );
        }
    }
}
