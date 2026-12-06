import { esc, keyLabel } from "./format.js";

const letters = "abcdefghijklmnopqrstuvwxyz".split("");
const digits = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
const fkeys = Array.from({ length: 24 }, (_, index) => `f${index + 1}`);

const control = [
  "enter",
  "escape",
  "tab",
  "space",
  "backspace",
  "delete",
  "insert",
  "capslock",
  "printscreen",
  "scrolllock",
  "pause",
  "application",
];

const navigation = [
  "left",
  "right",
  "up",
  "down",
  "home",
  "end",
  "pageup",
  "pagedown",
];

const symbols = [
  "minus",
  "equal",
  "leftbracket",
  "rightbracket",
  "backslash",
  "semicolon",
  "quote",
  "grave",
  "comma",
  "dot",
  "slash",
];

const numpad = [
  "numlock",
  "numpadslash",
  "numpadasterisk",
  "numpadminus",
  "numpadplus",
  "numpadenter",
  "numpad1",
  "numpad2",
  "numpad3",
  "numpad4",
  "numpad5",
  "numpad6",
  "numpad7",
  "numpad8",
  "numpad9",
  "numpad0",
  "numpaddot",
  "numpadequal",
];

export const KEY_GROUPS = [
  { label: "Буквы", keys: letters },
  { label: "Цифры", keys: digits },
  { label: "F-клавиши", keys: fkeys },
  { label: "Управление", keys: control },
  { label: "Навигация", keys: navigation },
  { label: "Символы", keys: symbols },
  { label: "NumPad", keys: numpad },
];

export const MODIFIERS = [
  ["ctrl", "Ctrl"],
  ["shift", "Shift"],
  ["alt", "Alt"],
  ["win", "Win"],
];

const ALL_KEYS = new Set(KEY_GROUPS.flatMap((group) => group.keys));

export function keyOptionsHtml(selected) {
  const custom =
    selected && !ALL_KEYS.has(selected)
      ? `<option value="${esc(selected)}" selected>${esc(keyLabel(selected))}</option>`
      : "";

  return (
    custom +
    KEY_GROUPS.map(
      (group) => `
      <optgroup label="${group.label}">
        ${group.keys
          .map(
            (key) =>
              `<option value="${key}"${key === selected ? " selected" : ""}>${keyLabel(key)}</option>`,
          )
          .join("")}
      </optgroup>
    `,
    ).join("")
  );
}

export function modifierButtons(activeModifiers, dataAttribute, extraAttributes = "") {
  return MODIFIERS.map(([value, label]) => {
    const active = activeModifiers.includes(value) ? " is-active" : "";
    return `<button class="mod-chip${active}" type="button" ${dataAttribute}="${value}" ${extraAttributes}>${label}</button>`;
  }).join("");
}
