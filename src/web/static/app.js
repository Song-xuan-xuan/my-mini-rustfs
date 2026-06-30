const state = {
  entries: [],
  selectedKey: null,
  prefix: "",
  browser: null,
  config: null,
};

const byId = (id) => document.getElementById(id);

function appendLog(message, level = "info") {
  const item = document.createElement("li");
  item.className = level;
  item.textContent = `[${new Date().toLocaleTimeString()}] ${message}`;
  byId("activityLog").prepend(item);
}

function setBusy(button, isBusy) {
  if (!button) return;
  button.disabled = isBusy;
}

async function requestJson(url, options = {}) {
  const response = await fetch(url, {
    headers: { "Content-Type": "application/json" },
    ...options,
  });
  const payload = await response.json();
  if (!response.ok || !payload.ok) {
    throw new Error(payload.error || `请求失败: ${response.status}`);
  }
  return payload.data;
}

function postJson(url, body) {
  return requestJson(url, {
    method: "POST",
    body: JSON.stringify(body),
  });
}

function formatSize(size) {
  if (!Number.isFinite(size)) return "-";
  if (size < 1024) return `${size} B`;
  if (size < 1024 * 1024) return `${(size / 1024).toFixed(1)} KiB`;
  if (size < 1024 * 1024 * 1024) return `${(size / 1024 / 1024).toFixed(1)} MiB`;
  return `${(size / 1024 / 1024 / 1024).toFixed(1)} GiB`;
}

function setText(id, value) {
  byId(id).textContent = value || "-";
}

function setConfigView(config) {
  state.config = config;
  byId("connectionText").textContent = config.endpoint;
  byId("currentBucketBadge").textContent = `Bucket: ${config.bucket}`;
  byId("bucketName").value = config.bucket;
}

async function loadConfig() {
  const config = await requestJson("/api/config");
  setConfigView(config);
}

async function loadBuckets() {
  const buckets = await requestJson("/api/buckets");
  const list = byId("bucketList");
  list.innerHTML = "";
  buckets.forEach((bucket) => {
    const option = document.createElement("option");
    option.value = bucket.name;
    option.textContent = bucket.name;
    option.selected = state.config?.bucket === bucket.name;
    list.appendChild(option);
  });
}

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function clearDetail() {
  state.selectedKey = null;
  ["detailKey", "detailBucket", "detailSize", "detailEtag", "detailSha", "detailModified"].forEach(
    (id) => setText(id, "-"),
  );
  byId("selectedBadge").textContent = "未选择";
}

async function selectObject(key) {
  state.selectedKey = key;
  renderObjects();
  byId("selectedBadge").textContent = "已选择";
  byId("downloadObject").value = key;
  byId("sourceKey").value = key;
  await showObjectDetail(key);
}

async function showObjectDetail(key) {
  try {
    const params = new URLSearchParams({ key });
    const detail = await requestJson(`/api/objects/stat?${params.toString()}`);
    setText("detailKey", detail.key);
    setText("detailBucket", detail.bucket);
    setText("detailSize", `${formatSize(detail.size)} (${detail.size} bytes)`);
    setText("detailEtag", detail.e_tag);
    setText("detailSha", detail.sha256);
    setText("detailModified", detail.last_modified);
  } catch (error) {
    appendLog(error.message, "error");
  }
}

async function runAction(button, action) {
  setBusy(button, true);
  try {
    await action();
  } catch (error) {
    appendLog(error.message, "error");
  } finally {
    setBusy(button, false);
  }
}

async function refreshAll() {
  await loadConfig();
  await Promise.all([loadBuckets(), loadObjects()]);
}

async function uploadPath() {
  const localPath = byId("uploadPath").value.trim();
  const objectName = byId("uploadObject").value.trim();
  const data = await postJson("/api/objects/upload-path", {
    local_path: localPath,
    object_name: objectName || null,
  });
  appendLog(data.message);
  await loadObjects();
}

async function downloadPath() {
  const data = await postJson("/api/objects/download-path", {
    object_name: byId("downloadObject").value.trim(),
    local_path: byId("downloadPath").value.trim(),
  });
  appendLog(data.message);
}

async function deleteSelected() {
  if (!state.selectedKey) {
    appendLog("请选择对象", "error");
    return;
  }
  if (!confirm(`删除 ${state.selectedKey}?`)) return;
  const params = new URLSearchParams({ key: state.selectedKey });
  const data = await requestJson(`/api/objects?${params.toString()}`, { method: "DELETE" });
  appendLog(data.message);
  clearDetail();
  await loadObjects();
}

async function copySelected() {
  const data = await postJson("/api/objects/copy", {
    source_key: byId("sourceKey").value.trim(),
    dest_key: byId("destKey").value.trim(),
  });
  appendLog(data.message);
  await loadObjects();
}

async function moveSelected() {
  const data = await postJson("/api/objects/move", {
    source_key: byId("sourceKey").value.trim(),
    dest_key: byId("destKey").value.trim(),
  });
  appendLog(data.message);
  clearDetail();
  await loadObjects();
}

async function uploadDir() {
  const data = await postJson("/api/objects/upload-dir", {
    local_dir: byId("directoryPath").value.trim(),
    prefix: byId("directoryPrefix").value.trim(),
  });
  appendLog(`目录上传完成：成功 ${data.success_count} 个，失败 ${data.fail_count} 个`);
  await loadObjects();
}

async function syncDir() {
  const data = await postJson("/api/objects/sync", {
    local_dir: byId("directoryPath").value.trim(),
    prefix: byId("directoryPrefix").value.trim(),
  });
  appendLog(
    `同步完成：上传 ${data.uploaded_count} 个，跳过 ${data.skipped_count} 个，失败 ${data.failed_count} 个`,
  );
  await loadObjects();
}

async function createBucket() {
  const bucket = byId("bucketName").value.trim();
  const data = await postJson(`/api/buckets/${encodeURIComponent(bucket)}`, {});
  appendLog(data.message);
  await loadBuckets();
}

async function deleteBucket() {
  const bucket = byId("bucketName").value.trim();
  if (!bucket || !confirm(`删除 bucket ${bucket}?`)) return;
  const data = await requestJson(`/api/buckets/${encodeURIComponent(bucket)}`, { method: "DELETE" });
  appendLog(data.message);
  await loadBuckets();
}

async function useBucket() {
  const bucket = byId("bucketName").value.trim();
  const config = await postJson("/api/config/bucket", { bucket });
  setConfigView(config);
  state.prefix = "";
  byId("prefixInput").value = "";
  clearDetail();
  await Promise.all([loadBuckets(), loadObjects()]);
  appendLog(`当前 bucket 已切换为: ${config.bucket}`);
}

function bindEvents() {
  byId("refreshBtn").addEventListener("click", () => runAction(byId("refreshBtn"), refreshAll));
  byId("prefixInput").addEventListener("keydown", (event) => {
    if (event.key === "Enter") runAction(byId("refreshBtn"), loadObjects);
  });
  byId("upBtn").addEventListener("click", () => {
    const parent = state.browser?.parent_prefix ?? "";
    runAction(byId("upBtn"), () => openPrefix(parent));
  });
  byId("bucketList").addEventListener("change", (event) => {
    byId("bucketName").value = event.target.value;
  });
  byId("uploadForm").addEventListener("submit", (event) => {
    event.preventDefault();
    runAction(event.submitter, uploadPath);
  });
  byId("downloadForm").addEventListener("submit", (event) => {
    event.preventDefault();
    runAction(event.submitter, downloadPath);
  });
  byId("deleteBtn").addEventListener("click", () => runAction(byId("deleteBtn"), deleteSelected));
  byId("copyBtn").addEventListener("click", () => runAction(byId("copyBtn"), copySelected));
  byId("moveBtn").addEventListener("click", () => runAction(byId("moveBtn"), moveSelected));
  byId("uploadDirBtn").addEventListener("click", () => runAction(byId("uploadDirBtn"), uploadDir));
  byId("syncBtn").addEventListener("click", () => runAction(byId("syncBtn"), syncDir));
  byId("useBucketBtn").addEventListener("click", () => runAction(byId("useBucketBtn"), useBucket));
  byId("createBucketBtn").addEventListener("click", () =>
    runAction(byId("createBucketBtn"), createBucket),
  );
  byId("deleteBucketBtn").addEventListener("click", () =>
    runAction(byId("deleteBucketBtn"), deleteBucket),
  );
  byId("clearLogBtn").addEventListener("click", () => {
    byId("activityLog").innerHTML = "";
  });
}

document.addEventListener("DOMContentLoaded", async () => {
  bindEvents();
  try {
    await refreshAll();
    appendLog("界面已就绪");
  } catch (error) {
    appendLog(error.message, "error");
  }
});
