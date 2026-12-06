const screens = {
  keys: {
    title: "Кнопки",
    subtitle: "Настройте, что делает каждая клавиша и энкодер.",
    hint: "6 кнопок · 1 энкодер · 1 слой",
  },
  lighting: {
    title: "Подсветка",
    subtitle: "Режим и цвет подсветки, которые понимает прошивка.",
    hint: "Цвет задаётся на всё устройство",
  },
  scripts: {
    title: "Сценарии",
    subtitle: "Цепочки действий, которые запускаются одной кнопкой.",
    hint: "Сложные сценарии выполняет агент",
  },
  device: {
    title: "Устройство",
    subtitle: "Состояние макропада, чтение конфигурации и бэкап.",
    hint: "USB 1189:8840",
  },
  settings: {
    title: "Настройки",
    subtitle: "Автозапуск, трей и поведение приложения.",
    hint: "Всё хранится локально",
  },
};

const navItems = [...document.querySelectorAll(".nav-item")];
const titleEl = document.getElementById("screen-title");
const subtitleEl = document.getElementById("screen-subtitle");
const hintEl = document.getElementById("hint");

function selectScreen(name) {
  const screen = screens[name] ?? screens.keys;
  navItems.forEach((item) => {
    item.classList.toggle("is-active", item.dataset.screen === name);
  });
  titleEl.textContent = screen.title;
  subtitleEl.textContent = screen.subtitle;
  hintEl.textContent = screen.hint;
}

navItems.forEach((item) => {
  item.addEventListener("click", () => selectScreen(item.dataset.screen));
});

selectScreen("keys");
