export const OPAQUE_HEX = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/;
const ANSI_TOKEN = /^--color-ansi-/;
const ACTIVITY_TOKEN = /^--color-activity$/;
const PANEL_TOKEN = /^--color-panel$/;

type Definition = { readonly name: string; readonly value: string; readonly line: number };
export type ContrastRule = "ansi-contrast" | "activity-contrast";
type ContrastViolation = {
  readonly rule: ContrastRule;
  readonly file: string;
  readonly line: number;
  readonly match: string;
};

const TEXT_CONTRAST = 4.5;
const NON_TEXT_CONTRAST = 3;
const MINIMUMS: readonly {
  readonly rule: ContrastRule;
  readonly token: RegExp;
  readonly ratio: number;
}[] = [
  { rule: "ansi-contrast", token: ANSI_TOKEN, ratio: TEXT_CONTRAST },
  { rule: "activity-contrast", token: ACTIVITY_TOKEN, ratio: NON_TEXT_CONTRAST },
];
/** The tokens `contrastFindings` measures; each must be `#rrggbb`, so none is left unmeasured. */
export const MEASURED_TOKENS: readonly RegExp[] = [
  PANEL_TOKEN,
  ...MINIMUMS.map(({ token }) => token),
];
const TENTHS = 10;
const HEX_RADIX = 16;
const CHANNEL_MAX = 255;
const SRGB = { knee: 0.04045, slope: 12.92, offset: 0.055, gamma: 2.4 };
const WEIGHTS = { red: 0.2126, green: 0.7152, blue: 0.0722 };
const FLARE = 0.05;

function linear(pair: string): number {
  const channel = Number.parseInt(pair, HEX_RADIX) / CHANNEL_MAX;
  if (channel <= SRGB.knee) return channel / SRGB.slope;
  return ((channel + SRGB.offset) / (1 + SRGB.offset)) ** SRGB.gamma;
}

function luminance(hex: string): number | undefined {
  const channels = OPAQUE_HEX.exec(hex)?.slice(1).map(linear);
  if (channels === undefined) return undefined;
  const [red = 0, green = 0, blue = 0] = channels;
  return WEIGHTS.red * red + WEIGHTS.green * green + WEIGHTS.blue * blue;
}

function contrastRatio(first: string, second: string): number | undefined {
  const [one, other] = [luminance(first), luminance(second)];
  if (one === undefined || other === undefined) return undefined;
  return (Math.max(one, other) + FLARE) / (Math.min(one, other) + FLARE);
}

/** Against the block's `--color-panel`: each `--color-ansi-*` under 4.5:1 (`ansi-contrast`), `--color-activity`
 *  under 3:1, WCAG 1.4.11's non-text minimum (`activity-contrast`). */
export function contrastFindings(block: {
  readonly file: string;
  readonly definitions: readonly Definition[];
}): ContrastViolation[] {
  const panel = block.definitions.find(({ name }) => PANEL_TOKEN.test(name))?.value ?? "";
  return block.definitions.flatMap(({ name, value, line }): ContrastViolation[] => {
    const minimum = MINIMUMS.find(({ token }) => token.test(name));
    if (minimum === undefined) return [];
    const ratio = contrastRatio(value, panel);
    if (ratio === undefined || ratio >= minimum.ratio) return [];
    const shown = (Math.floor(ratio * TENTHS) / TENTHS).toFixed(1);
    return [{ rule: minimum.rule, file: block.file, line, match: `${name}: ${value} ${shown}:1` }];
  });
}
