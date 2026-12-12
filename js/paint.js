import { height, universe, width, markDataChanged } from "./index.js";
import { sizeMap } from "./components/ui";
const canvas = document.getElementById("sand-canvas");

const eventDistance = (a, b) => {
  return Math.sqrt(
    Math.pow(a.clientX - b.clientX, 2) + Math.pow(a.clientY - b.clientY, 2),
    2
  );
};

const magnitude = (a) => {
  return Math.sqrt(Math.pow(a.clientX, 2) + Math.pow(a.clientY, 2), 2);
};

const norm = (a) => {
  let mag = magnitude(a);
  return { clientX: a.clientX / mag, clientY: a.clientY / mag };
};
const scale = (a, s) => {
  return { clientX: a.clientX * s, clientY: a.clientY * s };
};
const add = (a, b) => {
  return { clientX: a.clientX + b.clientX, clientY: a.clientY + b.clientY };
};
const sub = (a, b) => {
  return { clientX: a.clientX - b.clientX, clientY: a.clientY - b.clientY };
};

let painting = false;
let lastPaint = null;
let repeat = null;
let lastHeat = 0;

canvas.addEventListener("mousedown", (event) => {
  event.preventDefault();
  if (window.UI?.state.inspectMode) {window.UI.probeSpot(event,true);return;}
  if (window.UI) universe.push_undo();
  painting = true;
  clearInterval(repeat);
  repeat = window.setInterval(() => paint(event), 100);
  paint(event);
  lastPaint = event;
});

document.body.addEventListener("mouseup", (event) => {
  clearInterval(repeat);
  if (painting) {
    event.preventDefault();
    lastPaint = null;
    painting = false;
  }
});

canvas.addEventListener("mousemove", (event) => {
  clearInterval(repeat);
  smoothPaint(event);
});

canvas.addEventListener("mouseleave", (event) => {
  clearInterval(repeat);
  lastPaint = null;
});

canvas.addEventListener("touchstart", (event) => {
  if (window.UI?.state.inspectMode) {
    if (event.cancelable) event.preventDefault();
    window.UI.probeSpot(event,true);
    return;
  }
  if (window.UI) universe.push_undo();
  if (event.cancelable) {
    event.preventDefault();
  }
  painting = true;
  lastPaint = null;
  handleTouches(event);
});

canvas.addEventListener("touchend", (event) => {
  if (event.cancelable) {
    event.preventDefault();
  }
  lastPaint = null;
  painting = false;
  clearInterval(repeat);
});

canvas.addEventListener("touchcancel", () => {
  lastPaint = null;
  painting = false;
  clearInterval(repeat);
});

canvas.addEventListener("touchmove", (event) => {
  if (event.cancelable) {
    event.preventDefault();
  }
  clearInterval(repeat);
  handleTouches(event);
});

function smoothPaint(event) {
  clearInterval(repeat);
  repeat = window.setInterval(() => paint(event), 100);
  let startEvent = { clientX: event.clientX, clientY: event.clientY };
  if (!painting) {
    return;
  }
  let size = sizeMap[window.UI.state.size];
  let i = 0;
  const rect = canvas.getBoundingClientRect();
  let step = Math.max(0.5, size / 5 * rect.width / width);
  if (lastPaint) {
    while (eventDistance(startEvent, lastPaint) > step) {
      let d = eventDistance(startEvent, lastPaint);
      lastPaint = add(
        lastPaint,
        scale(norm(sub(lastPaint, event)), -Math.min(step, d))
      );
      i++;
      if (i > 1000) {
        break;
      }
      paint(lastPaint);
    }
  }
  paint(startEvent);

  lastPaint = event;
}

const handleTouches = (event) => {
  let touches = Array.from(event.touches);
  if (touches.length == 1) {
    smoothPaint(touches[0]);
  } else {
    touches.forEach(paint);
  }
};

const paint = (event) => {
  if (window.UI?.state.inspectMode || !painting) {
    return;
  }
  const boundingRect = canvas.getBoundingClientRect();

  const scaleX = width / boundingRect.width;
  const scaleY = height / boundingRect.height;

  const canvasLeft = (event.clientX - boundingRect.left) * scaleX;
  const canvasTop = (event.clientY - boundingRect.top) * scaleY;

  const x = Math.max(0, Math.min(Math.floor(canvasLeft), width - 1));
  const y = Math.max(0, Math.min(Math.floor(canvasTop), height - 1));
  const selected = window.UI.state.selectedElement;
  if (selected === -1) return;
  const size = sizeMap[window.UI.state.size];
  if (selected === -2 || selected === -3) {
    // Heat and cool deliver a gentle dose per input event, not one per
    // interpolated stroke point: the old path stacked ±60 °C on every
    // overlapping sample and appeared not to spread at all.
    const now = performance.now();
    if (now - lastHeat < 90) return;
    lastHeat = now;
    universe.heat_brush(x, y, size, selected === -2 ? 5 : -5);
  } else {
    universe.paint(x, y, size, selected);
  }
  markDataChanged();
};
