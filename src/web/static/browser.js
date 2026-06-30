async function loadObjects() {
  state.prefix = byId("prefixInput").value.trim();
  const params = new URLSearchParams();
  if (state.prefix) params.set("prefix", state.prefix);
  state.browser = await requestJson(`/api/objects/browse?${params.toString()}`);
  state.prefix = state.browser.prefix;
  state.entries = state.browser.entries;
  byId("prefixInput").value = state.prefix;
  renderPath();
  renderObjects();
}

function renderObjects() {
  const tbody = byId("objectTable");
  tbody.innerHTML = "";
  const folderCount = state.entries.filter((entry) => entry.kind === "folder").length;
  const fileCount = state.entries.length - folderCount;
  byId("objectCount").textContent = `${folderCount} 个目录，${fileCount} 个文件`;
  if (state.entries.length === 0) {
    tbody.innerHTML = '<tr><td colspan="4" class="empty-cell">当前目录为空</td></tr>';
    clearDetail();
    return;
  }

  state.entries.forEach((entry) => {
    const row = document.createElement("tr");
    row.tabIndex = 0;
    row.dataset.key = entry.key;
    row.className = `${entry.kind === "folder" ? "is-folder" : "is-file"} ${
      entry.key === state.selectedKey ? "is-selected" : ""
    }`;
    row.innerHTML = `
      <td>${entryLabel(entry)}</td>
      <td>${entry.kind === "folder" ? "-" : formatSize(entry.size)}</td>
      <td>${escapeHtml(entry.e_tag || "")}</td>
      <td>${escapeHtml(entry.last_modified || "")}</td>
    `;
    row.addEventListener("click", () => activateEntry(entry));
    row.addEventListener("keydown", (event) => {
      if (event.key === "Enter") activateEntry(entry);
    });
    tbody.appendChild(row);
  });
}

function entryLabel(entry) {
  const marker = `<span class="entry-marker ${entry.kind}" aria-hidden="true"></span>`;
  const name = entry.kind === "folder" ? `${entry.name}/` : entry.name;
  return `
    <span class="entry-name-cell" title="${escapeHtml(entry.key)}">
      ${marker}
      <span class="entry-name-text">${escapeHtml(name)}</span>
    </span>
  `;
}

function activateEntry(entry) {
  if (entry.kind === "folder") {
    openPrefix(entry.key);
  } else {
    selectObject(entry.key);
  }
}

async function openPrefix(prefix) {
  clearDetail();
  byId("prefixInput").value = prefix;
  await loadObjects();
}

function renderPath() {
  byId("upBtn").disabled = !state.browser?.parent_prefix && state.prefix === "";
  const nav = byId("breadcrumbs");
  nav.innerHTML = "";
  addCrumb(nav, "根目录", "");
  let current = "";
  state.prefix
    .split("/")
    .filter(Boolean)
    .forEach((part) => {
      current += `${part}/`;
      addCrumb(nav, part, current);
    });
}

function addCrumb(nav, label, prefix) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = label;
  button.className = prefix === state.prefix ? "is-current" : "";
  button.addEventListener("click", () => openPrefix(prefix));
  nav.appendChild(button);
}
