// One fresh instance per tuple. Only execution of the checked direct body can satisfy
// an expected trap. Loading, decoding and reading results are host operations.
const [file, id, width, route, ...tuples] = process.argv.slice(1);
const bytes = require("node:fs").readFileSync(file);
const program = new WebAssembly.Module(bytes);
for (const tuple of tuples) {
    const { exports: guest } = new WebAssembly.Instance(program);
    const invoke = guest[`__kf_test_${id}`];
    const direct = route === "wasm-direct";
    let trap;
    try {
        if (invoke(...(tuple ? tuple.split(",").map(Number) : [])) === 1) trap = "checked Rust error";
    } catch (error) {
        if (!direct || !(error instanceof WebAssembly.RuntimeError)) throw error;
        trap = error.message;
    }
    if (trap) {
        const site = guest.__kf_contract?.();
        if (site) trap = `contract ${site - 1} ${Math.max(0, guest.__kf_call() - 1)}`;
        console.log("trap " + trap);
    } else {
        const values = Array.from({length: Number(width)}, (_, i) =>
            direct ? guest[`__kf_slot_${i}`]() : guest.__kf_slot(i));
        console.log(JSON.stringify(values));
    }
}
