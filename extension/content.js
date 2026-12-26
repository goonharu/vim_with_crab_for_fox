// Runs inside every web page. Loads the Rust code and passes key presses to it.

// Loads the Rust code, says hello, then starts listening for keys.
async function start() {
  // wasm_bindgen comes from pkg/crabfox.js, which wasm-pack generates.
  const rustFile = browser.runtime.getURL("pkg/crabfox_bg.wasm");
  await wasm_bindgen({ module_or_path: rustFile });

  showHello(wasm_bindgen.greeting(location.hostname));

  // true = see the key before the website does.
  window.addEventListener("keydown", onKey, true);
}

// Scrolls the page if Rust says this key scrolls.
function onKey(event) {
  const amount = wasm_bindgen.scroll_amount(event.key)

  // Not a scroll key, so leave it for the website.
  if (amount === undefined) return;

  window.scrollBy(0, amount);
}

// Puts a small message in the corner for 3 seconds.
function showHello(text) {
  const box = document.createElement("div");
  box.textContent = "🦀 " + text;
  box.style.cssText =
    "position:fixed; right:16px; bottom:16px; z-index:2147483647;" +
    "padding:10px 14px; border-radius:8px; font:14px sans-serif;" +
    "background:#222; color:#fff;";
  document.body.append(box);
  setTimeout(() => box.remove(), 3000);
}

start();
