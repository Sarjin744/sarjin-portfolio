import init from "./pkg/sarjin_portfolio.js";

init().catch((err) => {
  console.error("WASM init failed:", err);
});
