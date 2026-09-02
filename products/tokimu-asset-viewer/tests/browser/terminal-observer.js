const parameters = new URLSearchParams(window.location.search);
const endpoint = parameters.get("tokimu_observer");
const runId = parameters.get("tokimu_run");
const operation = parameters.get("tokimu_operation") ?? "asset-viewer-mvp3-live-bounded-console-witness";
const subjectId = crypto.randomUUID();
let sequence = 0;
let terminal = false;

function emit(event, detail = "") {
  if (endpoint === null || runId === null || terminal) return;
  sequence += 1;
  void fetch(endpoint, {
    method: "POST",
    mode: "no-cors",
    cache: "no-store",
    keepalive: true,
    headers: { "Content-Type": "text/plain;charset=UTF-8" },
    body: JSON.stringify({
      schemaVersion: 1,
      runId,
      subjectId,
      sequence,
      event,
      operation,
      detail: String(detail).slice(0, 4096),
    }),
  }).catch(() => {
    // Only the observer outside this page can classify channel loss.
  });
}

function inspect() {
  const state = document.documentElement.dataset.state;
  const detail = document.querySelector("#terminal-report, #report")?.textContent?.trim() ?? "";
  if (state === "complete") {
    emit("operation-completed", detail);
    terminal = true;
  } else if (state === "failed") {
    emit("structured-rejection", detail);
    terminal = true;
  }
}

emit("subject-started");
emit("operation-started");
window.setInterval(() => emit("heartbeat"), 5000);
window.addEventListener("error", (event) => emit("page-error", event.message));
window.addEventListener("unhandledrejection", (event) =>
  emit("page-error", String(event.reason)),
);
window.addEventListener("tokimu-witness-progress", (event) =>
  emit("heartbeat", String(event.detail ?? "progress")),
);
new MutationObserver(inspect).observe(document.documentElement, {
  attributes: true,
  attributeFilter: ["data-state"],
});
inspect();
