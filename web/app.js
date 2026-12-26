import init, { run_sort } from "./pkg/cli_sort.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const algoEl = document.getElementById("algoSel");
const algoBadge = document.getElementById("algoBadge");
const keyEl = document.getElementById("keyField");
const delimEl = document.getElementById("delimInput");
const flagN = document.getElementById("flagN");
const flagR = document.getElementById("flagR");
const flagU = document.getElementById("flagU");
const flagF = document.getElementById("flagF");
const inputEl = document.getElementById("inputText");
let ready = false;

const PRESETS = {
  words: { n: false, r: false, u: false, f: false, k: 0, d: "", text: "delta\nalpha\nCharlie\nbravo\nalpha\n" },
  csv: { n: true, r: true, u: true, f: false, k: 2, d: ",", text: "a,10\nb,2\nc,100\nd,2\n" },
};

function run() {
  if (!ready) return;
  algoBadge.textContent = algoEl.value;
  terminalEl.textContent = run_sort(
    inputEl.value,
    algoEl.value,
    flagN.checked,
    flagR.checked,
    flagU.checked,
    flagF.checked,
    Number(keyEl.value) || 0,
    delimEl.value,
  );
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    const p = PRESETS[btn.dataset.preset];
    if (!p) return;
    flagN.checked = p.n;
    flagR.checked = p.r;
    flagU.checked = p.u;
    flagF.checked = p.f;
    keyEl.value = String(p.k);
    delimEl.value = p.d;
    inputEl.value = p.text;
    run();
  });
}
for (const el of [algoEl, keyEl, flagN, flagR, flagU, flagF]) el.addEventListener("change", run);
for (const el of [delimEl, inputEl]) el.addEventListener("input", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
