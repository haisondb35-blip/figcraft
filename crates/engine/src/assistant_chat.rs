//! Save chat with file: the desktop app changes the bytes of a `.figcraft` file about to be
//! written, to put the assistant's conversation about it in (or take it out). Without a hook
//! (automation, figcraft-cli, the web app) a file is written as it is.

use std::sync::OnceLock;

/// The bytes to write for a file at a path instead of the ones given, or None to keep them.
pub type SaveHook = Box<dyn Fn(&str, &[u8]) -> Option<Vec<u8>> + Send + Sync>;

static HOOK: OnceLock<SaveHook> = OnceLock::new();

/// Sets the [`SaveHook`] (once per run).
pub fn set_hook(hook: SaveHook) {
    let _ = HOOK.set(hook);
}

/// `bytes` as the hook has them written to `path`.
pub(crate) fn hooked(path: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    HOOK.get().and_then(|hook| hook(path, bytes))
}

/// Applies the hook to the file just written at `path`: reads it back and writes the hooked bytes
/// over it, when the hook has any. Nothing happens without a hook (automation, the CLI, the web).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn rewrite(path: &str) -> crate::Result<()> {
    if HOOK.get().is_none() {
        return Ok(());
    }
    let bytes = crate::file_access::read_capped(path, 4 << 30)?;
    match hooked(path, &bytes) {
        Some(with_chat) => crate::file_access::write(path, &with_chat),
        None => Ok(()),
    }
}
