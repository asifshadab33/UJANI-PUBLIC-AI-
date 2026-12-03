import assert from "node:assert/strict";
import test from "node:test";
import {
  FIRST_RUN_GUIDE_STORAGE_KEY,
  dismissFirstRunGuide,
  reopenFirstRunGuide,
  shouldShowFirstRunGuide,
} from "./firstRunGuidePreference.js";

function memoryStorage(values = {}) {
  let writes = 0;
  return {
    getItem(key) {
      return Object.hasOwn(values, key) ? values[key] : null;
    },
    setItem(key, value) {
      writes += 1;
      values[key] = String(value);
    },
    removeItem(key) {
      delete values[key];
    },
    get writes() {
      return writes;
    },
  };
}

test("a fresh installation shows the first-run guide without writing storage", () => {
  const storage = memoryStorage();
  assert.equal(shouldShowFirstRunGuide(storage), true);
  assert.equal(storage.writes, 0);
});

test("only an explicit dismissal hides the guide on later launches", () => {
  const storage = memoryStorage();
  assert.equal(dismissFirstRunGuide(storage), true);
  assert.equal(storage.getItem(FIRST_RUN_GUIDE_STORAGE_KEY), "dismissed");
  assert.equal(shouldShowFirstRunGuide(storage), false);
});

test("the guide can be reopened from Help and Support", () => {
  const storage = memoryStorage({ [FIRST_RUN_GUIDE_STORAGE_KEY]: "dismissed" });
  assert.equal(reopenFirstRunGuide(storage), true);
  assert.equal(shouldShowFirstRunGuide(storage), true);
  assert.equal(storage.getItem(FIRST_RUN_GUIDE_STORAGE_KEY), null);
});

test("unknown or corrupt preference values fail open by showing the guide", () => {
  const storage = memoryStorage({ [FIRST_RUN_GUIDE_STORAGE_KEY]: "true" });
  assert.equal(shouldShowFirstRunGuide(storage), true);
});

test("unavailable storage keeps onboarding usable for the current session", () => {
  assert.equal(shouldShowFirstRunGuide(null), true);
  assert.equal(dismissFirstRunGuide(null), false);
  assert.equal(reopenFirstRunGuide(null), false);
});

test("storage exceptions do not block startup or hide the guide", () => {
  const storage = {
    getItem() { throw new Error("storage denied"); },
    setItem() { throw new Error("storage denied"); },
    removeItem() { throw new Error("storage denied"); },
  };
  assert.equal(shouldShowFirstRunGuide(storage), true);
  assert.equal(dismissFirstRunGuide(storage), false);
  assert.equal(reopenFirstRunGuide(storage), false);
});
