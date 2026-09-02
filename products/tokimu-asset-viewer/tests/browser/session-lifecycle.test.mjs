import assert from "node:assert/strict";
import test from "node:test";

import {
  createAssetViewerSession,
  observeAssetViewerProtocol,
  protocolVersion,
} from "../../src/Tokimu.AssetViewer.Blazor/wwwroot/tokimu-asset-viewer.js";

class FakeHost {
  #attributes = new Map();
  children = [];
  clientWidth = 320;
  clientHeight = 180;
  ownerDocument = {
    createElement: () => new FakeCanvas(),
    defaultView: {
      createImageBitmap: async () => ({ close() {} }),
    },
  };

  getAttribute(name) {
    return this.#attributes.get(name) ?? null;
  }

  setAttribute(name, value) {
    this.#attributes.set(name, String(value));
  }

  removeAttribute(name) {
    this.#attributes.delete(name);
  }

  appendChild(child) {
    this.children.push(child);
    child.parent = this;
  }
}

class FakeCanvas {
  #attributes = new Map();
  width = 0;
  height = 0;
  clientWidth = 0;
  clientHeight = 0;
  className = "";
  tabIndex = -1;
  parent = null;
  focused = false;
  capturedPointers = new Set();
  listeners = new Map();
  children = [];
  disabled = false;
  hidden = false;
  textContent = "";
  value = "";
  style = {};
  scrollTop = 0;
  scrollHeight = 0;
  drawImageCalls = [];

  setAttribute(name, value) {
    this.#attributes.set(name, String(value));
  }

  getAttribute(name) {
    return this.#attributes.get(name) ?? null;
  }

  remove() {
    if (this.parent !== null) {
      this.parent.children = this.parent.children.filter((child) => child !== this);
      this.parent = null;
    }
  }

  appendChild(child) {
    this.children.push(child);
    child.parent = this;
  }

  addEventListener(type, handler) {
    const listeners = this.listeners.get(type) ?? new Set();
    listeners.add(handler);
    this.listeners.set(type, listeners);
  }

  removeEventListener(type, handler) {
    this.listeners.get(type)?.delete(handler);
  }

  dispatch(type, event) {
    const handlers = this.listeners.get(type) ?? [];
    return Promise.all([...handlers].map((handler) => handler(event)));
  }

  focus() {
    this.focused = true;
  }

  setPointerCapture(pointerId) {
    this.capturedPointers.add(pointerId);
  }

  hasPointerCapture(pointerId) {
    return this.capturedPointers.has(pointerId);
  }

  releasePointerCapture(pointerId) {
    this.capturedPointers.delete(pointerId);
  }

  listenerCount() {
    return [...this.listeners.values()].reduce((sum, listeners) => sum + listeners.size, 0);
  }

  getBoundingClientRect() {
    return { width: this.width, height: this.height };
  }

  getContext(type) {
    if (type !== "2d") return null;
    return {
      drawImage: (...arguments_) => this.drawImageCalls.push(arguments_),
    };
  }

  toBlob(callback, type) {
    queueMicrotask(() => callback(new Blob([
      new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 1, 2, 3, 4]),
    ], { type })));
  }
}

function selectedFile(name, bytes) {
  const source = Uint8Array.from(bytes);
  return {
    name,
    size: source.length,
    arrayBuffer: async () => source.buffer.slice(
      source.byteOffset,
      source.byteOffset + source.byteLength,
    ),
  };
}

function manifestContract(
  sessionScope,
  contentRevision,
  targets = [],
  sourceFormat = "svg",
  presentationStatus = targets.length === 0 ? "unavailable" : "complete",
  warnings = [],
) {
  return {
    kind: "tokimu-asset-viewer-manifest",
    schemaVersion: "tokimu-asset-viewer-manifest-mvp2-v2",
    sessionScope,
    contentRevision,
    source: contentRevision === 0 ? null : {
      format: sourceFormat,
      fileName: "fixture.svg",
      sourceBytes: 5,
      importerAuthority: "test",
    },
    presentationStatus,
    warnings,
    targets,
    authority: "mvp2-session-content-revision-presentation-manifest-not-durable-asset-identity",
  };
}

function target(sessionScope, contentRevision, suffix = "svg/record/0", sourceName = null) {
  return {
    id: `vector-record:session/${sessionScope}/revision/${contentRevision}/${suffix}`,
    kind: "vector-record",
    sourceName,
    hierarchyPath: null,
    sourceSpan: { start: 0, end: 5 },
    bounds: { min: [0, 0, 0], max: [1, 1, 0] },
    supportedOperations: ["inspect", "tint", "visibility", "emphasis", "reset"],
  };
}

function surfaceFactory(label) {
  return async (canvas, sessionScope) => {
    let revision = 0;
    let targets = [];
    let sourceFormat = "svg";
    let presentationStatus = "unavailable";
    let warnings = [];
    const presentation = new Map();
    const commit = () => {
      revision += 1;
      targets = [target(sessionScope, revision)];
      presentationStatus = "complete";
      warnings = [];
      presentation.clear();
    };
    const layersFor = (id) => {
      if (!presentation.has(id)) presentation.set(id, new Map());
      return presentation.get(id);
    };
    return {
      observe: () => `${label}:${canvas.width}x${canvas.height}`,
      cameraObservation: () => JSON.stringify(sourceFormat === "glb" ? {
        kind: "tokimu-asset-viewer-camera",
        contentRevision: revision,
        mode: "3d",
        center: [0, 0, 0],
        distance: 3,
        yaw: 0.5,
        pitch: 0.25,
        authority: "mvp3-read-only-current-view-profile-not-provider-camera-handle",
      } : {
        kind: "tokimu-asset-viewer-camera",
        contentRevision: revision,
        mode: "2d",
        center: [0, 0],
        zoom: 1,
        authority: "mvp3-read-only-current-view-profile-not-provider-camera-handle",
      }),
      manifest: () => JSON.stringify(manifestContract(
        sessionScope,
        revision,
        targets,
        sourceFormat,
        presentationStatus,
        warnings,
      )),
      pick: (x, y) => JSON.stringify({
        kind: "tokimu-asset-viewer-pick",
        sessionScope,
        contentRevision: revision,
        framebufferX: x,
        framebufferY: y,
        targetId: targets[0]?.id ?? null,
        authority: "mvp2-cpu-ray-against-current-prepared-triangles",
      }),
      panView: (horizontal, vertical) => `${label}:pan:${horizontal}:${vertical}`,
      zoomView: (factor) => `${label}:zoom:${factor}`,
      orbitView: (yaw, pitch) => `${label}:orbit:${yaw}:${pitch}`,
      fitView: () => `${label}:fit`,
      resetView: () => `${label}:reset`,
      setTargetTint: (id, layer, red, green, blue) => {
        layersFor(id).set(layer, { color: { red, green, blue } });
        return `${label}:tint:${id}:${layer}:${red}:${green}:${blue}`;
      },
      setTargetVisibility: (id, layer, visible) => {
        layersFor(id).set(layer, { visible });
        return `${label}:visibility:${id}:${layer}:${visible}`;
      },
      setTargetEmphasis: (id, emphasis) => {
        const layer = emphasis === "selected" ? "selection" : emphasis === "hovered" ? "hover" : emphasis;
        layersFor(id).set(layer, { emphasis });
        return `${label}:emphasis:${id}:${emphasis}`;
      },
      clearTargetLayer: (id, layer) => {
        layersFor(id).delete(layer);
        return `${label}:clear:${id}:${layer}`;
      },
      resetTargetPresentation: (id) => {
        layersFor(id).clear();
        return `${label}:reset-target:${id}`;
      },
      observeTargetPresentation: (id) => {
        const layers = layersFor(id);
        const resolved = { color: { red: 1, green: 1, blue: 1 }, opacity: 1, visible: true, emphasis: null };
        for (const layer of ["application", "selection", "hover", "warning", "hotspot"]) {
          Object.assign(resolved, layers.get(layer) ?? {});
        }
        return JSON.stringify({
          kind: "tokimu-asset-viewer-target-presentation",
          targetId: id,
          contentRevision: revision,
          resolved,
          activeLayers: [...layers.keys()],
          opacityAuthority: "source-only-update-unavailable",
          authority: "mvp2-presentation-control-resolved-observation",
        });
      },
      resize: (width, height) => {
        canvas.width = width;
        canvas.height = height;
      },
      loadGlb: (fileName, bytes) => {
        sourceFormat = "glb";
        commit();
        return `${label}:${fileName}:${bytes.length}`;
      },
      loadSvg: (fileName, bytes) => {
        sourceFormat = "svg";
        commit();
        return `${label}:${fileName}:${bytes.length}`;
      },
      loadPng: (fileName, bytes) => {
        sourceFormat = "png";
        revision += 1;
        targets = [];
        presentationStatus = "complete";
        warnings = [];
        presentation.clear();
        return `${label}:${fileName}:${bytes.length}`;
      },
      loadJpeg: (fileName, bytes) => {
        sourceFormat = "jpeg";
        revision += 1;
        targets = [];
        presentationStatus = "partial";
        warnings = [{
          scope: "source",
          code: "jpeg-colour-management-unavailable",
          stage: "preparation",
          message: "The image is visible, but its exact colours may differ.",
        }];
        presentation.clear();
        return `${label}:${fileName}:${bytes.length}`;
      },
      loadCgm: (fileName, bytes) => {
        sourceFormat = "cgm";
        commit();
        return `${label}:${fileName}:${bytes.length}`;
      },
      loadFbx: (fileName, bytes) => {
        sourceFormat = "fbx";
        commit();
        return `${label}:${fileName}:${bytes.length}`;
      },
      unload: () => {
        revision += 1;
        targets = [];
        presentationStatus = "unavailable";
        warnings = [];
        return `${label}:empty`;
      },
      dispose: () => {},
    };
  };
}

test("protocol observation is explicit and immutable", () => {
  const observation = observeAssetViewerProtocol();
  assert.equal(observation.protocolVersion, protocolVersion);
  assert.equal(observation.authority, "mvp0-packaging-spike-not-viewer-api");
  assert.equal(Object.isFrozen(observation), true);
});

test("browser-local file input routes CGM bytes through the existing load transaction", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("upload") });
  await session.initialize();
  const input = new FakeCanvas();
  const status = new FakeCanvas();
  input.files = [selectedFile("BIKE-1.CGM", [1, 2, 3, 4])];

  const binding = session.bindFileInput(input, status, { maximumBytes: 1024 });
  assert.deepEqual(binding.formats, ["svg", "glb", "png", "jpeg", "cgm", "fbx"]);
  assert.equal(binding.transfer, "browser-local-bytes-not-uploaded-to-aspnet");
  await input.dispatch("change", {});

  const observation = session.observe();
  assert.equal(observation.content, "upload:BIKE-1.CGM:4");
  assert.equal(observation.manifest.source.format, "cgm");
  assert.equal(observation.lifecycle.loadsCommitted, 1);
  assert.equal(status.textContent, "BIKE-1.CGM is ready.");
  assert.equal(input.value, "");
  assert.equal(input.disabled, false);

  session.dispose();
  assert.equal(input.listenerCount(), 0);
});

test("browser-local file input rejects unsupported and failed successors without replacing content", async () => {
  const host = new FakeHost();
  const baseFactory = surfaceFactory("upload");
  const session = createAssetViewerSession(host, {
    surfaceFactory: async (canvas, sessionScope) => {
      const surface = await baseFactory(canvas, sessionScope);
      surface.loadCgm = () => {
        throw new Error("asset-viewer-cgm-partial-fill-profile-unavailable-for-file");
      };
      return surface;
    },
  });
  await session.initialize();
  await session.load({ fileName: "known.svg", format: "svg", bytes: Uint8Array.of(1) });
  const committed = session.observe().manifest.contentRevision;
  const input = new FakeCanvas();
  const status = new FakeCanvas();
  session.bindFileInput(input, status);

  input.files = [selectedFile("notes.txt", [1])];
  await input.dispatch("change", {});
  assert.match(status.textContent, /notes\.txt is not enabled in this viewer yet/i);
  assert.match(status.textContent, /previous view was kept/i);
  assert.equal(session.observe().lifecycle.loadAttempts, 1);
  assert.match(
    session.executeConsoleCommand("DIAGNOSTICS source-format-not-enabled"),
    /file=notes\.txt; extension=txt/,
  );

  input.files = [selectedFile("unknown.cgm", [2, 3])];
  await input.dispatch("change", {});
  const afterFailure = session.observe();
  assert.equal(afterFailure.manifest.contentRevision, committed);
  assert.equal(afterFailure.manifest.source.format, "svg");
  assert.equal(afterFailure.lifecycle.loadsFailed, 1);
  assert.match(status.textContent, /not enabled in this viewer yet/i);
  assert.match(status.textContent, /previous view was kept/i);
  assert.match(
    session.executeConsoleCommand("DIAGNOSTICS product-profile-not-enabled"),
    /asset-viewer-cgm-partial-fill-profile-unavailable-for-file/,
  );
  session.dispose();
});

test("browser-local file input attributes picker byte ceilings before load", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("upload-limit") });
  await session.initialize();
  const input = new FakeCanvas();
  const status = new FakeCanvas();
  session.bindFileInput(input, status, { maximumBytes: 2 });
  input.files = [selectedFile("large.svg", [1, 2, 3])];

  await input.dispatch("change", {});

  assert.match(status.textContent, /large\.svg exceeds this viewer's current limits/i);
  assert.match(status.textContent, /Nothing was replaced/);
  assert.equal(session.observe().lifecycle.loadAttempts, 0);
  assert.match(
    session.executeConsoleCommand("DIAGNOSTICS source-file-byte-limit-exceeded"),
    /bytes=3; maximum=2/,
  );
  session.dispose();
});

test("browser-local file input classifies failures without hiding exact diagnostics", async () => {
  const cases = [
    {
      name: "decode.cgm",
      error: "asset-viewer-cgm-decode:truncated element",
      visible: /could not decode decode\.cgm/i,
      diagnostic: /"stage":"import".*"code":"source-decode-failed"/,
    },
    {
      name: "geometry.cgm",
      error: "asset-viewer-cgm-vector:real polybezier continuity is unsupported",
      visible: /decoded, but some geometry is not supported/i,
      diagnostic: /"stage":"preparation".*"code":"source-geometry-not-supported"/,
    },
    {
      name: "viewport.cgm",
      error: "SVG root requires a viewBox for the DocumentViewBox policy",
      visible: /viewport\.cgm is not enabled in this viewer yet/i,
      diagnostic: /"stage":"admission".*"code":"product-profile-not-enabled"/,
    },
    {
      name: "large.cgm",
      error: "asset-viewer-triangle-limit: actual=65; maximum=64",
      visible: /exceeds this viewer's current limits/i,
      diagnostic: /"stage":"resource-limit".*"code":"candidate-resource-limit-exceeded"/,
    },
    {
      name: "provider.cgm",
      error: "provider allocation failed",
      visible: /could not present provider\.cgm/i,
      diagnostic: /"stage":"presentation".*"code":"candidate-presentation-failed"/,
    },
  ];

  for (const fixture of cases) {
    const host = new FakeHost();
    const baseFactory = surfaceFactory(fixture.name);
    const session = createAssetViewerSession(host, {
      surfaceFactory: async (canvas, sessionScope) => {
        const surface = await baseFactory(canvas, sessionScope);
        surface.loadCgm = () => {
          throw new Error(fixture.error);
        };
        return surface;
      },
    });
    await session.initialize();
    const input = new FakeCanvas();
    const status = new FakeCanvas();
    session.bindFileInput(input, status);
    input.files = [selectedFile(fixture.name, [1, 2, 3])];

    await input.dispatch("change", {});

    assert.match(status.textContent, fixture.visible);
    assert.match(status.textContent, /Nothing was replaced/);
    const diagnostics = session.executeConsoleCommand("DIAGNOSTICS");
    assert.match(diagnostics, fixture.diagnostic);
    assert.ok(diagnostics.includes(fixture.error));
    session.dispose();
  }
});

test("browser-local file input renders hostile names as inert status text", async () => {
  const host = new FakeHost();
  const baseFactory = surfaceFactory("hostile-name");
  const session = createAssetViewerSession(host, {
    surfaceFactory: async (canvas, sessionScope) => {
      const surface = await baseFactory(canvas, sessionScope);
      surface.loadCgm = () => {
        throw new Error("asset-viewer-cgm-partial-fill-profile-unavailable-for-file");
      };
      return surface;
    },
  });
  await session.initialize();
  const input = new FakeCanvas();
  const status = new FakeCanvas();
  session.bindFileInput(input, status);
  input.files = [selectedFile("<img src=x onerror=alert(1)>.cgm", [1])];

  await input.dispatch("change", {});

  assert.match(status.textContent, /<img src=x onerror=alert\(1\)>\.cgm is not enabled/);
  assert.equal(status.children.length, 0);
  session.dispose();
});

test("two hosts own independent initialized surfaces", async () => {
  const firstHost = new FakeHost();
  const secondHost = new FakeHost();
  const first = createAssetViewerSession(firstHost, { surfaceFactory: surfaceFactory("first") });
  const second = createAssetViewerSession(secondHost, { surfaceFactory: surfaceFactory("second") });

  assert.equal(first.observe().state, "initializing");
  await first.initialize();
  await second.initialize();

  assert.equal(first.observe().state, "ready");
  assert.equal(second.observe().state, "ready");
  assert.equal(first.observe().surface, "first:320x180");
  assert.equal(second.observe().surface, "second:320x180");
  assert.equal(firstHost.getAttribute("data-tokimu-asset-viewer"), "ready");
  assert.equal(secondHost.getAttribute("data-tokimu-asset-viewer"), "ready");

  first.dispose();
  assert.equal(first.observe().state, "disposed");
  assert.equal(second.observe().state, "ready");
  second.dispose();
});

test("canvas backing dimensions follow the rendered canvas rather than decorated host height", async () => {
  const host = new FakeHost();
  host.clientWidth = 640;
  host.clientHeight = 480;
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("canvas-box") });
  const canvas = host.children[0];
  canvas.clientWidth = 640;
  canvas.clientHeight = 352;

  await session.initialize();

  assert.equal(session.observe().surface, "canvas-box:640x352");
  assert.equal(canvas.width, 640);
  assert.equal(canvas.height, 352);
  await session.dispose();
});

test("one host cannot be owned by two live sessions", () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("first") });
  assert.throws(() => createAssetViewerSession(host), /asset-viewer-host-already-owned/);
  session.dispose();
  const successor = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("second") });
  successor.dispose();
});

test("protocol mismatch rejects before claiming the host", () => {
  const host = new FakeHost();
  assert.throws(
    () => createAssetViewerSession(host, { expectedProtocolVersion: "wrong" }),
    /asset-viewer-protocol-mismatch/,
  );
  assert.equal(host.getAttribute("data-tokimu-asset-viewer"), null);
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("valid") });
  session.dispose();
});

test("dispose is idempotent and restores the caller's marker", () => {
  const host = new FakeHost();
  host.setAttribute("data-tokimu-asset-viewer", "caller-owned-value");
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("surface") });
  session.dispose();
  session.dispose();
  assert.equal(host.getAttribute("data-tokimu-asset-viewer"), "caller-owned-value");
  assert.equal(host.children.length, 0);
});

test("failed surface initialization releases the host and removes its canvas", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, {
    surfaceFactory: async () => {
      throw new Error("forced-provider-failure");
    },
  });

  await assert.rejects(() => session.initialize(), /forced-provider-failure/);
  assert.equal(session.observe().state, "disposed");
  assert.equal(host.children.length, 0);
  assert.equal(host.getAttribute("data-tokimu-asset-viewer"), null);

  const successor = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("successor") });
  successor.dispose();
});

test("a failed successor load preserves the last committed content observation", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, {
    surfaceFactory: async (canvas, sessionScope) => {
      const surface = await surfaceFactory("surface")(canvas, sessionScope);
      const loadGlb = surface.loadGlb;
      return {
        ...surface,
        loadGlb: (fileName, bytes) => {
          if (bytes[0] === 0xff) throw new Error("forced-load-failure");
          loadGlb(fileName, bytes);
          return `committed:${fileName}:${bytes.length}`;
        },
        loadSvg: (fileName, bytes) => {
          surface.loadSvg(fileName, bytes);
          return `svg:${fileName}:${bytes.length}`;
        },
        unload: () => {
          surface.unload();
          return "empty";
        },
      };
    },
  });
  await session.initialize();

  const committed = await session.load({
    fileName: "box.glb",
    format: "glb",
    bytes: new Uint8Array([1, 2, 3]),
  });
  assert.equal(committed, "committed:box.glb:3");
  await assert.rejects(
    () => session.load({ fileName: "bad.glb", format: "glb", bytes: new Uint8Array([0xff]) }),
    /forced-load-failure/,
  );
  assert.equal(session.observe().content, committed);
  const svgCommitted = await session.load({
    fileName: "shape.svg",
    format: "svg",
    bytes: new Uint8Array([60, 115, 118, 103, 62]),
  });
  assert.equal(svgCommitted, "svg:shape.svg:5");
  assert.equal(session.observe().content, svgCommitted);
  assert.equal(await session.unload(), "empty");
  assert.equal(session.observe().content, null);
  session.dispose();
});

test("PNG loads as a targetless image presentation", async () => {
  const session = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: surfaceFactory("png"),
  });
  await session.initialize();

  const observation = await session.load({
    fileName: "image.png",
    format: "png",
    bytes: new Uint8Array([137, 80, 78, 71]),
  });

  assert.equal(observation, "png:image.png:4");
  assert.equal(session.getManifest().source.format, "png");
  assert.equal(session.getManifest().presentationStatus, "complete");
  assert.deepEqual(session.getManifest().targets, []);
  assert.equal(session.pick({ x: 10, y: 10 }).target, null);
  session.dispose();
});

test("JPEG loads with one source-scoped warning and no synthetic target", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, {
    surfaceFactory: surfaceFactory("jpeg"),
  });
  await session.initialize();

  const observation = await session.load({
    fileName: "image.jpg",
    format: "jpeg",
    bytes: new Uint8Array([255, 216, 255, 217]),
  });

  assert.equal(observation, "jpeg:image.jpg:4");
  assert.equal(session.getManifest().source.format, "jpeg");
  assert.equal(session.getManifest().presentationStatus, "partial");
  assert.deepEqual(session.getManifest().targets, []);
  assert.deepEqual(session.getManifest().warnings, [{
    scope: "source",
    code: "jpeg-colour-management-unavailable",
    stage: "preparation",
    message: "The image is visible, but its exact colours may differ.",
  }]);
  assert.equal(host.children[1].hidden, false);
  assert.match(host.children[1].textContent, /exact colours may differ/);
  session.dispose();
});

test("fixed-current-viewport PNG capture carries committed state and bounded bytes", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("capture") });
  await session.initialize();

  await assert.rejects(
    () => session.capturePng(),
    /asset-viewer-png-capture-current-presentation-unavailable/,
  );
  await session.load({
    fileName: "shape.svg",
    format: "svg",
    bytes: new Uint8Array([60, 115, 118, 103, 62]),
  });
  const result = await session.capturePng();
  assert.equal(result.blob.type, "image/png");
  assert.equal(result.observation.contentRevision, session.getManifest().contentRevision);
  assert.equal(result.observation.presentationStatus, "complete");
  assert.equal(result.observation.schemaVersion, "tokimu-asset-viewer-png-capture-mvp4-v2");
  assert.equal(result.observation.sourceWidth, 320);
  assert.equal(result.observation.sourceHeight, 180);
  assert.equal(result.observation.width, 320);
  assert.equal(result.observation.height, 180);
  assert.equal(result.observation.pixels, 57_600);
  assert.equal(result.observation.maxWidth, null);
  assert.equal(result.observation.maxHeight, null);
  assert.equal(result.observation.scale, 1);
  assert.equal(result.observation.sizing, "current-viewport-no-upscale");
  assert.equal(result.observation.resampling, "none");
  assert.equal(result.observation.encodedBytes, 12);
  assert.equal(result.observation.background, "current-presented-viewport");
  assert.equal(result.observation.cancellation, "not-supported");
  assert.equal(result.observation.physicalGpuCompletion, "unobserved");

  const byteResult = await session.capturePngBytes();
  assert.deepEqual(
    [...byteResult.bytes.slice(0, 8)],
    [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a],
  );
  assert.equal(byteResult.observation.contentRevision, result.observation.contentRevision);

  const widthBounded = await session.capturePng({ maxWidth: 160 });
  assert.equal(widthBounded.observation.sourceWidth, 320);
  assert.equal(widthBounded.observation.sourceHeight, 180);
  assert.equal(widthBounded.observation.width, 160);
  assert.equal(widthBounded.observation.height, 90);
  assert.equal(widthBounded.observation.maxWidth, 160);
  assert.equal(widthBounded.observation.maxHeight, null);
  assert.equal(widthBounded.observation.scale, 0.5);
  assert.equal(
    widthBounded.observation.sizing,
    "aspect-preserving-downscale-within-maximum-bounds",
  );
  assert.equal(widthBounded.observation.resampling, "browser-2d-canvas-default");

  const heightBoundedBytes = await session.capturePngBytes({ maxHeight: 60 });
  assert.equal(heightBoundedBytes.observation.width, 107);
  assert.equal(heightBoundedBytes.observation.height, 60);
  assert.equal(heightBoundedBytes.observation.maxWidth, null);
  assert.equal(heightBoundedBytes.observation.maxHeight, 60);
  assert.equal(host.children[0].width, 320);
  assert.equal(host.children[0].height, 180);

  const noUpscale = await session.capturePng({ maxWidth: 640, maxHeight: 360 });
  assert.equal(noUpscale.observation.width, 320);
  assert.equal(noUpscale.observation.height, 180);
  assert.equal(noUpscale.observation.scale, 1);
  assert.equal(noUpscale.observation.sizing, "current-viewport-no-upscale");

  await assert.rejects(
    () => session.capturePng({ maxWidth: 0 }),
    /asset-viewer-png-capture-maxWidth-must-be-positive-integer/,
  );
  await assert.rejects(
    () => session.capturePng({ width: 160 }),
    /asset-viewer-png-capture-options-invalid/,
  );
  session.dispose();
});

test("CGM requests route through the Rust surface instead of browser source interpretation", async () => {
  const session = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: surfaceFactory("cgm"),
  });
  await session.initialize();

  const observation = await session.load({
    fileName: "INTSTL01.cgm",
    format: "cgm",
    bytes: new Uint8Array([0, 32, 0, 0]),
  });

  assert.equal(observation, "cgm:INTSTL01.cgm:4");
  assert.equal(session.getManifest().source.format, "cgm");
  assert.equal(session.getManifest().targets.length, 1);
  session.dispose();
});

test("FBX requests route through the Rust surface instead of browser source interpretation", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("surface") });
  await session.initialize();
  const observation = await session.load({
    fileName: "maya_cube_7500_ascii.fbx",
    format: "fbx",
    bytes: new Uint8Array([1, 2, 3]),
  });

  assert.equal(observation, "surface:maya_cube_7500_ascii.fbx:3");
  assert.equal(session.getManifest().source.format, "fbx");
  assert.equal(session.getManifest().targets.length, 1);
  session.dispose();
});

test("pointer focus and capture stay canvas-local and listeners are removed on disposal", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("surface") });
  await session.initialize();
  const canvas = host.children[0];

  assert.equal(canvas.tabIndex, 0);
  assert.equal(canvas.listenerCount(), 6);
  canvas.dispatch("pointerdown", { pointerId: 7 });
  assert.equal(canvas.focused, true);
  assert.equal(canvas.hasPointerCapture(7), true);
  canvas.dispatch("pointerup", { pointerId: 7 });
  assert.equal(canvas.hasPointerCapture(7), false);
  assert.deepEqual(session.observe().input, {
    focusRequests: 1,
    pointerCaptures: 1,
    pointerReleases: 1,
    activePointerCaptures: 0,
  });
  assert.deepEqual(session.observe().capabilities, {
    formats: ["svg", "glb", "png", "jpeg", "cgm", "fbx"],
    formatProfiles: {
      svg: {
        coverage: "selected-files",
        preview: true,
        presentationStatuses: ["complete"],
        itemManifest: true,
        inspectItems: true,
        picking: true,
        appearanceOverrides: true,
        controls: ["pan", "zoom", "fit", "reset"],
        pngCapture: true,
      },
      glb: {
        coverage: "selected-files",
        preview: true,
        presentationStatuses: ["complete", "partial"],
        itemManifest: true,
        inspectItems: true,
        picking: true,
        appearanceOverrides: true,
        controls: ["orbit", "pan", "zoom", "fit", "reset"],
        pngCapture: true,
      },
      png: {
        coverage: "selected-files",
        preview: true,
        presentationStatuses: ["complete"],
        itemManifest: false,
        inspectItems: false,
        picking: false,
        appearanceOverrides: false,
        controls: ["pan", "zoom", "fit", "reset"],
        pngCapture: true,
      },
      jpeg: {
        coverage: "selected-files",
        preview: true,
        presentationStatuses: ["complete"],
        itemManifest: false,
        inspectItems: false,
        picking: false,
        appearanceOverrides: false,
        controls: ["pan", "zoom", "fit", "reset"],
        pngCapture: true,
      },
      cgm: {
        coverage: "selected-files",
        preview: true,
        presentationStatuses: ["complete", "partial", "diagnostic-only"],
        itemManifest: true,
        inspectItems: true,
        picking: true,
        appearanceOverrides: true,
        controls: ["pan", "zoom", "fit", "reset"],
        pngCapture: true,
      },
      fbx: {
        coverage: "selected-files",
        preview: true,
        presentationStatuses: ["partial"],
        itemManifest: true,
        inspectItems: true,
        picking: true,
        appearanceOverrides: true,
        controls: ["orbit", "pan", "zoom", "fit", "reset"],
        pngCapture: true,
      },
    },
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

  session.dispose();
  assert.equal(canvas.listenerCount(), 0);
});

test("pointer picking resolves through the current manifest target", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("surface") });
  await session.initialize();
  await session.load({ fileName: "fixture.svg", format: "svg", bytes: new Uint8Array([1]) });

  const result = session.pick({ x: 160, y: 90 });
  assert.equal(result.target.id, session.getManifest().targets[0].id);
  assert.equal(result.observation.targetId, result.target.id);
  assert.equal(session.observe().selectedTargetId, result.target.id);

  host.children[0].dispatch("pointerup", { pointerId: 8, offsetX: 160, offsetY: 90 });
  assert.equal(session.observe().selectedTargetId, result.target.id);
});

test("partial manifest warnings remain visibly attributed until unload", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, {
    surfaceFactory: async (canvas, sessionScope) => {
      const surface = await surfaceFactory("surface")(canvas, sessionScope);
      return {
        ...surface,
        manifest: () => {
          const manifest = JSON.parse(surface.manifest());
          if (manifest.targets.length > 0) {
            manifest.presentationStatus = "partial";
            manifest.warnings = [{
              scope: "target",
              code: "test-deferred",
              stage: "preparation",
              targetId: manifest.targets[0].id,
              message: "test presentation meaning is deferred",
            }, {
              scope: "target",
              code: "test-deferred",
              stage: "preparation",
              targetId: manifest.targets[0].id,
              message: "test presentation meaning is deferred",
            }];
          }
          return JSON.stringify(manifest);
        },
      };
    },
  });
  await session.initialize();
  const warningPanel = host.children[1];
  assert.equal(warningPanel.hidden, true);

  await session.load({ fileName: "fixture.svg", format: "svg", bytes: new Uint8Array([1]) });
  assert.equal(warningPanel.hidden, false);
  assert.match(warningPanel.textContent, /test presentation meaning is deferred/);
  assert.equal(
    warningPanel.textContent.match(/test presentation meaning is deferred/g)?.length,
    1,
  );
  assert.equal(
    warningPanel.getAttribute("data-tokimu-asset-viewer-presentation-status"),
    "partial",
  );

  await session.unload();
  assert.equal(warningPanel.hidden, true);
  assert.equal(warningPanel.textContent, "");
});

test("manifest warning scope rejects missing or fabricated target identity", async () => {
  const invalidWarnings = [{
    scope: "target",
    code: "missing-target",
    stage: "preparation",
    message: "target warning without identity",
  }, {
    scope: "source",
    code: "fabricated-target",
    stage: "preparation",
    targetId: "source",
    message: "source warning with pseudo-target",
  }];

  for (const invalidWarning of invalidWarnings) {
    const session = createAssetViewerSession(new FakeHost(), {
      surfaceFactory: async (canvas, sessionScope) => {
        const surface = await surfaceFactory("invalid-warning")(canvas, sessionScope);
        return {
          ...surface,
          manifest: () => {
            const manifest = JSON.parse(surface.manifest());
            if (manifest.contentRevision > 0) manifest.warnings = [invalidWarning];
            return JSON.stringify(manifest);
          },
        };
      },
    });
    await session.initialize();
    await assert.rejects(
      () => session.load({
        fileName: "fixture.svg",
        format: "svg",
        bytes: new Uint8Array([1]),
      }),
      /asset-viewer-manifest-warning-scope-invalid/,
    );
    assert.equal(session.getManifest().contentRevision, 0);
    session.dispose();
  }
});

test("bounded view commands remain session-local and do not change the manifest", async () => {
  const session = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: surfaceFactory("surface"),
  });
  await session.initialize();
  await session.load({ fileName: "fixture.svg", format: "svg", bytes: new Uint8Array([1]) });
  const manifest = session.getManifest();

  assert.equal(session.panView(0.25, -0.1), "surface:pan:0.25:-0.1");
  assert.equal(session.zoomView(1.5), "surface:zoom:1.5");
  assert.equal(session.orbitView(0.1, -0.2), "surface:orbit:0.1:-0.2");
  assert.equal(session.fitView(), "surface:fit");
  assert.equal(session.resetView(), "surface:reset");
  assert.equal(session.getManifest(), manifest);
  assert.equal(session.observe().view, "surface:reset");
  assert.throws(() => session.panView(Number.NaN, 0), /view-values-must-be-finite/);
});

test("target presentation resolves current identity and leaves the manifest unchanged", async () => {
  const first = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: surfaceFactory("first"),
  });
  const second = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: surfaceFactory("second"),
  });
  await first.initialize();
  await second.initialize();
  await first.load({ fileName: "first.svg", format: "svg", bytes: new Uint8Array([1]) });
  await second.load({ fileName: "second.svg", format: "svg", bytes: new Uint8Array([2]) });
  const manifest = first.getManifest();
  const targetId = manifest.targets[0].id;

  assert.match(
    first.setTargetTint(targetId, "application", { red: 0.1, green: 0.2, blue: 0.3 }),
    /:tint:.*:application:0.1:0.2:0.3$/,
  );
  assert.match(first.setTargetVisibility(targetId, "warning", false), /:visibility:.*:warning:false$/);
  assert.match(first.setTargetEmphasis(targetId, "hotspot"), /:emphasis:.*:hotspot$/);
  assert.match(first.setTargetEmphasis(targetId, "selected"), /:emphasis:.*:selected$/);
  assert.equal(first.observeTargetPresentation(targetId).resolved.emphasis, "hotspot");
  assert.deepEqual(
    first.observeTargetPresentation(targetId).activeLayers,
    ["application", "warning", "hotspot", "selection"],
  );
  assert.match(first.clearTargetLayer(targetId, "selection"), /:clear:.*:selection$/);
  assert.equal(first.observeTargetPresentation(targetId).resolved.emphasis, "hotspot");
  assert.match(first.clearTargetLayer(targetId, "warning"), /:clear:.*:warning$/);
  assert.match(first.resetTargetPresentation(targetId), /:reset-target:/);
  assert.equal(first.getManifest(), manifest);
  assert.match(first.observe().presentation, /:reset-target:/);
  assert.throws(
    () => first.setTargetTint(second.getManifest().targets[0].id, "application", { red: 1, green: 0, blue: 0 }),
    /asset-viewer-target-foreign-session/,
  );
  assert.throws(() => first.setTargetOpacity(targetId, 0.5), /opacity-unavailable/);

  await first.load({ fileName: "replacement.svg", format: "svg", bytes: new Uint8Array([3]) });
  assert.throws(
    () => first.setTargetVisibility(targetId, "application", false),
    /asset-viewer-target-stale-revision/,
  );
  first.dispose();
  second.dispose();
});

test("toolbar and keyboard controls preserve browser-reserved modifier chords", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("surface") });
  await session.initialize();
  await session.load({ fileName: "fixture.svg", format: "svg", bytes: new Uint8Array([1]) });
  const canvas = host.children[0];
  const toolbar = host.children[2];
  const zoomButton = toolbar.children.find((button) => button.textContent === "Zoom in");
  zoomButton.dispatch("click", {});
  assert.equal(session.observe().view, "surface:zoom:1.2");

  let prevented = false;
  canvas.dispatch("keydown", {
    key: "ArrowLeft",
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    preventDefault: () => { prevented = true; },
  });
  assert.equal(prevented, true);
  assert.equal(session.observe().view, "surface:pan:-0.1:0");

  prevented = false;
  const beforeReservedChord = session.observe().view;
  canvas.dispatch("keydown", {
    key: "w",
    ctrlKey: true,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    preventDefault: () => { prevented = true; },
  });
  assert.equal(prevented, false);
  assert.equal(session.observe().view, beforeReservedChord);
});

test("mouse wheel and middle drag control the view without capturing modified wheel", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("surface") });
  await session.initialize();
  await session.load({ fileName: "fixture.svg", format: "svg", bytes: new Uint8Array([1]) });
  const canvas = host.children[0];
  let prevented = false;
  canvas.dispatch("pointerdown", {
    pointerId: 9, button: 1, offsetX: 100, offsetY: 80,
    ctrlKey: false, metaKey: false, altKey: false, shiftKey: false,
    preventDefault: () => { prevented = true; },
  });
  canvas.dispatch("pointermove", {
    pointerId: 9, offsetX: 132, offsetY: 98,
    preventDefault: () => { prevented = true; },
  });
  canvas.dispatch("pointerup", { pointerId: 9, button: 1, offsetX: 132, offsetY: 98 });
  assert.equal(prevented, true);
  assert.match(session.observe().view, /surface:pan:/);

  prevented = false;
  canvas.dispatch("wheel", {
    deltaY: -120, ctrlKey: false, metaKey: false, altKey: false,
    preventDefault: () => { prevented = true; },
  });
  assert.equal(prevented, true);
  assert.match(session.observe().view, /surface:zoom:/);

  prevented = false;
  const beforeModifiedWheel = session.observe().view;
  canvas.dispatch("wheel", {
    deltaY: -120, ctrlKey: true, metaKey: false, altKey: false,
    preventDefault: () => { prevented = true; },
  });
  assert.equal(prevented, false);
  assert.equal(session.observe().view, beforeModifiedWheel);
});

test("3D mouse gestures use object-centric horizontal direction", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("surface") });
  await session.initialize();
  await session.load({ fileName: "fixture.glb", format: "glb", bytes: new Uint8Array([1]) });
  const canvas = host.children[0];

  canvas.dispatch("pointerdown", {
    pointerId: 10, button: 1, offsetX: 100, offsetY: 80,
    ctrlKey: false, metaKey: false, altKey: false, shiftKey: false,
    preventDefault: () => {},
  });
  canvas.dispatch("pointermove", {
    pointerId: 10, offsetX: 132, offsetY: 80, preventDefault: () => {},
  });
  canvas.dispatch("pointerup", { pointerId: 10, button: 1, offsetX: 132, offsetY: 80 });
  assert.equal(session.observe().view, "surface:orbit:-0.2:0");

  canvas.dispatch("pointerdown", {
    pointerId: 11, button: 1, offsetX: 100, offsetY: 80,
    ctrlKey: false, metaKey: false, altKey: false, shiftKey: true,
    preventDefault: () => {},
  });
  canvas.dispatch("pointermove", {
    pointerId: 11, offsetX: 132, offsetY: 80, preventDefault: () => {},
  });
  canvas.dispatch("pointerup", { pointerId: 11, button: 1, offsetX: 132, offsetY: 80 });
  assert.equal(session.observe().view, "surface:pan:-0.1:0");
});

test("bounded console reuses manifest, view, and presentation operations", async () => {
  const host = new FakeHost();
  const session = createAssetViewerSession(host, { surfaceFactory: surfaceFactory("surface") });
  await session.initialize();
  await session.load({ fileName: "fixture.svg", format: "svg", bytes: new Uint8Array([1]) });
  const targetId = session.getManifest().targets[0].id;

  assert.equal(session.openConsole().open, true);
  const consolePanel = host.children[3];
  const consoleTranscript = consolePanel.children[0];
  assert.equal(consolePanel.style.minWidth, "0");
  assert.equal(consoleTranscript.style.overflowWrap, "anywhere");
  assert.match(session.executeConsoleCommand("STATUS"), /\n  "kind":/);
  assert.match(session.executeConsoleCommand("HELP"), /ITEMS/);
  assert.equal(session.executeConsoleCommand("FORMATS"), "svg\nglb\npng\njpeg\ncgm\nfbx");
  assert.match(session.executeConsoleCommand("ITEMS"), new RegExp(targetId.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")));
  assert.match(session.executeConsoleCommand(`ITEM ${targetId}`), /"kind": "vector-record"/);
  assert.equal(session.executeConsoleCommand("SELECTION"), "selection=none");
  assert.match(session.executeConsoleCommand("CAMERA"), /"mode": "2d"/);
  assert.deepEqual(session.observeCamera().center, [0, 0]);
  assert.match(session.executeConsoleCommand("FIT"), /:fit$/);
  assert.match(session.executeConsoleCommand(`SELECT ${targetId}`), /:emphasis:.*:selected$/);
  assert.equal(session.observe().selectedTargetId, targetId);
  assert.match(session.executeConsoleCommand("SELECTION"), new RegExp(targetId.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")));
  assert.match(session.executeConsoleCommand(`HIDE ${targetId}`), /:visibility:.*:false$/);
  assert.throws(() => session.executeConsoleCommand(`FIT ${targetId}`), /fit-target-unavailable/);
  assert.throws(() => session.executeConsoleCommand("SHELL rm"), /console-command-unknown/);
  assert.match(session.executeConsoleCommand("DIAGNOSTICS console"), /"stage":"console"/);
  assert.match(session.getConsoleTranscript(), /console-command-unknown/);
  for (let index = 0; index < 70; index += 1) session.executeConsoleCommand("HELP");
  assert.equal(session.observe().console.history, 64);
  assert.ok(session.observe().console.truncations > 0);
  assert.equal(session.closeConsole().open, false);
  assert.equal(session.executeConsoleCommand("CLEAR"), "cleared");
  assert.equal(session.getConsoleTranscript(), "");
});

test("repeated replacements retain bounded logical accounting and isolate sessions", async () => {
  const first = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: async (canvas, sessionScope) => {
      const surface = await surfaceFactory("first")(canvas, sessionScope);
      const loadGlb = surface.loadGlb;
      return {
        ...surface,
        loadGlb: (fileName, bytes) => {
          if (bytes[0] === 0xff) throw new Error(`forced:${fileName}`);
          return loadGlb(fileName, bytes);
        },
      };
    },
  });
  const second = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: surfaceFactory("second"),
  });
  await first.initialize();
  await second.initialize();

  for (let index = 0; index < 27; index += 1) {
    const shouldFail = index % 6 === 0;
    const request = {
      fileName: `candidate-${index}.glb`,
      format: "glb",
      bytes: new Uint8Array([shouldFail ? 0xff : index]),
    };
    if (shouldFail) {
      const prior = first.observe().content;
      await assert.rejects(() => first.load(request), /forced/);
      assert.equal(first.observe().content, prior);
    } else {
      await first.load(request);
    }
    if (index % 9 === 8) await first.unload();
  }

  assert.deepEqual(first.observe().lifecycle, {
    loadAttempts: 27,
    loadsCommitted: 22,
    loadsFailed: 5,
    unloadsCommitted: 3,
  });
  assert.deepEqual(second.observe().lifecycle, {
    loadAttempts: 0,
    loadsCommitted: 0,
    loadsFailed: 0,
    unloadsCommitted: 0,
  });
  assert.equal(second.observe().content, null);
  first.dispose();
  second.dispose();
});

test("manifest target resolution rejects foreign, stale, unknown, and ambiguous identity", async () => {
  const first = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: surfaceFactory("first"),
  });
  const second = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: surfaceFactory("second"),
  });
  await first.initialize();
  await second.initialize();
  await first.load({ fileName: "first.svg", format: "svg", bytes: new Uint8Array([1]) });
  await second.load({ fileName: "second.svg", format: "svg", bytes: new Uint8Array([2]) });

  const firstTarget = first.getManifest().targets[0];
  const secondTarget = second.getManifest().targets[0];
  assert.equal(first.resolveTarget(firstTarget.id), firstTarget);
  assert.throws(
    () => first.resolveTarget(secondTarget.id),
    /asset-viewer-target-foreign-session/,
  );
  assert.throws(
    () => first.resolveTarget(firstTarget.id.replace("svg/record/0", "svg/record/99")),
    /asset-viewer-target-unknown/,
  );

  await first.load({ fileName: "replacement.svg", format: "svg", bytes: new Uint8Array([3]) });
  assert.throws(() => first.resolveTarget(firstTarget.id), /asset-viewer-target-stale-revision/);
  await first.unload();
  assert.equal(first.getManifest().targets.length, 0);
  assert.equal(first.getManifest().presentationStatus, "unavailable");

  first.dispose();
  second.dispose();
});

test("source-name lookup rejects ambiguity instead of selecting by order", async () => {
  const session = createAssetViewerSession(new FakeHost(), {
    surfaceFactory: async (canvas, sessionScope) => ({
      observe: () => `ambiguous:${canvas.width}x${canvas.height}`,
      manifest: () => JSON.stringify(manifestContract(sessionScope, 1, [
        target(sessionScope, 1, "svg/record/0", "duplicate"),
        target(sessionScope, 1, "svg/record/1", "duplicate"),
      ])),
      resize: () => {},
      dispose: () => {},
      loadGlb: () => "unused",
      loadSvg: () => "unused",
      unload: () => "unused",
    }),
  });
  await session.initialize();
  assert.throws(
    () => session.resolveTarget({ sourceName: "duplicate" }),
    /asset-viewer-target-source-name-ambiguous:duplicate;matches=2/,
  );
  assert.throws(
    () => session.resolveTarget({ sourceName: "missing" }),
    /asset-viewer-target-source-name-unknown:missing/,
  );
  session.dispose();
});
