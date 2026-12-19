"""Offline Qwen3 GGUF adapter. No access to tasks, keys or probe results."""
from hashlib import sha256
from importlib.metadata import version


def local(path, protocol):
    from llama_cpp import Llama

    cfg = protocol["model"]
    if not path or sha256(path.read_bytes()).hexdigest() != cfg["sha256"]:
        raise ValueError("Wrong model weights")
    if version("llama-cpp-python") != cfg["llama_cpp_python"]:
        raise ValueError("Wrong llama-cpp-python version")
    llm = Llama(model_path=str(path), n_ctx=cfg["context"], n_threads=cfg["threads"],
                n_threads_batch=cfg["threads"], seed=cfg["seed"], verbose=False)

    def complete(question):
        # Qwen3 non-thinking ChatML. Start every completion from token zero.
        prompt = (f"<|im_start|>system\n{protocol['system']}<|im_end|>\n"
                  f"<|im_start|>user\n{question}<|im_end|>\n"
                  "<|im_start|>assistant\n<think>\n\n</think>\n\n")
        llm.reset()
        if len(llm.tokenize(prompt.encode(), special=True)) + cfg["max_tokens"] > cfg["context"]:
            raise ValueError("Trial prompt would truncate")
        result = llm(prompt, temperature=0.0, repeat_penalty=1.0, max_tokens=cfg["max_tokens"],
                     stop=["<|im_end|>", "<|im_start|>"])["choices"][0]
        return result["text"], result["finish_reason"]

    return complete
