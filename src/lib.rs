//! The part of the Ruka extension that is code: it tells Zed how to start the
//! language server, which is the `ruka` tool run as `ruka lsp`.
//!
//! Zed compiles this to WebAssembly when the extension is installed. Everything
//! else the extension does, highlighting, indentation and the outline, is in
//! `languages/ruka/` and needs no code.

use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result, Worktree};

/// The name the language server has in `extension.toml` and in Zed's settings.
const SERVER: &str = "ruka";

struct RukaExtension;

impl zed::Extension for RukaExtension {
    fn new() -> Self {
        Self
    }

    /// The command that starts the server: the `ruka` named in the settings, or
    /// else the one on the `PATH`, with `lsp` as its only argument unless the
    /// settings give others.
    fn language_server_command(
        &mut self,
        _server: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(SERVER, worktree)
            .ok()
            .and_then(|settings| settings.binary);

        let arguments = binary
            .as_ref()
            .and_then(|binary| binary.arguments.clone())
            .unwrap_or_else(|| vec!["lsp".to_string()]);

        let command = binary
            .and_then(|binary| binary.path)
            .or_else(|| worktree.which("ruka"))
            .ok_or_else(|| {
                "the ruka tool was not found: put it on your PATH, or name it in Zed's settings \
                 under lsp.ruka.binary.path"
                    .to_string()
            })?;

        Ok(zed::Command {
            command,
            args: arguments,
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(RukaExtension);
