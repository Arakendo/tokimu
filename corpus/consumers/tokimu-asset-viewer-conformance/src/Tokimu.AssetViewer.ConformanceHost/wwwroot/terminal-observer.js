const parameters = new URLSearchParams(window.location.search);
const endpoint = parameters.get("tokimu_observer");
const runId = parameters.get("tokimu_run");
const subjectId = crypto.randomUUID();
let sequence = 0;
let terminal = false;

function emit(event, detail = "") {
  if (endpoint === null || runId === null || terminal) return;
  sequence += 1;
  const body = JSON.stringify({
    schemaVersion: 1,
    runId,
    subjectId,
    sequence,
    event,
    operation: "asset-viewer-package-non-root-host-with-bounded-console",
    detail: String(detail).slice(0, 4096),
  });
  void fetch(endpoint, {
    method: "POST",
    mode: "no-cors",
    cache: "no-store",
    keepalive: true,
    headers: { "Content-Type": "text/plain;charset=UTF-8" },
    body,
  }).catch(() => {
    // Only the out-of-page observer can classify loss of this channel.
  });
}

function inspectObservation() {
  const observation = document.querySelector("#observation")?.textContent?.trim() ?? "";
  if (observation.startsWith("ready;")) {
    const thumbnails = [...document.querySelectorAll("[data-thumbnail]")];
    if (
      thumbnails.length !== 2 ||
      thumbnails.some((thumbnail) => !thumbnail.complete || thumbnail.naturalWidth <= 0) ||
      document.querySelector('[data-thumbnail-status="partial"]') === null ||
      document.querySelector("#disposal-probe") !== null ||
      document.querySelectorAll('[data-tokimu-asset-viewer-component-state="ready"] canvas').length !== 1
    ) return;
    const isolation = observation
      .split("\n")
      .find((line) => line.startsWith("component-sessions-isolated=")) ?? "";
    const cache = observation
      .split("\n")
      .find((line) => line.startsWith("thumbnail-grid=")) ?? "";
    emit(
      "operation-completed",
      `${isolation}\n${cache}\nthumbnail-images=${thumbnails.length}; ` +
        "thumbnail-images-decoded=True; remaining-viewer-canvases=1; " +
        `disposal-probe-removed=True\n${observation}`,
    );
    terminal = true;
  } else if (observation.startsWith("Asset Viewer startup failed:")) {
    emit("structured-rejection", observation);
    terminal = true;
  }
}

emit("subject-started");
emit("operation-started");
window.setInterval(() => {
  emit("heartbeat");
  inspectObservation();
}, 1000);
window.addEventListener("error", (event) => emit("page-error", event.message));
window.addEventListener("unhandledrejection", (event) =>
  emit("page-error", String(event.reason)),
);

const observer = new MutationObserver(inspectObservation);
observer.observe(document.documentElement, { childList: true, subtree: true, characterData: true });
inspectObservation();
