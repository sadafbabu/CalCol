(function () {
  "use strict";
  const sw = navigator.serviceWorker;
  let checking = false;
  let status = "";
  let registrationPromise;

  function setStatus(message) {
    status = message;
    window.dispatchEvent(new CustomEvent("calcol:update-status"));
  }

  function register() {
    if (!sw) return Promise.resolve(null);
    if (!registrationPromise) {
      registrationPromise = sw.register("./sw.js", { updateViaCache: "none" })
        .catch((error) => {
          registrationPromise = undefined;
          throw error;
        });
    }
    return registrationPromise;
  }

  function waitUntilInstalled(worker) {
    if (!worker) return Promise.resolve(null);
    return new Promise((resolve, reject) => {
      let timer;
      const finish = (error) => {
        clearTimeout(timer);
        worker.removeEventListener("statechange", check);
        error ? reject(error) : resolve(worker);
      };
      const check = () => {
        if (worker.state === "installed" || worker.state === "activated") finish();
        else if (worker.state === "redundant") finish(new Error("Update install failed"));
      };
      timer = setTimeout(() => finish(new Error("Update install timed out")), 20000);
      worker.addEventListener("statechange", check);
      check();
    });
  }

  function activateAndReload(worker) {
    return new Promise((resolve, reject) => {
      let timer;
      const cleanup = () => {
        clearTimeout(timer);
        sw.removeEventListener("controllerchange", onController);
      };
      const onController = () => {
        cleanup();
        resolve();
      };
      timer = setTimeout(() => {
        cleanup();
        reject(new Error("Update activation timed out"));
      }, 15000);
      sw.addEventListener("controllerchange", onController, { once: true });
      try {
        if (sw.controller === worker) onController();
        else worker.postMessage({ type: "CALCOL_SKIP_WAITING" });
      } catch (error) {
        cleanup();
        reject(error);
      }
    });
  }

  window.__calcolUpdateStatus = () => status;
  window.__calcolRequestUpdate = async function () {
    if (checking) return;
    if (navigator.onLine === false) {
      setStatus("Offline. Reconnect to check for updates.");
      return;
    }
    checking = true;
    setStatus("Checking for updates…");
    try {
      const registration = await register();
      if (registration) {
        if (!registration.waiting) await registration.update();
        const candidate = registration.waiting || await waitUntilInstalled(registration.installing);
        if (candidate && candidate.state !== "activated") {
          setStatus("Applying update…");
          await activateAndReload(candidate);
        }
      }
      // Manual refresh only. No localStorage/cache clearing or automatic reload
      // while the user has an in-progress calculation.
      window.location.reload();
    } catch (_) {
      setStatus("Could not update. Try again when online.");
    } finally {
      checking = false;
    }
  };

  if (sw) {
    window.addEventListener("load", () => { register().catch(() => {}); }, { once: true });
  }
})();
