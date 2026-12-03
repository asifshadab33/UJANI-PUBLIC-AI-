export const FIRST_RUN_GUIDE_STORAGE_KEY = "ujani.public.first-run-guide.v1";
const DISMISSED_VALUE = "dismissed";

function browserStorage() {
  try {
    return typeof window === "undefined" ? null : window.localStorage;
  } catch {
    return null;
  }
}

/**
 * Show the guide by default. Only an explicit dismissal is persisted, and no
 * prompt, file, model, device identifier or other user content is stored.
 *
 * @param {{ getItem: (key: string) => string | null } | null} [storage]
 */
export function shouldShowFirstRunGuide(storage = browserStorage()) {
  if (!storage) return true;
  try {
    return storage.getItem(FIRST_RUN_GUIDE_STORAGE_KEY) !== DISMISSED_VALUE;
  } catch {
    return true;
  }
}

/** Persist only the user's choice to hide the introductory guide. */
export function dismissFirstRunGuide(storage = browserStorage()) {
  if (!storage) return false;
  try {
    storage.setItem(FIRST_RUN_GUIDE_STORAGE_KEY, DISMISSED_VALUE);
    return true;
  } catch {
    return false;
  }
}

/** Allow the user to reopen the guide from Help & Support. */
export function reopenFirstRunGuide(storage = browserStorage()) {
  if (!storage) return false;
  try {
    storage.removeItem(FIRST_RUN_GUIDE_STORAGE_KEY);
    return true;
  } catch {
    return false;
  }
}
