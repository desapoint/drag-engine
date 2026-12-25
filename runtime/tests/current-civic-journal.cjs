// Exact current Civic creation/restart journal, from the canonical Rust
// restore_new_run contract. Never infer it from observed runtime storage.
module.exports = [45,77,102,104].map(op=>({Action:[op,0]}));
