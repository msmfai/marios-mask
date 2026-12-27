const inputs = {
  sm64: document.querySelector("#sm64-rom"),
  oot: document.querySelector("#oot-rom"),
  mm: document.querySelector("#mm-rom"),
};
const names = {
  sm64: document.querySelector("#sm64-name"),
  oot: document.querySelector("#oot-name"),
  mm: document.querySelector("#mm-name"),
};
const buildButton = document.querySelector("#build-rom");
const downloadRom = document.querySelector("#download-rom");
const status = document.querySelector("#patcher-status");
const customPalette = [...document.querySelectorAll("[data-mario-part]")];
const paletteRadios = [...document.querySelectorAll('input[name="mario-colour"]')];
const paletteConfirmation = document.querySelector("#palette-confirmation");
const confirmPalette = document.querySelector("#confirm-palette");
const cancelPalette = document.querySelector("#cancel-palette");
const palettes = {
  green: [[133, 56, 37], [30, 105, 27], [255, 255, 236], [71, 51, 42], [248, 191, 153], [222, 164, 69]],
  red: [[0, 0, 255], [255, 0, 0], [255, 255, 255], [114, 28, 14], [254, 193, 121], [115, 6, 0]],
};
const PALETTE_ACKNOWLEDGEMENT_KEY = "marios-mask-noncanonical-palette-understood";

let workerReady = false;
let building = false;
let downloadUrl = null;
let activePalette = "green";
let pendingPalette = null;
let paletteAcknowledged = false;
try {
  paletteAcknowledged = localStorage.getItem(PALETTE_ACKNOWLEDGEMENT_KEY) === "yes";
} catch {
  // Private browsing or locked-down storage still gets a one-time page acknowledgement.
}
const stableVersion = fetch("stable.json")
  .then((response) => response.json())
  .then((stable) => stable.version)
  .catch(() => "latest");
const versionLabel = document.querySelector("#builder-version");
// The standalone page already has its version, even when opened offline.
if (!versionLabel.textContent) {
  stableVersion.then((version) => {
    if (/^\d+\.\d+\.\d+$/.test(version)) versionLabel.textContent = `Beta ${version}`;
  });
}
const worker = new Worker(new URL("patcher-worker.js", import.meta.url), { type: "module" });

function setStatus(message, error = false) {
  status.textContent = message;
  status.classList.toggle("error", error);
}

function updateButton() {
  const hasAllRoms = Object.values(inputs).every((input) => input.files.length === 1);
  buildButton.disabled = !workerReady || !hasAllRoms || building;
}

for (const [key, input] of Object.entries(inputs)) {
  input.addEventListener("change", () => {
    names[key].textContent = input.files[0]?.name || "Select local ROM";
    updateButton();
  });
}

function selectPalette(name) {
  document.querySelector(`input[name="mario-colour"][value="${name}"]`).checked = true;
  activePalette = name;
  for (const input of customPalette) input.disabled = name !== "custom";
}

function confirmNonCanonicalPalette(name) {
  if (paletteAcknowledged) {
    selectPalette(name);
    return;
  }
  const label = name === "red" ? "Original" : "Custom";
  pendingPalette = name;
  selectPalette(activePalette);
  confirmPalette.textContent = `I understand — use ${label}`;
  paletteConfirmation.returnValue = "";
  paletteConfirmation.showModal();
}

for (const radio of paletteRadios) {
  radio.addEventListener("change", () => {
    if (!radio.checked) return;
    if (radio.value === "green") {
      pendingPalette = null;
      selectPalette("green");
      return;
    }
    confirmNonCanonicalPalette(radio.value);
  });
}

paletteConfirmation.addEventListener("close", () => {
  selectPalette(activePalette);
  pendingPalette = null;
});

confirmPalette.addEventListener("click", () => {
  if (!pendingPalette) return;
  paletteAcknowledged = true;
  try {
    localStorage.setItem(PALETTE_ACKNOWLEDGEMENT_KEY, "yes");
  } catch {
    // The in-memory acknowledgement remains valid for this page visit.
  }
  selectPalette(pendingPalette);
  pendingPalette = null;
  paletteConfirmation.close("confirm");
});

cancelPalette.addEventListener("click", () => {
  pendingPalette = null;
  paletteConfirmation.close("cancel");
});

selectPalette("green");

// The ROM never leaves the browser, so GitHub cannot see it being downloaded.
// Each stable release carries tiny tracker assets; requesting one once per
// built ROM adds the build to that release's download count. Standard builds
// keep the original tracker so counts stay comparable across releases; every
// other mode has its own, so the counts show which modes players choose. The
// response is opaque and ignored, and a failure never affects the patcher.
// GitHub counts the request at its redirect, so the count holds even if the
// file host moves.
function trackerName(mode) {
  return mode === "standard"
    ? "web-patcher-download-tracker.txt"
    : `web-patcher-download-tracker-${mode}.txt`;
}

function countWebDownload(version, mode) {
  fetch(`https://github.com/msmfai/marios-mask/releases/download/beta-v${version}/${trackerName(mode)}`, {
    mode: "no-cors",
    cache: "no-store",
    credentials: "omit",
    keepalive: true,
  }).catch(() => {});
}

function rgbFromHex(value) {
  return [1, 3, 5].map((offset) => Number.parseInt(value.slice(offset, offset + 2), 16));
}

function selectedMode() {
  return document.querySelector('input[name="game-mode"]:checked').value;
}

function selectedVariant() {
  return {
    edition: document.querySelector('input[name="edition"]:checked').value,
    fps: Number(document.querySelector('input[name="fps"]:checked').value),
  };
}

function selectedPalette() {
  const preset = document.querySelector('input[name="mario-colour"]:checked').value;
  return palettes[preset] || customPalette.map((input) => rgbFromHex(input.value));
}

let builtMode = "standard";
let builtVariant = { edition: "lite", fps: 20 };

worker.addEventListener("message", async ({ data }) => {
  if (data.type === "ready") {
    workerReady = true;
    setStatus("Ready. Select the three ROMs above.");
  } else if (data.type === "status") {
    setStatus(data.message);
  } else if (data.type === "complete") {
    downloadUrl = URL.createObjectURL(new Blob([data.rom], { type: "application/octet-stream" }));
    downloadRom.href = downloadUrl;
    downloadRom.download = `Marios-Mask-v${await stableVersion}-${builtVariant.edition}-${builtVariant.fps}fps.z64`;
    downloadRom.hidden = false;
    downloadRom.click();
    countWebDownload(await stableVersion, builtMode);
    building = false;
    setStatus("Complete. Your patched ROM has been downloaded.");
    updateButton();
  } else if (data.type === "error") {
    building = false;
    setStatus(data.message, true);
    updateButton();
  }
});

worker.addEventListener("error", () => {
  building = false;
  setStatus("The browser patcher could not start. Try the downloadable builder below.", true);
  updateButton();
});

buildButton.addEventListener("click", async () => {
  if (downloadUrl) URL.revokeObjectURL(downloadUrl);
  downloadUrl = null;
  downloadRom.hidden = true;
  building = true;
  updateButton();
  setStatus("Reading local ROMs…");
  builtMode = selectedMode();
  builtVariant = selectedVariant();
  try {
    const [sm64, oot, mm] = await Promise.all(
      Object.values(inputs).map((input) => input.files[0].arrayBuffer()),
    );
    worker.postMessage(
      { type: "build", sm64, oot, mm, palette: selectedPalette(), mode: builtMode, ...builtVariant },
      [sm64, oot, mm],
    );
  } catch (error) {
    building = false;
    setStatus(`Could not read the selected files: ${error.message}`, true);
    updateButton();
  }
});

window.addEventListener("pagehide", () => {
  if (downloadUrl) URL.revokeObjectURL(downloadUrl);
});

// Update check: a builder saved from an older release reads the site's release feed and, when it
// names a newer stable release, shows a banner linking that release's web builder.
const UPDATE_FEED = "https://msmfai.github.io/marios-mask/stable.json";

function isNewerVersion(candidate, current) {
  const parse = (value) => (/^\d+\.\d+\.\d+$/.test(value) ? value.split(".").map(Number) : null);
  const newer = parse(candidate);
  const older = parse(current);
  if (!newer || !older) return false;
  for (let part = 0; part < 3; part++) {
    if (newer[part] !== older[part]) return newer[part] > older[part];
  }
  return false;
}

async function checkForUpdate() {
  try {
    const current = await stableVersion;
    const response = await fetch(UPDATE_FEED, { cache: "no-store" });
    if (!response.ok) return;
    const feed = await response.json();
    if (!isNewerVersion(feed.version, current) || typeof feed.assets?.web !== "string") return;
    const url = `https://github.com/${feed.repository}/releases/download/${feed.tag}/${feed.assets.web}`;
    if (!/^https:\/\/github\.com\/[A-Za-z0-9_./-]+$/.test(url) || url.includes("..")) return;
    const banner = document.createElement("p");
    banner.className = "update-banner";
    banner.setAttribute("role", "status");
    const link = document.createElement("a");
    link.href = url;
    link.rel = "noopener";
    link.textContent = "Download the new builder";
    versionLabel.textContent = `Beta ${feed.version} available`;
    banner.append(`You're using Beta ${current}. `, link);
    versionLabel.after(banner);
  } catch {
    // Offline or no feed: no banner.
  }
}

checkForUpdate();
