import g513Layout from './g513-layout.json' with {type:'json'};
import x85ProLayout from './keyboard-layout.json';
import type {DeviceCapabilities} from './capabilities';

export type KeyDef = {
  code: string;
  x: number;
  y: number;
  width: number;
  height: number;
  label: string;
  slot: number;
  hid: number;
};

export type ConnectedDevice = {
  id: string;
  model_id: string;
  name: string;
  vendor: string;
  usb_id: string;
  device_id: number;
  fn_slot: number;
  max_slot: number;
  has_screen: boolean;
  has_knob: boolean;
  access_ok?: boolean;
  can_grant_usb_access?: boolean;
  capabilities: DeviceCapabilities;
};

export type DeviceModelSpec = {
  model_id: string;
  name: string;
  vendor: string;
  form_factor: string;
  usb_id: string;
  fn_slot: number;
  max_slot: number;
  has_screen: boolean;
  has_knob: boolean;
  layout: KeyDef[];
};

type RowItem = [code: string, label: string, u: number, hid: number, slot: number];

function buildGk61xLayout(): KeyDef[] {
  const unit = 48;
  const gap = 2;
  const startX = 25;
  const startY = 24;
  const rowH = 48;
  const rowStep = 52;

  const rows: RowItem[][] = [
    [
      ['Escape', 'Esc', 1, 41, 0],
      ['Digit1', '1', 1, 30, 1],
      ['Digit2', '2', 1, 31, 2],
      ['Digit3', '3', 1, 32, 3],
      ['Digit4', '4', 1, 33, 4],
      ['Digit5', '5', 1, 34, 5],
      ['Digit6', '6', 1, 35, 6],
      ['Digit7', '7', 1, 36, 7],
      ['Digit8', '8', 1, 37, 8],
      ['Digit9', '9', 1, 38, 9],
      ['Digit0', '0', 1, 39, 10],
      ['Minus', '-', 1, 45, 11],
      ['Equal', '=', 1, 46, 12],
      ['Backspace', '⌫', 2, 42, 13],
    ],
    [
      ['Tab', 'Tab', 1.5, 43, 14],
      ['KeyQ', 'Q', 1, 20, 15],
      ['KeyW', 'W', 1, 26, 16],
      ['KeyE', 'E', 1, 8, 17],
      ['KeyR', 'R', 1, 21, 18],
      ['KeyT', 'T', 1, 23, 19],
      ['KeyY', 'Y', 1, 28, 20],
      ['KeyU', 'U', 1, 24, 21],
      ['KeyI', 'I', 1, 12, 22],
      ['KeyO', 'O', 1, 18, 23],
      ['KeyP', 'P', 1, 19, 24],
      ['BracketLeft', '[', 1, 47, 25],
      ['BracketRight', ']', 1, 48, 26],
      ['Backslash', '\\', 1.5, 49, 27],
    ],
    [
      ['CapsLock', 'Caps', 1.75, 57, 28],
      ['KeyA', 'A', 1, 4, 29],
      ['KeyS', 'S', 1, 22, 30],
      ['KeyD', 'D', 1, 7, 31],
      ['KeyF', 'F', 1, 9, 32],
      ['KeyG', 'G', 1, 10, 33],
      ['KeyH', 'H', 1, 11, 34],
      ['KeyJ', 'J', 1, 13, 35],
      ['KeyK', 'K', 1, 14, 36],
      ['KeyL', 'L', 1, 15, 37],
      ['Semicolon', ';', 1, 51, 38],
      ['Quote', "'", 1, 52, 39],
      ['Enter', 'Enter', 2.25, 40, 40],
    ],
    [
      ['ShiftLeft', 'Shift', 2.25, 225, 41],
      ['KeyZ', 'Z', 1, 29, 42],
      ['KeyX', 'X', 1, 27, 43],
      ['KeyC', 'C', 1, 6, 44],
      ['KeyV', 'V', 1, 25, 45],
      ['KeyB', 'B', 1, 5, 46],
      ['KeyN', 'N', 1, 17, 47],
      ['KeyM', 'M', 1, 16, 48],
      ['Comma', ',', 1, 54, 49],
      ['Period', '.', 1, 55, 50],
      ['Slash', '/', 1, 56, 51],
      ['ShiftRight', 'Shift', 2.75, 229, 52],
    ],
    [
      ['ControlLeft', 'Ctrl', 1.25, 224, 53],
      ['MetaLeft', 'Win', 1.25, 227, 54],
      ['AltLeft', 'Alt', 1.25, 226, 55],
      ['Space', '', 6.25, 44, 56],
      ['AltRight', 'Alt', 1.25, 230, 57],
      ['Fn', 'Fn', 1.25, 0, 58],
      ['ContextMenu', 'Menu', 1.25, 101, 59],
      ['ControlRight', 'Ctrl', 1.25, 228, 60],
    ],
  ];

  const keys: KeyDef[] = [];
  rows.forEach((row, rIdx) => {
    let x = startX;
    const y = startY + rIdx * rowStep;
    for (const [code, label, u, hid, slot] of row) {
      const w = Math.round(u * unit - gap);
      keys.push({ code, x: Math.round(x), y, width: w, height: rowH, label, slot, hid });
      x += u * unit;
    }
  });
  return keys;
}

function buildLk67Layout(): KeyDef[] {
  const unit = 46;
  const gap = 2.5;
  const startX = 18;
  const startY = 24;
  const rowH = 46;
  const rowStep = 52;

  const rows: RowItem[][] = [
    [
      ['Escape', 'Esc', 1, 41, 1],
      ['Digit1', '1', 1, 30, 7],
      ['Digit2', '2', 1, 31, 13],
      ['Digit3', '3', 1, 32, 19],
      ['Digit4', '4', 1, 33, 25],
      ['Digit5', '5', 1, 34, 31],
      ['Digit6', '6', 1, 35, 37],
      ['Digit7', '7', 1, 36, 43],
      ['Digit8', '8', 1, 37, 49],
      ['Digit9', '9', 1, 38, 55],
      ['Digit0', '0', 1, 39, 61],
      ['Minus', '-', 1, 45, 67],
      ['Equal', '=', 1, 46, 73],
      ['Backspace', '⌫', 2, 42, 79],
    ],
    [
      ['Tab', 'Tab', 1.5, 43, 2],
      ['KeyQ', 'Q', 1, 20, 8],
      ['KeyW', 'W', 1, 26, 14],
      ['KeyE', 'E', 1, 8, 20],
      ['KeyR', 'R', 1, 21, 26],
      ['KeyT', 'T', 1, 23, 32],
      ['KeyY', 'Y', 1, 28, 38],
      ['KeyU', 'U', 1, 24, 44],
      ['KeyI', 'I', 1, 12, 50],
      ['KeyO', 'O', 1, 18, 56],
      ['KeyP', 'P', 1, 19, 62],
      ['BracketLeft', '[', 1, 47, 68],
      ['BracketRight', ']', 1, 48, 74],
      ['Backslash', '\\', 1.5, 49, 80],
      ['Delete', 'Del', 1, 76, 85],
    ],
    [
      ['CapsLock', 'Caps', 1.75, 57, 3],
      ['KeyA', 'A', 1, 4, 9],
      ['KeyS', 'S', 1, 22, 15],
      ['KeyD', 'D', 1, 7, 21],
      ['KeyF', 'F', 1, 9, 27],
      ['KeyG', 'G', 1, 10, 33],
      ['KeyH', 'H', 1, 11, 39],
      ['KeyJ', 'J', 1, 13, 45],
      ['KeyK', 'K', 1, 14, 51],
      ['KeyL', 'L', 1, 15, 57],
      ['Semicolon', ';', 1, 51, 63],
      ['Quote', "'", 1, 52, 69],
      ['Enter', 'Enter', 2.25, 40, 81],
      ['PageUp', 'PgUp', 1, 75, 86],
    ],
    [
      ['ShiftLeft', 'Shift', 2.25, 225, 4],
      ['KeyZ', 'Z', 1, 29, 16],
      ['KeyX', 'X', 1, 27, 22],
      ['KeyC', 'C', 1, 6, 28],
      ['KeyV', 'V', 1, 25, 34],
      ['KeyB', 'B', 1, 5, 40],
      ['KeyN', 'N', 1, 17, 46],
      ['KeyM', 'M', 1, 16, 52],
      ['Comma', ',', 1, 54, 58],
      ['Period', '.', 1, 55, 64],
      ['Slash', '/', 1, 56, 70],
      ['ShiftRight', 'Shift', 1.75, 229, 76],
      ['ArrowUp', '↑', 1, 82, 82],
      ['PageDown', 'PgDn', 1, 78, 87],
    ],
    [
      ['ControlLeft', 'Ctrl', 1.25, 224, 5],
      ['MetaLeft', 'Win', 1.25, 227, 11],
      ['AltLeft', 'Alt', 1.25, 226, 17],
      ['Space', '', 6.25, 44, 41],
      ['AltRight', 'Alt', 1, 230, 65],
      ['Fn', 'Fn', 1, 0, 71],
      ['ControlRight', 'Ctrl', 1, 228, 77],
      ['ArrowLeft', '←', 1, 80, 83],
      ['ArrowDown', '↓', 1, 81, 88],
      ['ArrowRight', '→', 1, 79, 89],
    ],
  ];

  const keys: KeyDef[] = [];
  rows.forEach((row, rIdx) => {
    let x = startX;
    const y = startY + rIdx * rowStep;
    for (const [code, label, u, hid, slot] of row) {
      const w = Math.round(u * unit - gap);
      keys.push({ code, x: Math.round(x), y, width: w, height: rowH, label, slot, hid });
      x += u * unit;
    }
  });
  return keys;
}

export const DEVICE_MODELS: Record<string, DeviceModelSpec> = {
  'logitech-g513': {model_id:'logitech-g513',name:'G513',vendor:'Logitech',form_factor:'100% ANSI · 104 teclas · RGB experimental',usb_id:'046d:c33c',fn_slot:255,max_slot:104,has_screen:false,has_knob:false,layout:g513Layout},
  'x85-pro': {
    model_id: 'x85-pro',
    name: 'X85 Pro',
    vendor: 'Attack Shark',
    form_factor: '75% · 81 teclas · TFT + Knob',
    usb_id: '3151:4015',
    fn_slot: 65,
    max_slot: 91,
    has_screen: true,
    has_knob: true,
    layout: x85ProLayout,
  },
  'gk61x': {
    model_id: 'gk61x',
    name: 'GK61X Wired',
    vendor: 'Skyloong / Semitek',
    form_factor: '60% ANSI · 61 teclas · Hot-Swap PCB',
    usb_id: '1ea7:0907',
    fn_slot: 58,
    max_slot: 60,
    has_screen: false,
    has_knob: false,
    layout: buildGk61xLayout(),
  },
  'gamakay-lk67': {
    model_id: 'gamakay-lk67',
    name: 'GamaKay LK67',
    vendor: 'GamaKay / ROYUAN',
    form_factor: '65% · 67 teclas · Tri-Mode + Knob',
    usb_id: '0461:4002',
    fn_slot: 71,
    max_slot: 89,
    has_screen: false,
    has_knob: true,
    layout: buildLk67Layout(),
  },
};

export function getModelSpec(modelId?: string): DeviceModelSpec {
  if (modelId && DEVICE_MODELS[modelId]) {
    return DEVICE_MODELS[modelId];
  }
  return DEVICE_MODELS['x85-pro'];
}
