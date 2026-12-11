export interface CanonicalKeyDef {
  index: number;
  id: string;
  primary: string;
  shifted?: string;
  row: 0 | 1 | 2 | 3 | 4;
  uWidth: number;
  xUnit: number;
  yUnit: number;
  ledIndex: number;
  keyMesh: string;
  switchMesh: string;
}

interface RawKeySpec {
  id: string;
  primary: string;
  shifted?: string;
  uWidth: number;
  ledIndex: number;
}

const ROWS: RawKeySpec[][] = [
  // Row 1 — 14 keys (total 15u)
  [
    { id: 'Esc', primary: 'Esc', uWidth: 1, ledIndex: 1 },
    { id: '1', primary: '1', shifted: '!', uWidth: 1, ledIndex: 7 },
    { id: '2', primary: '2', shifted: '@', uWidth: 1, ledIndex: 13 },
    { id: '3', primary: '3', shifted: '#', uWidth: 1, ledIndex: 19 },
    { id: '4', primary: '4', shifted: '$', uWidth: 1, ledIndex: 25 },
    { id: '5', primary: '5', shifted: '%', uWidth: 1, ledIndex: 31 },
    { id: '6', primary: '6', shifted: '^', uWidth: 1, ledIndex: 37 },
    { id: '7', primary: '7', shifted: '&', uWidth: 1, ledIndex: 43 },
    { id: '8', primary: '8', shifted: '*', uWidth: 1, ledIndex: 49 },
    { id: '9', primary: '9', shifted: '(', uWidth: 1, ledIndex: 55 },
    { id: '0', primary: '0', shifted: ')', uWidth: 1, ledIndex: 61 },
    { id: '-', primary: '-', shifted: '_', uWidth: 1, ledIndex: 67 },
    { id: '=', primary: '=', shifted: '+', uWidth: 1, ledIndex: 73 },
    { id: 'Backspace', primary: '←', uWidth: 2, ledIndex: 79 },
  ],
  // Row 2 — 14 keys (total 15u)
  [
    { id: 'Tab', primary: 'Tab', uWidth: 1.5, ledIndex: 2 },
    { id: 'Q', primary: 'Q', uWidth: 1, ledIndex: 8 },
    { id: 'W', primary: 'W', uWidth: 1, ledIndex: 14 },
    { id: 'E', primary: 'E', uWidth: 1, ledIndex: 20 },
    { id: 'R', primary: 'R', uWidth: 1, ledIndex: 26 },
    { id: 'T', primary: 'T', uWidth: 1, ledIndex: 32 },
    { id: 'Y', primary: 'Y', uWidth: 1, ledIndex: 38 },
    { id: 'U', primary: 'U', uWidth: 1, ledIndex: 44 },
    { id: 'I', primary: 'I', uWidth: 1, ledIndex: 50 },
    { id: 'O', primary: 'O', uWidth: 1, ledIndex: 56 },
    { id: 'P', primary: 'P', uWidth: 1, ledIndex: 62 },
    { id: '[', primary: '[', shifted: '{', uWidth: 1, ledIndex: 68 },
    { id: ']', primary: ']', shifted: '}', uWidth: 1, ledIndex: 74 },
    { id: '\\', primary: '\\', shifted: '|', uWidth: 1.5, ledIndex: 80 },
  ],
  // Row 3 — 13 keys (total 15u)
  [
    { id: 'CapsLock', primary: 'CapsLk', uWidth: 1.75, ledIndex: 3 },
    { id: 'A', primary: 'A', uWidth: 1, ledIndex: 9 },
    { id: 'S', primary: 'S', uWidth: 1, ledIndex: 15 },
    { id: 'D', primary: 'D', uWidth: 1, ledIndex: 21 },
    { id: 'F', primary: 'F', uWidth: 1, ledIndex: 27 },
    { id: 'G', primary: 'G', uWidth: 1, ledIndex: 33 },
    { id: 'H', primary: 'H', uWidth: 1, ledIndex: 39 },
    { id: 'J', primary: 'J', uWidth: 1, ledIndex: 45 },
    { id: 'K', primary: 'K', uWidth: 1, ledIndex: 51 },
    { id: 'L', primary: 'L', uWidth: 1, ledIndex: 57 },
    { id: ';', primary: ';', shifted: ':', uWidth: 1, ledIndex: 63 },
    { id: "'", primary: "'", shifted: '"', uWidth: 1, ledIndex: 69 },
    { id: 'Enter', primary: 'Enter', uWidth: 2.25, ledIndex: 81 },
  ],
  // Row 4 — 12 keys (total 15u)
  [
    { id: 'LShift', primary: 'Shift', uWidth: 2.25, ledIndex: 4 },
    { id: 'Z', primary: 'Z', uWidth: 1, ledIndex: 10 },
    { id: 'X', primary: 'X', uWidth: 1, ledIndex: 16 },
    { id: 'C', primary: 'C', uWidth: 1, ledIndex: 22 },
    { id: 'V', primary: 'V', uWidth: 1, ledIndex: 28 },
    { id: 'B', primary: 'B', uWidth: 1, ledIndex: 34 },
    { id: 'N', primary: 'N', uWidth: 1, ledIndex: 40 },
    { id: 'M', primary: 'M', uWidth: 1, ledIndex: 46 },
    { id: ',', primary: ',', shifted: '<', uWidth: 1, ledIndex: 52 },
    { id: '.', primary: '.', shifted: '>', uWidth: 1, ledIndex: 58 },
    { id: '/', primary: '/', shifted: '?', uWidth: 1, ledIndex: 64 },
    { id: 'RShift', primary: 'Shift', uWidth: 2.75, ledIndex: 82 },
  ],
  // Row 5 — 8 keys (total 15u)
  [
    { id: 'LCtrl', primary: 'Ctrl', uWidth: 1.25, ledIndex: 5 },
    { id: 'LWin', primary: 'Win', uWidth: 1.25, ledIndex: 11 },
    { id: 'LAlt', primary: 'Alt', uWidth: 1.25, ledIndex: 17 },
    { id: 'Space', primary: '—', uWidth: 6.25, ledIndex: 35 },
    { id: 'RAlt', primary: 'Alt', uWidth: 1.25, ledIndex: 53 },
    { id: 'Fn', primary: 'Fn', uWidth: 1.25, ledIndex: 59 },
    { id: 'App', primary: 'Menu', uWidth: 1.25, ledIndex: 77 },
    { id: 'RCtrl', primary: 'Ctrl', uWidth: 1.25, ledIndex: 83 },
  ],
];

export const K617_ANSI_LAYOUT: CanonicalKeyDef[] = (() => {
  const out: CanonicalKeyDef[] = [];
  let idx = 0;
  for (let r = 0; r < ROWS.length; r++) {
    let cursorX = 0;
    for (const spec of ROWS[r]) {
      const tag = String(idx).padStart(2, '0');
      out.push({
        index: idx,
        id: spec.id,
        primary: spec.primary,
        shifted: spec.shifted,
        row: r as 0 | 1 | 2 | 3 | 4,
        uWidth: spec.uWidth,
        xUnit: cursorX + spec.uWidth / 2,
        yUnit: r + 0.5,
        ledIndex: spec.ledIndex,
        keyMesh: `Key_${tag}`,
        switchMesh: `Switch_${tag}`,
      });
      cursorX += spec.uWidth;
      idx++;
    }
  }
  return out;
})();

export const K617_ANSI_BY_ID: Record<string, CanonicalKeyDef> = Object.fromEntries(
  K617_ANSI_LAYOUT.map((k) => [k.id, k]),
);
