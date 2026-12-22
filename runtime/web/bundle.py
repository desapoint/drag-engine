"""Package the generated WASM glue and binary in a single offline HTML.
The JavaScript is only wasm-bindgen glue and initial canvas startup."""
from pathlib import Path
import base64, sys
out = Path(sys.argv[1])
html = Path(__file__).with_name("index.html").read_text()
glue = (out / "drag_runtime.js").read_text()
wasm = base64.b64encode((out / "drag_runtime_bg.wasm").read_bytes()).decode()
html = html.replace('<script src="drag_runtime.js"></script>', '<script>\n'+glue.replace("</script", "<\\/script")+'\n</script>')
html = html.replace("await wasm_bindgen();", 'await wasm_bindgen({module_or_path:Uint8Array.from(atob("'+wasm+'"),c=>c.charCodeAt(0))});')
audio = base64.b64encode((out / "audio_core.wasm").read_bytes()).decode()
html = html.replace('WebAssembly.compileStreaming(fetch("audio_core.wasm"))', 'WebAssembly.compile(Uint8Array.from(atob("'+audio+'"),c=>c.charCodeAt(0)))')
(out / "Drag-Engine-Rust-Offline.html").write_text(html)
