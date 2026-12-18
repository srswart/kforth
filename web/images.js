// Read the source dimensions before asking the browser to allocate a bitmap.
function dimensions(data) {
  const view = new DataView(data);
  const size = view.byteLength;
  const invalid = new Error("Invalid or incomplete image header.");
  if (size >= 8 && view.getUint32(0) === 0x89504e47 && view.getUint32(4) === 0x0d0a1a0a) {
    if (size < 24 || view.getUint32(8) !== 13 || view.getUint32(12) !== 0x49484452) throw invalid;
    return [view.getUint32(16), view.getUint32(20)];
  }
  if (size < 2 || view.getUint16(0) !== 0xffd8) throw new Error("Choose a PNG or JPEG file.");

  // Skip JPEG metadata by segment length. A frame must precede the first scan.
  let offset = 2;
  while (offset < size) {
    if (view.getUint8(offset++) !== 0xff) break;
    while (offset < size && view.getUint8(offset) === 0xff) offset++;
    if (offset + 3 > size) break;
    const marker = view.getUint8(offset++);
    if (marker === 0xda || marker === 0xd9) break;
    const length = view.getUint16(offset);
    if (length < 2 || offset + length > size) break;
    if ([0xc0, 0xc1, 0xc2].includes(marker)) {
      if (length < 8) break;
      return [view.getUint16(offset + 5), view.getUint16(offset + 3)];
    }
    offset += length;
  }
  throw invalid;
}

function validate(width, height) {
  if (!width || !height) throw new Error("Invalid image dimensions.");
  if (width * height > 16_000_000) throw new Error("Choose an image up to 16 megapixels.");
}

async function decode(file, current) {
  if (!file.size) throw new Error("The selected file is empty.");
  if (file.size > 8 * 1024 * 1024) throw new Error("Choose a file up to 8 MiB.");
  validate(...dimensions(await file.arrayBuffer()));
  if (!current()) return;
  const bitmap = await createImageBitmap(file, {imageOrientation: "from-image"});
  const canvas = document.createElement("canvas");
  try {
    if (!current()) return;
    validate(bitmap.width, bitmap.height);
    const scale = Math.min(1, 1024 / Math.max(bitmap.width, bitmap.height));
    const width = canvas.width = Math.max(1, Math.round(bitmap.width * scale));
    const height = canvas.height = Math.max(1, Math.round(bitmap.height * scale));
    const ctx = canvas.getContext("2d");
    ctx.drawImage(bitmap, 0, 0, width, height);
    return ctx.getImageData(0, 0, width, height);
  } finally {
    bitmap.close();
    canvas.width = canvas.height = 0;
  }
}

export function setupImages(onImage, onError) {
  const input = document.querySelector("#picture");
  const open = document.querySelector("#open-image");
  const panel = document.querySelector("#preview");
  const canvas = document.querySelector("#canvas");
  const status = document.querySelector("#image-status");
  let revision = 0;

  function invalidate() {
    revision++;
    status.textContent = "";
  }

  open.onclick = () => {
    invalidate();
    input.click();
  };
  input.onchange = async () => {
    invalidate();
    const file = input.files[0];
    if (!file) return;
    input.value = "";
    const token = revision;
    const current = () => token === revision;
    status.textContent = "Reading…";
    try {
      const image = await decode(file, current);
      if (image && current()) onImage(image);
    } catch (error) {
      if (current()) onError(error.name === "InvalidStateError" ? "Invalid image data." : error.message);
    } finally {
      if (current()) status.textContent = "";
    }
  };

  return function update(engine, {stack, continuing, error}) {
    invalidate();
    open.disabled = continuing;
    const editable = !continuing && stack.at(-1)?.type === "Image";
    for (const button of panel.querySelectorAll("[data-word]")) {
      button.disabled = continuing || (!editable && button.dataset.word !== "drop");
    }
    if (error) return;
    const image = engine.preview();
    panel.hidden = !image;
    if (!image) {
      canvas.width = canvas.height = 0;
      return;
    }
    const {width, height, rgba} = image;
    canvas.width = width;
    canvas.height = height;
    canvas.setAttribute("aria-label", "Stack image, " + width + " by " + height + " pixels");
    canvas.getContext("2d").putImageData(new ImageData(rgba, width, height), 0, 0);
  };
}
