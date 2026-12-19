const MOD_LABELS = {
  ctrl: "Ctrl",
  shift: "Shift",
  alt: "Alt",
  win: "Win",
  rctrl: "R.Ctrl",
  rshift: "R.Shift",
  ralt: "R.Alt",
  rwin: "R.Win",
  opt: "Alt",
  cmd: "Win",
  ropt: "R.Alt",
  rcmd: "R.Win",
};

const KEY_LABELS = {
  enter: "Enter",
  return: "Enter",
  escape: "Esc",
  esc: "Esc",
  backspace: "Backspace",
  tab: "Tab",
  space: "Space",
  delete: "Del",
  del: "Del",
  insert: "Ins",
  ins: "Ins",
  left: "←",
  right: "→",
  up: "↑",
  down: "↓",
  pageup: "PgUp",
  pgup: "PgUp",
  pagedown: "PgDn",
  pgdn: "PgDn",
  home: "Home",
  end: "End",
  printscreen: "PrtSc",
  scrolllock: "ScrLk",
  capslock: "Caps",
  numlock: "Num",
  application: "Menu",
  minus: "−",
  equal: "=",
  semicolon: ";",
  quote: "'",
  comma: ",",
  dot: ".",
  slash: "/",
  backslash: "\\",
  grave: "`",
};

const MEDIA_LABELS = {
  play: "Play / Pause",
  mute: "Mute",
  volumeup: "Громче",
  volumedown: "Тише",
  next: "Следующий трек",
  prev: "Предыдущий трек",
  previous: "Предыдущий трек",
  stop: "Стоп",
  brightnessup: "Ярче",
  brightnessdown: "Тусклее",
  calculator: "Калькулятор",
  screenlock: "Блокировка",
  favorites: "Избранное",
  webpagehome: "Домой",
  webpageback: "Назад",
  webpageforward: "Вперёд",
};

export function esc(value) {
  return String(value ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

export function keyLabel(key) {
  if (!key) return "—";
  const lower = String(key).toLowerCase();
  if (KEY_LABELS[lower]) return KEY_LABELS[lower];
  if (lower.startsWith("f") && /^f\d+$/.test(lower)) return lower.toUpperCase();
  if (lower.length === 1) return lower.toUpperCase();
  return key;
}

export function modsLabel(mods = []) {
  return mods.map((mod) => MOD_LABELS[String(mod).toLowerCase()] ?? mod).join(" + ");
}

export function comboLabel(key, mods = []) {
  return [modsLabel(mods), keyLabel(key)].filter(Boolean).join(" + ");
}

const VIRTUAL_TRIGGER_KEYS = {
  "btn-1": "f13",
  "btn-2": "f14",
  "btn-3": "f15",
  "btn-4": "f16",
  "btn-5": "f17",
  "btn-6": "f18",
  "knob-ccw": "f19",
  "knob-press": "f20",
  "knob-cw": "f21",
};

export function controlTrigger(controlId) {
  const key = VIRTUAL_TRIGGER_KEYS[controlId];
  return key ? `rctrl-ralt-rshift-${key}` : null;
}

function layerLabel(layerId, layers) {
  const layer = layers?.find((item) => item.id === layerId);
  if (layer?.name) return layer.name;
  const match = /^layer-(\d+)$/.exec(String(layerId ?? ""));
  return match ? `Слой ${match[1]}` : String(layerId ?? "—");
}

export function formatAction(value, layers) {
  const binding = value?.binding ?? value;
  if (!binding) return "Не настроено";
  if (binding.kind === "script") return "Сценарий";
  if (binding.kind === "layer_switch") {
    const action = binding.action;
    if (action?.type === "next") return "Следующий слой";
    if (action?.type === "prev") return "Предыдущий слой";
    if (action?.type === "set") return `Слой: ${layerLabel(action.layerId, layers)}`;
    return "Переключение слоя";
  }
  const action = binding.action;
  if (!action) return "Не настроено";

  switch (action.type) {
    case "key":
      return comboLabel(action.key, action.modifiers);
    case "sequence": {
      const count = action.chords?.length ?? 0;
      const first = action.chords?.[0];
      const suffix = count === 1 && first ? ` · ${comboLabel(first.key, first.modifiers)}` : "";
      return `${count} ${pressWord(count)}${suffix}`;
    }
    case "media":
      return MEDIA_LABELS[String(action.key).toLowerCase()] ?? `Медиа: ${action.key}`;
    case "mouse": {
      const mouse = action.action;
      if (!mouse) return "Мышь";
      if (mouse.type === "wheel") return `Колесо ${mouse.delta > 0 ? "+" : ""}${mouse.delta}`;
      if (mouse.type === "click") return `Клик · ${mouse.button}`;
      if (mouse.type === "move") return `Мышь · ${mouse.dx}, ${mouse.dy}`;
      return "Мышь";
    }
    case "none":
      return "Ничего";
    default:
      return action.type;
  }
}

export function controlSummary(control) {
  return formatAction(control?.binding);
}

export function isNative(control) {
  const binding = control?.binding ?? control;
  return binding?.kind === "native";
}

function pressWord(count) {
  const mod10 = count % 10;
  const mod100 = count % 100;
  if (mod10 === 1 && mod100 !== 11) return "нажатие";
  if (mod10 >= 2 && mod10 <= 4 && !(mod100 >= 12 && mod100 <= 14)) return "нажатия";
  return "нажатий";
}
