// The only elements exposed to kforth. A successful Run owns a new set of
// listeners. Retiring their signal also discards that session's event queue.
export function setupControls(deliver, report) {
  const panel = document.querySelector("#controls");
  const button = document.querySelector("#ui-button");
  const label = document.querySelector("#ui-label");
  let lifetime;
  let click = false;

  function available() {
    return [button?.isConnected, label?.isConnected];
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
  }

  function render(view, replace) {
    if (replace || !lifetime || click !== view.click) listen(view);
    if (button) {
      button.hidden = view.button === null && !click;
      button.disabled = !click;
      button.textContent = view.button ?? "Click";
    }
    if (label) {
      label.hidden = view.label === null;
      label.textContent = view.label ?? "";
    }
    panel.hidden = !click && view.label === null && view.button === null;
  }

  return {available, detach, render};
}
