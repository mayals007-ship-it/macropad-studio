export function showConfirm({
  title,
  body,
  confirmText = "Подтвердить",
  cancelText = "Отмена",
  danger = false,
}) {
  return new Promise((resolve) => {
    const overlay = document.createElement("div");
    overlay.className = "modal-overlay";
    overlay.innerHTML = `
      <div class="modal-card" role="dialog" aria-modal="true">
        <div class="modal-head">
          <span class="eyebrow">${danger ? "Внимание" : "Подтверждение"}</span>
          <h2 class="modal-title"></h2>
        </div>
        <div class="modal-body"></div>
        <div class="modal-actions">
          <button class="btn btn-ghost" type="button" data-modal-cancel></button>
          <button class="btn ${danger ? "btn-danger-solid" : "btn-primary"}" type="button" data-modal-confirm></button>
        </div>
      </div>
    `;

    overlay.querySelector(".modal-title").textContent = title;
    overlay.querySelector(".modal-body").innerHTML = body;
    overlay.querySelector("[data-modal-cancel]").textContent = cancelText;
    overlay.querySelector("[data-modal-confirm]").textContent = confirmText;

    const finish = (value) => {
      overlay.classList.add("is-leaving");
      setTimeout(() => overlay.remove(), 160);
      resolve(value);
    };

    overlay.querySelector("[data-modal-cancel]").addEventListener("click", () => finish(false));
    overlay.querySelector("[data-modal-confirm]").addEventListener("click", () => finish(true));
    overlay.addEventListener("click", (event) => {
      if (event.target === overlay) finish(false);
    });

    const onKey = (event) => {
      if (event.key === "Escape") {
        window.removeEventListener("keydown", onKey, true);
        finish(false);
      } else if (event.key === "Enter" && !event.target.closest("textarea")) {
        event.preventDefault();
        window.removeEventListener("keydown", onKey, true);
        finish(true);
      }
    };
    window.addEventListener("keydown", onKey, true);

    document.body.appendChild(overlay);
  });
}
