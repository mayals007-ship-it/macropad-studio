let container = null;

function ensureContainer() {
  if (container) return container;
  container = document.createElement("div");
  container.className = "toast-stack";
  document.body.appendChild(container);
  return container;
}

export function showToast(message, type = "info", timeout = 4200) {
  const stack = ensureContainer();
  const toast = document.createElement("div");
  toast.className = `toast toast-${type}`;
  toast.innerHTML = `
    <span class="toast-dot"></span>
    <span class="toast-text"></span>
    <button class="toast-close" type="button" aria-label="Закрыть">×</button>
  `;
  toast.querySelector(".toast-text").textContent = message;
  const close = () => {
    toast.classList.add("is-leaving");
    setTimeout(() => toast.remove(), 180);
  };
  toast.querySelector(".toast-close").addEventListener("click", close);
  stack.appendChild(toast);
  setTimeout(close, timeout);
}
