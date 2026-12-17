import assert from "node:assert/strict";
import test from "node:test";
import {
  LEGACY_MODEL_SELECTION_STORAGE_KEY,
  MODEL_SELECTION_STORAGE_KEY,
  readModelSelectionPreference,
} from "./modelSelectionPreference.js";

function memoryStorage(values = {}) {
  return {
    getItem(key) {
      return Object.hasOwn(values, key) ? values[key] : null;
    },
  };
}

test("fresh installations require an explicit installed-model or Automatic choice", () => {
  assert.deepEqual(readModelSelectionPreference(null), {
    mode: "manual",
    model: "",
  });
  assert.deepEqual(readModelSelectionPreference(), {
    mode: "manual",
    model: "",
  });
});

test("legacy manual-empty defaults remain unselected instead of becoming Automatic", () => {
  const storage = memoryStorage({
    [LEGACY_MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({
      mode: "manual",
      model: "",
    }),
  });

  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "manual",
    model: "",
  });
});

test("an explicitly saved Automatic preference is preserved", () => {
  const storage = memoryStorage({
    [MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({
      mode: "auto",
      model: "",
    }),
  });

  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "auto",
    model: "",
  });
});

test("a previously selected installed model is preserved", () => {
  const storage = memoryStorage({
    [MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({
      mode: "manual",
      model: "qwen3:4b",
    }),
  });

  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "manual",
    model: "qwen3:4b",
  });
});

test("invalid current data falls back to a valid legacy preference", () => {
  const storage = memoryStorage({
    [MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({
      mode: "automatic",
      model: "qwen3:4b",
    }),
    [LEGACY_MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({
      mode: "auto",
      model: "",
    }),
  });

  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "auto",
    model: "",
  });
});

test("corrupt or oversized preferences fail closed to no selected model", () => {
  const storage = memoryStorage({
    [MODEL_SELECTION_STORAGE_KEY]: "{not-json",
    [LEGACY_MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({
      mode: "manual",
      model: "x".repeat(129),
    }),
  });

  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "manual",
    model: "",
  });
});

test("oversized persisted JSON is rejected before parsing and legacy fallback remains available", () => {
  const storage = memoryStorage({
    [MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({ padding: "x".repeat(8192) }),
    [LEGACY_MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({ mode: "manual", model: "qwen3:4b" }),
  });
  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "manual",
    model: "qwen3:4b",
  });
});

test("persisted model identifiers must match the native runtime grammar", () => {
  for (const model of [
    "../outside",
    "qwen3:4b" + String.fromCharCode(10),
    "qwen3:4b" + String.fromCharCode(0),
    "qwen3:4b?download=true",
    "qwen3:4b\\\\path",
    "x".repeat(129),
  ]) {
    const storage = memoryStorage({
      [MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({ mode: "manual", model }),
    });
    assert.deepEqual(readModelSelectionPreference(storage), {
      mode: "manual",
      model: "",
    });
  }
});

test("Automatic preferences cannot retain a stale manual model identifier", () => {
  const storage = memoryStorage({
    [MODEL_SELECTION_STORAGE_KEY]: JSON.stringify({
      mode: "auto",
      model: "qwen3:4b",
    }),
  });
  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "manual",
    model: "",
  });
});

test("storage access failures do not create an implicit model selection", () => {
  const storage = {
    getItem() {
      throw new Error("storage denied");
    },
  };

  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "manual",
    model: "",
  });
});


test("feature permissions cards expose stable accessible names, summaries and live status", async () => {
  const { readFile } = await import("node:fs/promises");
  const source = await readFile(new URL("./FeaturePermissionsCentre.tsx", import.meta.url), "utf8");
  assert.match(source, /<div className="feature-centre-grid" role="region" aria-label="Feature capability entries">/);
  assert.match(source, /<h3 id=\{"feature-title-" \+ feature\.id\}>/);
  assert.match(source, /<p id=\{"feature-summary-" \+ feature\.id\} className="feature-centre-summary">/);
  assert.match(source, /aria-labelledby=\{"feature-title-" \+ feature\.id\}/);
  assert.match(source, /aria-describedby=\{"feature-summary-" \+ feature\.id\}/);
  assert.match(source, /<span role="status"/);
  assert.match(source, /<summary>Permissions, data and limitations<\/summary>/);
});

test("non-string persisted values fail closed instead of becoming model selections", () => {
  const storage = {
    getItem(key) {
      return key === MODEL_SELECTION_STORAGE_KEY
        ? { mode: "auto", model: "" }
        : null;
    },
  };

  assert.deepEqual(readModelSelectionPreference(storage), {
    mode: "manual",
    model: "",
  });
});
