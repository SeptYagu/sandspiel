// Keep the two canvas layers aligned. Fit the square world inside its own
// responsive viewport; the controls never cover the simulation.
const stage = document.getElementById("world-stage");
const sand = document.getElementById("sand-canvas");
const fluid = document.getElementById("fluid-canvas");

function resize() {
  if (!stage || !sand || !fluid) return;
  const bounds = stage.getBoundingClientRect();
  const side = Math.max(1, Math.floor(Math.min(bounds.width, bounds.height) - 8));
  for (const canvas of [sand, fluid]) {
    canvas.style.width = side + "px";
    canvas.style.height = side + "px";
  }
}
// Modern browsers size the two canvases directly from the CSS container.
// Keep the existing JavaScript fallback for older mobile browsers.
if (stage && !(window.CSS && CSS.supports("width", "1cqw") && CSS.supports("height", "1cqh"))) {
  resize();
  if (typeof ResizeObserver !== "undefined") {
    const observer = new ResizeObserver(resize);
    observer.observe(stage);
  }
  window.addEventListener("resize", resize);
  window.addEventListener("deviceorientation", resize);
}
