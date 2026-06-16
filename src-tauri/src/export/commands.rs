use super::super::a2l::builder::A2lBuilder;
use super::canape;
use super::inca;
use crate::database::schema::SymbolRecord;

pub fn export_canape(
    project_name: String,
    module_name: String,
    measurements: Vec<SymbolRecord>,
    characteristics: Vec<SymbolRecord>,
) -> Result<String, String> {
    let mut builder = A2lBuilder::new(&project_name, &module_name);
    for m in &measurements {
        builder.add_measurement(m).map_err(|e| e.to_string())?;
    }
    for c in &characteristics {
        builder.add_characteristic(c).map_err(|e| e.to_string())?;
    }
    let mut output = canape::header();
    output.push_str(&builder.build());
    Ok(output)
}

pub fn export_inca(
    project_name: String,
    module_name: String,
    measurements: Vec<SymbolRecord>,
    characteristics: Vec<SymbolRecord>,
) -> Result<String, String> {
    let mut builder = A2lBuilder::new(&project_name, &module_name);
    for m in &measurements {
        builder.add_measurement(m).map_err(|e| e.to_string())?;
    }
    for c in &characteristics {
        builder.add_characteristic(c).map_err(|e| e.to_string())?;
    }
    let mut output = inca::header();
    output.push_str(&builder.build());
    Ok(output)
}
