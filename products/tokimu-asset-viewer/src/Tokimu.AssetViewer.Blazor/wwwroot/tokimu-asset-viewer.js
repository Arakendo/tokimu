const protocolVersion = "tokimu-asset-viewer-mvp1-v1";
const sessionsByHost = new WeakMap();
let nextSessionScope = 1;
const twoDimensionalControls = Object.freeze(["pan", "zoom", "fit", "reset"]);
const threeDimensionalControls = Object.freeze(["orbit", "pan", "zoom", "fit", "reset"]);
const pngCaptureMaxPixels = 16_777_216;
const pngCaptureMaxEncodedBytes = 32 * 1024 * 1024;
let wasmBindingsInitialization;
const formatCapabilities = Object.freeze({
  svg: Object.freeze({
    coverage: "selected-files",
    preview: true,
    presentationStatuses: Object.freeze(["complete"]),
    itemManifest: true,
    inspectItems: true,
    picking: true,
    appearanceOverrides: true,
    controls: twoDimensionalControls,
    pngCapture: true,
  }),
  glb: Object.freeze({
    coverage: "selected-files",
    preview: true,
    presentationStatuses: Object.freeze(["complete", "partial"]),
    itemManifest: true,
    inspectItems: true,
    picking: true,
    appearanceOverrides: true,
    controls: threeDimensionalControls,
    pngCapture: true,
  }),
  png: Object.freeze({
    coverage: "selected-files",
    preview: true,
    presentationStatuses: Object.freeze(["complete"]),
    itemManifest: false,
    inspectItems: false,
    picking: false,
    appearanceOverrides: false,
    controls: twoDimensionalControls,
    pngCapture: true,
  }),
  jpeg: Object.freeze({
    coverage: "selected-files",
    preview: true,
    presentationStatuses: Object.freeze(["complete"]),
    itemManifest: false,
    inspectItems: false,
    picking: false,
    appearanceOverrides: false,
    controls: twoDimensionalControls,
    pngCapture: true,
  }),
  cgm: Object.freeze({
    coverage: "selected-files",
    preview: true,
    presentationStatuses: Object.freeze(["complete", "partial", "diagnostic-only"]),
    itemManifest: true,
    inspectItems: true,
    picking: true,
    appearanceOverrides: true,
    controls: twoDimensionalControls,
    pngCapture: true,
  }),
  fbx: Object.freeze({
    coverage: "selected-files",
    preview: true,
    presentationStatuses: Object.freeze(["partial"]),
    itemManifest: true,
    inspectItems: true,
    picking: true,
    appearanceOverrides: true,
    controls: threeDimensionalControls,
    pngCapture: true,
  }),
});
const mvp1Capabilities = Object.freeze({
  formats: Object.freeze(["svg", "glb", "png", "jpeg", "cgm", "fbx"]),
  formatProfiles: formatCapabilities,
  load: true,
  replace: true,
  unload: true,
  resizeDpi: true,
  canvasFocusPointerCapture: true,
  manifest: true,
  targetIds: true,
  picking: true,
  viewControls: true,
  toolbarKeyboardBindings: true,
  mouseViewControls: true,
  presentationOverrides: true,
  opacity: false,
  pngCapture: true,
  console: true,
});

function classifyLoadFailure(error) {
  const detail = String(error);
  const normalized = detail.toLowerCase();
  if (
    normalized.includes("limit") ||
    normalized.includes("overflow") ||
    normalized.includes("maximum") ||
    normalized.includes("too large")
  ) {
    return Object.freeze({
      kind: "resource-limit",
      owner: "product-adapter",
      stage: "resource-limit",
      code: "candidate-resource-limit-exceeded",
    });
  }
  if (
    normalized.includes("-decode:") ||
    normalized.includes("svg-not-utf8") ||
    normalized.includes("source-scene:") ||
    normalized.includes("invalid glb") ||
    normalized.includes("invalid gltf") ||
    normalized.includes("unexpected end of") ||
    normalized.includes("truncated")
  ) {
    return Object.freeze({
      kind: "decode-failed",
      owner: "importer-adapter",
      stage: "import",
      code: "source-decode-failed",
    });
  }
  if (
    normalized.includes("format-unsupported") ||
    normalized.includes("profile-unavailable") ||
    normalized.includes("profile-requires") ||
    normalized.includes("profile-mismatch") ||
    normalized.includes("presentation-unavailable") ||
    normalized.includes("requires a viewbox for the documentviewbox policy") ||
    normalized.includes("deferred-by") ||
    normalized.includes("outside the admitted") ||
    normalized.includes("unexecuted-")
  ) {
    return Object.freeze({
      kind: "not-enabled",
      owner: "product-adapter",
      stage: "admission",
      code: "product-profile-not-enabled",
    });
  }
  if (
    normalized.includes("-vector:") ||
    normalized.includes("-geometry:") ||
    normalized.includes("-fill:") ||
    normalized.includes("-stroke:") ||
    normalized.includes("polybezier") ||
    normalized.includes("produced-no-geometry") ||
    normalized.includes("produced-no-triangles") ||
    normalized.includes("degenerate-prepared-triangle") ||
    normalized.includes("index-outside") ||
    normalized.includes("coordinate-outside")
  ) {
    return Object.freeze({
      kind: "lowering-failed",
      owner: "preparation-adapter",
      stage: "preparation",
      code: "source-geometry-not-supported",
    });
  }
  return Object.freeze({
    kind: "presentation-failed",
    owner: "renderer-provider",
    stage: "presentation",
    code: "candidate-presentation-failed",
  });
}

function loadFailureStatus(fileName, classification, hadCommittedView) {
  const lead = classification.kind === "not-enabled"
    ? `${fileName} is not enabled in this viewer yet.`
    : classification.kind === "decode-failed"
      ? `Tokimu could not decode ${fileName}.`
      : classification.kind === "lowering-failed"
        ? `${fileName} was decoded, but some geometry is not supported.`
        : classification.kind === "resource-limit"
          ? `${fileName} exceeds this viewer's current limits.`
          : `Tokimu could not present ${fileName}.`;
  const containment = hadCommittedView
    ? "The previous view was kept."
    : "Nothing was replaced.";
  return `${lead} ${containment} Open the diagnostics console for technical details.`;
}

/**
 * Returns immutable package/browser protocol evidence for the MVP 0 packaging
 * spike. This is not yet a viewer-session factory.
 */
export function observeAssetViewerProtocol() {
  return Object.freeze({
    kind: "tokimu-asset-viewer-protocol",
    protocolVersion,
    authority: "mvp0-packaging-spike-not-viewer-api",
  });
}

/**
 * Creates one host-element-scoped MVP 1 session. Asset loading and rendering
 * remain outside this bounded lifecycle proof.
 */
export function createAssetViewerSession(host, options = {}) {
  validateHost(host);

  const expectedProtocolVersion = options.expectedProtocolVersion ?? protocolVersion;
  if (expectedProtocolVersion !== protocolVersion) {
    throw new Error(
      `asset-viewer-protocol-mismatch: expected=${expectedProtocolVersion}; actual=${protocolVersion}`,
    );
  }

  if (sessionsByHost.has(host)) {
    throw new Error("asset-viewer-host-already-owned");
  }
  if (nextSessionScope > 0xffffffff) {
    throw new Error("asset-viewer-session-scope-exhausted");
  }

  const previousMarker = host.getAttribute("data-tokimu-asset-viewer");
  const canvas = createSurfaceCanvas(host, options);
  const sessionScope = nextSessionScope;
  nextSessionScope += 1;
  const session = new AssetViewerSession(
    host,
    canvas,
    previousMarker,
    sessionScope,
    options,
  );
  sessionsByHost.set(host, session);
  host.setAttribute("data-tokimu-asset-viewer", "initializing");
  return session;
}

class AssetViewerSession {
  #host;
  #canvas;
  #previousMarker;
  #sessionScope;
  #options;
  #state = "initializing";
  #surface = null;
  #surfaceObservation = null;
  #contentObservation = null;
  #manifestObservation = null;
  #warningPanel = null;
  #toolbar = null;
  #orbitButtons = [];
  #resizeObserver = null;
  #eventCleanup = [];
  #loadAttempts = 0;
  #loadsCommitted = 0;
  #loadsFailed = 0;
  #unloadsCommitted = 0;
  #focusRequests = 0;
  #pointerCaptures = 0;
  #pointerReleases = 0;
  #capturedPointers = new Set();
  #selectedTargetId = null;
  #viewObservation = null;
  #presentationObservation = null;
  #dragGesture = null;
  #consolePanel = null;
  #consoleTranscript = null;
  #consoleInput = null;
  #consoleLines = [];
  #consoleHistory = [];
  #consoleHistoryIndex = 0;
  #consoleTruncations = 0;
  #diagnostics = [];
  #fileInputCleanup = null;

  constructor(host, canvas, previousMarker, sessionScope, options) {
    this.#host = host;
    this.#canvas = canvas;
    this.#previousMarker = previousMarker;
    this.#sessionScope = sessionScope;
    this.#options = options;
  }

  async initialize() {
    if (this.#state !== "initializing") {
      throw new Error(`asset-viewer-session-cannot-initialize-from-${this.#state}`);
    }

    try {
      this.#resizeCanvas();
      const factory = this.#options.surfaceFactory ?? createTokimuWebGpuSurface;
      this.#surface = await factory(this.#canvas, this.#sessionScope);
      this.#surfaceObservation = await this.#surface.observe();
      this.#recordDiagnostic(
        "info",
        "renderer-provider",
        "initialization",
        "surface-ready",
        this.#surfaceObservation,
      );
      this.#manifestObservation = this.#readManifest();
      this.#installWarningPanel();
      this.#installToolbar();
      this.#installConsole();
      this.#refreshWarningPanel();
      this.#refreshToolbar();
      this.#installResizeObserver();
      this.#installLocalInputOwnership();
      this.#state = "ready";
      this.#host.setAttribute("data-tokimu-asset-viewer", "ready");
      return this.observe();
    } catch (error) {
      this.dispose();
      throw error;
    }
  }

  observe() {
    return Object.freeze({
      kind: "tokimu-asset-viewer-session",
      protocolVersion,
      state: this.#state,
      surface: this.#surfaceObservation,
      content: this.#contentObservation,
      manifest: this.#manifestObservation,
      selectedTargetId: this.#selectedTargetId,
      view: this.#viewObservation,
      presentation: this.#presentationObservation,
      console: Object.freeze({
        open: this.#consolePanel?.hidden === false,
        lines: this.#consoleLines.length,
        characters: this.#consoleLines.join("\n").length,
        history: this.#consoleHistory.length,
        truncations: this.#consoleTruncations,
      }),
      capabilities: mvp1Capabilities,
      lifecycle: Object.freeze({
        loadAttempts: this.#loadAttempts,
        loadsCommitted: this.#loadsCommitted,
        loadsFailed: this.#loadsFailed,
        unloadsCommitted: this.#unloadsCommitted,
      }),
      input: Object.freeze({
        focusRequests: this.#focusRequests,
        pointerCaptures: this.#pointerCaptures,
        pointerReleases: this.#pointerReleases,
        activePointerCaptures: this.#capturedPointers.size,
      }),
      authority: "mvp7-host-webgpu-session-with-incubating-multi-format-profiles",
    });
  }

  getManifest() {
    if (this.#state !== "ready" || this.#manifestObservation === null) {
      throw new Error(`asset-viewer-session-cannot-get-manifest-from-${this.#state}`);
    }
    return this.#manifestObservation;
  }

  resolveTarget(query) {
    const manifest = this.getManifest();
    if (typeof query === "string") query = { id: query };
    if (query === null || typeof query !== "object") {
      throw new TypeError("asset-viewer-target-query-required");
    }
    const hasId = typeof query.id === "string";
    const hasSourceName = typeof query.sourceName === "string";
    if (hasId === hasSourceName) {
      throw new TypeError("asset-viewer-target-query-requires-exactly-one-id-or-source-name");
    }
    if (hasId) {
      const scope = /^.+:session\/(\d+)\/revision\/(\d+)\//.exec(query.id);
      if (scope !== null && Number(scope[1]) !== this.#sessionScope) {
        throw new Error(
          `asset-viewer-target-foreign-session:requested=${scope[1]};current=${this.#sessionScope}`,
        );
      }
      if (scope !== null && Number(scope[2]) !== manifest.contentRevision) {
        throw new Error(
          `asset-viewer-target-stale-revision:requested=${scope[2]};current=${manifest.contentRevision}`,
        );
      }
      const target = manifest.targets.find((candidate) => candidate.id === query.id);
      if (target === undefined) throw new Error(`asset-viewer-target-unknown:${query.id}`);
      return target;
    }
    const matches = manifest.targets.filter(
      (candidate) => candidate.sourceName === query.sourceName,
    );
    if (matches.length === 0) {
      throw new Error(`asset-viewer-target-source-name-unknown:${query.sourceName}`);
    }
    if (matches.length > 1) {
      throw new Error(
        `asset-viewer-target-source-name-ambiguous:${query.sourceName};matches=${matches.length}`,
      );
    }
    return matches[0];
  }

  pick(request) {
    if (this.#state !== "ready" || this.#surface === null) {
      throw new Error(`asset-viewer-session-cannot-pick-from-${this.#state}`);
    }
    if (request === null || typeof request !== "object") {
      throw new TypeError("asset-viewer-pick-request-required");
    }
    const x = Number(request.x);
    const y = Number(request.y);
    const coordinateSpace = request.coordinateSpace ?? "canvas-css";
    if (!Number.isFinite(x) || !Number.isFinite(y)) {
      throw new TypeError("asset-viewer-pick-coordinate-must-be-finite");
    }
    if (coordinateSpace !== "canvas-css") {
      throw new Error(`asset-viewer-pick-coordinate-space-unsupported:${coordinateSpace}`);
    }
    const rect = this.#canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0 || x < 0 || y < 0 || x >= rect.width || y >= rect.height) {
      throw new Error("asset-viewer-pick-coordinate-out-of-bounds");
    }
    const framebufferX = x * (this.#canvas.width / rect.width);
    const framebufferY = y * (this.#canvas.height / rect.height);
    const observation = deepFreeze(JSON.parse(this.#surface.pick(framebufferX, framebufferY)));
    const manifest = this.getManifest();
    if (
      observation.sessionScope !== manifest.sessionScope ||
      observation.contentRevision !== manifest.contentRevision
    ) {
      throw new Error("asset-viewer-pick-observation-stale-or-foreign");
    }
    const target = observation.targetId === null
      ? null
      : this.resolveTarget({ id: observation.targetId });
    this.#selectedTargetId = target?.id ?? null;
    if (typeof this.#host.dispatchEvent === "function" && typeof globalThis.CustomEvent === "function") {
      this.#host.dispatchEvent(new globalThis.CustomEvent("tokimu-asset-viewer-selection-changed", {
        detail: Object.freeze({ target, observation }),
      }));
    }
    return Object.freeze({ target, observation });
  }

  panView(horizontal, vertical) {
    return this.#commitView("panView", horizontal, vertical);
  }

  observeCamera() {
    if (this.#state !== "ready" || this.#surface === null) {
      throw new Error(`asset-viewer-session-cannot-observe-camera-from-${this.#state}`);
    }
    return deepFreeze(JSON.parse(this.#surface.cameraObservation()));
  }

  async capturePng(options = undefined) {
    if (this.#state !== "ready") {
      throw new Error(`asset-viewer-session-cannot-capture-png-from-${this.#state}`);
    }
    const manifest = this.getManifest();
    if (manifest.source === null || manifest.presentationStatus === "unavailable") {
      throw new Error("asset-viewer-png-capture-current-presentation-unavailable");
    }
    const requestedOptions = options ?? {};
    if (
      typeof requestedOptions !== "object" ||
      Array.isArray(requestedOptions) ||
      Object.keys(requestedOptions).some((key) => key !== "maxWidth" && key !== "maxHeight")
    ) {
      throw new Error("asset-viewer-png-capture-options-invalid");
    }
    const validateMaximum = (name) => {
      const value = requestedOptions[name];
      if (value === undefined || value === null) return null;
      if (!Number.isSafeInteger(value) || value <= 0) {
        throw new Error(`asset-viewer-png-capture-${name}-must-be-positive-integer`);
      }
      return value;
    };
    const maxWidth = validateMaximum("maxWidth");
    const maxHeight = validateMaximum("maxHeight");
    const sourceWidth = this.#canvas.width;
    const sourceHeight = this.#canvas.height;
    const sourcePixels = sourceWidth * sourceHeight;
    if (
      !Number.isSafeInteger(sourcePixels) ||
      sourcePixels <= 0 ||
      sourcePixels > pngCaptureMaxPixels
    ) {
      throw new Error(
        `asset-viewer-png-capture-pixel-limit:actual=${sourcePixels};maximum=${pngCaptureMaxPixels}`,
      );
    }
    const scale = Math.min(
      maxWidth === null ? 1 : maxWidth / sourceWidth,
      maxHeight === null ? 1 : maxHeight / sourceHeight,
      1,
    );
    const width = Math.max(1, Math.round(sourceWidth * scale));
    const height = Math.max(1, Math.round(sourceHeight * scale));
    const pixels = width * height;
    if (typeof this.#canvas.toBlob !== "function") {
      throw new Error("asset-viewer-png-capture-browser-encoder-unavailable");
    }
    const capturedState = {
      contentRevision: manifest.contentRevision,
      presentationStatus: manifest.presentationStatus,
      warnings: structuredClone(manifest.warnings),
      camera: this.observeCamera(),
    };
    const encodeCanvas = (canvas) => new Promise((resolve, reject) => {
      canvas.toBlob(
        (candidate) => candidate === null
          ? reject(new Error("asset-viewer-png-capture-browser-encoder-returned-null"))
          : resolve(candidate),
        "image/png",
      );
    });
    const sourceBlob = await encodeCanvas(this.#canvas);
    if (sourceBlob.type !== "image/png") {
      throw new Error(`asset-viewer-png-capture-media-type:${sourceBlob.type}`);
    }
    if (sourceBlob.size <= 0 || sourceBlob.size > pngCaptureMaxEncodedBytes) {
      throw new Error(
        `asset-viewer-png-capture-source-byte-limit:actual=${sourceBlob.size};maximum=${pngCaptureMaxEncodedBytes}`,
      );
    }
    let blob = sourceBlob;
    if (scale < 1) {
      const browserWindow = this.#host.ownerDocument.defaultView;
      const createBitmap = browserWindow?.createImageBitmap?.bind(browserWindow)
        ?? globalThis.createImageBitmap;
      if (typeof createBitmap !== "function") {
        throw new Error("asset-viewer-png-capture-browser-resampler-unavailable");
      }
      const sourceBitmap = await createBitmap(sourceBlob);
      const encodingCanvas = this.#host.ownerDocument.createElement("canvas");
      encodingCanvas.width = width;
      encodingCanvas.height = height;
      const context = encodingCanvas.getContext?.("2d");
      if (context === null || context === undefined || typeof context.drawImage !== "function") {
        sourceBitmap.close?.();
        throw new Error("asset-viewer-png-capture-browser-resampler-unavailable");
      }
      context.drawImage(sourceBitmap, 0, 0, width, height);
      sourceBitmap.close?.();
      blob = await encodeCanvas(encodingCanvas);
    }
    if (blob.type !== "image/png") {
      throw new Error(`asset-viewer-png-capture-media-type:${blob.type}`);
    }
    if (blob.size <= 0 || blob.size > pngCaptureMaxEncodedBytes) {
      throw new Error(
        `asset-viewer-png-capture-encoded-byte-limit:actual=${blob.size};maximum=${pngCaptureMaxEncodedBytes}`,
      );
    }
    const observation = deepFreeze({
      kind: "tokimu-asset-viewer-png-capture",
      schemaVersion: "tokimu-asset-viewer-png-capture-mvp4-v2",
      contentRevision: capturedState.contentRevision,
      presentationStatus: capturedState.presentationStatus,
      warnings: capturedState.warnings,
      camera: capturedState.camera,
      sourceWidth,
      sourceHeight,
      width,
      height,
      pixels,
      maxWidth,
      maxHeight,
      scale,
      sizing: scale < 1
        ? "aspect-preserving-downscale-within-maximum-bounds"
        : "current-viewport-no-upscale",
      resampling: scale < 1 ? "browser-2d-canvas-default" : "none",
      encodedBytes: blob.size,
      mediaType: blob.type,
      background: "current-presented-viewport",
      alpha: "not-configurable-observed-opaque-profile",
      colorSpace: "browser-canvas-encoding-default",
      cancellation: "not-supported",
      physicalGpuCompletion: "unobserved",
      authority: "ar-0037-current-viewport-or-maximum-bounds-browser-canvas-encoding",
    });
    this.#recordDiagnostic(
      "info",
      "browser-adapter",
      "capture",
      "png-capture-complete",
      JSON.stringify(observation),
    );
    return Object.freeze({ blob, observation });
  }

  async capturePngBytes(options = undefined) {
    const result = await this.capturePng(options);
    return Object.freeze({
      bytes: new Uint8Array(await result.blob.arrayBuffer()),
      observation: result.observation,
    });
  }

  zoomView(factor) {
    return this.#commitView("zoomView", factor);
  }

  orbitView(yawDelta, pitchDelta) {
    return this.#commitView("orbitView", yawDelta, pitchDelta);
  }

  fitView() {
    return this.#commitView("fitView");
  }

  resetView() {
    return this.#commitView("resetView");
  }

  setTargetTint(query, layer, color) {
    const target = this.resolveTarget(query);
    if (color === null || typeof color !== "object") {
      throw new TypeError("asset-viewer-presentation-color-required");
    }
    return this.#commitPresentation(
      "setTargetTint",
      target.id,
      String(layer),
      Number(color.red),
      Number(color.green),
      Number(color.blue),
    );
  }

  setTargetVisibility(query, layer, visible) {
    const target = this.resolveTarget(query);
    if (typeof visible !== "boolean") {
      throw new TypeError("asset-viewer-presentation-visibility-must-be-boolean");
    }
    return this.#commitPresentation("setTargetVisibility", target.id, String(layer), visible);
  }

  setTargetEmphasis(query, emphasis) {
    const target = this.resolveTarget(query);
    return this.#commitPresentation("setTargetEmphasis", target.id, String(emphasis));
  }

  clearTargetLayer(query, layer) {
    const target = this.resolveTarget(query);
    return this.#commitPresentation("clearTargetLayer", target.id, String(layer));
  }

  resetTargetPresentation(query) {
    const target = this.resolveTarget(query);
    return this.#commitPresentation("resetTargetPresentation", target.id);
  }

  observeTargetPresentation(query) {
    if (this.#state !== "ready" || this.#surface === null) {
      throw new Error(`asset-viewer-session-cannot-observe-presentation-from-${this.#state}`);
    }
    const target = this.resolveTarget(query);
    const observation = deepFreeze(JSON.parse(this.#surface.observeTargetPresentation(target.id)));
    if (
      observation.targetId !== target.id ||
      observation.contentRevision !== this.getManifest().contentRevision
    ) {
      throw new Error("asset-viewer-presentation-observation-stale-or-foreign");
    }
    return observation;
  }

  setTargetOpacity() {
    throw new Error(
      "asset-viewer-opacity-unavailable:transparent-ordering-and-depth-profile-not-proven",
    );
  }

  openConsole() {
    this.#requireReadyConsole();
    this.#consolePanel.hidden = false;
    this.#consoleInput.focus();
    return this.observe().console;
  }

  closeConsole() {
    this.#requireReadyConsole();
    this.#consolePanel.hidden = true;
    this.#canvas.focus();
    return this.observe().console;
  }

  toggleConsole() {
    return this.#consolePanel?.hidden === false ? this.closeConsole() : this.openConsole();
  }

  getConsoleTranscript() {
    this.#requireReadyConsole();
    return this.#consoleLines.join("\n");
  }

  executeConsoleCommand(command) {
    this.#requireReadyConsole();
    if (typeof command !== "string" || command.length > 1024) {
      throw new TypeError("asset-viewer-console-command-invalid-or-too-long");
    }
    const normalized = command.trim();
    if (normalized.length === 0) return "";
    this.#consoleHistory.push(normalized);
    if (this.#consoleHistory.length > 64) this.#consoleHistory.shift();
    this.#consoleHistoryIndex = this.#consoleHistory.length;
    this.#appendConsoleLine(`> ${normalized}`);
    const [name, ...arguments_] = normalized.split(/\s+/u);
    let output;
    try {
      switch (name.toUpperCase()) {
        case "HELP":
          output = "commands: HELP CLEAR STATUS FORMATS ITEMS [filter] ITEM <target-id> SELECTION CAMERA DIAGNOSTICS [filter] FIT [ALL] RESET SELECT <target-id> SHOW <target-id> HIDE <target-id>";
          break;
        case "CLEAR":
          this.#consoleLines = [];
          this.#refreshConsoleTranscript();
          return "cleared";
        case "STATUS":
          output = JSON.stringify(this.observe(), null, 2);
          break;
        case "FORMATS":
          output = mvp1Capabilities.formats.join("\n");
          break;
        case "ITEMS":
          output = this.getManifest().targets
            .filter((target) => this.#matchesConsoleFilter(target, arguments_.join(" ")))
            .map((target) => `${target.id} kind=${target.kind} name=${target.sourceName ?? "-"}`)
            .join("\n") || "no items";
          break;
        case "ITEM":
          output = JSON.stringify(this.resolveTarget(arguments_.join(" ")), null, 2);
          break;
        case "SELECTION":
          output = this.#selectedTargetId === null
            ? "selection=none"
            : JSON.stringify(this.resolveTarget(this.#selectedTargetId), null, 2);
          break;
        case "CAMERA":
          output = JSON.stringify(this.observeCamera(), null, 2);
          break;
        case "DIAGNOSTICS": {
          const filter = arguments_.join(" ").toLowerCase();
          output = this.#diagnostics
            .filter((diagnostic) => filter.length === 0 || JSON.stringify(diagnostic).toLowerCase().includes(filter))
            .map((diagnostic) => JSON.stringify(diagnostic))
            .join("\n") || "no diagnostics";
          break;
        }
        case "FIT":
          if (arguments_.length > 0 && arguments_[0].toUpperCase() !== "ALL") {
            throw new Error("asset-viewer-console-fit-target-unavailable");
          }
          output = this.fitView();
          break;
        case "RESET":
          output = this.resetView();
          break;
        case "SELECT": {
          const target = this.resolveTarget(arguments_.join(" "));
          if (this.#selectedTargetId !== null && this.#selectedTargetId !== target.id) {
            this.clearTargetLayer(this.#selectedTargetId, "selection");
          }
          output = this.setTargetEmphasis(target.id, "selected");
          this.#selectedTargetId = target.id;
          break;
        }
        case "SHOW":
        case "HIDE": {
          const target = this.resolveTarget(arguments_.join(" "));
          output = this.setTargetVisibility(target.id, "application", name.toUpperCase() === "SHOW");
          break;
        }
        default:
          throw new Error(`asset-viewer-console-command-unknown:${name}`);
      }
      this.#appendConsoleLine(output);
      return output;
    } catch (error) {
      this.#appendConsoleLine(`error: ${String(error)}`);
      this.#recordDiagnostic("error", "product-adapter", "console", "command-rejected", String(error));
      throw error;
    }
  }

  #requireReadyConsole() {
    if (this.#state !== "ready" || this.#consolePanel === null) {
      throw new Error(`asset-viewer-session-cannot-use-console-from-${this.#state}`);
    }
  }

  #appendConsoleLine(value) {
    const source = String(value);
    for (const line of source.split(/\r?\n/u)) {
      if (line.length > 4096) this.#consoleTruncations += 1;
      this.#consoleLines.push(line.slice(0, 4096));
    }
    while (this.#consoleLines.length > 200 || this.#consoleLines.join("\n").length > 32768) {
      this.#consoleLines.shift();
      this.#consoleTruncations += 1;
    }
    this.#refreshConsoleTranscript();
  }

  #matchesConsoleFilter(target, filter) {
    const normalized = filter.trim().toLowerCase();
    return normalized.length === 0 || JSON.stringify(target).toLowerCase().includes(normalized);
  }

  #recordDiagnostic(severity, owner, stage, code, message, targetId = null) {
    this.#diagnostics.push(Object.freeze({ severity, owner, stage, code, message, targetId }));
    if (this.#diagnostics.length > 128) this.#diagnostics.shift();
  }

  #refreshConsoleTranscript() {
    if (this.#consoleTranscript === null) return;
    this.#consoleTranscript.textContent = this.#consoleLines.join("\n");
    this.#consoleTranscript.scrollTop = this.#consoleTranscript.scrollHeight;
  }

  #commitPresentation(operation, ...values) {
    if (this.#state !== "ready" || this.#surface === null) {
      throw new Error(`asset-viewer-session-cannot-change-presentation-from-${this.#state}`);
    }
    if (values.some((value) => typeof value === "number" && !Number.isFinite(value))) {
      throw new TypeError("asset-viewer-presentation-values-must-be-finite");
    }
    this.#presentationObservation = this.#surface[operation](...values);
    this.#surfaceObservation = this.#surface.observe();
    return this.#presentationObservation;
  }

  #commitView(operation, ...values) {
    if (this.#state !== "ready" || this.#surface === null) {
      throw new Error(`asset-viewer-session-cannot-change-view-from-${this.#state}`);
    }
    if (values.some((value) => !Number.isFinite(value))) {
      throw new TypeError("asset-viewer-view-values-must-be-finite");
    }
    this.#viewObservation = this.#surface[operation](...values);
    this.#surfaceObservation = this.#surface.observe();
    return this.#viewObservation;
  }

  async load(request) {
    if (this.#state !== "ready" || this.#surface === null) {
      throw new Error(`asset-viewer-session-cannot-load-from-${this.#state}`);
    }
    this.#loadAttempts += 1;
    try {
      if (request === null || typeof request !== "object") {
        throw new TypeError("asset-viewer-load-request-required");
      }
      const format = String(request.format ?? "").toLowerCase();
      if (
        format !== "glb" &&
        format !== "svg" &&
        format !== "png" &&
        format !== "jpeg" &&
        format !== "cgm" &&
        format !== "fbx"
      ) {
        throw new Error(`asset-viewer-mvp1-format-unsupported:${format || "unspecified"}`);
      }
      if (!(request.bytes instanceof Uint8Array)) {
        throw new TypeError("asset-viewer-load-bytes-must-be-uint8array");
      }
      const fileName = String(request.fileName ?? `unnamed.${format}`);
      if (
        fileName.length === 0 ||
        fileName.length > 1024 ||
        /[\u0000-\u001f\u007f]/u.test(fileName)
      ) {
        throw new Error("asset-viewer-file-name-invalid");
      }
      const candidateObservation = await (format === "glb"
        ? this.#surface.loadGlb(fileName, request.bytes)
        : format === "svg"
          ? this.#surface.loadSvg(fileName, request.bytes)
          : format === "png"
            ? this.#surface.loadPng(fileName, request.bytes)
            : format === "jpeg"
              ? this.#surface.loadJpeg(fileName, request.bytes)
              : format === "cgm"
                ? this.#surface.loadCgm(fileName, request.bytes)
                : this.#surface.loadFbx(fileName, request.bytes));
      this.#contentObservation = candidateObservation;
      this.#surfaceObservation = await this.#surface.observe();
      this.#manifestObservation = this.#readManifest();
      this.#recordDiagnostic(
        "info",
        "importer-adapter",
        "import",
        "source-accepted",
        `format=${format}; file=${fileName}; bytes=${request.bytes.length}`,
      );
      this.#recordDiagnostic(
        "info",
        "preparation-adapter",
        "preparation",
        "content-prepared",
        candidateObservation,
      );
      this.#recordDiagnostic(
        "info",
        "renderer-provider",
        "presentation",
        "resource-set-presented",
        this.#surfaceObservation,
      );
      for (const warning of this.#manifestObservation.warnings) {
        this.#recordDiagnostic(
          "warning",
          warning.stage === "preparation" ? "preparation-adapter" : "importer-adapter",
          warning.stage,
          warning.code,
          warning.message,
          warning.targetId ?? null,
        );
      }
      this.#selectedTargetId = null;
      this.#viewObservation = null;
      this.#presentationObservation = null;
      this.#refreshWarningPanel();
      this.#refreshToolbar();
      this.#loadsCommitted += 1;
      return candidateObservation;
    } catch (error) {
      this.#loadsFailed += 1;
      const classification = classifyLoadFailure(error);
      this.#recordDiagnostic(
        "error",
        classification.owner,
        classification.stage,
        classification.code,
        String(error),
      );
      throw error;
    }
  }

  bindFileInput(input, status, options = {}) {
    if (this.#state !== "ready") {
      throw new Error(`asset-viewer-session-cannot-bind-file-input-from-${this.#state}`);
    }
    if (
      input === null || typeof input !== "object" ||
      typeof input.addEventListener !== "function" ||
      typeof input.removeEventListener !== "function"
    ) {
      throw new TypeError("asset-viewer-file-input-required");
    }
    if (status === null || typeof status !== "object") {
      throw new TypeError("asset-viewer-file-status-required");
    }
    const maximumBytes = options.maximumBytes ?? (64 * 1024 * 1024);
    if (!Number.isSafeInteger(maximumBytes) || maximumBytes <= 0 || maximumBytes > 64 * 1024 * 1024) {
      throw new RangeError("asset-viewer-file-input-maximum-bytes-invalid");
    }

    this.unbindFileInput();
    const extensions = Object.freeze({
      svg: "svg",
      glb: "glb",
      png: "png",
      jpg: "jpeg",
      jpeg: "jpeg",
      cgm: "cgm",
      fbx: "fbx",
    });
    const setStatus = (message) => {
      status.textContent = message;
    };
    const onChange = async () => {
      const file = input.files?.[0];
      if (file === undefined) return;
      const hadCommittedView = this.#manifestObservation?.source !== null;
      const extension = String(file.name ?? "").split(".").pop()?.toLowerCase() ?? "";
      const format = extensions[extension];
      if (format === undefined) {
        const classification = Object.freeze({
          kind: "not-enabled",
          owner: "product-adapter",
          stage: "intake",
          code: "source-format-not-enabled",
        });
        this.#recordDiagnostic(
          "error",
          classification.owner,
          classification.stage,
          classification.code,
          `file=${String(file.name)}; extension=${extension || "none"}`,
        );
        setStatus(loadFailureStatus(file.name, classification, hadCommittedView));
        input.value = "";
        return;
      }
      if (!Number.isSafeInteger(file.size) || file.size < 0 || file.size > maximumBytes) {
        const classification = Object.freeze({
          kind: "resource-limit",
          owner: "product-adapter",
          stage: "resource-limit",
          code: "source-file-byte-limit-exceeded",
        });
        this.#recordDiagnostic(
          "error",
          classification.owner,
          classification.stage,
          classification.code,
          `file=${String(file.name)}; bytes=${String(file.size)}; maximum=${maximumBytes}`,
        );
        setStatus(loadFailureStatus(file.name, classification, hadCommittedView));
        input.value = "";
        return;
      }

      input.disabled = true;
      setStatus(`Opening ${file.name}…`);
      try {
        const bytes = new Uint8Array(await file.arrayBuffer());
        await this.load({ fileName: file.name, format, bytes });
        const manifest = this.getManifest();
        const warning = manifest.warnings?.[0]?.message;
        if (manifest.presentationStatus === "diagnostic-only") {
          setStatus(
            `${file.name} is shown as an inspection view, not a complete rendering.` +
            (warning ? ` ${warning}` : ""),
          );
        } else if (manifest.presentationStatus === "partial") {
          setStatus(
            `${file.name} is shown, but some details are missing.` +
            (warning ? ` ${warning}` : ""),
          );
        } else {
          setStatus(`${file.name} is ready.`);
        }
      } catch (error) {
        setStatus(loadFailureStatus(
          file.name,
          classifyLoadFailure(error),
          hadCommittedView,
        ));
      } finally {
        input.disabled = false;
        input.value = "";
      }
    };
    input.addEventListener("change", onChange);
    this.#fileInputCleanup = () => input.removeEventListener("change", onChange);
    setStatus("Choose an SVG, GLB, PNG, CGM, or FBX file to view it locally.");
    return Object.freeze({
      kind: "tokimu-asset-viewer-file-input",
      formats: mvp1Capabilities.formats,
      maximumBytes,
      transfer: "browser-local-bytes-not-uploaded-to-aspnet",
      authority: "mvp6-browser-local-file-intake-over-existing-load-transaction",
    });
  }

  unbindFileInput() {
    this.#fileInputCleanup?.();
    this.#fileInputCleanup = null;
  }

  async unload() {
    if (this.#state !== "ready" || this.#surface === null) {
      throw new Error(`asset-viewer-session-cannot-unload-from-${this.#state}`);
    }
    const observation = await this.#surface.unload();
    this.#contentObservation = null;
    this.#surfaceObservation = await this.#surface.observe();
    this.#manifestObservation = this.#readManifest();
    this.#recordDiagnostic(
      "info",
      "renderer-provider",
      "presentation",
      "content-unloaded",
      observation,
    );
    this.#selectedTargetId = null;
    this.#viewObservation = null;
    this.#presentationObservation = null;
    this.#refreshWarningPanel();
    this.#refreshToolbar();
    this.#unloadsCommitted += 1;
    return observation;
  }

  #resizeCanvas() {
    const ratio = globalThis.devicePixelRatio ?? 1;
    const width = Math.max(1, Math.round(
      (this.#canvas.clientWidth || this.#host.clientWidth || 640) * ratio,
    ));
    const height = Math.max(1, Math.round(
      (this.#canvas.clientHeight || this.#host.clientHeight || 360) * ratio,
    ));
    this.#canvas.width = width;
    this.#canvas.height = height;
    return { width, height };
  }

  #readManifest() {
    const manifest = JSON.parse(this.#surface.manifest());
    if (
      manifest.kind !== "tokimu-asset-viewer-manifest" ||
      manifest.schemaVersion !== "tokimu-asset-viewer-manifest-mvp2-v2" ||
      manifest.sessionScope !== this.#sessionScope ||
      !Array.isArray(manifest.targets) ||
      !Array.isArray(manifest.warnings)
    ) {
      throw new Error("asset-viewer-manifest-contract-invalid");
    }
    const targetIds = new Set(manifest.targets.map((target) => target.id));
    const warningsValid = manifest.warnings.every((warning) => {
      if (
        warning === null ||
        typeof warning !== "object" ||
        typeof warning.code !== "string" ||
        typeof warning.stage !== "string" ||
        typeof warning.message !== "string"
      ) {
        return false;
      }
      if (warning.scope === "source") {
        return manifest.source !== null && !("targetId" in warning);
      }
      if (warning.scope === "target") {
        return typeof warning.targetId === "string" && targetIds.has(warning.targetId);
      }
      return false;
    });
    if (!warningsValid) {
      throw new Error("asset-viewer-manifest-warning-scope-invalid");
    }
    return deepFreeze(manifest);
  }

  #installWarningPanel() {
    const document = this.#host.ownerDocument ?? globalThis.document;
    if (document === undefined || typeof document.createElement !== "function") {
      throw new Error("asset-viewer-host-document-unavailable");
    }
    const panel = document.createElement("div");
    panel.className = "tokimu-asset-viewer-warning";
    panel.setAttribute("role", "status");
    panel.setAttribute("aria-live", "polite");
    panel.hidden = true;
    this.#host.appendChild(panel);
    this.#warningPanel = panel;
  }

  #installConsole() {
    const document = this.#host.ownerDocument ?? globalThis.document;
    const panel = document.createElement("section");
    panel.className = "tokimu-asset-viewer-console";
    panel.hidden = true;
    panel.setAttribute("aria-label", "Tokimu Asset Viewer diagnostics console");
    panel.style.maxHeight = "16rem";
    panel.style.overflow = "hidden";
    panel.style.minWidth = "0";
    panel.style.maxWidth = "100%";
    panel.style.boxSizing = "border-box";
    const transcript = document.createElement("pre");
    transcript.className = "tokimu-asset-viewer-console-transcript";
    transcript.setAttribute("aria-live", "polite");
    transcript.style.maxHeight = "12rem";
    transcript.style.overflowY = "auto";
    transcript.style.overflowX = "auto";
    transcript.style.whiteSpace = "pre-wrap";
    transcript.style.overflowWrap = "anywhere";
    transcript.style.wordBreak = "break-word";
    transcript.style.maxWidth = "100%";
    transcript.style.boxSizing = "border-box";
    const input = document.createElement("input");
    input.className = "tokimu-asset-viewer-console-input";
    input.setAttribute("aria-label", "Console command");
    input.addEventListener("keydown", (event) => {
      event.stopPropagation?.();
      if (event.key === "Escape") {
        event.preventDefault?.();
        this.closeConsole();
      } else if (event.key === "Enter") {
        event.preventDefault?.();
        const command = input.value;
        input.value = "";
        try { this.executeConsoleCommand(command); } catch { /* transcript owns rejection */ }
      } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
        event.preventDefault?.();
        const delta = event.key === "ArrowUp" ? -1 : 1;
        this.#consoleHistoryIndex = Math.min(
          this.#consoleHistory.length,
          Math.max(0, this.#consoleHistoryIndex + delta),
        );
        input.value = this.#consoleHistory[this.#consoleHistoryIndex] ?? "";
      }
    });
    panel.appendChild(transcript);
    panel.appendChild(input);
    this.#host.appendChild(panel);
    this.#consolePanel = panel;
    this.#consoleTranscript = transcript;
    this.#consoleInput = input;
    this.#appendConsoleLine("Tokimu Asset Viewer console ready; type HELP to list commands");
  }

  #refreshWarningPanel() {
    if (this.#warningPanel === null || this.#manifestObservation === null) return;
    const warnings = this.#manifestObservation.warnings;
    const warningMessages = [...new Set(warnings.map((warning) => warning.message))];
    this.#warningPanel.hidden = warnings.length === 0;
    this.#warningPanel.textContent = warnings.length === 0
      ? ""
      : `Some details could not be shown: ${warningMessages.join(" | ")}`;
    this.#warningPanel.setAttribute(
      "data-tokimu-asset-viewer-presentation-status",
      this.#manifestObservation.presentationStatus,
    );
  }

  #installToolbar() {
    const document = this.#host.ownerDocument ?? globalThis.document;
    if (document === undefined || typeof document.createElement !== "function") {
      throw new Error("asset-viewer-host-document-unavailable");
    }
    const toolbar = document.createElement("div");
    toolbar.className = "tokimu-asset-viewer-toolbar";
    toolbar.setAttribute("role", "toolbar");
    toolbar.setAttribute("aria-label", "Asset view controls");
    const controls = [
      ["Pan left", () => this.panView(-0.1, 0), false],
      ["Pan right", () => this.panView(0.1, 0), false],
      ["Pan up", () => this.panView(0, -0.1), false],
      ["Pan down", () => this.panView(0, 0.1), false],
      ["Zoom in", () => this.zoomView(1.2), false],
      ["Zoom out", () => this.zoomView(1 / 1.2), false],
      ["Fit", () => this.fitView(), false],
      ["Reset", () => this.resetView(), false],
      ["Orbit left", () => this.orbitView(-0.15, 0), true],
      ["Orbit right", () => this.orbitView(0.15, 0), true],
      ["Orbit up", () => this.orbitView(0, 0.12), true],
      ["Orbit down", () => this.orbitView(0, -0.12), true],
    ];
    for (const [label, action, orbitOnly] of controls) {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = label;
      button.setAttribute("aria-label", label);
      button.addEventListener("click", () => this.#runControl(action));
      toolbar.appendChild(button);
      if (orbitOnly) this.#orbitButtons.push(button);
    }
    this.#host.appendChild(toolbar);
    this.#toolbar = toolbar;
  }

  #refreshToolbar() {
    const orbitAvailable = ["glb", "fbx"].includes(
      this.#manifestObservation?.source?.format,
    );
    for (const button of this.#orbitButtons) button.disabled = !orbitAvailable;
  }

  #runControl(action) {
    try {
      const observation = action();
      this.#host.removeAttribute("data-tokimu-asset-viewer-control-error");
      return observation;
    } catch (error) {
      this.#host.setAttribute("data-tokimu-asset-viewer-control-error", String(error));
      this.#recordDiagnostic(
        "error",
        "product-adapter",
        "control",
        "control-rejected",
        String(error),
      );
      return null;
    }
  }

  #installResizeObserver() {
    if (typeof globalThis.ResizeObserver !== "function") return;
    this.#resizeObserver = new globalThis.ResizeObserver(() => {
      if (this.#state !== "ready" || this.#surface === null) return;
      const { width, height } = this.#resizeCanvas();
      this.#surface.resize(width, height);
      this.#surfaceObservation = this.#surface.observe();
    });
    this.#resizeObserver.observe(this.#canvas);
  }

  #installLocalInputOwnership() {
    const onPointerDown = (event) => {
      this.#canvas.focus();
      this.#focusRequests += 1;
      if (typeof this.#canvas.setPointerCapture === "function") {
        this.#canvas.setPointerCapture(event.pointerId);
        if (
          typeof this.#canvas.hasPointerCapture !== "function" ||
          this.#canvas.hasPointerCapture(event.pointerId)
        ) {
          this.#capturedPointers.add(event.pointerId);
          this.#pointerCaptures += 1;
        }
      }
      if (
        event.button === 1 &&
        !event.ctrlKey && !event.metaKey && !event.altKey
      ) {
        event.preventDefault?.();
        const threeDimensional = ["glb", "fbx"].includes(
          this.#manifestObservation?.source?.format,
        );
        this.#dragGesture = {
          pointerId: event.pointerId,
          x: event.offsetX,
          y: event.offsetY,
          moved: false,
          pan: event.shiftKey || !threeDimensional,
          threeDimensional,
        };
      }
    };
    const releasePointer = (event, allowPick) => {
      const gesture = this.#dragGesture?.pointerId === event.pointerId
        ? this.#dragGesture
        : null;
      if (
        typeof this.#canvas.hasPointerCapture === "function" &&
        this.#canvas.hasPointerCapture(event.pointerId)
      ) {
        this.#canvas.releasePointerCapture(event.pointerId);
        this.#capturedPointers.delete(event.pointerId);
        this.#pointerReleases += 1;
      }
      this.#dragGesture = null;
      if (
        allowPick && event.button === 0 && gesture === null &&
        Number.isFinite(event.offsetX) && Number.isFinite(event.offsetY)
      ) {
        this.pick({ x: event.offsetX, y: event.offsetY, coordinateSpace: "canvas-css" });
      }
    };
    const onPointerUp = (event) => releasePointer(event, true);
    const onPointerCancel = (event) => releasePointer(event, false);
    const onPointerMove = (event) => {
      const gesture = this.#dragGesture;
      if (gesture === null || gesture.pointerId !== event.pointerId) return;
      const deltaX = event.offsetX - gesture.x;
      const deltaY = event.offsetY - gesture.y;
      gesture.x = event.offsetX;
      gesture.y = event.offsetY;
      if (!Number.isFinite(deltaX) || !Number.isFinite(deltaY)) return;
      if (Math.abs(deltaX) + Math.abs(deltaY) < 0.5) return;
      gesture.moved = true;
      event.preventDefault?.();
      const rect = this.#canvas.getBoundingClientRect();
      const horizontal = deltaX / Math.max(1, rect.width);
      const vertical = deltaY / Math.max(1, rect.height);
      this.#runControl(() => gesture.pan
        ? this.panView(gesture.threeDimensional ? -horizontal : horizontal, vertical)
        : this.orbitView(-horizontal * 2, vertical * 2));
    };
    const onWheel = (event) => {
      if (event.ctrlKey || event.metaKey || event.altKey || !Number.isFinite(event.deltaY)) return;
      event.preventDefault?.();
      const unboundedFactor = Math.exp(-event.deltaY * 0.001);
      const factor = Math.min(5.0, Math.max(0.2, unboundedFactor));
      this.#runControl(() => this.zoomView(factor));
    };
    const onKeyDown = (event) => {
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      let action = null;
      if (event.key === "`" || event.key === "Backquote") action = () => this.toggleConsole();
      else if (event.key === "Escape" && this.#consolePanel?.hidden === false) action = () => this.closeConsole();
      else if (event.shiftKey && event.key === "ArrowLeft") action = () => this.orbitView(-0.15, 0);
      else if (event.shiftKey && event.key === "ArrowRight") action = () => this.orbitView(0.15, 0);
      else if (event.shiftKey && event.key === "ArrowUp") action = () => this.orbitView(0, 0.12);
      else if (event.shiftKey && event.key === "ArrowDown") action = () => this.orbitView(0, -0.12);
      else if (event.key === "ArrowLeft") action = () => this.panView(-0.1, 0);
      else if (event.key === "ArrowRight") action = () => this.panView(0.1, 0);
      else if (event.key === "ArrowUp") action = () => this.panView(0, -0.1);
      else if (event.key === "ArrowDown") action = () => this.panView(0, 0.1);
      else if (event.key === "+" || event.key === "=") action = () => this.zoomView(1.2);
      else if (event.key === "-" || event.key === "_") action = () => this.zoomView(1 / 1.2);
      else if (event.key === "f" || event.key === "F") action = () => this.fitView();
      else if (event.key === "r" || event.key === "R") action = () => this.resetView();
      if (action === null) return;
      event.preventDefault();
      this.#runControl(action);
    };
    for (const [type, handler] of [
      ["pointerdown", onPointerDown],
      ["pointerup", onPointerUp],
      ["pointercancel", onPointerCancel],
      ["pointermove", onPointerMove],
      ["wheel", onWheel],
      ["keydown", onKeyDown],
    ]) {
      this.#canvas.addEventListener(type, handler, type === "wheel" ? { passive: false } : undefined);
      this.#eventCleanup.push(() => this.#canvas.removeEventListener(type, handler));
    }
  }

  dispose() {
    if (this.#state === "disposed") return;

    this.#resizeObserver?.disconnect();
    this.#resizeObserver = null;
    this.unbindFileInput();
    for (const cleanup of this.#eventCleanup.splice(0)) cleanup();
    this.#surface?.dispose();
    this.#surface = null;
    this.#manifestObservation = null;
    this.#selectedTargetId = null;
    this.#viewObservation = null;
    this.#capturedPointers.clear();
    this.#dragGesture = null;
    this.#canvas.remove();
    this.#warningPanel?.remove();
    this.#warningPanel = null;
    this.#toolbar?.remove();
    this.#toolbar = null;
    this.#orbitButtons = [];
    this.#consolePanel?.remove();
    this.#consolePanel = null;
    this.#consoleTranscript = null;
    this.#consoleInput = null;
    this.#consoleLines = [];
    this.#consoleHistory = [];
    this.#consoleHistoryIndex = 0;
    this.#diagnostics = [];

    if (sessionsByHost.get(this.#host) === this) {
      sessionsByHost.delete(this.#host);
      if (this.#previousMarker === null) {
        this.#host.removeAttribute("data-tokimu-asset-viewer");
      } else {
        this.#host.setAttribute("data-tokimu-asset-viewer", this.#previousMarker);
      }
    }

    this.#state = "disposed";
  }
}

function createSurfaceCanvas(host, options) {
  const document = host.ownerDocument ?? globalThis.document;
  if (document === undefined || typeof document.createElement !== "function") {
    throw new Error("asset-viewer-host-document-unavailable");
  }
  const canvas = document.createElement("canvas");
  canvas.className = options.canvasClass ?? "tokimu-asset-viewer-surface";
  canvas.tabIndex = 0;
  canvas.setAttribute("data-tokimu-asset-viewer-surface", "webgpu");
  host.appendChild(canvas);
  return canvas;
}

async function createTokimuWebGpuSurface(canvas, sessionScope) {
  if (wasmBindingsInitialization === undefined) {
    wasmBindingsInitialization = (async () => {
      const bindings = await import("./wasm/tokimu_asset_viewer_wasm.js");
      await bindings.default();
      return bindings;
    })();
  }
  let bindings;
  try {
    bindings = await wasmBindingsInitialization;
  } catch (error) {
    wasmBindingsInitialization = undefined;
    throw error;
  }
  return bindings.createAssetViewerSurface(canvas, sessionScope);
}

function deepFreeze(value) {
  if (value !== null && typeof value === "object" && !Object.isFrozen(value)) {
    for (const child of Object.values(value)) deepFreeze(child);
    Object.freeze(value);
  }
  return value;
}

function validateHost(host) {
  if (
    host === null ||
    typeof host !== "object" ||
    typeof host.getAttribute !== "function" ||
    typeof host.setAttribute !== "function" ||
    typeof host.removeAttribute !== "function" ||
    typeof host.appendChild !== "function"
  ) {
    throw new TypeError("asset-viewer-host-must-be-an-html-element");
  }
}

export { protocolVersion };
