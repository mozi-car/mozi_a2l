interface AddressUpdateViewProps {
  addressA2lPath: string;
  addressElfPath: string;
  addressUpdateMode: string;
  onSelectAddressA2l: () => void;
  onSelectAddressElf: () => void;
  onAddressUpdateModeChange: (value: string) => void;
  onRunAddressUpdate: () => void;
}

export default function AddressUpdateView({
  addressA2lPath,
  addressElfPath,
  addressUpdateMode,
  onSelectAddressA2l,
  onSelectAddressElf,
  onAddressUpdateModeChange,
  onRunAddressUpdate,
}: AddressUpdateViewProps) {
  return (
    <div className="view-address-update">
      <div className="view-header">
        <div>
          <h1>A2L Address Update</h1>
          <p>Load an A2L and ELF, then update ECU_ADDRESS values from the compiled image.</p>
        </div>
      </div>
      <div className="tool-card">
        <div className="form-row">
          <label>
            Source A2L
            <div className="path-picker">
              <input className="text-input" value={addressA2lPath} readOnly placeholder="Select .a2l file..." />
              <button className="btn btn-secondary" onClick={onSelectAddressA2l}>Browse</button>
            </div>
          </label>
          <label>
            ELF File
            <div className="path-picker">
              <input className="text-input" value={addressElfPath} readOnly placeholder="Select .elf file..." />
              <button className="btn btn-secondary" onClick={onSelectAddressElf}>Browse</button>
            </div>
          </label>
        </div>
        <label>
          Update Mode
          <select
            className="select-input"
            value={addressUpdateMode}
            onChange={(event) => onAddressUpdateModeChange(event.target.value)}
          >
            <option value="ADDRESSES_STRICT">Addresses only / strict</option>
            <option value="ADDRESSES_PRESERVE">Addresses only / preserve invalid items</option>
            <option value="FULL_PRESERVE">Full update / preserve invalid items</option>
          </select>
        </label>
        <div className="btn-row">
          <button className="btn btn-primary" onClick={onRunAddressUpdate} disabled={!addressA2lPath || !addressElfPath}>
            ⌖ Update ECU Addresses
          </button>
        </div>
      </div>
    </div>
  );
}
