import { useEffect, useRef, useState } from "react";
import { relaunch } from "@tauri-apps/plugin-process";
import { invoke } from "@tauri-apps/api/core";

type UpdateInfo = {
  version: string;
  body?: string | null;
};

const isTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
const isDevBuild = (import.meta as ImportMeta & { env?: { DEV?: boolean } }).env?.DEV === true;

async function checkWithTimeout(): Promise<UpdateInfo | null> {
  return invoke<UpdateInfo | null>("check_signed_update");
}

export default function UpdateNotice() {
  const [available, setAvailable] = useState<UpdateInfo | null>(null);
  const [message, setMessage] = useState("");
  const [installing, setInstalling] = useState(false);
  const [checking, setChecking] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const checkingRef = useRef(false);
  const installingRef = useRef(false);

  async function checkForUpdates() {
    if (!isTauri() || isDevBuild || installingRef.current || checkingRef.current) return;
    checkingRef.current = true;
    setChecking(true);
    setDismissed(false);
    setMessage("Checking for a signed update…");
    try {
      const update = await checkWithTimeout();
      setAvailable(update);
      setMessage(update ? "" : "UJANI is up to date. No signed update is currently available.");
    } catch (error) {
      setMessage("Update check: " + String(error));
    } finally {
      checkingRef.current = false;
      setChecking(false);
    }
  }

  useEffect(() => {
    if (!isTauri() || isDevBuild) return;
    // Update metadata is fetched only after the user opens Updates & releases.
    // Mounting the app must not create an unsolicited network request.
    const onManualCheck = () => { void checkForUpdates(); };
    window.addEventListener("ujani-check-updates", onManualCheck);
    return () => {
      window.removeEventListener("ujani-check-updates", onManualCheck);
    };
  }, []);

  async function installUpdate() {
    if (!available || installingRef.current || checkingRef.current) return;
    installingRef.current = true;
    setInstalling(true);
    setMessage("Confirm installation in the native UJANI dialog…");
    try {
      await invoke<void>("install_signed_update", {
        expectedVersion: available.version,
      });
      setAvailable(null);
      setMessage("Update installed. Restarting UJANI…");
      try {
        await relaunch();
      } catch (error) {
        setMessage("Update installed, but UJANI could not restart automatically. Close and reopen the application. " + String(error));
        setInstalling(false);
        installingRef.current = false;
      }
    } catch (error) {
      setMessage("Update could not be installed: " + String(error));
      setInstalling(false);
      installingRef.current = false;
    }
  }

  if (dismissed || (!available && !message)) return null;
  return (
    <section className="update-notice" role="status" aria-live="polite">
      <div className="update-notice__content">
        <strong className="update-notice__title">
          {available ? "UJANI update available · " + available.version : "UJANI update center"}
        </strong>
        <span className="update-notice__message">
          {message || available?.body || "A signed update is ready to install."}
        </span>
      </div>
      <div className="update-notice__actions">
        {!available && !installing && <button type="button" onClick={() => { void checkForUpdates(); }} disabled={checking}>
          {checking ? "Checking…" : "Check again"}
        </button>}
        {available && <button type="button" onClick={installUpdate} disabled={installing || checking}>
          {installing ? "Installing…" : "Install and restart"}
        </button>}
        {!installing && <button type="button" onClick={() => { setAvailable(null); setDismissed(true); }} disabled={checking} aria-label="Dismiss update notice">Later</button>}
      </div>
    </section>
  );
}
