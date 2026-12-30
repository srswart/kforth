// The only elements exposed to knotforth. A successful Run owns a new set of
// listeners. Retiring their signal also discards that session's event queue.
export function setupControls(deliver, report) {
  const panel = document.querySelector("#controls");
  const button = document.querySelector("#ui-button");
  const label = document.querySelector("#ui-label");
  const board = document.querySelector("#board");
  const canvas = document.querySelector("#ui-canvas");
  const ctx = canvas?.getContext("2d");
  const hint = document.querySelector("#ui-hint");
  let lifetime;
  let click = false;
  let point = false;
  let marker;

  function available() {
    return [button?.isConnected, label?.isConnected, canvas?.isConnected && !!ctx];
  }

  function detach() {
    lifetime?.abort();
    lifetime = null;
  }

  function listen(view) {
    detach();
    lifetime = new AbortController();
    const {signal} = lifetime;
    const queue = [];
    let draining = false;
    async function enqueue(data) {
      if (signal.aborted) return;
      if (queue.length >= 32) {
        report("Control event queue full");
        return;
      }
      queue.push(data);
      if (draining) return;
      draining = true;
      try {
        while (queue.length && !signal.aborted) await deliver(queue.shift());
      } finally {
        draining = false;
      }
    }
    click = view.click;
    if (click) button.addEventListener("click", () => enqueue("click"), {signal});
    point = view.point;
    if (!point) return;

    function select(x, y) {
      if (x >= 0 && x < canvas.width && y >= 0 && y < canvas.height) {
        enqueue(JSON.stringify([x, y]));
      }
    }
    canvas.addEventListener("click", event => {
      const rect = canvas.getBoundingClientRect();
      select(Math.floor((event.clientX - rect.left) * canvas.width / rect.width),
             Math.floor((event.clientY - rect.top) * canvas.height / rect.height));
    }, {signal});
    canvas.addEventListener("keydown", event => {
      const [x, y] = marker ?? [0, 0];
      switch (event.key) {
        case "ArrowLeft": select(x - 1, y); break;
        case "ArrowRight": select(x + 1, y); break;
        case "ArrowUp": select(x, y - 1); break;
        case "ArrowDown": select(x, y + 1); break;
        default: return;
      }
      event.preventDefault();
    }, {signal});
  }

  function draw(view) {
    marker = view.marker;
    board.hidden = !point && !marker;
    if (!ctx) return;
    const [width, height] = view.grid;
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
      canvas.style.backgroundSize = (100 / width) + "% " + (100 / height) + "%";
    }
    canvas.tabIndex = point ? 0 : -1;
    hint.hidden = !point;
    ctx.clearRect(0, 0, width, height);
    if (marker) {
      ctx.fillStyle = "#68edbf";
      ctx.fillRect(...marker, 1, 1);
    }
    const name = width + " by " + height + " grid";
    canvas.setAttribute("aria-label", marker ? name + ", marker at " + marker.join(", ") : name);
  }

  function render(view, replace) {
    if (replace || !lifetime || click !== view.click || point !== view.point) listen(view);
    draw(view);
    if (button) {
      button.hidden = view.button === null && !click;
      button.disabled = !click;
      button.textContent = view.button ?? "Click";
    }
    if (label) {
      label.hidden = view.label === null;
      label.textContent = view.label ?? "";
    }
    panel.hidden = board.hidden && !click && view.label === null && view.button === null;
  }

  return {available, detach, render};
}
