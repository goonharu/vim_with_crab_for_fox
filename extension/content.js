// content.js = the thin glue. It runs inside every web page and does 3 jobs:
//   1. load our Rust
//   2. show a hello message
//   3. pass key presses to Rust

// Loading takes a moment, so this is an async function:
// `await` means "wait here until it's finished".
async function start() {
  // wasm_bindgen comes from pkg/crabfox.js, the file wasm-pack makes.
  // Calling it loads the compiled Rust. After that, our Rust functions
  // are available as wasm_bindgen.greeting(...) and so on.
  const rustFile = browser.runtime.getURL("pkg/crabfox_bg.wasm");
  await wasm_bindgen({ module_or_path: rustFile });

  // location.hostname = the site's name, like "github.com".
  showHello(wasm_bindgen.greeting(location.hostname));

  // Every time a key is pressed, run onKey.
  // `true` = we get the key before the website does.
  window.addEventListener("keydown", onKey, true);
}

function onKey(event) {
  // event.key = the key's name: "j", "k", "J", "Enter"...

  // YOUR TURN (3 of 3): ask Rust how far to scroll for this key,
  // and save the answer in a variable called `amount`.
  //
  // Example with the same shape (from start() above, saved in a variable):
  //     const message = wasm_bindgen.greeting(location.hostname);
  const amount = wasm_bindgen.scroll_amount(event.key)

  // Rust's None becomes `undefined` in JavaScript.
  // So this means "not our key: stop here and leave it alone".
  if (amount === undefined) return;

  // Rust's Some(60) becomes plain 60. Scroll by 0 sideways, `amount` down.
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
