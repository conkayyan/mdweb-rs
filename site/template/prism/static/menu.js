const menu = document.querySelector(".topbar .menu");
if (menu) {
  const desktop = matchMedia("(min-width: 721px) and (hover: hover) and (pointer: fine)");
  let closeTimer;
  menu.classList.add("flyouts");

  function position(branch) {
    const panel = branch.querySelector(":scope > ul");
    const row = branch.parentElement.getBoundingClientRect();
    const width = panel.offsetWidth;
    const left = row.left - width + 1;
    panel.style.left = Math.max(8, left >= 8 ? left : Math.min(row.right - 1, innerWidth - width - 8)) + "px";
    panel.style.top = Math.max(8, Math.min(row.top - 5, innerHeight - panel.offsetHeight - 8)) + "px";
  }

  function selectRow(row) {
    for (const sibling of row.parentElement.children) {
      if (sibling !== row) {
        sibling.querySelectorAll("details[open]").forEach(branch => { branch.open = false; });
      }
    }
  }

  function closeMenu() {
    clearTimeout(closeTimer);
    menu.open = false;
    menu.querySelectorAll("details[open]").forEach(branch => { branch.open = false; });
  }

  menu.addEventListener("pointerover", event => {
    if (!desktop.matches || event.pointerType !== "mouse") return;
    clearTimeout(closeTimer);
    menu.open = true;
    const row = event.target.closest(".menu-node");
    if (!row || row.contains(event.relatedTarget)) return;
    selectRow(row);
    const branch = row.querySelector(":scope > details");
    if (branch) {
      branch.open = true;
      position(branch);
    }
  });
  menu.addEventListener("pointerleave", event => {
    if (desktop.matches && event.pointerType === "mouse") closeTimer = setTimeout(closeMenu, 180);
  });

  menu.addEventListener("toggle", event => {
    const branch = event.target;
    if (!branch.open) {
      branch.querySelectorAll("details[open]").forEach(child => { child.open = false; });
    } else if (branch !== menu) {
      selectRow(branch.parentElement);
      if (desktop.matches) position(branch);
    }
  }, true);

  menu.addEventListener("keydown", event => {
    if (event.key !== "Escape") return;
    const branch = event.target.closest("details[open]");
    if (branch) {
      branch.open = false;
      branch.querySelector("summary").focus();
      event.preventDefault();
    }
  });
  menu.addEventListener("focusout", event => {
    if (event.relatedTarget && !menu.contains(event.relatedTarget)) closeMenu();
  });
  document.addEventListener("pointerdown", event => {
    if (menu.open && !menu.contains(event.target)) closeMenu();
  });
  function reposition() {
    if (desktop.matches) menu.querySelectorAll("details[open]").forEach(position);
  }
  document.addEventListener("scroll", reposition, true);
  window.addEventListener("resize", reposition);
  desktop.addEventListener("change", closeMenu);
}
