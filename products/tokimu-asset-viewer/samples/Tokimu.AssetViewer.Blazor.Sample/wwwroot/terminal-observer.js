const parameters = new URLSearchParams(window.location.search);
const endpoint = parameters.get("tokimu_observer");
const runId = parameters.get("tokimu_run");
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
      operation: "asset-viewer-package-only-handoff-sample",
      detail: String(detail).slice(0, 4096),
    }),
  }).catch(() => {
    // Only the observer outside this page can classify channel loss.
  });
}

function inspect() {
  const result = document.querySelector("#witness-result");
  const status = result?.dataset.status;
  if (status === "complete") {
    emit("operation-completed", result.textContent?.trim() ?? "");
    terminal = true;
  } else if (status === "failed") {
    emit("structured-rejection", result.textContent?.trim() ?? "");
    terminal = true;
  }
}

if (endpoint !== null && runId !== null) {
  emit("subject-started");
  emit("operation-started");
  window.setInterval(() => {
    emit("heartbeat");
    inspect();
  }, 1000);
  window.addEventListener("error", (event) => emit("page-error", event.message));
  window.addEventListener("unhandledrejection", (event) => emit("page-error", String(event.reason)));
  new MutationObserver(inspect).observe(document.documentElement, {
    childList: true,
    subtree: true,
    characterData: true,
    attributes: true,
  });
  inspect();
}
