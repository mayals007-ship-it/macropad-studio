const CODE_MAP = {
  Space: "space",
  Enter: "enter",
  NumpadEnter: "numpadenter",
  Escape: "escape",
  Backspace: "backspace",
  Tab: "tab",
  Delete: "delete",
  Insert: "insert",
  Home: "home",
  End: "end",
  PageUp: "pageup",
  PageDown: "pagedown",
  ArrowLeft: "left",
  ArrowRight: "right",
  ArrowUp: "up",
  ArrowDown: "down",
  Minus: "minus",
  Equal: "equal",
  BracketLeft: "leftbracket",
  BracketRight: "rightbracket",
  Backslash: "backslash",
  Semicolon: "semicolon",
  Quote: "quote",
  Backquote: "grave",
  Comma: "comma",
  Period: "dot",
  Slash: "slash",
  CapsLock: "capslock",
  PrintScreen: "printscreen",
  ScrollLock: "scrolllock",
  Pause: "pause",
  NumLock: "numlock",
  NumpadDivide: "numpadslash",
  NumpadMultiply: "numpadasterisk",
  NumpadSubtract: "numpadminus",
  NumpadAdd: "numpadplus",
  NumpadDecimal: "numpaddot",
  NumpadEqual: "numpadequal",
};

const MODIFIER_CODES = new Set([
  "ControlLeft",
  "ControlRight",
  "ShiftLeft",
  "ShiftRight",
  "AltLeft",
  "AltRight",
  "MetaLeft",
  "MetaRight",
]);

export function eventToKey(event) {
  const code = event.code;

  if (code.startsWith("Key")) return code.slice(3).toLowerCase();
  if (code.startsWith("Digit")) return code.slice(5);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code.toLowerCase();
  if (/^Numpad[0-9]$/.test(code)) return code.toLowerCase();
  if (CODE_MAP[code]) return CODE_MAP[code];
  if (event.key && event.key.length === 1) return event.key.toLowerCase();
  return null;
}

export function eventModifiers(event) {
  const modifiers = [];
  if (event.ctrlKey) modifiers.push("ctrl");
  if (event.shiftKey) modifiers.push("shift");
  if (event.altKey) modifiers.push("alt");
  if (event.metaKey) modifiers.push("win");
  return modifiers;
}

export function captureNextKey(callback) {
  let finished = false;

  const handler = (event) => {
    if (MODIFIER_CODES.has(event.code)) return;
    const key = eventToKey(event);
    if (!key) return;

    event.preventDefault();
    event.stopPropagation();
    if (finished) return;
    finished = true;
    window.removeEventListener("keydown", handler, true);
    callback({ key, modifiers: eventModifiers(event) });
  };

  window.addEventListener("keydown", handler, true);

  return () => {
    finished = true;
    window.removeEventListener("keydown", handler, true);
  };
}
