use a2lfile::{A2lObjectName, DataType};

use super::asap2::A2lDataType;
use super::types::a2l_project::A2lProject;
use super::types::a2l_type::ElementType;
use super::types::a2l_type::RecordLayout;
use super::types::axis::AxisPts;
use super::types::characteristic::{Characteristic, CharacteristicType};
use super::types::compu_method::CompuMethod;
use super::types::measurement::Measurement;

pub fn parse_project(content: &str) -> Result<A2lProject, String> {
    let loaded = a2ltool::load_string(content, false)?;
    let a2l_file = loaded.file;

    let mut project = A2lProject::new(&a2l_file.project.name);
    if !loaded.warnings.is_empty() {
        project.header = loaded.warnings.join("\n");
    }

    for module in a2l_file.project.module.iter() {
        for compu_method in module.compu_method.iter() {
            let mut local = CompuMethod::new(compu_method.get_name());
            local.description = compu_method.long_identifier.clone();
            project.add_element(ElementType::CompuMethod(local));
        }

        for measurement in module.measurement.iter() {
            let address = measurement
                .ecu_address
                .as_ref()
                .map(|ecu_address| ecu_address.address as u64)
                .unwrap_or_default();
            let mut local = Measurement::new(
                measurement.get_name(),
                address,
                map_data_type(&measurement.datatype),
            );
            local.base.long_identifier = measurement.long_identifier.clone();
            local.base.conversion_method = measurement.conversion.clone();
            local.resolution = measurement.resolution as i32;
            local.accuracy = measurement.accuracy;
            local.lower_limit = measurement.lower_limit;
            local.upper_limit = measurement.upper_limit;
            local.read_write = measurement.read_write.is_some();
            local.matrix_dim = measurement.matrix_dim.as_ref().map(matrix_dim);
            project.add_element(ElementType::Measurement(local));
        }

        for characteristic in module.characteristic.iter() {
            let data_type = map_characteristic_data_type(characteristic);
            let mut local = Characteristic::new(
                characteristic.get_name(),
                characteristic.address as u64,
                data_type,
            );
            local.base.long_identifier = characteristic.long_identifier.clone();
            local.base.conversion_method = characteristic.conversion.clone();
            local.characteristic_type =
                map_characteristic_type(&characteristic.characteristic_type);
            local.deposit = characteristic.deposit.clone();
            local.max_diff = characteristic.max_diff;
            local.lower_limit = characteristic.lower_limit;
            local.upper_limit = characteristic.upper_limit;
            local.matrix_dim = characteristic.matrix_dim.as_ref().map(matrix_dim);
            project.add_element(ElementType::Characteristic(local));
        }

        for axis_pts in module.axis_pts.iter() {
            let mut local = AxisPts::new(
                axis_pts.get_name(),
                axis_pts.address as u64,
                A2lDataType::Uword,
            );
            local.base.long_identifier = axis_pts.long_identifier.clone();
            local.base.conversion_method = axis_pts.conversion.clone();
            local.input_quantity = axis_pts.input_quantity.clone();
            local.deposit = axis_pts.deposit_record.clone();
            local.max_axis_points = axis_pts.max_axis_points as u32;
            local.lower_limit = axis_pts.lower_limit;
            local.upper_limit = axis_pts.upper_limit;
            project.add_element(ElementType::AxisPts(local));
        }

        for record_layout in module.record_layout.iter() {
            project.add_element(ElementType::RecordLayout(RecordLayout {
                name: record_layout.get_name().to_string(),
                entries: Vec::new(),
            }));
        }
    }

    Ok(project)
}

pub fn merge_projects(a_content: &str, b_content: &str, overwrite: bool) -> Result<String, String> {
    a2ltool::merge_strings(a_content, b_content, overwrite)
}

fn map_data_type(data_type: &DataType) -> A2lDataType {
    match data_type {
        DataType::Ubyte => A2lDataType::Ubyte,
        DataType::Sbyte => A2lDataType::Sbyte,
        DataType::Uword => A2lDataType::Uword,
        DataType::Sword => A2lDataType::Sword,
        DataType::Ulong => A2lDataType::Ulong,
        DataType::Slong => A2lDataType::Slong,
        DataType::AUint64 => A2lDataType::AUint64,
        DataType::AInt64 => A2lDataType::AInt64,
        DataType::Float16Ieee => A2lDataType::Float32Ieee,
        DataType::Float32Ieee => A2lDataType::Float32Ieee,
        DataType::Float64Ieee => A2lDataType::Float64Ieee,
    }
}

fn map_characteristic_type(
    characteristic_type: &a2lfile::CharacteristicType,
) -> CharacteristicType {
    match characteristic_type {
        a2lfile::CharacteristicType::Curve => CharacteristicType::Curve,
        a2lfile::CharacteristicType::Map => CharacteristicType::Map,
        a2lfile::CharacteristicType::Ascii => CharacteristicType::ASCII,
        a2lfile::CharacteristicType::Cuboid
        | a2lfile::CharacteristicType::Cube4
        | a2lfile::CharacteristicType::Cube5
        | a2lfile::CharacteristicType::ValBlk => CharacteristicType::ValBlk,
        a2lfile::CharacteristicType::Value => CharacteristicType::Value,
    }
}

fn map_characteristic_data_type(characteristic: &a2lfile::Characteristic) -> A2lDataType {
    characteristic
        .matrix_dim
        .as_ref()
        .map(|_| A2lDataType::Uword)
        .unwrap_or(A2lDataType::Ulong)
}

fn matrix_dim(matrix_dim: &a2lfile::MatrixDim) -> Vec<usize> {
    matrix_dim
        .dim_list
        .iter()
        .map(|dim| *dim as usize)
        .collect()
}
