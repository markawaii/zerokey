export type DeviceCapabilities = {
  key_remapping: boolean;
  macros: boolean;
  lighting_readback: boolean;
};

export const NO_CAPABILITIES: DeviceCapabilities = {
  key_remapping: false, macros: false, lighting_readback: false,
};

// Only used to describe explicit demo models. Real devices provide their
// capabilities from Rust; absent metadata must never enable an operation.
export function capabilitiesForModel(modelId: string): DeviceCapabilities {
  return ['x85-pro', 'gamakay-lk67'].includes(modelId)
    ? { key_remapping: true, macros: true, lighting_readback: true }
    : { ...NO_CAPABILITIES };
}

export function canUseSection(capabilities: DeviceCapabilities, section: string): boolean {
  return section === 'keys' ? capabilities.key_remapping
    : section === 'macros' ? capabilities.macros : true;
}

export function commandSupportError(capabilities: DeviceCapabilities, command: string): string | undefined {
  if (['read_matrix', 'set_key'].includes(command) && !capabilities.key_remapping) {
    return 'El remapeo todavía no está implementado para este teclado.';
  }
  if (['read_macro', 'save_macro'].includes(command) && !capabilities.macros) {
    return 'Las macros todavía no están implementadas para este teclado.';
  }
  if (['export_snapshot', 'undo_last', 'restore_lighting'].includes(command) && !capabilities.lighting_readback) {
    return 'Este controlador no puede leer el estado original del teclado para hacer copias o restaurarlo.';
  }
}
